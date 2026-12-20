# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## chacha20-rattle, hex-rattle, md-5-rattle and openssl-rattle

By the same author, under the GNU General Public License, version 3. These files are adapted from them, and have their
copyright lines:

| Files | Follow |
|:--|:--|
| `blake3/src/one.rt`, `blake3/src/mix.rt`, `blake3/src/lanes.rt` | The rounds on rows and on eight lanes, and turning rows into columns, in [chacha20-rattle](https://github.com/jiayaoqijia/chacha20-rattle) |
| `blake3/specs/Internal.antt`, `blake3/proofs/Lanes.antt`, `blake3/proofs/Shuffles.antt`, `blake3/proofs/Steps.antt`, `blake3/proofs/Bytes.antt`, and the part of `blake3/proofs/Lib.antt` on the rounds | The proofs about these |
| `blake3/specs/Hex.antt`, `blake3/proofs/Texts.antt`, and the part of `blake3/specs/Lemmas.antt` on text | The definition of hexadecimal text and its laws in [hex-rattle](https://github.com/jiayaoqijia/hex-rattle) |
| `blake3/src/bytes.rt`, `blake3/proofs/Pieces.antt` | Copying into a buffer, in [md-5-rattle](https://github.com/jiayaoqijia/md-5-rattle), and before that in [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle) |

The eight lanes of chacha20-rattle follow an idea of
[sidewinder](https://github.com/oddurs/sidewinder/tree/072f36b712726cc71ec07649cce7b59151d3a535) by Oddur Sigurdsson:
one vector for each word of the state, and contracts that speak of one lane. No code of it is here.

## The Rust crate `blake3`

By Jack O'Connor, Samuel Neves and others, under [CC0-1.0](licenses/blake3/LICENSE_CC0), the
[Apache License 2.0](licenses/blake3/LICENSE_A2), or the [Apache License 2.0 with the LLVM
exception](licenses/blake3/LICENSE_A2LLVM), as you choose.

| Files | Follow |
|:--|:--|
| `blake3/src/hasher.rt`, `blake3/src/output.rt`, `blake3/src/hash.rt` | The interface of version 1.8.9: the names, the signatures, what each function does, and the texts of the two errors |
| `blake3/src/hasher.rt`, `blake3/src/stack.rt`, `blake3/src/wide.rt` | Its way to hash in pieces: a stack of chaining values that are joined late, and subtrees of which the two halves stay apart |
| `tests/vector_test/src/published.rs`, `blake3/proofs/Definition.antt` | The digest of "foo" in its tests |

The code is written anew. `tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it
is in this repository.

## The definition

`blake3/specs/Blake3.antt` was written from the paper ["BLAKE3: one function, fast
everywhere"](https://github.com/BLAKE3-team/BLAKE3-specs/blob/ac784c9f22a48327782f042ec2f4d8126b3b1744/blake3.pdf) by
Jack O'Connor, Jean-Philippe Aumasson, Samuel Neves and Zooko Wilcox-O'Hearn. The two examples in
`tests/vector_test/src/published.rs` and `blake3/proofs/Definition.antt` are from appendix B of
[draft-aumasson-blake3-00](https://datatracker.ietf.org/doc/html/draft-aumasson-blake3-00#appendix-B) by the same
authors. The title of the second one says `keyed_hash`, but its steps are those of `hash`.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
