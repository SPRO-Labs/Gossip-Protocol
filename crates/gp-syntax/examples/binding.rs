//! Fictional transport-free binding example.
use gp_syntax::{encode_a, encode_x, negotiate, parse_a, render_h, Dictionary, Offer};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dictionaries = [Dictionary::from_json(
        r#"{"v":"0.1","id":"sample","entries":{"1":"inspection","2":"dispatch"}}"#,
    )?];
    let local = &dictionaries[0];
    let exact = [(local.id(), local.digest())];
    let missing = [(local.id(), "unavailable")];
    let records = parse_a("dep dispatch=inspection; val inspection=fail")?;

    for (advertised, expected_mode) in [(&exact, "X"), (&missing, "A")] {
        let offer = Offer {
            versions: &["0.1"],
            modes: &["A", "X"],
            packs: &[],
            dictionaries: advertised,
        };
        let selected = negotiate(&offer, &[], &dictionaries)?;
        let packet = if let Some(dictionary) = selected.dictionary {
            json!({
                "v":"0.1", "mode":"X", "id":"sample",
                "body":encode_x(&records, dictionary),
                "context":{"id":dictionary.id(),"digest":dictionary.digest()},
            })
        } else {
            json!({"v":"0.1","mode":"A","id":"sample","body":encode_a(&records)})
        };
        assert_eq!(packet["mode"], expected_mode);
        let decoded = selected.validate_envelope(&packet.to_string())?;
        assert_eq!(decoded.records, records);
        println!("{}", render_h(&decoded.records));
    }
    Ok(())
}
