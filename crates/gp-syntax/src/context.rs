use crate::json::strict_json;
use gp_core::Error;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

const CANONICAL_LIMIT: usize = 1_048_576;
const WIRE_LIMIT: usize = 8 * CANONICAL_LIMIT;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DictionaryFields {
    v: String,
    id: String,
    entries: BTreeMap<String, String>,
}

/// Dictionary data validated once and kept immutable during use.
#[derive(Debug)]
pub struct Dictionary {
    id: String,
    digest: String,
    entries: BTreeMap<String, String>,
    reverse: BTreeMap<String, String>,
}

impl Dictionary {
    pub fn from_json(input: &str) -> Result<Self, Error> {
        let canonical = strict_json(input, WIRE_LIMIT)?;
        let fields: DictionaryFields = serde_json::from_value(canonical.clone())
            .map_err(|_| Error::new("E_CONTEXT", "invalid dictionary shape"))?;
        if fields.v != "0.1" || fields.id.is_empty() || fields.entries.len() > 4096 {
            return Err(Error::new(
                "E_CONTEXT",
                "invalid dictionary version, ID or entry count",
            ));
        }
        let canonical = serde_json::to_vec(&canonical)
            .map_err(|_| Error::new("E_CONTEXT", "invalid canonical dictionary"))?;
        if canonical.len() > CANONICAL_LIMIT {
            return Err(Error::new("E_LIMIT", "canonical dictionary too large"));
        }
        let mut reverse = BTreeMap::new();
        for (key, value) in &fields.entries {
            if !matches!(key.as_bytes().first(), Some(b'1'..=b'9'))
                || !key.bytes().all(|byte| byte.is_ascii_digit())
                || value.is_empty()
                || reverse.insert(value.clone(), key.clone()).is_some()
            {
                return Err(Error::new(
                    "E_CONTEXT",
                    "invalid or duplicate dictionary entry",
                ));
            }
        }
        Ok(Self {
            id: fields.id,
            digest: format!("{:x}", Sha256::digest(canonical)),
            entries: fields.entries,
            reverse,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn digest(&self) -> &str {
        &self.digest
    }

    pub fn verify(&self, id: &str, digest: &str) -> Result<(), Error> {
        if (id, digest) == (self.id(), self.digest()) {
            Ok(())
        } else {
            Err(Error::new("E_CONTEXT", "dictionary ID or digest mismatch"))
        }
    }

    pub(crate) fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    pub(crate) fn key_for(&self, value: &str) -> Option<&str> {
        self.reverse.get(value).map(String::as_str)
    }
}

/// Capabilities advertised by a binding. The caller authenticates the peer
/// and decides which local dictionaries are authorized for the session.
#[derive(Debug)]
pub struct Offer<'a> {
    pub versions: &'a [&'a str],
    pub modes: &'a [&'a str],
    pub packs: &'a [&'a str],
    pub dictionaries: &'a [(&'a str, &'a str)],
}

#[derive(Debug)]
pub struct Selection<'a> {
    pub dictionary: Option<&'a Dictionary>,
    pub packs: BTreeSet<&'a str>,
}

/// Require the GP-A fallback and select GP-X only for an exact mutual context.
pub fn negotiate<'a>(
    peer: &Offer<'a>,
    local_packs: &[&str],
    dictionaries: &'a [Dictionary],
) -> Result<Selection<'a>, Error> {
    if !peer.versions.contains(&"0.1") {
        return Err(Error::new("E_VERSION", "no mutual protocol version"));
    }
    if !peer.modes.contains(&"A") {
        return Err(Error::new("E_MODE", "GP-A fallback unavailable"));
    }
    let dictionary = peer
        .modes
        .contains(&"X")
        .then(|| {
            dictionaries.iter().find(|dictionary| {
                peer.dictionaries
                    .contains(&(dictionary.id(), dictionary.digest()))
            })
        })
        .flatten();
    let packs = peer
        .packs
        .iter()
        .copied()
        .filter(|pack| local_packs.contains(pack))
        .collect();
    Ok(Selection { dictionary, packs })
}
