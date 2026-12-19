// Copyright 2026 The base64-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Runs the decoder and the encoder over the files named on the command line, which make_vectors.py
// wrote. Its first lines say how to read them.

use base64::Config;
use base64::decode;
use base64::encode;

fn hex_digit(c: u8) -> u8 {
    if c >= b'a' { c - b'a' + 10 } else { c - b'0' }
}

// The part of `line` before the next space, and where the part after it starts.
fn word(data: &[u8], from: usize, end: usize) -> usize {
    let mut i = from;
    while i < end && data[i] != b' ' {
        i += 1;
    }
    i
}

fn run(data: &[u8], from: usize, end: usize) -> bool {
    let config = Config { is_url_safe: data[from] == b'U', is_padded: data[from + 2] == b'P' };
    let text_from = from + 4;
    let text_end = word(data, text_from, end);
    let mut text = &data[text_from..text_end];
    if text == b"-" && data[text_end + 1] != b'!' {
        text = b"";
    }
    let shown = &data[text_end + 1..end];
    let mut want: Vec<u8> = Vec::new();
    if shown != b"!" && shown != b"-" {
        let mut i = 0;
        while i + 1 < shown.len() {
            want.push(hex_digit(shown[i]) * 16 + hex_digit(shown[i + 1]));
            i += 2;
        }
    }
    match decode(text, config) {
        Ok(bytes) => shown != b"!" && bytes[..] == want[..] && encode(&want, config)[..] == *text,
        Err(_) => shown == b"!",
    }
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let mut first = true;
    for path in std::env::args() {
        if first {
            first = false;
            continue;
        }
        let data = match std::fs::read(&path) {
            Ok(v) => v,
            Err(_) => {
                println!("cannot read {}", path);
                std::process::exit(2);
            }
        };
        let mut from = 0;
        let mut line = 1;
        while from < data.len() {
            let mut end = from;
            while end < data.len() && data[end] != b'\n' {
                end += 1;
            }
            if run(&data, from, end) {
                passed += 1;
            } else {
                failed += 1;
                println!("FAIL {}:{}", path, line);
            }
            from = end + 1;
            line += 1;
        }
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed > 0 || passed == 0 {
        std::process::exit(1);
    }
}
