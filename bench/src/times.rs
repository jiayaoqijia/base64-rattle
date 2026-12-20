// Copyright 2026 The base64-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times encoding and decoding, each into a new `Vec`. bench/rust compiles this file too, with the Rust crate `base64`.

use std::hint::black_box;
use std::time::Instant;

// The best of 7 runs. The speed counts the bytes, and not the symbols.
fn one(what: &str, run: fn(&[u8]) -> Vec<u8>, input: &[u8], len: usize, rounds: usize) {
    let mut best = u64::MAX;
    for _ in 0..7 {
        let mut total: usize = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            let output = run(black_box(input));
            total = total.wrapping_add(black_box(output.as_slice()).len());
        }
        let nanos = start.elapsed().as_nanos() as u64;
        black_box(total);
        if nanos < best {
            best = nanos;
        }
    }
    let tenths = best * 10 / rounds as u64;
    let speed = (len * rounds) as u64 * 1000 / best;
    println!("{:<8} {:>8} bytes {:>10}.{} ns {:>6} MB/s", what, len, tenths / 10, tenths % 10, speed);
}

fn both(encode: fn(&[u8]) -> Vec<u8>, decode: fn(&[u8]) -> Vec<u8>, len: usize, rounds: usize) {
    let mut data: Vec<u8> = Vec::new();
    let mut state: u64 = 20261220;
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push((state >> 56) as u8);
    }
    let text = encode(&data);
    one("encode", encode, &data, len, rounds);
    one("decode", decode, &text, len, rounds);
}

pub fn all(encode: fn(&[u8]) -> Vec<u8>, decode: fn(&[u8]) -> Vec<u8>) {
    both(encode, decode, 16, 2000000);
    both(encode, decode, 64, 1000000);
    both(encode, decode, 1024, 100000);
    both(encode, decode, 16384, 5000);
    both(encode, decode, 1048576, 60);
}
