// Copyright 2026 The base64-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

use base64::{engine::general_purpose::STANDARD, Engine};

fn encode(bytes: &[u8]) -> Vec<u8> {
    STANDARD.encode(bytes).into_bytes()
}

fn decode(text: &[u8]) -> Vec<u8> {
    STANDARD.decode(text).unwrap()
}

fn main() {
    times::all(encode, decode);
}
