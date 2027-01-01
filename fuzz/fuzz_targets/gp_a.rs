#![no_main]

use gp_syntax::{encode_a, encode_x, parse_a, parse_x, validate_envelope, Dictionary};
use libfuzzer_sys::fuzz_target;
use std::sync::OnceLock;

fn dictionary() -> &'static Dictionary {
    static DICTIONARY: OnceLock<Dictionary> = OnceLock::new();
    DICTIONARY.get_or_init(|| {
        Dictionary::from_json(
            r#"{"v":"0.1","id":"example","entries":{"1":"inspection","2":"dispatch"}}"#,
        )
        .unwrap()
    })
}

fuzz_target!(|input: &[u8]| {
    let Ok(body) = std::str::from_utf8(input) else {
        return;
    };
    let dictionary = dictionary();
    let id = dictionary.id();
    let digest = dictionary.digest();
    if let Ok(records) = parse_a(body) {
        assert_eq!(parse_a(&encode_a(&records)).as_ref(), Ok(&records));
        let encoded = encode_x(&records, dictionary);
        assert_eq!(
            parse_x(&encoded, dictionary, id, digest).as_ref(),
            Ok(&records)
        );
    }
    if let Ok(records) = parse_x(body, dictionary, id, digest) {
        assert_eq!(parse_a(&encode_a(&records)).as_ref(), Ok(&records));
    }
    if let Ok(envelope) = validate_envelope(body, Some(dictionary)) {
        assert_eq!(
            parse_a(&encode_a(&envelope.records)).as_ref(),
            Ok(&envelope.records)
        );
    }
});
