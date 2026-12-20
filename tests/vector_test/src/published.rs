// Copyright 2026 The blake3-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Digests that others published.

use blake3::Hasher;

fn right(name: &str, pieces: &[&[u8]], wanted: &str) -> bool {
    let mut hasher = Hasher::new();
    for piece in pieces {
        hasher.update(piece);
    }
    let same = hasher.finalize().to_hex().as_str() == wanted;
    if !same {
        println!("wrong: {}", name);
    }
    same
}

/// How many are wrong, of how many
pub fn check() -> (usize, usize) {
    // The Rust crate's src/test.rs, `test_hex_encoding_decoding`
    let foo = right("foo", &[b"foo"], "04e0bb39f30b1a3feb89f536c93be15055482df748674b00d26e5a75777702e9");
    // Sections B.1 and B.2 of draft-aumasson-blake3-00
    let ietf = right("IETF", &[b"IETF"], "83a2de1ee6f4e6ab686889248f4ec0cf4cc5709446a682ffd1cbb4d6165181e2");
    let two = right(
        "two chunks",
        &[&[0xaa; 1024], &[0xbb; 1024]],
        "e79d2838915accd3b21bb0ba76b5edf8dc08d3d78d0db65b713f0f37ec58c346",
    );
    (!foo as usize + !ietf as usize + !two as usize, 3)
}
