# Third-party sources

All of this repository is under the [GNU General Public License, version 3](LICENSE). It has no code from elsewhere, and
this page names what it builds on.

## The definition

`base64/specs/Lib.antt` follows sections 3 to 5 of [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648), by S. Josefsson.
It copies no text from there. The RFC's test vectors, from its section 10, are in `base64/proofs/Vectors.antt`.

## The vector code

Encoding with shuffles and shifts, 24 bytes at a time, is an approach that Wojciech Muła and Daniel Lemire describe in
[Faster Base64 Encoding and Decoding Using AVX2 Instructions](https://arxiv.org/abs/1704.00605). The code here is
written anew for Rattle's portable vectors, and decodes in another way: it guesses the values and encodes them again.

## Base64 elsewhere in Rattle

The [README](README.md) names four other projects that have it. Nothing here comes from them.

## The tests and benchmarks

`tests/make_vectors.py` uses the module `base64` of Python. `bench/rust` depends on the Rust crate `base64`, and `cargo`
downloads it. No copy of either is in this repository.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
