// Copyright 2026 The blake3-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The bytes of one line of the test file, one after the other. tests/oracle compiles this file too, against the Rust
// crate, so both programs make the same calls.

use crate::bytes;
use blake3::{Hash, Hasher, derive_key, hash, keyed_hash};

const CONTEXTS: [&str; 3] = ["", "blake3-rattle 2026-12-20 16:18:03 vector test", "Grüße, 世界"];

pub fn outputs(kind: u8, pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    let data = bytes::bytes(pattern, seed, len);
    match kind {
        b'w' => whole(&data, seed),
        b'p' => pieces(&data, &bytes::cuts(seed, len), seed),
        b's' => small(&data, (seed % 2100 + 1) as usize),
        b'x' => long(&data, seed),
        _ => text(&data, seed),
    }
}

fn key(seed: u64) -> [u8; 32] {
    let mut out = [0u8; 32];
    out.copy_from_slice(&bytes::bytes(2, seed ^ 1, 32));
    out
}

/// A context of the list, or a long one
fn context(seed: u64) -> String {
    let which = (seed % 4) as usize;
    if which < 3 {
        return String::from(CONTEXTS[which]);
    }
    let mut out = String::new();
    for i in 0..seed / 4 % 3000 {
        out.push((b'a' + (i % 26) as u8) as char);
    }
    out
}

/// One of the three modes
fn hasher_of(seed: u64) -> Hasher {
    match seed / 16 % 3 {
        0 => Hasher::new(),
        1 => Hasher::new_keyed(&key(seed)),
        _ => Hasher::new_derive_key(&context(seed)),
    }
}

/// One message at once, in each mode
fn whole(data: &[u8], seed: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(hash(data).as_bytes());
    out.extend_from_slice(keyed_hash(&key(seed), data).as_bytes());
    out.extend_from_slice(&derive_key(&context(seed), data));
    let mut hasher = hasher_of(seed);
    hasher.update(data);
    out.extend_from_slice(hasher.finalize().as_bytes());
    out.extend_from_slice(&hasher.count().to_le_bytes());
    out
}

/// The message in pieces, with copies of the hasher that go on in another way, twice by the same hasher
fn pieces(data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut hasher = hasher_of(seed);
    for round in 0..2 {
        let mut from = 0;
        for (i, &to) in cuts.iter().enumerate() {
            hasher.update(&data[from..to]);
            from = to;
            if (seed >> i) % 2 == round {
                out.extend_from_slice(hasher.finalize().as_bytes());
                let mut other = hasher.clone();
                other.update(&data[..to / 2]).update(b"another ending");
                out.extend_from_slice(other.finalize().as_bytes());
                out.extend_from_slice(&other.count().to_le_bytes());
            }
        }
        out.extend_from_slice(hasher.finalize().as_bytes());
        hasher.reset();
    }
    out.extend_from_slice(hasher.finalize().as_bytes());
    out
}

/// Pieces of one length, that all differ from the others
fn small(data: &[u8], piece: usize) -> Vec<u8> {
    let mut hasher = Hasher::new();
    for chunk in data.chunks(piece) {
        hasher.update(chunk);
    }
    hasher.finalize().as_bytes().to_vec()
}

/// Long outputs, from several places
fn long(data: &[u8], seed: u64) -> Vec<u8> {
    let mut random = bytes::Random { state: seed };
    let mut hasher = hasher_of(seed);
    hasher.update(data);
    let mut reader = hasher.finalize_xof();
    let mut out: Vec<u8> = Vec::new();
    for i in 0..6 {
        let len = random.next() % [10, 70, 300, 1500][(random.next() % 4) as usize];
        let mut piece = bytes::bytes(2, seed, len as usize);
        reader.fill(&mut piece);
        out.extend_from_slice(&piece);
        out.extend_from_slice(&reader.position().to_le_bytes());
        if i % 2 == 1 {
            // The blocks' numbers have up to 58 bits.
            reader.set_position(random.next() >> (random.next() % 64) >> 1);
        }
    }
    out
}

/// Digests as text, and text as digests
fn text(data: &[u8], seed: u64) -> Vec<u8> {
    let digest = hash(data);
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(digest.to_hex().as_bytes());
    out.extend_from_slice(format!("{} {:?}", digest, digest).as_bytes());
    let mut random = bytes::Random { state: seed };
    let mut digits: Vec<u8> = digest.to_hex().as_bytes().to_vec();
    for round in 0..6 {
        match Hash::from_hex(&digits) {
            Ok(other) => {
                out.push((other == digest) as u8);
                out.extend_from_slice(other.as_bytes());
            }
            Err(error) => out.extend_from_slice(format!("{}", error).as_bytes()),
        }
        if round >= 4 {
            digits.truncate((random.next() % 64) as usize);
            continue;
        }
        let at = (random.next() % 64) as usize;
        digits[at] = match round {
            0 | 1 => digits[at].to_ascii_uppercase(),
            2 => b"0123456789abcdefABCDEF"[(random.next() % 22) as usize],
            _ => (random.next() >> 56) as u8,
        };
    }
    let mut other = *digest.as_bytes();
    other[(seed % 32) as usize] ^= 1 << (seed / 32 % 8);
    out.push((Hash::from_bytes(other) == digest) as u8);
    out
}
