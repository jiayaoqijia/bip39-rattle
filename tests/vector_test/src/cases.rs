// Copyright 2026 The bip39-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What one line of the test file says. tests/oracle compiles this file too, against the Rust crate, so both programs make
// the same calls.

use bip39::{Language, Mnemonic};

pub const KINDS: &[u8] = b"abcdefghij";

pub fn result(kind: u8, input: &[u8]) -> String {
    if kind == b'a' {
        return match Mnemonic::from_entropy(input) {
            Ok(m) => show(&m),
            Err(e) => format!("error {}", e),
        };
    }
    if kind == b'e' {
        return seed(input, false);
    }
    if kind == b'h' {
        return seed(input, true);
    }
    if kind == b'j' {
        return entropy_array(input);
    }
    let text = match std::str::from_utf8(input) {
        Ok(text) => text,
        Err(_) => return String::from("not utf-8"),
    };
    if kind == b'i' {
        return match Language::English.find_word(text) {
            Some(i) => format!("{}", i),
            None => String::from("none"),
        };
    }
    let parsed = if kind == b'b' {
        Mnemonic::parse_normalized(text)
    } else if kind == b'c' {
        Mnemonic::parse_in_normalized(Language::English, text)
    } else if kind == b'f' {
        Mnemonic::parse(text)
    } else if kind == b'g' {
        Mnemonic::parse_in(Language::English, text)
    } else {
        Mnemonic::parse_in_normalized_without_checksum_check(Language::English, text)
    };
    match parsed {
        Ok(m) => show(&m),
        Err(e) => format!("error {}", e),
    }
}

pub fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut out = String::new();
    for &byte in bytes {
        out.push(digits[(byte >> 4) as usize] as char);
        out.push(digits[(byte & 15) as usize] as char);
    }
    out
}

/// The count of words, the checksum, the entropy, the numbers of the words and the phrase.
fn show(m: &Mnemonic) -> String {
    let mut out = format!("{} {} {} ", m.word_count(), m.checksum(), hex(&m.to_entropy()));
    for i in m.word_indices() {
        out.push_str(&format!("{},", i));
    }
    out.push(' ');
    out.push_str(&m.to_string());
    out
}

/// The first byte is the length of the entropy, and the bytes after it are the passphrase, which `to_seed` puts in NFKD.
fn seed(input: &[u8], normalize: bool) -> String {
    if input.is_empty() {
        return String::from("short");
    }
    let len = input[0] as usize;
    if input.len() < 1 + len {
        return String::from("short");
    }
    let passphrase = match std::str::from_utf8(&input[1 + len..]) {
        Ok(text) => text,
        Err(_) => return String::from("not utf-8"),
    };
    match Mnemonic::from_entropy(&input[1..1 + len]) {
        Ok(m) => {
            if normalize {
                hex(&m.to_seed(passphrase))
            } else {
                hex(&m.to_seed_normalized(passphrase))
            }
        }
        Err(e) => format!("error {}", e),
    }
}

/// The entropy of the mnemonic of some entropy, by `to_entropy_array`.
fn entropy_array(input: &[u8]) -> String {
    match Mnemonic::from_entropy(input) {
        Ok(m) => {
            let (bytes, len) = m.to_entropy_array();
            format!("{} {}", len, hex(&bytes))
        }
        Err(e) => format!("error {}", e),
    }
}
