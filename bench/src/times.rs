// Copyright 2026 The blake3-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the hash function. This file also compiles against the Rust crate `blake3`, with which it compares: see
// README.md.

use blake3::{Hasher, derive_key, hash, keyed_hash};
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    let data = black_box(vec![7u8; 1 << 20]);
    let mut out = vec![0u8; 1 << 16];

    println!("hash of one message");
    for (name, len, rounds) in [
        ("  0 bytes", 0, 100_000),
        ("  16 bytes", 16, 100_000),
        ("  64 bytes", 64, 100_000),
        ("  256 bytes", 256, 50_000),
        ("  1024 bytes", 1024, 10_000),
        ("  2048 bytes", 2048, 10_000),
        ("  4096 bytes", 4096, 10_000),
        ("  7000 bytes", 7000, 5_000),
        ("  8192 bytes", 8192, 5_000),
        ("  16384 bytes", 16384, 2_000),
        ("  65536 bytes", 65536, 500),
        ("  1048576 bytes", 1 << 20, 30),
    ] {
        time!(name, rounds, {
            black_box(hash(black_box(&data[..len])));
        });
    }
    let key = [7u8; 32];
    time!("keyed_hash of 64 bytes", 100_000, {
        black_box(keyed_hash(black_box(&key), black_box(&data[..64])));
    });
    time!("derive_key from 32 bytes", 50_000, {
        black_box(derive_key(black_box("blake3-rattle 2026 bench"), black_box(&data[..32])));
    });
    println!("Hasher");
    time!("  new, 64 bytes, finalize", 100_000, {
        let mut hasher = Hasher::new();
        hasher.update(black_box(&data[..64]));
        black_box(hasher.finalize());
    });
    let mut hasher = Hasher::new();
    time!("  update with 13 bytes", 200_000, {
        hasher.update(black_box(&data[..13]));
    });
    time!("  update with 1000 bytes", 10_000, {
        hasher.update(black_box(&data[..1000]));
    });
    let mut hasher = Hasher::new();
    time!("  update with 16384 bytes", 2_000, {
        hasher.update(black_box(&data[..16384]));
    });
    let mut hasher = Hasher::new();
    time!("  update with 65536 bytes", 500, {
        hasher.update(black_box(&data[..65536]));
    });
    println!("OutputReader");
    let mut reader = hasher.finalize_xof();
    time!("  fill 64 bytes", 100_000, {
        reader.fill(black_box(&mut out[..64]));
    });
    time!("  fill 65536 bytes", 200, {
        reader.fill(black_box(&mut out[..]));
    });
}
