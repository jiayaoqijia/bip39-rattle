// Copyright 2026 The bip39-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `bip39` 3.0.0 gives.
//!
//! A line is `KIND INPUT RESULT`. KIND is a letter, which says what `cases.rs` does with the bytes INPUT, in hexadecimal
//! after an `x`. RESULT is the text that it gives.
//!
//! The inputs are entropy of every length up to 40 bytes; texts of words from the list, with the right checksum or a
//! wrong one, parted by every kind of white space, with words that are not on the list, words cut short, capitals and
//! bytes that are not UTF-8; and entropy with a passphrase, for the seed. Kinds f to h put the text or the passphrase
//! in NFKD first, and their inputs have characters that NFKD changes, some of which change its length.

#[path = "../../vector_test/src/cases.rs"]
mod cases;

use bip39::{Language, Mnemonic};
use std::io::Write;

/// SplitMix64
struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, limit: u64) -> usize {
        (self.next() % limit) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    /// A length of entropy: mostly one that BIP-39 allows
    fn entropy_len(&mut self) -> usize {
        if self.below(4) == 0 { self.below(41) } else { 16 + 4 * self.below(5) }
    }

    fn space(&mut self) -> &'static str {
        const SPACES: [&str; 24] = [
            " ", " ", " ", " ", " ", " ", "  ", "\t", "\n", "\r\n", "\u{b}", "\u{c}", "\u{85}", "\u{a0}", "\u{1680}",
            "\u{2000}", "\u{2009}", "\u{200a}", "\u{2028}", "\u{2029}", "\u{202f}", "\u{205f}", "\u{3000}", " \t ",
        ];
        SPACES[self.below(SPACES.len() as u64)]
    }

    /// A word that is not on the list, or is not one at all
    fn wrong(&mut self, word: &str) -> String {
        match self.below(9) {
            0 => word.to_uppercase(),
            1 => word[..word.len() - 1].to_string(),
            2 => format!("{word}s"),
            3 => String::from("zzzz"),
            4 => String::from("café"),
            5 => format!("{word}\u{200b}"),
            6 => (0..1 + self.below(9)).map(|_| (b'a' + self.below(26) as u8) as char).collect(),
            7 => format!("{word}{word}"),
            _ => String::from("abandon\u{0}"),
        }
    }

    /// A text of words
    fn text(&mut self) -> Vec<u8> {
        let list = Language::English.word_list();
        if self.below(40) == 0 {
            let len = self.below(60);
            return self.bytes(len);
        }
        let mut words: Vec<String> = if self.below(5) < 3 {
            let len = 16 + 4 * self.below(5);
            let entropy = self.bytes(len);
            Mnemonic::from_entropy(&entropy).unwrap().words().map(String::from).collect()
        } else {
            let count = if self.below(2) == 0 { 12 + 3 * self.below(5) } else { self.below(28) };
            (0..count).map(|_| list[self.below(2048)].to_string()).collect()
        };
        if !words.is_empty() && self.below(5) == 0 {
            let at = self.below(words.len() as u64);
            words[at] = list[self.below(2048)].to_string();
        }
        if !words.is_empty() && self.below(6) == 0 {
            let at = self.below(words.len() as u64);
            words[at] = self.wrong(&words[at].clone());
        }
        let mut out = String::new();
        if self.below(6) == 0 {
            out.push_str(self.space());
        }
        let one = self.space();
        let same = self.below(3) != 0;
        for (i, word) in words.iter().enumerate() {
            if i > 0 {
                out.push_str(if same { one } else { self.space() });
            }
            out.push_str(word);
        }
        if self.below(6) == 0 {
            out.push_str(self.space());
        }
        out.into_bytes()
    }

    /// A passphrase with characters that NFKD changes: composed and decomposed letters, compatibility forms, Hangul
    /// syllables, which grow into several letters, and ligatures
    fn unicode_passphrase(&mut self) -> Vec<u8> {
        const PARTS: [&str; 20] = [
            "p\u{e4}ssw\u{f6}rd", "pa\u{308}sswo\u{308}rd", "\u{d55c}\u{ad6d}\u{c5b4}", "\u{1112}\u{1161}\u{11ab}",
            "\u{fb03}", "\u{fb01}x", "\u{2460}\u{2461}", "\u{212b}", "\u{c5}", "A\u{30a}", "\u{ff21}\u{ff22}\u{ff23}",
            "\u{3000}", "\u{a0}", "\u{2126}", "\u{1e9b}\u{323}", "\u{3060}", "\u{30bf}\u{3099}", "\u{ff8a}\u{ff9f}",
            "\u{1f600}", "\u{2075}\u{2082}",
        ];
        let mut out = String::new();
        for _ in 0..1 + self.below(5) {
            out.push_str(PARTS[self.below(PARTS.len() as u64)]);
            if self.below(3) == 0 {
                out.push((b'a' + self.below(26) as u8) as char);
            }
        }
        out.into_bytes()
    }

    /// A word of the list written so that NFKD gives it back, or so that it doesn't
    fn unicode_word(&mut self, word: &str) -> String {
        match self.below(5) {
            0 => word.chars().map(|c| char::from_u32(c as u32 - 0x61 + 0xff41).unwrap()).collect(),
            1 => word.replacen("fi", "\u{fb01}", 1).replacen("ff", "\u{fb00}", 1).replacen("fl", "\u{fb02}", 1),
            2 => format!("{word}\u{301}"),
            3 => word.replacen('e', "\u{e9}", 1),
            _ => word.chars().map(|c| if c == 'a' { '\u{ff41}' } else { c }).collect(),
        }
    }

    /// A text of words with characters that NFKD changes
    fn unicode_text(&mut self) -> Vec<u8> {
        let text = String::from_utf8(self.text()).unwrap_or_default();
        let mut out = String::new();
        for (i, word) in text.split(' ').enumerate() {
            if i > 0 {
                out.push_str(match self.below(6) {
                    0 => "\u{3000}",
                    1 => "\u{a0}",
                    2 => "\u{2003}",
                    _ => " ",
                });
            }
            if !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase()) && self.below(4) == 0 {
                out.push_str(&self.unicode_word(word));
            } else {
                out.push_str(word);
            }
        }
        out.into_bytes()
    }

    fn passphrase(&mut self) -> Vec<u8> {
        match self.below(5) {
            0 => Vec::new(),
            1 => b"TREZOR".to_vec(),
            2 => "pässwörd 秘密".as_bytes().to_vec(),
            3 => {
                let len = self.below(200);
                (0..len).map(|_| b' ' + self.below(95) as u8).collect()
            }
            _ => {
                let len = self.below(20);
                (0..len).map(|_| b'a' + self.below(26) as u8).collect()
            }
        }
    }
}

fn inputs(kind: u8, r: &mut Random) -> Vec<Vec<u8>> {
    let mut all = Vec::new();
    let count = if kind == b'e' || kind == b'h' { 500 } else { 4000 };
    for _ in 0..count {
        let input = match kind {
            b'a' => {
                let len = r.entropy_len();
                r.bytes(len)
            }
            b'e' | b'h' => {
                let len = r.entropy_len();
                let mut input = vec![len as u8];
                input.extend(r.bytes(len));
                if kind == b'h' && r.below(3) != 0 {
                    input.extend(r.unicode_passphrase());
                } else {
                    input.extend(r.passphrase());
                }
                if r.below(30) == 0 {
                    input.push(0xff);
                }
                input
            }
            b'j' => {
                let len = r.entropy_len();
                r.bytes(len)
            }
            b'f' | b'g' => {
                if r.below(2) == 0 { r.unicode_text() } else { r.text() }
            }
            b'i' => {
                let list = Language::English.word_list();
                let word = list[r.below(2048)];
                match r.below(4) {
                    0 => r.wrong(word).into_bytes(),
                    1 => word[..1 + r.below(word.len() as u64)].as_bytes().to_vec(),
                    2 => {
                        let len = r.below(10);
                        (0..len).map(|_| b'a' + r.below(26) as u8).collect()
                    }
                    _ => word.as_bytes().to_vec(),
                }
            }
            _ => r.text(),
        };
        all.push(input);
    }
    all
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    if let Some(parent) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = Random { state: 20261223 };
    let mut lines = 0;
    for &kind in cases::KINDS {
        for input in inputs(kind, &mut random) {
            write!(out, "{} x", kind as char).unwrap();
            for byte in &input {
                write!(out, "{byte:02x}").unwrap();
            }
            writeln!(out, " {}", cases::result(kind, &input)).unwrap();
            lines += 1;
        }
    }
    println!("{lines} cases");
}
