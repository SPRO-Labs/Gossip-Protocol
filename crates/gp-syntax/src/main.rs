use gp_core::{Error, MAX_BODY};
use gp_syntax::{
    encode_a, encode_x, parse_a, render_h, validate_envelope, Dictionary, MAX_ENVELOPE_WIRE,
};
use serde_json::json;
use std::fs::File;
use std::io::{self, Read};

const MAX_DICTIONARY_WIRE: usize = 8 * 1_048_576;
const USAGE: &str = "Usage: gp <parse|normalize|render|validate|compress|expand|inspect> <file|-> [dictionary-file]";

fn input(path: &str, limit: usize) -> Result<String, Error> {
    let reader: Box<dyn Read> = if path == "-" {
        Box::new(io::stdin().lock())
    } else {
        Box::new(File::open(path).map_err(|_| Error::new("E_IO", "cannot open input"))?)
    };
    let mut bytes = Vec::new();
    reader
        .take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::new("E_IO", "cannot read input"))?;
    if bytes.len() > limit {
        return Err(Error::new("E_LIMIT", "input too large"));
    }
    String::from_utf8(bytes).map_err(|_| Error::new("E_SYNTAX", "input must be UTF-8"))
}

fn execute(args: &[String]) -> Result<String, Error> {
    let usage = Error::new("E_USAGE", USAGE);
    let [command, file, trailing @ ..] = args else {
        return Err(usage);
    };
    if trailing.len() > 1 {
        return Err(usage);
    }
    let dictionary = || -> Result<Option<Dictionary>, Error> {
        trailing
            .first()
            .map(|path| {
                if path == "-" {
                    return Err(Error::new("E_USAGE", "dictionary argument must be a file"));
                }
                Dictionary::from_json(&input(path, MAX_DICTIONARY_WIRE)?)
            })
            .transpose()
    };
    match command.as_str() {
        "parse" | "normalize" | "render" if trailing.is_empty() => {
            let records = parse_a(&input(file, MAX_BODY)?)?;
            Ok(match command.as_str() {
                "parse" => json!(records).to_string(),
                "normalize" => encode_a(&records),
                _ => json!({"human": render_h(&records), "a": encode_a(&records)}).to_string(),
            })
        }
        "validate" | "expand" => {
            let dictionary = dictionary()?;
            let envelope =
                validate_envelope(&input(file, MAX_ENVELOPE_WIRE)?, dictionary.as_ref())?;
            Ok(if command == "expand" {
                encode_a(&envelope.records)
            } else {
                json!({"envelope": envelope.fields, "records": envelope.records}).to_string()
            })
        }
        "inspect" if trailing.is_empty() => {
            let dictionary = Dictionary::from_json(&input(file, MAX_DICTIONARY_WIRE)?)?;
            Ok(json!({"id": dictionary.id(), "digest": dictionary.digest()}).to_string())
        }
        "compress" if trailing.len() == 1 => {
            let dictionary = dictionary()?.expect("one dictionary was supplied");
            let records = parse_a(&input(file, MAX_BODY)?)?;
            Ok(encode_x(&records, &dictionary))
        }
        _ => Err(usage),
    }
}

fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--help"] {
        println!("{USAGE}");
        return std::process::ExitCode::SUCCESS;
    }
    match execute(&args) {
        Ok(output) => {
            println!("{output}");
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::from(if error.code == "E_USAGE" { 2 } else { 1 })
        }
    }
}
