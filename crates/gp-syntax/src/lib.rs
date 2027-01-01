//! Bounded GP-A parsing and deterministic rendering for parsed records.

use gp_core::{
    is_name, name_byte, validate_record, Error, Record, Value, MAX_ATTR, MAX_BODY, MAX_DEPTH,
    MAX_RECORDS,
};
use std::collections::BTreeMap;

mod context;
mod envelope;
mod json;
pub use context::{negotiate, Dictionary, Offer, Selection};
pub use envelope::{validate_envelope, Envelope, MAX_ENVELOPE_WIRE};

/// Parse a complete GP-A body without interpreting it as an instruction.
pub fn parse_a(body: &str) -> Result<Vec<Record>, Error> {
    parse(body, None)
}

/// Parse GP-X only under the verified context named by the envelope or binding.
pub fn parse_x(
    body: &str,
    dictionary: &Dictionary,
    id: &str,
    digest: &str,
) -> Result<Vec<Record>, Error> {
    dictionary.verify(id, digest)?;
    let records = parse(body, Some(dictionary))?;
    if encode_a(&records).len() > MAX_BODY {
        return Err(Error::new("E_LIMIT", "expanded body too large"));
    }
    Ok(records)
}

fn parse(body: &str, dictionary: Option<&Dictionary>) -> Result<Vec<Record>, Error> {
    if body.len() > MAX_BODY {
        return Err(Error::new("E_LIMIT", "body too large"));
    }
    Parser {
        body,
        pos: 0,
        dictionary,
        alias_bytes: 0,
    }
    .parse()
}

struct Parser<'a> {
    body: &'a str,
    pos: usize,
    dictionary: Option<&'a Dictionary>,
    alias_bytes: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.body.as_bytes().get(self.pos).copied()
    }

    fn take(&mut self, byte: u8) -> bool {
        if self.peek() != Some(byte) {
            return false;
        }
        self.pos += 1;
        true
    }

    fn require(&mut self, byte: u8, message: &'static str) -> Result<(), Error> {
        if self.take(byte) {
            Ok(())
        } else {
            Err(self.error("E_SYNTAX", message))
        }
    }

    fn error(&self, code: &'static str, message: &'static str) -> Error {
        Error::new(code, message).at(self.pos)
    }

    fn scan(&mut self, predicate: impl Fn(u8) -> bool) {
        while self.peek().is_some_and(&predicate) {
            self.pos += 1;
        }
    }

    fn ws(&mut self) -> bool {
        let start = self.pos;
        self.scan(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'));
        start != self.pos
    }

    fn name(&mut self) -> Result<String, Error> {
        let start = self.pos;
        if !self.peek().is_some_and(|byte| byte.is_ascii_alphabetic()) {
            return Err(self.error("E_SYNTAX", "expected name"));
        }
        self.scan(name_byte);
        Ok(self.body[start..self.pos].into())
    }

    fn quoted(&mut self) -> Result<String, Error> {
        let mut tokens =
            serde_json::Deserializer::from_str(&self.body[self.pos..]).into_iter::<String>();
        let value = tokens
            .next()
            .expect("a quote is present")
            .map_err(|_| self.error("E_SYNTAX", "invalid quoted string"))?;
        self.pos += tokens.byte_offset();
        Ok(value)
    }

    fn alias(&mut self, allowed: bool) -> Result<String, Error> {
        let dictionary = self
            .dictionary
            .filter(|_| allowed)
            .ok_or_else(|| self.error("E_ALIAS", "alias not allowed here"))?;
        self.pos += 1;
        let start = self.pos;
        if !matches!(self.peek(), Some(b'1'..=b'9')) {
            return Err(self.error("E_ALIAS", "invalid alias"));
        }
        self.scan(|byte| byte.is_ascii_digit());
        let value = dictionary
            .get(&self.body[start..self.pos])
            .ok_or_else(|| self.error("E_ALIAS", "unknown alias"))?;
        self.alias_bytes += value.len();
        if self.alias_bytes > MAX_BODY {
            return Err(self.error("E_LIMIT", "expanded alias data exceeds limit"));
        }
        Ok(value.to_owned())
    }

    fn subject(&mut self, allowed: bool) -> Result<String, Error> {
        let subject = match self.peek() {
            Some(b'"') => self.quoted()?,
            Some(b'$') => self.alias(allowed)?,
            _ => self.name()?,
        };
        if subject.is_empty() {
            return Err(self.error("E_SEMANTICS", "empty subject"));
        }
        Ok(subject)
    }

    fn number(&mut self) -> Result<Value, Error> {
        let start = self.pos;
        self.take(b'-');
        if !self.take(b'0') {
            let digits = self.pos;
            self.scan(|byte| byte.is_ascii_digit());
            if self.pos == digits {
                return Err(Error::new("E_SYNTAX", "expected decimal").at(start));
            }
        }
        if self.peek() == Some(b'.')
            && self
                .body
                .as_bytes()
                .get(self.pos + 1)
                .is_some_and(u8::is_ascii_digit)
        {
            self.pos += 1;
            self.scan(|byte| byte.is_ascii_digit());
        }
        let v = self.body[start..self.pos].to_owned();
        self.ws();
        if !self.take(b'[') {
            return Ok(Value::Num { v });
        }
        let unit = self.pos;
        self.scan(|byte| byte.is_ascii_alphanumeric() || b"%./^*_-".contains(&byte));
        if unit == self.pos {
            return Err(self.error("E_SYNTAX", "expected unit"));
        }
        let u = self.body[unit..self.pos].to_owned();
        self.require(b']', "expected closing unit bracket")?;
        Ok(Value::Qty { v, u })
    }

    fn list(&mut self, depth: usize, allowed: bool) -> Result<Value, Error> {
        self.pos += 1;
        if depth >= MAX_DEPTH {
            return Err(self.error("E_LIMIT", "value nesting exceeds limit"));
        }
        self.ws();
        let mut v = Vec::new();
        if !self.take(b')') {
            loop {
                v.push(self.value(depth + 1, allowed)?);
                self.ws();
                if self.take(b')') {
                    break;
                }
                self.require(b',', "expected list separator")?;
                self.ws();
            }
        }
        Ok(Value::List { v })
    }

    fn value(&mut self, depth: usize, allowed: bool) -> Result<Value, Error> {
        match self.peek() {
            Some(b'"') => Ok(Value::Str { v: self.quoted()? }),
            Some(b'$') => Ok(Value::Str {
                v: self.alias(allowed)?,
            }),
            Some(b'(') => self.list(depth, allowed),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => {
                let v = self.name()?;
                Ok(match v.as_str() {
                    "null" => Value::Null,
                    "true" => Value::Bool { v: true },
                    "false" => Value::Bool { v: false },
                    _ => Value::Str { v },
                })
            }
        }
    }

    fn attributes(&mut self) -> Result<BTreeMap<String, Value>, Error> {
        let mut attributes = BTreeMap::new();
        self.ws();
        if !self.take(b'{') {
            return Ok(attributes);
        }
        self.ws();
        loop {
            let key = self.name()?;
            if attributes.contains_key(&key) {
                return Err(self.error("E_FIELD", "duplicate attribute"));
            }
            if attributes.len() == MAX_ATTR {
                return Err(self.error("E_LIMIT", "too many attributes"));
            }
            self.ws();
            self.require(b'=', "expected attribute assignment")?;
            self.ws();
            let allowed = alias_attribute(&key);
            attributes.insert(key, self.value(0, allowed)?);
            self.ws();
            if self.take(b'}') {
                return Ok(attributes);
            }
            self.require(b',', "expected attribute separator")?;
            self.ws();
        }
    }

    fn record(&mut self) -> Result<Record, Error> {
        let kind = self.name()?;
        if !self.ws() {
            return Err(self.error("E_SYNTAX", "kind and subject must be separated"));
        }
        let subject = self.subject(alias_subject(&kind))?;
        self.ws();
        self.require(b'=', "expected record assignment")?;
        self.ws();
        let value = self.value(0, alias_value(&kind))?;
        let attributes = self.attributes()?;
        let record = Record {
            kind,
            subject,
            value,
            attributes,
        };
        validate_record(&record)?;
        Ok(record)
    }

    fn parse(mut self) -> Result<Vec<Record>, Error> {
        self.ws();
        let mut records = Vec::new();
        loop {
            if records.len() == MAX_RECORDS {
                return Err(self.error("E_LIMIT", "too many records"));
            }
            records.push(self.record()?);
            self.ws();
            if self.peek().is_none() {
                return Ok(records);
            }
            self.require(b';', "expected record separator")?;
            self.ws();
            if self.peek().is_none() {
                return Ok(records);
            }
        }
    }
}

fn alias_subject(kind: &str) -> bool {
    !matches!(kind, "appr" | "auth")
}

fn alias_value(kind: &str) -> bool {
    !matches!(kind, "appr" | "auth" | "val")
}

fn alias_attribute(key: &str) -> bool {
    !matches!(key, "state" | "scope" | "authority" | "op")
}

fn write_string(out: &mut String, text: &str, subject: bool, dictionary: Option<&Dictionary>) {
    let start = out.len();
    if is_name(text) && (subject || !matches!(text, "true" | "false" | "null")) {
        out.push_str(text);
    } else {
        out.push_str(&serde_json::to_string(text).expect("a Rust string serializes as JSON"));
    }
    if let Some(key) = dictionary.and_then(|dictionary| dictionary.key_for(text)) {
        if key.len() < out.len() - start - 1 {
            out.truncate(start);
            out.push('$');
            out.push_str(key);
        }
    }
}

fn write_value(out: &mut String, value: &Value, dictionary: Option<&Dictionary>) {
    match value {
        Value::Str { v } => write_string(out, v, false, dictionary),
        Value::Num { v } => out.push_str(v),
        Value::Qty { v, u } => {
            out.push_str(v);
            out.push('[');
            out.push_str(u);
            out.push(']');
        }
        Value::Bool { v } => out.push_str(if *v { "true" } else { "false" }),
        Value::Null => out.push_str("null"),
        Value::List { v } => {
            out.push('(');
            for (index, item) in v.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_value(out, item, dictionary);
            }
            out.push(')');
        }
    }
}

/// Encode records obtained from a GP parser. Callers constructing records
/// themselves are responsible for supplying a valid canonical model.
pub fn encode_a(records: &[Record]) -> String {
    encode(records, None)
}

/// Encode exact string aliases using an immutable dictionary.
pub fn encode_x(records: &[Record], dictionary: &Dictionary) -> String {
    encode(records, Some(dictionary))
}

fn encode(records: &[Record], dictionary: Option<&Dictionary>) -> String {
    let out = encode_with_separator(records, dictionary, "; ");
    if out.len() > MAX_BODY && records.len() > 1 {
        return encode_with_separator(records, dictionary, ";");
    }
    out
}

fn encode_with_separator(
    records: &[Record],
    dictionary: Option<&Dictionary>,
    separator: &str,
) -> String {
    let mut out = String::new();
    for (index, record) in records.iter().enumerate() {
        if index > 0 {
            out.push_str(separator);
        }
        out.push_str(&record.kind);
        out.push(' ');
        write_string(
            &mut out,
            &record.subject,
            true,
            dictionary.filter(|_| alias_subject(&record.kind)),
        );
        out.push('=');
        write_value(
            &mut out,
            &record.value,
            dictionary.filter(|_| alias_value(&record.kind)),
        );
        if !record.attributes.is_empty() {
            out.push('{');
            for (index, (key, value)) in record.attributes.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(key);
                out.push('=');
                write_value(&mut out, value, dictionary.filter(|_| alias_attribute(key)));
            }
            out.push('}');
        }
    }
    out
}

/// Human-facing view. Use `encode_a` for the exact machine-readable companion.
pub fn render_h(records: &[Record]) -> String {
    use std::fmt::Write;

    let mut out = String::new();
    for (index, record) in records.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        write!(
            out,
            "{} [{}]: ",
            gp_core::kind_label(&record.kind),
            record.kind
        )
        .expect("writing a String cannot fail");
        write_string(&mut out, &record.subject, true, None);
        out.push_str(" = ");
        write_value(&mut out, &record.value, None);
        if !record.attributes.is_empty() {
            out.push_str(" (");
            for (index, (key, value)) in record.attributes.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                out.push_str(key);
                out.push('=');
                write_value(&mut out, value, None);
            }
            out.push(')');
        }
    }
    out
}
