# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `bip39`

By Steven Roose, under [CC0 1.0](licenses/bip39/LICENSE).

| Files | Follow |
|:--|:--|
| `bip39/src` | The names and signatures of its types and functions, in version 3.0.0, and the order of its checks, so that the results are the same |
| `bip39/src/lib.rt` | The kinds of its errors and their messages |
| `bip39/src/text.rt` | Its search of the word list by halves. The keys that it searches are new |
| `bip39/src/english.rt`, `bip39/specs/English.antt` | Its English word list, which is that of BIP-39 |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## SHA-256, SHA-512 and HMAC, from openssl-rattle

The folders `sha256`, `sha512` and `hmac_sha2` were copied from
[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/331dda2e6a51fffd98bdea25e8156dcd8d9fd769/crypto)
at commit `331dda2`, by the same author, under GPL-3.0-only. Only the paths of their dependencies in
`hmac_sha2/BUILD.bazel` were changed. The code follows OpenSSL's `crypto/sha/sha256.c`, `crypto/sha/sha512.c` and
`crypto/hmac/hmac.c`, copyright The OpenSSL Project Authors, under the [Apache License 2.0](licenses/openssl/LICENSE).
Each file with code keeps that notice.

## Unicode normalization, from unicode-normalization-rattle

The folder `unicode_normalization` was copied unchanged from
[unicode-normalization-rattle](https://github.com/jiayaoqijia/unicode-normalization-rattle/tree/c33b87b913a78f1831b39bc84ce0ec82ee801454/unicode_normalization)
at commit `c33b87b`, by the same author, under GPL-3.0-only. Its interface follows the Rust crate
`unicode-normalization` 0.1.26, by kwantam, Manish Goregaokar and the other authors of unicode-rs, copyright (c) 2015
The Rust Project Developers, under the [MIT](licenses/unicode-normalization/LICENSE-MIT) or
[Apache-2.0](licenses/unicode-normalization/LICENSE-APACHE) license, as you choose
([COPYRIGHT](licenses/unicode-normalization/COPYRIGHT)). Its tables in `src/tables.rt` and `specs/Data.antt` hold
data of the Unicode Character Database, copyright (c) 1991-2023 Unicode, Inc., under the
[Unicode License v3](licenses/unicode-normalization/LICENSE-UNICODE), which came with that crate. A program that
contains the tables contains that data. Unicode is a registered trademark of Unicode, Inc.

## PBKDF2, from scrypt-rattle

`bip39/specs/Seed.antt`, the lemmas on PBKDF2 in `bip39/specs/Lemmas.antt`, the invariants of `seed-xor` and
`seed-block`, and `bip39/proofs/Seeds.antt` were adapted from
[scrypt-rattle](https://github.com/jiayaoqijia/scrypt-rattle/tree/dae58aa49f17921f9f603ea529bc283a8d332582/pbkdf2) at
commit `dae58aa`, by the same author, under GPL-3.0-only, from HMAC-SHA-256 to HMAC-SHA-512.

## borsh-rattle and rs_merkle-rattle

By the same author, under GPL-3.0-only. The frame of the tests, of the benchmarks and of these pages is adapted from
them.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
