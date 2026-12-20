// Copyright 2026 The base64-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

use base64::STANDARD;

fn encode(bytes: &[u8]) -> Vec<u8> {
    base64::encode(bytes, STANDARD)
}

fn decode(text: &[u8]) -> Vec<u8> {
    match base64::decode(text, STANDARD) {
        Ok(bytes) => bytes,
        Err(_) => Vec::new(),
    }
}

fn main() {
    times::all(encode, decode);
}
