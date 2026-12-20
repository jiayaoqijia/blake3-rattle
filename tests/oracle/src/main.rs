// Copyright 2026 The blake3-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `blake3` 1.8.9 gives.
//!
//! A line is `KIND PATTERN SEED LENGTH` in base 10, and then the bytes of `cases.rs` in hexadecimal. PATTERN, SEED and
//! LENGTH name the message, and SEED also the mode, the key, the context and the pieces (`bytes.rs`). The kinds are:
//!
//! - `w`: one message at once, in each of the three modes
//! - `p`: the message in pieces, with copies of the hasher that go on in another way, twice by the same hasher
//! - `s`: the message in pieces of one length from 1 to 2100 bytes
//! - `x`: long outputs from several places
//! - `t`: digests as text, and text as digests

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261220 };

    let mut lengths: Vec<usize> = (0..=200).collect();
    // Around the ends of blocks of the first chunks, and around the ends of chunks
    for block in 4..=40 {
        lengths.extend([64 * block - 1, 64 * block, 64 * block + 1]);
    }
    for chunk in 3..=70 {
        lengths.extend([1024 * chunk - 1, 1024 * chunk, 1024 * chunk + 1]);
    }
    for chunk in [126, 127, 128, 129, 130, 192, 255, 256, 257, 384, 512, 1000, 1024, 1025] {
        lengths.extend([1024 * chunk - 1, 1024 * chunk, 1024 * chunk + 1]);
    }
    for _ in 0..600 {
        lengths.push((random.next() % 20_000) as usize);
        lengths.push((random.next() % 300_000) as usize);
    }
    for len in lengths {
        for kind in [b'w', b'p', b's', b'x', b't'] {
            for _ in 0..if len < 80_000 && kind == b'p' { 4 } else { 1 } {
                let pattern = random.next() % 5;
                let seed = random.next();
                write!(out, "{} {pattern} {seed} {len} ", kind as char).unwrap();
                for byte in cases::outputs(kind, pattern, seed, len) {
                    write!(out, "{byte:02x}").unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
}
