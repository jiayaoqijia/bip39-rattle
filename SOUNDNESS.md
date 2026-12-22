# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function gives what a definition gives**, where [`bip39/specs/Bip39.antt`](bip39/specs/Bip39.antt) defines
BIP-39 for English and [`bip39/specs/Seed.antt`](bip39/specs/Seed.antt) PBKDF2:

- `Mnemonic::from_entropy` gives `Ok` with the numbers of the words that BIP-39 defines for 16, 20, 24, 28 or 32
  bytes, and `BadEntropyBitCount` with the count of bits for any other length.
- `parse_in_normalized` splits the text at the 25 characters of Unicode's White_Space, as `split_whitespace` does,
  and gives `BadWordCount` with the count, `UnknownWord` with the place of the first word that isn't on the list,
  `InvalidChecksum`, or `Ok` with the numbers of the words, in that order of checks.
  `parse_in_normalized_without_checksum_check` leaves the last check out, and `parse_normalized` first checks that
  there is a word and that the first is English, as the crate's guess of the language does.
- `parse_in`, `parse` and `to_seed` do the same after `normalize_utf8_cow`, which gives the UTF-8 of Unicode's NFKD of
  the text, as [`unicode_normalization/specs`](unicode_normalization/specs) defines it from UAX #15. With English the
  only language, `parse` reads the text in English, as the crate's does then. `Language::find_word` gives the place of
  a word in the list, or `None`.
- `to_entropy` gives the bytes of the first bits of the words, for up to 24 words, and `to_entropy_array` the first 33
  bytes of those bits with the length of the entropy. `checksum` gives the last bits of the
  last word, and `to_string` the words with a space between two.
- `to_seed_normalized` gives PBKDF2 of RFC 8018 with HMAC-SHA-512, 2048 rounds and the salt `mnemonic` followed by the
  passphrase, of the phrase. SHA-256 and SHA-512 are those of FIPS 180-4, and HMAC that of RFC 2104, by the proofs of
  the copied packages.
- The tables of numbers that the code reads hold the 2048 words of the list, and the keys that it searches by halves
  ascend, which lemmas show by computing them.

**Two theorems join the directions**, in [`bip39/specs/RoundTrip.antt`](bip39/specs/RoundTrip.antt). For a list `e`
of 16, 20, 24, 28 or 32 bytes, `entropy_of (mnemonic e) ≡ e`, and `parse_in` and `parse` of `phrase (mnemonic e)`
give `Ok (mnemonic e)`.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does `parse` of a mnemonic's phrase give it back? | The theorem is about the phrase before NFKD, which `parse_normalized` reads. That NFKD leaves an ASCII phrase alone is tested, in 33,000 cases |
| Are the definitions those of BIP-39? | They were written from it. The tests compare with the Rust crate, and the example with BIP-39's first test vector |
| What does `words` give? | Tested. The words as `&str` can't be named in a contract yet |
| Is the definition of NFKD that of Unicode? | It was written from UAX #15, with the tables of the Rust crate `unicode-normalization`. The tests compare with that crate |
| What does `FromStr` give? | Tested. It calls `parse`, but an impl of a trait can't carry a contract of its own |
| Which message does an error print? | Tested to be the one of the Rust crate |
| Are secrets wiped from memory, and is the time free of them? | No. Neither is claimed, and neither holds |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 33,000 cases give the same results. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** They are short, and written from BIP-39, RFC 8018, RFC 2104, FIPS 180-4 and UAX #15. If one had a step
  wrong, the code could follow it, and the proofs would hold. Against that, the vector test compares the code with the
  Rust crate.
- **The word list.** [`English.antt`](bip39/specs/English.antt) has the 2048 words as bytes, each with its text in a
  comment. The tests show that they are the crate's.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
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
