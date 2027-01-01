use gp_syntax::{encode_a, encode_x, parse_a, parse_x, Dictionary};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct CountingAllocator;

static COUNTING: AtomicBool = AtomicBool::new(false);
static REQUESTS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn count_allocation(pointer: *mut u8, bytes: usize) {
    if !pointer.is_null() && COUNTING.load(Relaxed) {
        REQUESTS.fetch_add(1, Relaxed);
        BYTES.fetch_add(bytes, Relaxed);
    }
}

// SAFETY: Each method forwards the original pointer, size and layout to System.
// The counters allocate no memory and never affect the allocation result.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        count_allocation(pointer, layout.size());
        pointer
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc_zeroed(layout) };
        count_allocation(pointer, layout.size());
        pointer
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let pointer = unsafe { System.realloc(pointer, layout, size) };
        count_allocation(pointer, size);
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) };
    }
}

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

    REQUESTS.store(0, Relaxed);
    BYTES.store(0, Relaxed);
    COUNTING.store(true, Relaxed);
    black_box(operation());
    COUNTING.store(false, Relaxed);

    println!(
        "{name:24} {:>8} {:>8} {:>10} {:>10}",
        samples[SAMPLES / 2 - 1],
        samples[SAMPLES * 95 / 100 - 1],
        REQUESTS.load(Relaxed),
        BYTES.load(Relaxed),
    );
}

fn main() {
    let sample = "obs stock=120{src=\"urn:example:count:7\"}; dep shipment=inspection";
    let full = vec!["est length=12.50[mm]{conf=0.80,uncert=0.10[mm]}"; 256].join("; ");
    let malformed = format!("note sample=\"{}", "x".repeat(65_000));
    let start = Instant::now();
    let sample_records = parse_a(black_box(sample)).unwrap();
    let first_parse = start.elapsed();
    let full_records = parse_a(&full).unwrap();
    assert!(parse_a(&malformed).is_err());

    println!(
        "First 2-record parse in this process: {} ns",
        first_parse.as_nanos()
    );
    println!("Warm single-operation latency (ns), {WARMUP} warmups, {SAMPLES} samples");
    println!(
        "{:24} {:>8} {:>8} {:>10} {:>10}",
        "case", "p50", "p95", "requests", "bytes"
    );
    measure("parse 2 records", || parse_a(black_box(sample)).unwrap());
    measure("encode 2 records", || encode_a(black_box(&sample_records)));
    measure("parse 256 records", || parse_a(black_box(&full)).unwrap());
    measure("encode 256 records", || encode_a(black_box(&full_records)));
    let source = r#"{"v":"0.1","id":"sample","entries":{"1":"inspection","2":"shipment"}}"#;
    let dictionary = Dictionary::from_json(source).unwrap();
    let typed = parse_a("dep shipment=inspection").unwrap();
    let compressed = encode_x(&typed, &dictionary);
    measure("initialize dictionary", || {
        Dictionary::from_json(black_box(source)).unwrap()
    });
    measure("verify and parse GP-X", || {
        parse_x(
            black_box(&compressed),
            &dictionary,
            dictionary.id(),
            dictionary.digest(),
        )
        .unwrap()
    });
    measure("encode GP-X", || encode_x(black_box(&typed), &dictionary));
    measure("reject malformed string", || {
        parse_a(black_box(&malformed)).unwrap_err()
    });
}
