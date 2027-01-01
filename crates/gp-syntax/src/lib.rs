//! Bounded GP-A parsing and deterministic rendering for parsed records.

use gp_core::{
    is_name, name_byte, validate_record, Error, Record, Value, MAX_ATTR, MAX_BODY, MAX_DEPTH,
    MAX_RECORDS,
};
use std::collections::BTreeMap;

/// Parse a complete GP-A body without interpreting it as an instruction.
pub fn parse_a(body: &str) -> Result<Vec<Record>, Error> {
    if body.len() > MAX_BODY {
        return Err(Error::new("E_LIMIT", "body too large"));
    }
    Parser { body, pos: 0 }.parse()
}

struct Parser<'a> {
    body: &'a str,
    pos: usize,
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

    fn subject(&mut self) -> Result<String, Error> {
        let subject = match self.peek() {
            Some(b'"') => self.quoted()?,
            Some(b'$') => return Err(self.error("E_ALIAS", "alias not allowed in GP-A")),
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

    fn list(&mut self, depth: usize) -> Result<Value, Error> {
        self.pos += 1;
        if depth >= MAX_DEPTH {
            return Err(self.error("E_LIMIT", "value nesting exceeds limit"));
        }
        self.ws();
        let mut v = Vec::new();
        if !self.take(b')') {
            loop {
                v.push(self.value(depth + 1)?);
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

    fn value(&mut self, depth: usize) -> Result<Value, Error> {
        match self.peek() {
            Some(b'"') => Ok(Value::Str { v: self.quoted()? }),
            Some(b'$') => Err(self.error("E_ALIAS", "alias not allowed in GP-A")),
            Some(b'(') => self.list(depth),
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
            attributes.insert(key, self.value(0)?);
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
        let subject = self.subject()?;
        self.ws();
        self.require(b'=', "expected record assignment")?;
        self.ws();
        let value = self.value(0)?;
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

fn write_string(out: &mut String, text: &str, subject: bool) {
    if is_name(text) && (subject || !matches!(text, "true" | "false" | "null")) {
        out.push_str(text);
    } else {
        out.push_str(&serde_json::to_string(text).expect("a Rust string serializes as JSON"));
    }
}

fn write_value(out: &mut String, value: &Value) {
    match value {
        Value::Str { v } => write_string(out, v, false),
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
                write_value(out, item);
            }
            out.push(')');
        }
    }
}

/// Encode records obtained from a GP parser. Callers constructing records
/// themselves are responsible for supplying a valid canonical model.
pub fn encode_a(records: &[Record]) -> String {
    let mut out = String::new();
    for (index, record) in records.iter().enumerate() {
        if index > 0 {
            out.push_str("; ");
        }
        out.push_str(&record.kind);
        out.push(' ');
        write_string(&mut out, &record.subject, true);
        out.push('=');
        write_value(&mut out, &record.value);
        if !record.attributes.is_empty() {
            out.push('{');
            for (index, (key, value)) in record.attributes.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(key);
                out.push('=');
                write_value(&mut out, value);
            }
            out.push('}');
        }
    }
    out
}
