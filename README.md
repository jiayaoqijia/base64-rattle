# base64-rattle

Base64 in [Rattle](https://github.com/anthropics/rattle), with the standard and its padding, the
URL-safe alphabet, and both without padding. It follows [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648).

**Status: proved.** `bazel build` checks the proofs of every contract below, and it passes with Rattle
`3237c1496` on x86-64 Linux. There are no axioms and no unproved functions in this repository. The
proof rests on Rattle itself and on the specification, which is short enough to compare with the RFC.

## What the contracts say

[`base64/specs/Lib.antt`](base64/specs/Lib.antt) defines base64 in about 30 lines. Against it,
[`base64/src/lib.rt`](base64/src/lib.rt) promises:

- `encode` returns exactly what the RFC defines.
- `decode` returns `Ok(bytes)` only if those bytes encode to exactly this text.
- `decode` returns `Err` only if no bytes at all encode to this text.

So a stray symbol, missing or extra padding, and a last symbol with bits left over are all refused.
Rattle also asks for a proof that nothing panics, overflows or reads outside a slice, and that every
call ends.

## Build and test

Rattle's compiler runs on x86-64 Linux. Set the path of your Rattle checkout in `MODULE.bazel`, then:

```sh
bazel build //base64
python3 tests/make_vectors.py
bazel run //tests/vector_test -- $PWD/tests/vectors/random.txt
```

`make_vectors.py` writes 5,910 cases with Python's own `base64`, about half of them texts that
`decode` has to refuse.

## Licence

MIT or Apache-2.0, as you prefer.
