<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">blake3-rattle</h1>

<p align="center">
  <strong>BLAKE3 with extended output, proved equal to the definition in the paper</strong>
  <br />
  The Rust crate <a href="https://github.com/BLAKE3-team/BLAKE3"><code>blake3</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-1%20call%2C%20proved-brightgreen" alt="unsafe: 1 call, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20blake3%201.8.9-12%2C585%20cases-blue" alt="tested against blake3 1.8.9: 12,585 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/BLAKE3-team/BLAKE3"><img src="https://img.shields.io/badge/port%20of-blake3-dea584?logo=rust&amp;logoColor=white" alt="port of: blake3" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

BLAKE3 is a hash function that also works with a key, derives keys from a secret, and gives output of any length. This
library has the interface of the Rust crate. A message may come at once or in pieces, and eight chunks of it are hashed
side by side.

```rust
use blake3::{Hasher, hash};

let digest = hash(b"foobarbaz");

// The same in pieces
let mut hasher = Hasher::new();
hasher.update(b"foo").update(b"bar").update(b"baz");
assert!(hasher.finalize() == digest);

// As much output as you need. Its start is the digest.
let mut output = [0; 1000];
hasher.finalize_xof().fill(&mut output);
assert!(output.starts_with(digest.as_bytes()));

println!("{}", digest);
```

| Claim | Basis |
|:--|:--|
| Every digest, key and output is the one that the [BLAKE3 paper](https://github.com/BLAKE3-team/BLAKE3-specs/blob/ac784c9f22a48327782f042ec2f4d8126b3b1744/blake3.pdf) defines, in all three modes, for every message below 2^64 bytes and every way to cut it into pieces | **Proved** |
| Nothing reads or writes memory that it shouldn't. Only `update` and `fill` can panic, and only at 2^64 bytes | **Proved**, for every input |
| It gives the same results as the Rust crate, in 12,585 cases, and 3 published digests | **Tested** |
| It takes 1.6 times the time of the Rust crate's AVX2 assembly for long messages, and 1.2 times for one block | **Measured**, on one machine |
| The time of a call doesn't depend on the message or the key | **No claim** |

**Related work.** Two other projects have BLAKE3 in Rattle.
[johnpyp/rattle-libs](https://github.com/johnpyp/rattle-libs/tree/e5e4f1ad5a638eefd3b581063ae24d91573d05be/lib/cryptography/blake3)
has the whole function in portable code, tested with the official vectors. It proves how blocks are scheduled, and says
that the compression and the digest are outside its proofs.
[RattleSolana/Rattle-Solana-Client](https://github.com/RattleSolana/Rattle-Solana-Client/blob/3527d4f10bc48b5024f413d5d74911910d9c6e9a/lib/Crypto/Blake3.rt)
has it with extended output and sixteen lanes of AVX-512, and proves memory safety. This one has the interface of the
Rust crate, and proofs that its results are those of the paper. No code comes from these two. The parts for eight lanes
come from [chacha20-rattle](https://github.com/jiayaoqijia/chacha20-rattle), by the same author.

## Features

- **The interface of `blake3` 1.8.9**: `hash`, `keyed_hash`, `derive_key`, `Hasher`, `OutputReader` and `Hash`, with the
  same names.
- **Proved from a short definition** that follows sections 2.1 to 2.6 of the paper, and that the proof checker runs on
  published digests.
- **Eight chunks at once** with AVX2, under the same contract as one chunk.
- **One `unsafe` call**, with a proof that it is right.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/blake3-rattle.git
cd blake3-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/blake3.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/blake3.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute or two.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "blake3_rattle")
local_path_override(module_name = "blake3_rattle", path = "../blake3-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@blake3_rattle//blake3",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of BLAKE3 on numbers and lists of bytes, [`blake3/specs/Blake3.antt`](blake3/specs/Blake3.antt). It has about
200 lines, with the section of the paper next to each part. This is its tree:

```
-- The node above two others, of which it takes the chaining values
parent mode left right =
    record { h = mode.key; m = both left right; t = 0; b = 64; d = bit_or mode.flags parent_flag }

-- The bytes of 2 ^ height chunks
span height = 1024 * 2 ^ height

-- The top node for `bytes`, which are at most 2 ^ height chunks, the first of them with the number `first`
subtree zero mode first bytes = chunk_node mode first bytes
subtree (suc n) mode first bytes =
    cond (leb (length bytes) (span n))
      (subtree n mode first bytes)
      (parent mode
        (chaining_value (subtree n mode first (take (span n) bytes)))
        (chaining_value (subtree n mode (first + 2 ^ n) (drop (span n) bytes))))

digest mode message = output (root mode message) 0 32
```

The paper says how many bytes are on the left side of the tree by a formula with a logarithm. A
[proof](blake3/proofs/Definition.antt) shows that this definition gives the same, for every length. In the same file the
proof checker computes three published digests from the definition, without any of the code. One of them is for a
message of two chunks.

```mermaid
flowchart LR
    src["<b>blake3/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>blake3/specs</b><br/>the paper as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>blake3/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

`After mode message hasher` says that a hasher has got this message, in whatever pieces it came. A mode is `hashing`,
`keyed key` or `deriving_key context`.

| Function | Promise |
|:--|:--|
| `hash`, `keyed_hash`, `derive_key` | They give `hash input`, `keyed_hash key input` and `derive_key context material` of the definition |
| `Hasher::new`, `new_keyed`, `new_derive_key` | `After mode [] result` |
| `update` | `After mode message` becomes `After mode (message ++ input)`. It panics only if the message would have 2^64 bytes or more |
| `finalize` | `digest mode message` |
| `finalize_xof` | A reader at the start of the output for `message` |
| `reset` | `After mode []` again |
| `count` | `length message` |
| `OutputReader::fill` | The next `length buf` bytes of the output. It panics only if they would end at 2^64 or later |
| `position`, `set_position` | The place in the output, which can be any |
| `to_hex`, `Display` | `to_hex digest`: 64 digits in lower case |
| `from_hex` | The bytes, or which error it is. It undoes `to_hex` |
| `==` on two digests | `true` if the bytes are the same, and `false` if they aren't |
| `clone` | The same hasher or reader |

[`blake3/specs/Lemmas.antt`](blake3/specs/Lemmas.antt) has facts for your own proofs, such as that a digest has 32 bytes
and is the start of every longer output.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare [`Blake3.antt`](blake3/specs/Blake3.antt) with the paper, and read the contracts of the functions that
  you use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about time.** For a digest or an output, the source has no branch and no table that depends on
the bytes of the message or of the key, only on lengths and places. But no proof covers that, and the compiler behind
Rattle, rustc, can add branches that the source lacks. Comparing digests with `==` and reading or writing them as text
do depend on the bytes. Keys and messages aren't overwritten when a hasher goes away either. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,257 | 680 | 3,913 |

The largest parts are the eight lanes, and that the hasher's stack gives the tree of the paper.

An early draft had no proofs, and gave wrong output from far places. It wrote `t as u32` for the lower half of a block's
number. In Rust that cuts a large number. Rattle allows it only if the number fits, and a build asks for a proof of
that. The comparison with the Rust crate found the mistake.

## Design

```mermaid
flowchart LR
    msg["pieces of<br/>the message"] --> buf["<b>buffer</b><br/>up to 1 KiB"]
    msg --> wide["<b>wide</b><br/>up to 128 chunks,<br/>8 at once"]
    buf -- "when more comes" --> chunk["<b>chunk</b><br/>1 KiB"]
    chunk --> stack["<b>stack</b><br/>nodes of the tree,<br/>the highest below"]
    wide --> stack
    stack -- "two of the same height" --> join["join them"]
    join --> stack
    stack --> root["<b>root</b><br/>joins all that is left"]
    buf -- "at the end" --> root
    root --> out["digest, or output<br/>of any length"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class buf,wide,chunk,stack,join,root step
    class out done
```

BLAKE3 cuts a message into chunks of 1 KiB, and joins them in a binary tree. The top node has a flag that no other node
may have, and which node is on top depends on the length. A hasher doesn't know the length before the end.

So it keeps a stack of finished subtrees, and waits with the last step. Two nodes of the same height are joined only
when more bytes come, and a full chunk stays in the buffer until then. The proof has an invariant for this. Each node on
the stack is the node of the paper for its part of the message, and the heights get smaller towards the top. And the
last node of the tree is still open: either bytes are left in the buffer, or at least two nodes are on the stack.

Large pieces go through [`wide.rt`](blake3/src/wide.rt). It takes up to 128 chunks, as many as the tree allows at that
place. It hashes eight of them side by side, with one vector for each word of the state, and joins the results level by
level down to two. Those two stay apart on the stack, since the node above them may be the top one.

A hasher keeps a whole chunk of the message, where the Rust crate keeps one block of 64 bytes. That makes the code and
the proofs simpler, but a new hasher costs more.

## API

| Part | Available |
|:--|:--|
| Functions | `hash`, `keyed_hash`, `derive_key` |
| `Hasher` | `new`, `new_keyed`, `new_derive_key`, `update`, `finalize`, `finalize_xof`, `reset`, `count`, `Clone`, `Default`, `Debug` |
| `OutputReader` | `fill`, `position`, `set_position`, `Clone`, `Debug` |
| `Hash` | `as_bytes`, `from_bytes`, `to_hex`, `from_hex`, `==`, `Copy`, `Clone`, `Display`, `Debug` |
| Constants | `OUT_LEN`, `KEY_LEN`, `BLOCK_LEN`, `CHUNK_LEN` |

### What is missing

- Threads and files: `update_rayon`, `update_reader`, and `update_mmap` with its variant for threads.
- The traits `Read`, `Write` and `Seek`, and those of the crate `digest`.
- For `Hash`: `as_slice`, `from_slice`, the conversions from and to `[u8; 32]`, `FromStr`, the standard library's trait
  `Hash`, and `==` with a `[u8; 32]` or a slice. In Rattle, `==` compares a type only with itself, so make a `Hash` with
  `from_bytes` first.
- The module `hazmat`, the feature `zeroize`, and a `no_std` build.
- Faster code for two or three chunks at once, for AVX-512 and for other processors.

### What differs

- **`==` on two digests makes no promise about its time.** In the Rust crate it does. So don't check a secret digest,
  such as that of `keyed_hash`, with `==` if an attacker can measure the time.
- `to_hex` gives a `HashText`, with `as_str` and `as_bytes`. In the crate it is an `ArrayString` of the crate
  `arrayvec`.
- `update` panics if a message would have 2^64 bytes or more, and `fill` if the output would. The paper allows neither,
  and the crate's pages leave open what `fill` does there.
- `HexError` is an enum that you can match. In the crate it has only a text, which is the same here.

## Use it with an AI model

[`skills/blake3-rattle`](skills/blake3-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, which mode to take, what
each function promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/blake3-rattle
/plugin install blake3-rattle@blake3-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/blake3-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that hashes a header and a body under a key, and prove which bytes the digest covers.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`blake3/src`](blake3/src) | The code, with its contracts |
| [`blake3/specs`](blake3/specs) | The paper as a definition, the words of the contracts, and facts for your proofs |
| [`blake3/proofs`](blake3/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 12,585 cases, and compares each with what the Rust crate 1.8.9 gives. They are of five
kinds, and the modes, keys and contexts change from case to case:

- 5,553 hash a message in up to eight random pieces, with copies of the hasher that go on in another way, and twice by
  the same hasher with a reset between.
- 1,758 hash a message at once, with each of the three functions.
- 1,758 use pieces of one length from 1 to 2,100 bytes.
- 1,758 read the output in six parts, from places up to 2^63.
- 1,758 write digests as text, and read text as digests, also with wrong characters and lengths.

The lengths of the messages are all from 0 to 200, those around the ends of blocks and of chunks up to 1,025 chunks, and
1,200 random ones.

The same program checks three published digests: one from the tests of the Rust crate, and the two examples in
[draft-aumasson-blake3-00](https://datatracker.ietf.org/doc/html/draft-aumasson-blake3-00#appendix-B). The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Sixty-three planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a digit of the initial value is wrong
- the counter loses its upper half
- the number of bytes and the flags are swapped
- one state: a rotation by 13 in place of 12
- one state: the diagonals turn the wrong way
- one state: two words of the permutation are swapped
- one state: the last round gets the words of the first
- the chaining value takes the wrong half
- a word of the block is read twice
- the output forgets the chaining value
- a digest without the flag for the root
- a parent without its flag
- a parent has its children the wrong way round
- the last block of a chunk has its first half twice
- two words of a node's block change places
- each block of a chunk has the flag for the first
- the last block of a chunk has the flag for the first
- a chunk's last block is empty if its length is a multiple of 64
- a short block counts as 64 bytes
- eight lanes: a rotation by 9 in place of 8
- eight lanes: a wrong word in the third column
- eight lanes: the counters are all the same
- eight lanes: the upper half of a counter lacks the carry
- eight lanes: rows and columns are mixed up
- eight lanes: the last block lacks its flag
- eight lanes: one block too few
- eight lanes: the last parent is not written
- eight lanes: the output starts one block late
- the chunk after the eights has a wrong number
- the bytes after the last whole chunk are lost
- a node without a partner is lost
- a pair is joined with the next one
- nodes of different heights are joined
- a joined node is written to the place of its right half
- a joined node keeps its height
- a chunk that just got full is closed at once
- the last chunk is closed before more bytes come
- a subtree doesn't look at the stack
- two nodes of the stack change places when they are joined
- the two halves of a subtree are swapped
- the second half of a subtree gets one height too much
- the count of chunks grows by one for a subtree
- the bytes that filled the buffer are hashed again
- the last bytes are kept one place too late
- a digest joins the stack from below
- a digest takes the rest of the buffer and not the kept bytes
- `update` lets the count overflow
- `reset` keeps the stack
- a clone has an empty buffer
- `keyed_hash` hashes without its flag
- `new_keyed` forgets the key
- `derive_key` takes the flag for the context twice
- hash takes the way for 128 chunks one chunk too far
- the output repeats its first block
- a place inside a block is ignored
- eight blocks of output start over in each call
- the place doesn't move with eight blocks
- `set_position` goes to the start of a block
- a reader starts at the second block
- `to_hex` has the low half of each byte first
- `from_hex` takes the character before `a` for a digit
- `from_hex` swaps the two halves of a byte
- equality always says yes

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. A refusal was
therefore counted only if the build's log shows a goal of a contract that stays open, or a proof that fails over a
value.

Where that left a doubt, a harmless change was built for comparison. One passes: `from_hex` then looks at `g` as at the
digits from `a` to `f`, which gives 16, the number for what isn't a digit. Others are refused, such as `| false` after
the comparison in `==`, because the proof there fits only the expression as it is. With a proof that looks through `|`,
that one passes too, and the bug is still refused.

</details>

## Benchmarks

The lower the better. `Rust` is `blake3` 1.8.9 as `cargo` builds it, by rustc 1.97 with LTO. On this machine it runs its
own assembly, for AVX2 and SSE4.1. It also has code for AVX-512, which this processor lacks. The next column lets rustc
use AVX2 too, and `pure` is a feature of the crate that replaces the assembly by Rust code.

| What | This crate | Rust | Rust with AVX2 | Rust, `pure` |
|:--|--:|--:|--:|--:|
| A message of 0 bytes | 84.9 ns | 67.7 ns | 67.8 ns | 70.5 ns |
| A message of 16 bytes | 85.4 ns | 68.8 ns | 78.8 ns | 70.3 ns |
| A message of 64 bytes | 82.1 ns | 69.2 ns | 68.2 ns | 71.4 ns |
| A message of 256 bytes | 279.2 ns | 258.7 ns | 266.3 ns | 270.1 ns |
| A message of 1,024 bytes | 1,054.7 ns | 1,002.6 ns | 1,007.0 ns | 1,048.0 ns |
| A message of 2,048 bytes | 2,232.0 ns | 1,049.0 ns | 1,044.2 ns | 2,151.2 ns |
| A message of 4,096 bytes | 3,567.1 ns | 1,929.7 ns | 1,935.6 ns | 2,611.2 ns |
| A message of 7,000 bytes | 4,727.3 ns | 3,899.2 ns | 3,915.6 ns | 5,877.7 ns |
| A message of 8,192 bytes | 3,785.5 ns | 2,357.5 ns | 2,356.9 ns | 2,783.1 ns |
| A message of 16,384 bytes | 7,413.1 ns | 4,622.4 ns | 4,615.9 ns | 5,381.2 ns |
| A message of 65,536 bytes | 28.9 µs | 18.1 µs | 18.1 µs | 20.9 µs |
| A message of 1,048,576 bytes | 469.6 µs | 293.1 µs | 292.8 µs | 337.2 µs |
| `keyed_hash` of 64 bytes | 83.8 ns | 73.2 ns | 69.3 ns | 74.1 ns |
| `derive_key` from 32 bytes | 169.7 ns | 151.5 ns | 156.7 ns | 152.8 ns |
| A new `Hasher`, 64 bytes, `finalize` | 145.0 ns | 82.0 ns | 79.7 ns | 81.1 ns |
| `update` with 13 bytes | 20.4 ns | 25.9 ns | 26.2 ns | 26.1 ns |
| `update` with 1,000 bytes | 1,131.3 ns | 1,074.1 ns | 1,078.2 ns | 1,119.8 ns |
| `update` with 16,384 bytes | 7,442.4 ns | 4,692.4 ns | 4,708.2 ns | 5,466.1 ns |
| `update` with 65,536 bytes | 29.0 µs | 18.2 µs | 18.2 µs | 21.1 µs |
| `fill` 64 bytes | 71.1 ns | 67.1 ns | 67.3 ns | 69.6 ns |
| `fill` 65,536 bytes | 26.6 µs | 63.8 µs | 63.7 µs | 65.4 µs |

Long messages take 1.6 times as long here as with the crate's assembly, and 1.4 times as long as with its Rust code.
One block takes 1.2 times as long. Two chunks take 2.1 times as long, since this library has no code for two at once,
and the assembly has. A new `Hasher` takes 1.8 times as long, because it clears room for a whole chunk.

Long output takes less than half the time here. `fill` makes eight blocks at once, where the crate makes one at a time
unless the processor has AVX-512.

These are the best of 8 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Why is it slower than the Rust crate?

Most of the time goes into the rounds. They use the same eight lanes as the crate, but Rattle has its own proved
compiler, and no assembly is written by hand here. For an exclusive or of two vectors, that compiler has only the
instruction `vxorps`. Processors of this kind run it in one of their units, and the instruction `vpxor` of the other
programs in three. That is our explanation, and not a measured one.

### Can I use it for passwords?

No. BLAKE3 is fast, which helps whoever tries out passwords. Take a function made for them, such as Argon2. The same
holds for `derive_key`, whose secret has to be hard to guess.

### Can I check a message with `keyed_hash`?

The digest is the right one, and that is proved. But comparing it with `==` may take a time that depends on the bytes.
See [what differs](#what-differs).

### Does the proof say that BLAKE3 is secure?

No. It says that the code computes BLAKE3. `hash a ≡ hash b` doesn't give `a ≡ b` in a proof either, and it can't, since
there are more messages than digests.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `blake3` there.

### Why is there an `unsafe` call?

The text of a digest has to be valid UTF-8 to become a `&str`, and checking it again would take time.
`str::from_utf8_unchecked` doesn't check it, and the build asks for a proof instead. The proof says that all digits are
ASCII.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //blake3:blake3.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/blake3-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

blake3-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

BLAKE3 is by Jack O'Connor, Jean-Philippe Aumasson, Samuel Neves and Zooko Wilcox-O'Hearn. The interface follows their
Rust crate, which is under CC0-1.0 or the Apache License 2.0, as you choose. None of them has a part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
