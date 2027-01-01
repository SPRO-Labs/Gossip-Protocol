//! Typed Gossip Protocol v0.1 records and core semantic validation.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

pub const MAX_BODY: usize = 65_536;
pub const MAX_RECORDS: usize = 256;
pub const MAX_ATTR: usize = 32;
pub const MAX_DEPTH: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    #[serde(rename = "k")]
    pub kind: String,
    #[serde(rename = "s")]
    pub subject: String,
    #[serde(rename = "v")]
    pub value: Value,
    #[serde(rename = "a")]
    pub attributes: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Value {
    Str { v: String },
    Num { v: String },
    Qty { v: String, u: String },
    Bool { v: bool },
    Null,
    List { v: Vec<Value> },
}

impl Value {
    fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str { v } => Some(v),
            _ => None,
        }
    }
}

/// A protocol diagnostic with an optional zero-based UTF-8 byte offset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub code: &'static str,
    pub message: &'static str,
    pub offset: Option<usize>,
}

impl Error {
    pub const fn new(code: &'static str, message: &'static str) -> Self {
        Self {
            code,
            message,
            offset: None,
        }
    }

    pub const fn at(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)?;
        if let Some(offset) = self.offset {
            write!(f, " at byte {offset}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}

#[derive(Deserialize)]
struct Registry {
    kinds: BTreeMap<String, String>,
    attributes: BTreeMap<String, String>,
    enums: BTreeMap<String, Vec<String>>,
}

fn registry() -> &'static Registry {
    static REGISTRY: OnceLock<Registry> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        serde_json::from_str(include_str!("../../../spec/core-registry.json"))
            .expect("the embedded GP core registry is valid")
    })
}

pub fn name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.')
}

pub fn is_name(value: &str) -> bool {
    let mut bytes = value.bytes();
    bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic()) && bytes.all(name_byte)
}

fn is_qualified(value: &str) -> bool {
    value.split_once('.').is_some_and(|(namespace, local)| {
        let mut bytes = namespace.bytes();
        bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
            && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            && is_name(local)
    })
}

fn enum_value(group: &str, value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| registry().enums[group].iter().any(|item| item == text))
}

fn valid_confidence(value: &Value) -> bool {
    let Value::Num { v } = value else {
        return false;
    };
    let (whole, fraction) = v.split_once('.').unwrap_or((v, ""));
    // The parser supplies a valid decimal lexeme. Negative zero is exactly zero.
    match whole {
        "0" => true,
        "-0" | "1" => fraction.bytes().all(|byte| byte == b'0'),
        _ => false,
    }
}

/// Validate the semantics of a syntactically parsed record.
pub fn validate_record(record: &Record) -> Result<(), Error> {
    let kind = record.kind.as_str();
    let attrs = &record.attributes;
    let value = &record.value;
    if record.subject.is_empty() {
        return Err(Error::new("E_SEMANTICS", "empty subject"));
    }
    if !registry().kinds.contains_key(kind) && !is_qualified(kind) {
        return Err(Error::new("E_FIELD", "unknown unqualified record kind"));
    }
    for (key, value) in attrs {
        if !registry().attributes.contains_key(key) && !is_qualified(key) {
            return Err(Error::new("E_FIELD", "unknown unqualified attribute"));
        }
        if registry().attributes.contains_key(key) && !matches!(key.as_str(), "conf" | "uncert") {
            let text = value
                .as_str()
                .ok_or(Error::new("E_TYPE", "attribute must be string"))?;
            if matches!(key.as_str(), "scope" | "authority") && text.is_empty() {
                return Err(Error::new("E_SEMANTICS", "empty scope or authority"));
            }
        }
    }
    match kind {
        "val" if !enum_value("validation", value) => {
            return Err(Error::new("E_SEMANTICS", "invalid validation status"));
        }
        "appr" | "auth" => {
            if !enum_value("approval", value) {
                return Err(Error::new(
                    "E_SEMANTICS",
                    "invalid approval or authorization status",
                ));
            }
            if !attrs.contains_key("scope") || (kind == "auth" && !attrs.contains_key("authority"))
            {
                return Err(Error::new(
                    "E_SEMANTICS",
                    "explicit scope or authority required",
                ));
            }
        }
        "dep" | "gate" | "sup" if value.as_str().is_none_or(str::is_empty) => {
            return Err(Error::new(
                "E_SEMANTICS",
                "expected one nonempty prerequisite",
            ));
        }
        _ => {}
    }
    if attrs
        .get("op")
        .is_some_and(|value| !enum_value("comparison", value))
    {
        return Err(Error::new("E_SEMANTICS", "unknown comparison"));
    }
    if attrs
        .get("prio")
        .is_some_and(|value| !enum_value("priority", value))
    {
        return Err(Error::new("E_SEMANTICS", "unknown priority"));
    }
    if attrs
        .get("conf")
        .is_some_and(|value| !valid_confidence(value))
    {
        return Err(Error::new(
            "E_SEMANTICS",
            "confidence must be a decimal between 0 and 1",
        ));
    }
    Ok(())
}

/// Human-facing label for a core kind, or the exact qualified extension name.
pub fn kind_label(kind: &str) -> &str {
    registry().kinds.get(kind).map_or(kind, String::as_str)
}
