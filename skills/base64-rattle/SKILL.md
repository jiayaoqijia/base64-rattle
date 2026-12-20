---
name: base64-rattle
description: "Use base64-rattle, a base64 encoder and strict decoder for Rattle that is proved to be what RFC 4648 defines. Use when Rattle code (.rt files) encodes or decodes base64 or base64url, as in HTTP Basic authentication, JWTs, PEM, data URLs or signed tokens, when a decoder has to refuse every non-canonical text, or when a proof has to say what base64 is."
license: GPL-3.0-only
---

# base64-rattle

Base64 that is proved to write what RFC 4648 defines, and to accept nothing else.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `base64-rattle`. If there is none, clone `https://github.com/jiayaoqijia/base64-rattle.git` beside the
   project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "base64_rattle")
   local_path_override(module_name = "base64_rattle", path = "../base64-rattle")
   ```

3. Add `"@base64_rattle//base64"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use base64::{STANDARD, URL_SAFE_NO_PAD};

let text: Vec<u8> = base64::encode(b"hello", STANDARD);      // b"aGVsbG8="
match base64::decode(b"aGVsbG8=", STANDARD) {
    Ok(bytes) => { }
    Err(_) => { }                                            // it doesn't say where
}
```

| `Config` | Alphabet | Padding | Use for |
|:--|:--|:--|:--|
| `STANDARD` | `+` `/` | `=` | Basic authentication, data URLs, PEM |
| `STANDARD_NO_PAD` | `+` `/` | None | |
| `URL_SAFE` | `-` `_` | `=` | File names, URLs |
| `URL_SAFE_NO_PAD` | `-` `_` | None | JWTs |

The decoder takes only what `encode` writes. It refuses line breaks, spaces, missing or extra padding, and a last symbol
with bits left over. For PEM or MIME, take the line breaks out first. The text is `Vec<u8>`, not `String`. Both functions
work on 32 symbols at a time with AVX2, and look the rest up in tables. That isn't constant-time, so **don't use them for
secrets where timing matters**.

## Prove with it

`Rattle.base64.specs` has `encode is_url_safe is_padded bytes`, the standard as a function on lists, and `AreBytes`.

| Call | Facts |
|:--|:--|
| `encode(bytes, config)` | `result ≡ specs.encode config.is_url_safe config.is_padded bytes.now` |
| `decode(text, config)` is `Ok bytes` | `known.decode.ensures.decodes bytes is : AreBytes bytes × (encode u p bytes ≡ text.now)` |
| `decode(text, config)` is `Err e` | `known.decode.ensures.refuses e is bytes are_bytes` says that `encode u p bytes` isn't the text |

`STANDARD` is `encode false true`. This needs no proof by hand, since the numbers are the bytes of `Basic `:

```rattle
ghost { from Rattle.base64.specs use encode as encoded };

pub fn basic(user_and_password: &[u8]) -> Vec<u8>
    ensures { result ≡ [ 66, 97, 115, 105, 99, 32 ] ++ encoded false true user_and_password.now }
{
    let mut header = Vec::new();
    header.extend_from_slice(b"Basic ");
    header.extend_from_slice(&base64::encode(user_and_password, STANDARD));
    header
}
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
