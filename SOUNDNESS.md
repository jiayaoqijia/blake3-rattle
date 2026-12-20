# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The digests, derived keys and outputs are those that the BLAKE3 paper defines**, as
[`blake3/specs/Blake3.antt`](blake3/specs/Blake3.antt) writes them down. This holds in all three modes, for every
message below 2^64 bytes, every way to cut it into pieces, and every order of the calls, with copies and after a reset.
It holds for every part of the output below 2^64 bytes, and from every place. The contracts are in
[`blake3/src/hasher.rt`](blake3/src/hasher.rt) and [`blake3/src/output.rt`](blake3/src/output.rt).

**The stack of a hasher is a part of the paper's tree.** Its entries are the nodes of the paper for the first chunks of
the message, side by side. [`blake3/specs/Incremental.antt`](blake3/specs/Incremental.antt) says this as an invariant,
and that the last node is still open, so that no node gets the flag for the root too early or too late.

**The text of a digest** is 64 digits in lower case. `from_hex` gives the digest back, takes both cases, and gives the
right error for everything else.

**Only two functions can panic**: `update`, if the message would have 2^64 bytes or more, and `fill`, if the output
would end at 2^64 or later. All functions end.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- There is one `unsafe` call, `str::from_utf8_unchecked` in [`blake3/src/hash.rt`](blake3/src/hash.rt). Its condition is
  proved. No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is BLAKE3 secure? | Nothing. The proofs are about the definition. The [paper](https://github.com/BLAKE3-team/BLAKE3-specs/blob/ac784c9f22a48327782f042ec2f4d8126b3b1744/blake3.pdf) has the arguments of its authors |
| Does the time depend on the message or the key? | Nothing is claimed. For digests and outputs the source has no branch or table that depends on the bytes, but no proof covers that, and rustc can add branches that the source lacks |
| Does the time of `==` depend on the digests? | It may, and the same holds for `to_hex` and `from_hex`. The Rust crate promises constant time for `==`, and this library doesn't |
| Does anything of a key or a message stay in memory? | Yes, it may. Nothing is overwritten when a hasher goes away |
| What does `{:?}` print? | `Hash` prints its digits, and is tested to be the same as in the Rust crate. A hasher and a reader show nothing of what they hold |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 12,585 cases give the same results. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of BLAKE3.** It is about 200 lines, with the section numbers of the paper. If it copied the paper
  wrongly, the code would compute something else, and the proofs would hold. Against that,
  [`blake3/proofs/Definition.antt`](blake3/proofs/Definition.antt) computes three published digests from it, and proves
  the paper's formula for the left side of the tree. The vector test compares the code with the Rust crate, in all
  modes.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
