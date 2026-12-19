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
| How long a call takes, how much memory it uses, and what its timing gives away | **No claim** |

## Features

- **Proved against the standard**: [42 lines](base64/specs/Lib.antt) define base64, with the section numbers of
  [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648), and the code does exactly that.
- **A strict decoder**: it refuses a stray symbol, missing or extra padding, and a last symbol with bits left over.
- **A complete one too**: it refuses a text only if no bytes encode to it.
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

**Don't use this for secrets where timing matters.** The code branches on the bytes that it encodes and decodes, so its
timing may tell something about them.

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
| [`base64/src`](base64/src) | The code, with its contracts |
| [`base64/specs`](base64/specs) | RFC 4648, in AnTT |
| [`base64/proofs`](base64/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/make_vectors.py`](tests/make_vectors.py) | Writes test cases with Python's `base64` |
| [`tests/vector_test`](tests/vector_test) | The proved program that checks them |

## Tests

The proved program passes 5,910 cases that Python's own `base64` wrote. About half of them are texts that `decode` has
to refuse. The [quickstart](#quickstart) has the commands.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use it there.

### Is it fast?

It hasn't been measured. The code handles three bytes at a time without vectors, so expect SIMD libraries to be much
faster.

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

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
