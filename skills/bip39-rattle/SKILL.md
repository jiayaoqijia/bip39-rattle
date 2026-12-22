---
name: bip39-rattle
description: "Use bip39-rattle, BIP-39 mnemonic codes (the crate bip39 3.0.0, English) for Rattle. Use when Rattle code (.rt files) turns entropy into a phrase of 12 to 24 words, reads such a phrase and checks its checksum, works out a wallet's seed from a phrase and passphrase, when porting Rust code that uses the `bip39` crate, or when a proof has to say what words, entropy or seed a function gives."
license: GPL-3.0-only
---

# bip39-rattle

BIP-39 for English, with the interface of the Rust crate `bip39` 3.0.0. Its contracts are proved: each phrase, parse,
entropy, checksum and seed is the one that a definition written from BIP-39 gives, with SHA-256, SHA-512, HMAC,
PBKDF2 and Unicode's NFKD.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `bip39-rattle`. If there is none, clone `https://github.com/jiayaoqijia/bip39-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "bip39_rattle")
   local_path_override(module_name = "bip39_rattle", path = "../bip39-rattle")
   ```

3. Add `"@bip39_rattle//bip39"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use bip39::{Error, Language, Mnemonic};

let m: Mnemonic = Mnemonic::from_entropy(&entropy)?;        // 16, 20, 24, 28 or 32 bytes
let text: String = m.to_string();                           // words with one space between two
let back: Mnemonic = Mnemonic::parse(&text)?;              // or parse_in(Language::English, &text)
let entropy2: Vec<u8> = back.to_entropy();
let seed: [u8; 64] = back.to_seed("passphrase");
```

- `parse`, `parse_in` and `to_seed` put the text or the passphrase in NFKD first. The `_normalized` forms take text
  that is in NFKD already, and are cheaper.
- There is no `generate`. Make the entropy from a good source of random numbers, and pass it to `from_entropy`.
- `words` and `word_indices` give a `Vec`. Only English is here.
- `words` is tested and has no contract. `FromStr` calls `parse`, but has no contract of its own: call `parse`.
- Nothing runs in constant time, and nothing is wiped.

## Prove with it

`Rattle.bip39.specs` has the words. Entropy, text and seeds are lists of bytes, and a mnemonic is the list of the numbers
of its words.

| Word | Meaning |
|:--|:--|
| `from_entropy e` | `Ok` with the numbers of the words of `e`, or `Err (BadEntropyBitCount bits)` |
| `parse text`, `parse_in text`, `parse_unchecked text` | What `parse_normalized`, `parse_in_normalized` and the one without the checksum give |
| `nfkd`, `encode_all`, `characters_of` | NFKD of a list of characters (`Rattle.unicode_normalization.specs`), its UTF-8, and the characters of UTF-8 |
| `entropy_of ws`, `checksum_holds ws` | The entropy of the words, and whether their checksum is right |
| `phrase ws` | The text of the words |
| `seed ws pass` | PBKDF2-HMAC-SHA512 of the phrase, 2048 rounds, with the salt `mnemonic` and `pass` |

| After | The fact is |
|:--|:--|
| `Mnemonic::from_entropy(e)` gives `Ok m` | `from_entropy e.now ≡ Ok m.words` |
| `Mnemonic::parse_normalized(s)` gives `Ok m` or `Err x` | `parse s.now ≡ Ok m.words`, or `parse s.now ≡ Err x` |
| `Mnemonic::parse(s)` or `parse_in(English, s)` gives `Ok m` or `Err x` | The same with `parse_in (encode_all (nfkd (characters_of s.now)))` |
| `m.to_seed(p)` gives `s` | `s ≡ seed m.words (encode_all (nfkd (characters_of p.now)))` |
| `m.to_string()` gives `t` | `t ≡ phrase m.words` |
| `m.to_seed_normalized(p)` gives `s` | `s ≡ seed m.words p.now` |
| `m.to_entropy()` gives `e` | `e ≡ entropy_of m.words`, if `m` has at most 24 words |

These contracts are proved in the example, by the tactic in
[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt):

```rattle
ghost { from Rattle.bip39.specs use parse, seed };

#[total]
fn seed_of(text: &str, passphrase: &str) -> Option<[u8; 64]>
    ensures { (ws : _) → parse text.now ≡ Ok ws → result ≡ Some (seed ws passphrase.now) }
{
    match Mnemonic::parse_normalized(text) {
        Ok(m) => Some(m.to_seed_normalized(passphrase)),
        Err(_) => None,
    }
}
```

Two theorems of `Rattle.bip39.specs.RoundTrip` hold for entropy `e` of 16, 20, 24, 28 or 32 bytes, given as
`valid_entropy (length e) ≡ true` and each byte below 256: `entropy-mnemonic e …` proves
`entropy_of (mnemonic e) ≡ e`, and `parse_in-phrase e …` and `parse-phrase e …` prove that `parse_in` and `parse` of
`phrase (mnemonic e)` give `Ok (mnemonic e)`. Use them to show that a phrase made with `from_entropy` reads back with
`parse_normalized` or `parse_in_normalized`.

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
