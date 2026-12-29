use std::hint::black_box;
use std::time::{Duration, Instant};

use mysha1::Sha1;
use sha1::{Digest, Sha1 as ReferenceSha1};

const SAMPLES: usize = 5;

fn measure_digest(input: &[u8], iterations: usize) -> Duration {
    let mut sha1 = Sha1::new();
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(sha1.digest(black_box(input)));
    }
    start.elapsed()
}

fn measure_digest_hex(input: &[u8], iterations: usize) -> Duration {
    let mut sha1 = Sha1::new();
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(sha1.digest_hex(black_box(input)));
    }
    start.elapsed()
}

fn measure_reference(input: &[u8], iterations: usize) -> Duration {
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(ReferenceSha1::digest(black_box(input)));
    }
    start.elapsed()
}

fn report(
    name: &str,
    input: &[u8],
    iterations: usize,
    measure: fn(&[u8], usize) -> Duration,
) {
    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        samples.push(measure(input, iterations));
    }
    samples.sort_unstable();

    let median = samples[SAMPLES / 2];
    let ns_per_hash = median.as_nanos() as f64 / iterations as f64;
    let mib_per_second =
        (input.len() * iterations) as f64 / median.as_secs_f64() / (1024.0 * 1024.0);

    println!(
        "{name:>10} | {:>8} B | {iterations:>7} hashes | {ns_per_hash:>10.2} ns/hash | {mib_per_second:>8.2} MiB/s",
        input.len()
    );
}

fn main() {
    let inputs = [
        ("empty", vec![], 1024),
        ("64 B", vec![b'a'; 64], 1024),
        ("1 KiB", vec![b'a'; 1024], 1024),
        ("64 KiB", vec![b'a'; 64 * 1024], 512),
        ("1 MiB", vec![b'a'; 1024 * 1024], 64),
        ("16 MiB", vec![b'a'; 16 * 1024 * 1024], 4),
    ];

    println!("SHA-1 digest benchmark (median of {SAMPLES} samples)");
    println!("   method |    input | iterations |        time | throughput");
    for (name, input, iterations) in &inputs {
        let actual = Sha1::new().digest(input);
        let expected = ReferenceSha1::digest(input);
        assert_eq!(
            &actual[..],
            &expected[..],
            "SHA-1 mismatch for {name}"
        );

        report(name, input, *iterations, measure_digest);
        report(
            &format!("{name} hex"),
            input,
            *iterations,
            measure_digest_hex,
        );
        report(
            &format!("{name} sha1"),
            input,
            *iterations,
            measure_reference,
        );
    }
}
