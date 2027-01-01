use gp_syntax::{encode_a, parse_a};
use std::hint::black_box;
use std::time::Instant;

const SAMPLES: usize = 2_000;
const WARMUP: usize = 200;

fn measure<T>(name: &str, mut operation: impl FnMut() -> T) {
    for _ in 0..WARMUP {
        black_box(operation());
    }
    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let start = Instant::now();
        black_box(operation());
        samples.push(start.elapsed().as_nanos());
    }
    samples.sort_unstable();
    println!(
        "{name:24} {:>8} {:>8}",
        samples[SAMPLES / 2 - 1],
        samples[SAMPLES * 95 / 100 - 1]
    );
}

fn main() {
    let sample = "obs stock=120{src=\"urn:example:count:7\"}; dep shipment=inspection";
    let full = vec!["est length=12.50[mm]{conf=0.80,uncert=0.10[mm]}"; 256].join("; ");
    let malformed = format!("note sample=\"{}", "x".repeat(65_000));
    let sample_records = parse_a(sample).unwrap();
    let full_records = parse_a(&full).unwrap();
    assert!(parse_a(&malformed).is_err());

    println!("Warm single-operation latency (ns), {WARMUP} warmups, {SAMPLES} samples");
    println!("{:24} {:>8} {:>8}", "case", "p50", "p95");
    measure("parse 2 records", || parse_a(black_box(sample)).unwrap());
    measure("encode 2 records", || encode_a(black_box(&sample_records)));
    measure("parse 256 records", || parse_a(black_box(&full)).unwrap());
    measure("encode 256 records", || encode_a(black_box(&full_records)));
    measure("reject malformed string", || {
        parse_a(black_box(&malformed)).unwrap_err()
    });
}
