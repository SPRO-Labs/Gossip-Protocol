use crate::{json::strict_json, parse_a, parse_x, Dictionary, Selection};
use gp_core::{Error, Record};
use regex::Regex;
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::sync::OnceLock;

pub const MAX_ENVELOPE_WIRE: usize = 1_048_576;

const OPTIONAL_TEXT: [&str; 5] = ["thread", "reply_to", "sender", "recipient", "created_at"];
const REQUIRED: [&str; 4] = ["v", "mode", "id", "body"];

/// A validated envelope and its complete records. Retains the supplied metadata.
#[derive(Debug)]
pub struct Envelope {
    pub fields: Map<String, Value>,
    pub records: Vec<Record>,
}

fn text(value: &Value) -> Result<&str, Error> {
    value
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or(Error::new("E_TYPE", "expected nonempty envelope string"))
}

fn date_time(value: &str) -> bool {
    static DATE: OnceLock<Regex> = OnceLock::new();
    let date = DATE.get_or_init(|| {
        Regex::new(concat!(
            r"\A([0-9]{4})-(0[1-9]|1[0-2])-([0-9]{2})",
            r"[Tt](?:[01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]",
            r"(?:\.[0-9]+)?(?:[Zz]|[+-](?:[01][0-9]|2[0-3]):[0-5][0-9])\z"
        ))
        .expect("timestamp regex is valid")
    });
    let Some(parts) = date.captures(value) else {
        return false;
    };
    let year: u32 = parts[1].parse().expect("year contains four digits");
    let month: usize = parts[2].parse().expect("month contains two digits");
    let day: u32 = parts[3].parse().expect("day contains two digits");
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = [
        31,
        28 + u32::from(leap),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    (1..=days[month - 1]).contains(&day)
}

fn pack_name(value: &str) -> bool {
    static PACK: OnceLock<Regex> = OnceLock::new();
    PACK.get_or_init(|| {
        Regex::new(r"\A[a-z][a-z0-9-]*@[0-9]+\.[0-9]+\.[0-9]+\z").expect("pack regex is valid")
    })
    .is_match(value)
}

/// Decode an envelope atomically. Sender and recipient remain supplied claims.
/// A binding supplies authenticated identity and issuer-scoped replay handling.
pub fn validate_envelope(input: &str, dictionary: Option<&Dictionary>) -> Result<Envelope, Error> {
    decode(input, dictionary, None)
}

impl Selection<'_> {
    /// Validate under the negotiated context and exact pack versions.
    pub fn validate_envelope(&self, input: &str) -> Result<Envelope, Error> {
        decode(input, self.dictionary, Some(&self.packs))
    }
}

fn decode(
    input: &str,
    dictionary: Option<&Dictionary>,
    selected_packs: Option<&BTreeSet<&str>>,
) -> Result<Envelope, Error> {
    let Value::Object(fields) = strict_json(input, MAX_ENVELOPE_WIRE)? else {
        return Err(Error::new("E_TYPE", "expected envelope object"));
    };
    if REQUIRED.iter().any(|key| !fields.contains_key(*key))
        || fields.keys().any(|key| {
            let key = key.as_str();
            !REQUIRED.contains(&key)
                && !OPTIONAL_TEXT.contains(&key)
                && !matches!(key, "packs" | "context")
        })
    {
        return Err(Error::new("E_FIELD", "missing or unknown envelope field"));
    }
    if fields["v"].as_str() != Some("0.1") {
        return Err(Error::new("E_VERSION", "unsupported version"));
    }
    let mode = fields["mode"]
        .as_str()
        .filter(|mode| matches!(*mode, "A" | "X"))
        .ok_or(Error::new("E_MODE", "unsupported mode"))?;
    let id = text(&fields["id"])?;
    let body = text(&fields["body"])?;
    if id.chars().count() > 256 {
        return Err(Error::new("E_LIMIT", "message ID too long"));
    }
    for key in OPTIONAL_TEXT {
        if let Some(value) = fields.get(key) {
            let value = text(value)?;
            if key == "created_at" && !date_time(value) {
                return Err(Error::new("E_TYPE", "invalid date-time"));
            }
        }
    }
    if let Some(packs) = fields.get("packs") {
        let mut names = BTreeSet::new();
        let packs = packs
            .as_array()
            .ok_or(Error::new("E_FIELD", "invalid pack list"))?;
        for pack in packs {
            let name = pack
                .as_str()
                .filter(|name| pack_name(name) && names.insert(*name))
                .ok_or(Error::new("E_FIELD", "invalid pack list"))?;
            if selected_packs.is_some_and(|packs| !packs.contains(name)) {
                return Err(Error::new(
                    "E_UNSUPPORTED",
                    "pack version was not negotiated",
                ));
            }
        }
    }
    let records = if mode == "A" {
        if fields.contains_key("context") {
            return Err(Error::new(
                "E_CONTEXT",
                "A must not carry dictionary context",
            ));
        }
        parse_a(body)?
    } else {
        let invalid = Error::new("E_CONTEXT", "X requires verified dictionary context");
        let context = fields
            .get("context")
            .and_then(Value::as_object)
            .filter(|context| context.len() == 2)
            .ok_or_else(|| invalid.clone())?;
        let id = context
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid.clone())?;
        let digest = context
            .get("digest")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid.clone())?;
        parse_x(body, dictionary.ok_or(invalid)?, id, digest)?
    };
    Ok(Envelope { fields, records })
}
