---
name: blake3-rattle
description: "Use blake3-rattle, BLAKE3 (the crate blake3 1.8.9) with proofs for Rattle. Use when Rattle code (.rt files) uses `blake3::hash`, `keyed_hash`, `derive_key`, `Hasher` or `OutputReader`, needs a fast cryptographic hash, a message authentication code, a key derived from a secret, or output of any length, when porting Rust code that uses the `blake3` crate, or when a proof has to say what such a digest is."
license: GPL-3.0-only
---

# blake3-rattle

BLAKE3 with the interface of the Rust crate `blake3` 1.8.9. Its contracts are proved from the BLAKE3 paper, so your
proofs can build on them. It is a research project that nobody has audited, so tell the user not to use it in
production.

The proofs say that the code computes BLAKE3. They say nothing about security, and nothing about timing: rustc, which
is behind Rattle's compiler, can add branches that the source lacks.

## Choose the function

| Need | Take |
|:--|:--|
| The digest of some data | `hash` |
| A code that only holders of a key can make | `keyed_hash`, with a key of 32 random bytes |
| Keys from a secret that is hard to guess | `derive_key`, with a context string that is written in the code and that no other use has |
| More than 32 bytes | `finalize_xof` on a `Hasher` in any mode |
| To store passwords | Neither. Take a function made for them, such as Argon2 |

Don't check a secret digest with `==` where an attacker can measure the time. `==` makes no promise about it here, other
than in the Rust crate.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `blake3-rattle`. If there is none, clone `https://github.com/jiayaoqijia/blake3-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "blake3_rattle")
   local_path_override(module_name = "blake3_rattle", path = "../blake3-rattle")
   ```

3. Add `"@blake3_rattle//blake3"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use blake3::{Hash, Hasher, derive_key, hash, keyed_hash};

let message = b"abc";
let key = [7; 32];
let digest = hash(message);                        // a Hash
let tag = keyed_hash(&key, message);               // the key has 32 bytes, chosen at random
let subkey: [u8; 32] = derive_key("my app 2026-12-20 12:00:00 file encryption key", &key);

let mut hasher = Hasher::new();                    // or new_keyed(&key), new_derive_key(context)
hasher.update(b"a").update(b"bc");
let copy = hasher.clone();                         // goes on by itself
assert!(hasher.finalize() == digest);              // the hasher can go on after this
assert!(hasher.count() == 3);

let mut reader = copy.finalize_xof();              // output of any length
let mut output = [0; 100];
reader.set_position(64);
reader.fill(&mut output);

let text = digest.to_hex();                        // text.as_str() has 64 digits
assert!(Hash::from_hex(text.as_str()).is_ok());
assert!(tag != digest && subkey != key);
```

- **How the message is cut doesn't matter**, only its bytes. Large pieces are faster: from 4 KiB on, chunks are hashed
  side by side.
- `update` panics if the message would have 2^64 bytes, and `fill` if the output would. Nothing else panics.
- A `Hash` can't be compared with a `[u8; 32]`. Make one with `Hash::from_bytes`.
- `update_rayon`, `update_mmap`, `update_reader`, `Read`, `Write`, `Seek`, `FromStr`, `zeroize` and `hazmat` are missing.

## Prove with it

`Rattle.blake3.specs` has the words:

| Word | Meaning |
|:--|:--|
| `hash message`, `keyed_hash key message`, `derive_key context material` | The digest, as a list of 32 bytes |
| `hashing`, `keyed key`, `deriving_key context` | The three modes |
| `digest mode message` | The digest in a mode. `hash message` is `digest hashing message` |
| `After mode message hasher` | This hasher has got this message, in whatever pieces it came |
| `output (root mode message) position count` | `count` bytes of the output, from `position` on |
| `to_hex`, `from_hex`, `equal` | Digests as text, and `==` |

| After | The fact is |
|:--|:--|
| `Hasher::new()` | `After hashing [] result` |
| `hasher.update(bytes)` | For each `mode` and `message`: `After mode message` before it gives `After mode (message ++ bytes.now)` |
| `hasher.finalize()` | For each `mode` and `message`: `After mode message hasher` gives `result ≡ digest mode message` |
| `reader.fill(buf)` | `buf.new ≡ output reader.top reader.position (length buf.old)`, and the position is further by the length |

`Rattle.blake3.specs.Lemmas` has facts that a proof often needs. Import them by name:

| Fact | Meaning |
|:--|:--|
| `count_is` | A hasher after `message` has counted `length message` bytes, so `update` doesn't panic if that is small |
| `length-digest`, `length-output`, `output-add` | Lengths, and an output in two parts |
| `digest_first` | The digest is the start of every longer output |
| `equal_itself`, `same_if_equal` | `==` on digests is equality |
| `digest_back` | `from_hex` undoes `to_hex` |

So a function that hashes has a contract such as this one:

```rattle
ghost { from Rattle.blake3.specs use hash };

#[total]
pub fn fingerprint(message: &[u8]) -> Hash
    ensures { result ≡ hash message.now }
{
    let mut hasher = Hasher::new();
    hasher.update(message);
    hasher.finalize()
}
```

With the function `hash` in its body, the standard library's tactic `auto` proves it alone. With a `Hasher`, give the
message to each step yourself, since the contracts hold for every message:

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.app.crate.needs use fingerprint-returns-goal
from Rattle.blake3.specs use After, hashing
from Rattle.core.specs.Lemmas.Auto use auto
from std.List use []
from std.Path use subst, sym, ◌∙◌

pub ruleset default_tactic = (auto)

pub fingerprint-returns {𝓁} : fingerprint-returns-goal {𝓁}
fingerprint-returns known =
    let got = known.update.ensures.message hashing [] known.new-hasher.ensures.value in
    let same = known.update.ensures.returns ∙ known.end-value in
    known.finalize.ensures.value hashing known.args.message.now
      (subst (After hashing known.args.message.now) (sym same) got)
```

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) does the same for two pieces, for extended output and for a
digest that comes as text. For a loop that hashes many pieces, let the invariant say `After hashing` of the bytes so
far, and that they are fewer than 2^64.

Nothing here gives `a ≡ b` from `hash a ≡ hash b`, and it can't, since there are more messages than digests. A contract
that needs it has to name the messages and not their digests.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
