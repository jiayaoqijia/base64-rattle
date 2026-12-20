<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">base64-rattle</h1>

<p align="center">
  <strong>Base64, proved to be what RFC 4648 defines</strong>
  <br />
  Written in <a href="https://github.com/anthropics/rattle">Rattle</a>, with the standard and the URL-safe alphabet
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tests-5%2C910%20cases-blue" alt="tests: 5,910 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

Base64 writes bytes as 64 printable symbols. Some decoders accept more than the standard allows, so that two different
texts give the same bytes. This one accepts a text only if `encode` can write it, and that is proved.

```rust
use base64::STANDARD;

assert!(base64::encode(b"hello", STANDARD) == b"aGVsbG8=");

match base64::decode(b"aGVsbG8=", STANDARD) {
    Ok(bytes) => assert!(bytes == b"hello"),
    Err(_) => unreachable!(),
}
assert!(base64::decode(b"aGVsbG8", STANDARD).is_err());  // the padding is missing
```

| Claim | Basis |
|:--|:--|
| `encode` writes what RFC 4648 defines, and `decode` accepts exactly the texts that `encode` can write | **Proved**, for every input |
| The results are those of Python's `base64`, in 5,910 cases | **Tested** |
| It is 3.2 to 4.1 times as fast as the Rust crate on 1 KiB and more | **Measured**, on one machine |
| How much memory a call uses, and what its timing gives away | **No claim** |

**Related work.** Others have base64 in Rattle too:

- [greglum/kurokeep-rattle](https://github.com/greglum/kurokeep-rattle/tree/d0c0b38b31634c7415a20875220d88fc6dbc8d2f/crates/base64)
  has both alphabets with exact contracts for encoding and strict decoding: the standard one with padding, and the
  URL-safe one without.
- [pete-builds/rattle-workshop](https://github.com/pete-builds/rattle-workshop/tree/7fe0833797b8d9f3d199d0a8feda5ad44aa407fa/projects/base64-rattle)
  has exact contracts for the standard alphabet, with the round trip in them.
- [iluebbe/coilback](https://github.com/iluebbe/coilback/tree/49cc8f4d2ae870c7ee5205b36151911dd74ccbbb/coilback) has the
  same for the standard alphabet, beside hexadecimal text.
- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/base64)
  has an encoder with SIMD code. Its contracts are exact for single symbols and groups. For a whole text, they give the
  length of the result or a bound on it.

Compared with these, this one adds the choice of alphabet and padding apart from each other, and SIMD code for both
directions under exact contracts.

## Features

- **Proved against the standard**: [42 lines](base64/specs/Lib.antt) define base64, with the section numbers of
  [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648), and the code does exactly that.
- **A strict decoder**: it refuses a stray symbol, missing or extra padding, and a last symbol with bits left over.
- **A complete one too**: it refuses a text only if no bytes encode to it.
- **32 symbols at a time** with AVX2, in safe code under the same contracts.
- **No `unsafe`**. Nothing panics, and every call ends.
- **Four kinds**: the standard and the URL-safe alphabet, each with and without padding.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/base64-rattle.git
cd base64-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with Python's own base64, and check them with the proved program
python3 tests/make_vectors.py
bazel run //tests/vector_test -- $PWD/tests/vectors/random.txt
```

The first build also checks the proofs of Rattle's standard library, and took 29 minutes on 8 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "base64_rattle")
local_path_override(module_name = "base64_rattle", path = "../base64-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@base64_rattle//base64",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails.

```mermaid
flowchart LR
    src["<b>base64/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>base64/specs</b><br/>RFC 4648 in AnTT"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>base64/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `encode` | It returns exactly the text that the RFC defines. |
| `decode` gives `Ok(bytes)` | Those bytes encode to exactly this text. |
| `decode` gives `Err` | No bytes at all encode to this text. |

It follows that decoding undoes encoding, and that no two texts give the same bytes. The RFC's own examples are
checked against the definition in [`base64/proofs/Vectors.antt`](base64/proofs/Vectors.antt). Nothing panics,
overflows or reads outside a slice, and every call ends.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the two in [`base64/src/lib.rt`](base64/src/lib.rt) and the 42 lines of [`base64/specs/Lib.antt`](base64/specs/Lib.antt), which you can compare with the RFC.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

**Don't use this for secrets where timing matters.** The last bytes of each input go through tables in memory, at places
that depend on the data, so the time of a call may tell something about them. The decoder also stops at the first group
that it refuses.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 245 | 69 | 1,615 |

That is about seven lines of proof for each line of code. Most came with the vectors: the first version took one group
at a time, and its contracts are still the same, word for word. The ones for `encode` and `decode` and the 42 lines of
the specification are all that a reader needs.

## Design

Three bytes are 24 bits, which make four symbols of 6 bits each. For the bytes `hel`:

```mermaid
flowchart LR
    h["h<br/>01101000"] --> bits["011010 000110<br/>010101 101100"]
    e["e<br/>01100101"] --> bits
    l["l<br/>01101100"] --> bits
    bits --> a["26 = <b>a</b>"]
    bits --> b["6 = <b>G</b>"]
    bits --> c["21 = <b>V</b>"]
    bits --> d["44 = <b>s</b>"]
    classDef symbol fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class a,b,c,d symbol
```

One or two bytes at the end make two or three symbols, and their last bits are zero. `decode` refuses a text in which
they aren't, since `encode` never writes one.

Most of an input goes through vectors of 32 bytes, in [`base64/src/wide.rt`](base64/src/wide.rt):

- **Encoding** takes 24 bytes at a time. A shuffle and four shifts cut them into 32 values, and a second shuffle looks
  up what to add to each value for its symbol. That is one number for A to Z, one for a to z, one for the digits, and
  one for each of the last two symbols. This needs 32 bytes, since it reads 8 more than it uses.
- **Decoding** takes 32 symbols at a time. It guesses the value of each, mostly from its upper four bits, encodes the
  values again, and compares the result with the text. If they are the same, the guess was right. If not, the group
  has padding or a byte that isn't a symbol, and the code below deals with it.

The rest, at most 31 bytes or 32 symbols of a valid text, goes one group at a time through the tables in
[`base64/src/table.rt`](base64/src/table.rt), which have 64 symbols and 256 values for each alphabet. The proof checker
computes the RFC's definition for each of the 64 values and compares every table with it, also those for the shuffles.

## API

```rust
pub fn encode(bytes: &[u8], config: Config) -> Vec<u8>
pub fn decode(text: &[u8], config: Config) -> Result<Vec<u8>, DecodeError>
```

| `Config` | Alphabet | Padding |
|:--|:--|:--|
| `STANDARD` | `+` and `/` (section 4) | `=` |
| `STANDARD_NO_PAD` | `+` and `/` | None |
| `URL_SAFE` | `-` and `_` (section 5) | `=` |
| `URL_SAFE_NO_PAD` | `-` and `_` | None |

### What is missing

- `DecodeError` doesn't say where the text is wrong.
- There are no streams, no custom alphabets, and no functions that write into your buffer.
- Line breaks are refused, as RFC 4648 asks. MIME's base64 has them.

## Use it with an AI model

[`skills/base64-rattle`](skills/base64-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what both functions promise,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/base64-rattle
/plugin install base64-rattle@base64-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/base64-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Build the Authorization header from the user and the password, and prove that it has the right form.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`base64/src`](base64/src) | The code and its contracts: whole texts, vectors, and tables |
| [`base64/specs`](base64/specs) | RFC 4648, in AnTT |
| [`base64/proofs`](base64/proofs) | The proofs |
| [`bench`](bench) | The [benchmark](#benchmarks), for this crate and for the Rust crate |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/make_vectors.py`](tests/make_vectors.py) | Writes test cases with Python's `base64` |
| [`tests/vector_test`](tests/vector_test) | The proved program that checks them |

## Tests

The proved program passes 5,910 cases that Python's own `base64` wrote. About half of them are texts that `decode` has
to refuse. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>23 planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time.

In each of the eight tables, one wrong entry or two:

- the last two symbols are swapped in the standard table of symbols
- the URL-safe one has `+` for `-`
- the standard table of values lets `-` through
- the URL-safe one has a wrong value for `-`
- the vector code adds one too much to each value from 26 to 51, for a to z
- it adds one too much for `-`, but only in the upper 16 lanes
- it guesses a wrong value for `+`
- it guesses wrong values for p to z, but only in the upper 16 lanes

In the rest of the vector code:

- two bytes are swapped in the shuffle before the bytes are cut
- the third value of each four is shifted too little
- `z` is taken for a digit
- 32 symbols are accepted if one of them is right
- `/` has no guess of its own
- the second value of each four loses two bits
- two bytes are swapped in the shuffle after the values are joined
- the encoder leaves out 8 bytes after each 24
- the decoder takes 25 bytes from each vector

In the code for one group:

- a bit of a byte is lost
- there is one `=` where two belong
- a stray third symbol is let through
- bits that are left over in the last symbol are let through
- missing padding is let through
- a text is refused if nothing is left of it after the vectors, so the empty text too

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against the contracts too, and breaks one. The wrong guesses break only those of inner functions, since
`decode` checks each guess and would still be right, but slower.

</details>

## Benchmarks

One call of `encode` or `decode` with `STANDARD`, and the lower the better. The length is that of the bytes. `Rust` is
`base64` 0.22.1, compiled by rustc 1.97 with LTO. A Rattle program always needs a processor with AVX2, and Rust's
default is any x86-64, so there is a column for each. The Rust crate has no vector code of its own, and AVX2 doesn't
make it faster.

| Length | This crate | Rust 1.97 | Rust 1.97, with AVX2 |
|:--|--:|--:|--:|
| Encode 16 bytes | **50 ns** | 68 ns | 70 ns |
| Encode 64 bytes | **61 ns** | 105 ns | 110 ns |
| Encode 1 KiB | **251 ns** | 806 ns | 836 ns |
| Encode 16 KiB | **3.28 µs** | 12.2 µs | 12.5 µs |
| Encode 1 MiB | **206 µs** | 815 µs | 815 µs |
| Decode 16 bytes | **53 ns** | 71 ns | 73 ns |
| Decode 64 bytes | **70 ns** | 127 ns | 128 ns |
| Decode 1 KiB | **348 ns** | 1.23 µs | 1.23 µs |
| Decode 16 KiB | **4.69 µs** | 18.7 µs | 18.7 µs |
| Decode 1 MiB | **299 µs** | 1.22 ms | 1.22 ms |

These are the best of four rounds of seven runs, on random bytes and on a shared cloud machine (Intel Xeon at 2.2 GHz),
so small differences mean little. Each call makes a new `Vec`, and that time is included. For 1 MiB it's 5.1 GB/s for
encoding and 3.5 for decoding, where the Rust crate has 1.3 and 0.86.

Where the vectors can't help, a byte takes longer: when encoding less than 32 bytes or decoding less than 24, and in the
last symbols of a text with padding. Decoding 23 bytes takes 72 ns, and 24 bytes only 29. The Rust crate wasn't faster
at any of the 20 lengths that were tried, from 0 bytes to 1 MiB. Libraries with vector code, such as the Rust crate
`base64-simd`, weren't measured, and neither was the time to refuse a text.

`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source. For AVX2 in Rust, set
`RUSTFLAGS="-C target-feature=+avx2"`.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use it there.

### Is it fast?

It encodes 1 MiB at 5.1 GB/s and decodes it at 3.5, which is about four times as fast as the Rust crate `base64`. For 16
bytes it needs about three quarters of that crate's time. Libraries with vector code of their own weren't measured. The
[benchmarks](#benchmarks) have the details.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //base64:base64.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/base64-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

base64-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The code is written from [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648), and not from another library.
[THIRD_PARTY.md](THIRD_PARTY.md) names the sources.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
