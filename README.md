<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">bip39-rattle</h1>

<p align="center">
  <strong>BIP-39 mnemonic codes, where each result is the one that the standard's definitions give, and the proofs say so</strong>
  <br />
  With the interface of the Rust crate <a href="https://github.com/rust-bitcoin/rust-bip39"><code>bip39</code></a>, in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20bip39%203.0.0-33%2C000%20cases-blue" alt="tested against bip39 3.0.0: 33,000 cases" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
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
> nobody has audited this code for security. The interface may change without notice. Don't keep real funds behind a
> phrase that it made or read.

> [!IMPORTANT]
> - **Proved:** every function below, against definitions written from BIP-39, FIPS 180-4, RFC 2104 and RFC 8018,
>   with Unicode's NFKD from unicode-normalization-rattle's definition of UAX #15. Also two theorems for any entropy
>   of 16 to 32 bytes: the words of the entropy give it back, and the phrase of the words parses to them again.
> - **Only tested:** `words`, whose list of `&str` can't be named in a contract yet, and `FromStr`, which calls `parse`
>   but can't carry a contract of its own.
> - **Nothing is wiped, and nothing is constant-time.** Entropy, phrases and seeds stay in memory after use, and the
>   search of the word list and the lookups in its tables depend on the words, as the crate's do.
> - **Missing:** `generate`, which needs a source of random numbers; the other nine languages and `language_of`;
>   `word_iter`, `serde`, `zeroize` and `no_std`. [The list](#what-is-missing).

BIP-39 turns 16 to 32 bytes of random entropy into 12 to 24 English words, with a checksum, and the words with a
passphrase into a seed of 64 bytes. Wallets show the words to their users as a backup, and derive their keys from the
seed. This library does both, with the interface of the Rust crate `bip39` 3.0.0 for English: the words of some
entropy, the parse of a phrase with or without its checksum, the entropy and checksum of a mnemonic, and the seed,
with the text and the passphrase put in Unicode's NFKD first or not. Each result is proved to be the one that a
definition written from BIP-39, with SHA-256, SHA-512, HMAC, PBKDF2 and NFKD, gives.

```rust
use bip39::Mnemonic;

let m = Mnemonic::from_entropy(&[0u8; 16])?;
let text = m.to_string();             // abandon abandon … abandon about
let back = Mnemonic::parse(&text)?;   // the same words
let seed = back.to_seed("TREZOR");    // c55257c3…
```

| Claim | Basis |
|:--|:--|
| `from_entropy` gives the words that BIP-39 defines, and the error for a wrong length | **Proved**, for every input |
| `parse_normalized` and `parse_in_normalized` split the text at Unicode's white space, find each word in the list and check the checksum, with the error that the definition gives | **Proved**, for every text |
| `parse`, `parse_in` and `to_seed` do the same after putting the text or the passphrase in NFKD | **Proved**, for every text |
| `to_entropy`, `to_entropy_array`, `checksum` and `to_string` give the entropy, checksum and phrase of the words | **Proved** |
| `to_seed_normalized` is PBKDF2 with HMAC-SHA-512, 2048 rounds and the salt `mnemonic` and the passphrase | **Proved**, with SHA-512 of FIPS 180-4 |
| The entropy of the words of some entropy is that entropy, and the phrase of the words parses to them | **Proved**, for 16, 20, 24, 28 and 32 bytes |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results and error messages as the Rust crate, in 33,000 cases | **Tested** |
| It parses in 0.7 to 0.8 times the time of the Rust crate, and takes 0.8 to 1.2 times as long for the rest | **Measured**, on one machine |

**Related work.** [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36)
has HMAC and PBKDF2 of its own, in its folders `hmac` and `pbkdf2`, with a different interface. It has no BIP-39.

## Features

- **The interface of `bip39` 3.0.0, for English**: `Mnemonic` with `from_entropy`, `from_entropy_in`, `parse`,
  `parse_in`, `parse_normalized`, `parse_in_normalized`, `parse_in_normalized_without_checksum_check`,
  `normalize_utf8_cow`, `word_count`, `word_indices`, `words`, `to_entropy`, `to_entropy_array`, `checksum`,
  `to_string`, `to_seed`, `to_seed_normalized`, `Display` and `FromStr`; `Language` with `find_word`; `Error` with the
  crate's messages.
- **NFKD** with the proved tables of [unicode-normalization-rattle](https://github.com/jiayaoqijia/unicode-normalization-rattle/tree/c33b87b913a78f1831b39bc84ce0ec82ee801454).
- **A search by halves** of the word list, as the crate's, with the order of the list checked by the proof checker.
- **The whole of BIP-39's English path**, from the entropy to the seed, proved, with the hashes that it needs.
- **The white space of `split_whitespace`**: all 25 characters of Unicode's White_Space, in UTF-8.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then this block checks every proof, and runs the example, the tests and the benchmarks:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/bip39-rattle.git
cd bip39-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# The same benchmark here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores, and
those of the copied SHA-256, SHA-512, HMAC and Unicode normalization packages. The example prints the words of 16 zero bytes, the seed of
BIP-39's first test vector with the passphrase `TREZOR`, and the error for twelve `abandon`s.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "bip39_rattle")
local_path_override(module_name = "bip39_rattle", path = "../bip39-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@bip39_rattle//bip39",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on
definitions in [`bip39/specs`](bip39/specs), written from BIP-39 and not from the code. This is the heart of them:

```
mnemonic e = the numbers of 11 bits each of  e ++ the first length e / 4 bits of sha256 e
entropy_of ws = the bytes of the first 32 · length ws / 3 bits of the words
checksum_holds ws = the bits after them are the first bits of sha256 (entropy_of ws)
words s = the parts of s between white space, as split_whitespace gives them
seed ws pass = PBKDF2-HMAC-SHA512 (phrase ws) ("mnemonic" ++ pass) 2048, its first block
```

[`English.antt`](bip39/specs/English.antt) has the 2048 words as lists of bytes. The code keeps them in a table of
numbers, eight bytes in each, and a lemma shows that the table holds the same words.

```mermaid
flowchart LR
    src["<b>bip39/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>bip39/specs</b><br/>BIP-39 as definitions"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>bip39/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `Mnemonic::from_entropy`, `from_entropy_in` | `Ok` with the words `mnemonic e` for 16, 20, 24, 28 or 32 bytes, and `BadEntropyBitCount` with the count of bits otherwise |
| `parse_in_normalized` | `BadWordCount` for a count of words other than 12, 15, 18, 21 or 24, `UnknownWord` with the place of the first word not on the list, `InvalidChecksum`, or `Ok` with the numbers of the words |
| `parse_in_normalized_without_checksum_check` | The same, without the checksum |
| `parse_normalized` | As `parse_in_normalized`, after the crate's guess of the language: `BadWordCount(0)` for no words, `UnknownWord(0)` if the first word isn't English |
| `normalize_utf8_cow` | The UTF-8 of `nfkd` of the characters of the text |
| `parse_in`, `parse`, `FromStr` | `parse_in_normalized` of the text in NFKD. With English the only language, the crate's `parse` reads the text in English without guessing, and so does this one. `FromStr` calls `parse`, and has no contract of its own |
| `Language::find_word` | `find`: the place of the word in the list, or `None` |
| `word_count`, `word_indices` | The count and the numbers of the words |
| `to_entropy` | `entropy_of` the words, for a mnemonic of up to 24 words, as each one that this library makes is |
| `to_entropy_array` | The first 33 bytes of the bits of the words, with zeros after them, and the length of the entropy, whose bytes come first |
| `checksum` | The last bits of the last word, one for each three words |
| `to_string`, `Display` | The words with a space between two |
| `to_seed_normalized` | `seed` of the words and the passphrase |
| `to_seed` | `seed` of the words and the passphrase in NFKD |

Two theorems in [`specs/RoundTrip.antt`](bip39/specs/RoundTrip.antt) hold for each list `e` of 16, 20, 24, 28 or 32
bytes:

| Theorem | Says |
|:--|:--|
| `entropy-mnemonic` | `entropy_of (mnemonic e) ≡ e`: the words keep each bit of the entropy |
| `parse_in-phrase`, `parse-phrase` | `parse_in (phrase (mnemonic e)) ≡ Ok (mnemonic e)`, and the same for `parse`: the phrase of the words parses to them |

With the contracts above, they say that `Mnemonic::from_entropy(e)?.to_entropy()` is `e`, and that
`parse_normalized` and `parse_in_normalized` of `to_string()` give the same words. That NFKD leaves the phrase alone,
so that `parse` does too, is tested and not proved. The proof checks that no two words of the list share their first eight bytes, by
computing the list's order.

SHA-256 and SHA-512 are those of FIPS 180-4, and HMAC that of RFC 2104, by the proofs of the copied packages.
PBKDF2 is that of RFC 8018, as scrypt-rattle defines it.

`Mnemonic` has no invariant, so the promises of `to_entropy` and `to_entropy_array` name the bound on the count of words that the
functions which make a mnemonic keep. `words` gives the words as text, and has no contract: the list of words as
`&str` can't be named in a contract yet, so it is tested.

RustSec has no advisories for `bip39`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are short, so read them, or rely on the tests and on BIP-39's test vector in the example.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about time, about memory that keeps secrets, or about the text of an error. A program can still
end because it has no stack or heap left. [SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines of `bip39`, without comments and blank ones, without the word list (1156 lines of tables in the code and 2053
in the definitions) and without the copied hash functions and Unicode normalization:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 496 | 616 | 964 |

The tactic proved most loops once each had an invariant in terms of the definition. The proofs by hand are the step
of each loop over the words, the split at white space, the search by halves, the loop over NFKD's characters, PBKDF2,
whose proof was adapted from scrypt-rattle's for HMAC-SHA-256, and the two theorems, which take the bits of each word
apart and split the phrase again.

## Design

```mermaid
flowchart LR
    entropy["entropy"] --> sha["<b>SHA-256</b>"]
    sha --> bits["11 bits a word"]
    entropy --> bits
    bits --> words["numbers of words"]
    words --> phrase["<b>to_string</b><br/>the phrase"]
    text["a phrase"] --> nfkd["<b>NFKD</b>"]
    nfkd --> split["<b>split_words</b><br/>at white space"]
    split --> find["<b>find_word</b><br/>by halves"]
    find --> check["<b>checksum_holds</b>"]
    check --> words
    phrase --> seed["<b>PBKDF2-HMAC-SHA512</b><br/>2048 rounds"]
    seed --> out["seed of 64 bytes"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class sha,nfkd,split,find,check,seed step
    class out done
```

[`english.rt`](bip39/src/english.rt) keeps the words three times: as `&str` for `words`, as numbers of eight bytes
with their lengths, which the proved code reads, and as keys of eight bytes, the first the highest, which ascend as
the words do. [`text.rt`](bip39/src/text.rt) splits a text as `split_whitespace` does and finds each word by halves
of the keys, then compares it in full. `normalize_utf8_cow` puts text in NFKD with the copied
[`unicode_normalization`](unicode_normalization). [`bits.rt`](bip39/src/bits.rt) moves between bytes and words
one bit at a time, and [`seed.rt`](bip39/src/seed.rt) is PBKDF2 over the copied HMAC-SHA-512.

## API

| Part | Available |
|:--|:--|
| `Mnemonic` | `from_entropy`, `from_entropy_in`, `parse`, `parse_in`, `parse_normalized`, `parse_in_normalized`, `parse_in_normalized_without_checksum_check`, `normalize_utf8_cow`, `language`, `word_count`, `word_indices`, `words`, `to_entropy`, `to_entropy_array`, `checksum`, `to_string`, `to_seed`, `to_seed_normalized`, `Display`, `FromStr` |
| `Language` | `English`, `find_word` |
| `Error` | `BadWordCount`, `UnknownWord`, `BadEntropyBitCount`, `InvalidChecksum`, with the crate's messages |

### What is missing

- `generate`, `generate_in` and `generate_in_with`, which need a source of random numbers. Make the entropy yourself
  and pass it to `from_entropy`.
- The other nine languages, the feature `all-languages`, `Language::word_list` and `language_of`, and the error
  `AmbiguousLanguages`.
- `word_iter`, `serde` and `zeroize`.
- A `no_std` build.

### What differs

- `words` and `word_indices` give a `Vec`, where the crate gives an iterator.
- `normalize_utf8_cow` takes a `&str` and gives a `String`, where the crate changes a `Cow` in place.
- `parse`, `parse_in` and `to_seed` take a `&str`, where the crate takes anything that becomes a `Cow`.

## Use it with an AI model

[`skills/bip39-rattle`](skills/bip39-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/bip39-rattle
/plugin install bip39-rattle@bip39-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/bip39-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a 24-word phrase, refuse it if the checksum is wrong, and prove that my function returns the seed that BIP-39
> gives for it with an empty passphrase.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`bip39/src`](bip39/src) | The code, with its contracts |
| [`bip39/specs`](bip39/specs) | BIP-39 as definitions, the word list, and lemmas |
| [`bip39/proofs`](bip39/proofs) | The proofs |
| [`sha256`](sha256), [`sha512`](sha512), [`hmac_sha2`](hmac_sha2) | The proved hash functions, copied from openssl-rattle |
| [`unicode_normalization`](unicode_normalization) | The proved NFKD, copied from unicode-normalization-rattle |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program goes through 33,000 cases, and compares each with what the Rust crate 3.0.0 gives: entropy of
every length up to 40 bytes; texts of words with the right checksum and with a wrong one, of every count up to 27,
parted by each of Unicode's white space characters, with space before and after, with words that are not on the list,
cut short, in capitals, doubled or with a character that isn't white space, and bytes that aren't UTF-8; each with
and without the check of the checksum; and the seeds of entropy with passphrases, empty, ASCII and not. Then the
same through `parse`, `parse_in` and `to_seed`, with texts and passphrases that NFKD changes: words in full-width
letters, with ligatures, accents and combining marks, white space that NFKD turns into a space, and passphrases with
composed and decomposed letters, Hangul syllables, compatibility forms and emoji, some of which NFKD makes longer.
Last come `find_word` for words, parts of words and other text, and `to_entropy_array`. Each case gives the count of
words, the checksum, the entropy, the numbers and the phrase, or the error's message. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>38 planted bugs, and the build refused each</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

| Function | Bug | What failed |
|:--|:--|:--|
| `valid_entropy` | Allows 36 bytes | `returns` |
| `from_entropy` | Counts the error in bytes, not bits | `err` |
| `index_at` | Takes 10 bits for a word | `returns` |
| `mnemonic_of` | Makes one word too few | The loop's invariant, and an overflow |
| `ent_bit` | Reads the checksum from its second bit | `returns`, and an overflow |
| `bit_of` | Reads the lowest bit first | `returns` |
| `valid_count` | Allows 27 words | `returns` |
| `checksum_holds` | Checks one bit too few | `returns` |
| `parse_in_normalized` | Skips the checksum | `ok` |
| `lookup_all` | Counts unknown words from 1 | A step of the proof |
| `is_word` | Compares one byte too few | A step of the proof, at a word of one byte |
| `find_word` | Goes right when the key is equal | A step of the proof, at the middle word |
| `find_word` | Gives the middle word when it doesn't match | A step of the proof |
| `find_word` | Leaves out the last word | The loop's invariant |
| `key_of` | Reads byte 4 for byte 3 | `returns` |
| `letter` | Stops a byte early | `returns`, and an overflow |
| `Language::find_word` | Looks for the word less its last byte | `returns` |
| `ascii_space` | Takes the null byte for a space | `returns` |
| `split_words` | Drops the last word | The proof no longer fits |
| `parse_normalized` | Gives the wrong count for an empty text | `err` |
| `normalize_utf8_cow` | Starts with a space | The loop's invariant |
| `normalize_utf8_cow` | Drops no-break spaces | The proof no longer fits |
| `normalize_utf8_cow` | Decomposes canonically only, as NFD | The loop's invariant |
| `parse_in` | Skips NFKD | `ok` and `err` |
| `parse` | Looks at the first word, as `parse_normalized` does | `err` |
| `to_seed` | Skips NFKD | `returns` |
| `to_entropy_array` | Copies 32 bytes | A step of the proof, at byte 32 |
| `to_entropy_array` | Counts one byte more | A step of the proof |
| `bytes_of` | Reads the next byte | The loop's invariant, and a bound |
| `byte_at` | Reads the bits of the next byte | The loop's invariant |
| `entropy_of` | Makes one byte too few | The loop's invariant, and an overflow |
| `checksum` | Keeps one bit too many | `returns`, and a cast |
| `phrase_of` | Puts a space first | The proof no longer fits |
| `push_word` | Writes the first letter twice | A step of the proof |
| `to_seed_normalized` | Salts with `mnemonics` | `returns` |
| `pbkdf2` | Does 2047 rounds | `returns` |
| `pbkdf2` | Counts its blocks from 0 | `returns` |
| `xor` | Leaves the last byte | `returns` |

With the originals back, the build passes again.

</details>

## Benchmarks

The lower the better. `Rust` is `bip39` 3.0.0, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the last
column lets Rust do that too.

| Case | This port | Rust | Rust, AVX2 |
|:--|--:|--:|--:|
| Words of 16 bytes of entropy, and their phrase | 0.78 µs | 0.73 µs | 0.85 µs |
| Words of 32 bytes of entropy, and their phrase | 1.11 µs | 0.93 µs | 1.22 µs |
| Parse of 12 words, and their entropy | 1.92 µs | 2.61 µs | 2.64 µs |
| Parse of 24 words, and their entropy | 3.37 µs | 4.76 µs | 4.75 µs |
| `parse` of 24 words, with NFKD | 4.03 µs | 4.90 µs | 4.89 µs |
| Seed of 12 words, 2048 rounds of HMAC-SHA-512 | 1.72 ms | 2.06 ms | 2.03 ms |
| `to_seed`, with a passphrase that NFKD changes | 1.72 ms | 2.07 ms | 2.03 ms |

The best of three runs, on one x86-64 machine with AVX2 that other jobs shared, with the commands of the
[quickstart](#quickstart).

## FAQ

### Is a phrase that it makes safe to use?

Not for real funds. The library is unaudited, it doesn't wipe secrets from memory, and it can't make entropy: that
part, which matters most, is yours.

### How is text put in NFKD?

With the copied [`unicode_normalization`](unicode_normalization), whose NFKD is proved against a definition of
UAX #15 with the tables of Unicode 18.0.0. English words are ASCII, which NFKD leaves alone, so it matters for
passphrases and for text that has full-width letters, ligatures or other white space.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `bip39` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //bip39:bip39.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/bip39-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

bip39-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The interface follows [`bip39`](https://github.com/rust-bitcoin/rust-bip39) by Steven Roose, which is under CC0 1.0. He
has no part in this library. The word list is BIP-39's. SHA-256, SHA-512 and HMAC come from
[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle), and the proof of PBKDF2 from
[scrypt-rattle](https://github.com/jiayaoqijia/scrypt-rattle), by the same author. [THIRD_PARTY.md](THIRD_PARTY.md)
says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
