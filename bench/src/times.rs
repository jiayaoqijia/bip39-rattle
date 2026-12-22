// Copyright 2026 The bip39-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `bip39`, with which it compares: see README.md.

use bip39::{Language, Mnemonic};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 9;

fn report(name: &str, best: u64, calls: usize) {
    let hundredths = best * 100 / calls as u64;
    println!("{:<36} {:>11}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn entropy(len: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < len {
        out.push((i * 37 + 11) as u8);
        i += 1;
    }
    out
}

fn words(name: &str, len: usize, rounds: usize) {
    let bytes = entropy(len);
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            match Mnemonic::from_entropy(black_box(&bytes)) {
                Ok(m) => {
                    black_box(m.to_string());
                }
                Err(_) => return,
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, rounds);
}

fn parse(name: &str, text: &str, rounds: usize) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            match Mnemonic::parse_in_normalized(Language::English, black_box(text)) {
                Ok(m) => {
                    black_box(m.to_entropy());
                }
                Err(_) => return,
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, rounds);
}

/// `parse`, which puts the text in NFKD first
fn parse_nfkd(name: &str, text: &str, rounds: usize) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            match Mnemonic::parse(black_box(text)) {
                Ok(m) => {
                    black_box(m.to_entropy());
                }
                Err(_) => return,
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, rounds);
}

/// `to_seed`, which puts the passphrase in NFKD first
fn seed_nfkd(name: &str, m: &Mnemonic, passphrase: &str, rounds: usize) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(m.to_seed(black_box(passphrase)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, rounds);
}

fn seed(name: &str, m: &Mnemonic, rounds: usize) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(m.to_seed_normalized(black_box("TREZOR")));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, rounds);
}

pub fn all() {
    words("words of 16 bytes", 16, 20000);
    words("words of 32 bytes", 32, 20000);
    let twelve = match Mnemonic::from_entropy(&entropy(16)) {
        Ok(m) => m,
        Err(_) => return,
    };
    let text12 = twelve.to_string();
    let text24 = match Mnemonic::from_entropy(&entropy(32)) {
        Ok(m) => m.to_string(),
        Err(_) => return,
    };
    parse("parse 12 words", &text12, 5000);
    parse("parse 24 words", &text24, 5000);
    parse_nfkd("parse 24 words, NFKD", &text24, 5000);
    seed("seed of 12 words", &twelve, 20);
    seed_nfkd("seed, NFKD passphrase", &twelve, "p\u{e4}ssw\u{f6}rd \u{d55c}\u{ad6d}\u{c5b4}", 20);
}
