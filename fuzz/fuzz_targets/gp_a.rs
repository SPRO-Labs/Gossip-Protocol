#![no_main]

use gp_syntax::{encode_a, parse_a};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    let Ok(body) = std::str::from_utf8(input) else {
        return;
    };
    if let Ok(records) = parse_a(body) {
        let encoded = encode_a(&records);
        assert_eq!(parse_a(&encoded).as_ref(), Ok(&records));
    }
});
