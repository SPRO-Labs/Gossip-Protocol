use gp_core::Error;
use serde::de::{self, Deserialize, MapAccess, Visitor};
use serde_json::{value::RawValue, Value};
use std::collections::BTreeMap;
use std::fmt;

const DUPLICATE: &str = "duplicate JSON key";

struct Object(BTreeMap<String, Box<RawValue>>);

impl<'de> Deserialize<'de> for Object {
    fn deserialize<D: de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor;
        impl<'de> Visitor<'de> for ObjectVisitor {
            type Value = Object;

            fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
                out.write_str("an object with unique keys")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Object, M::Error> {
                let mut fields = BTreeMap::new();
                while let Some((key, raw)) = map.next_entry()? {
                    if fields.insert(key, raw).is_some() {
                        return Err(de::Error::custom(DUPLICATE));
                    }
                }
                Ok(Object(fields))
            }
        }
        deserializer.deserialize_map(ObjectVisitor)
    }
}

fn diagnostic(error: serde_json::Error) -> Error {
    if error.to_string().starts_with(DUPLICATE) {
        Error::new("E_FIELD", DUPLICATE)
    } else {
        Error::new("E_SYNTAX", "invalid JSON")
    }
}

pub(crate) fn strict_json(input: &str, limit: usize) -> Result<Value, Error> {
    if input.len() > limit {
        return Err(Error::new("E_LIMIT", "JSON input too large"));
    }
    decode(input.trim_matches([' ', '\t', '\r', '\n']), 0)
}

fn decode(input: &str, depth: usize) -> Result<Value, Error> {
    if depth >= 32 {
        return Err(Error::new("E_LIMIT", "JSON nesting too deep"));
    }
    match input.as_bytes().first() {
        Some(b'{') => {
            let Object(fields) = serde_json::from_str(input).map_err(diagnostic)?;
            fields
                .into_iter()
                .map(|(key, raw)| Ok((key, decode(raw.get(), depth + 1)?)))
                .collect::<Result<_, _>>()
                .map(Value::Object)
        }
        Some(b'[') => {
            let values: Vec<Box<RawValue>> = serde_json::from_str(input).map_err(diagnostic)?;
            values
                .iter()
                .map(|raw| decode(raw.get(), depth + 1))
                .collect::<Result<_, _>>()
                .map(Value::Array)
        }
        _ => serde_json::from_str(input).map_err(diagnostic),
    }
}
