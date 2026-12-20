#!/usr/bin/env python3
# Copyright 2026 The base64-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
"""Writes tests/vectors/random.txt with Python's own base64, as a second opinion on the Rattle code.

Each line is an alphabet (S or U), P for padded or N, the text, and the bytes in hex, or `!` if the
text must be refused. An empty text or no bytes is written as `-`.
"""
import base64
import os
import random

random.seed(4648)
STANDARD = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
URL = STANDARD[:62] + b"-_"


def encode(data, url, padded):
    text = base64.urlsafe_b64encode(data) if url else base64.standard_b64encode(data)
    return text if padded else text.rstrip(b"=")


def decode(text, url, padded):
    """The bytes that encode to exactly this text, if any do."""
    body = text.rstrip(b"=")
    if any(c not in (URL if url else STANDARD) for c in body) or len(body) % 4 == 1:
        return None
    full = body + b"=" * (-len(body) % 4)
    data = base64.urlsafe_b64decode(full) if url else base64.standard_b64decode(full)
    return data if encode(data, url, padded) == text else None


def spoil(text):
    text = bytearray(text)
    kind = random.randrange(5)
    if kind == 0 and text:
        text[random.randrange(len(text))] = random.randrange(33, 127)
    elif kind == 1 and text:
        del text[random.randrange(len(text))]
    elif kind == 2:
        text.insert(random.randrange(len(text) + 1), random.choice(STANDARD + b"=-_"))
    elif kind == 3:
        text += b"=" * random.randrange(1, 4)
    elif text:
        text[-1] = random.choice(STANDARD + b"=")
    return bytes(text)


os.makedirs("tests/vectors", exist_ok=True)
with open("tests/vectors/random.txt", "w") as out:
    def line(text, url, padded):
        data = decode(text, url, padded)
        shown = "!" if data is None else (data.hex() or "-")
        out.write(f"{'SU'[url]} {'NP'[padded]} {text.decode() or '-'} {shown}\n")

    for size in list(range(70)) * 4 + [random.randrange(70, 2000) for _ in range(60)]:
        for url in (False, True):
            for padded in (False, True):
                text = encode(random.randbytes(size), url, padded)
                line(text, url, padded)
                line(spoil(text), url, padded)
                line(text, not url, padded)
                line(text, url, not padded)
    # Every text of one or two symbols that could be an end, and every last symbol.
    for first in range(33, 127):
        line(bytes([first]), False, False)
        line(b"A" + bytes([first]), False, False)
        line(b"A" + bytes([first]) + b"==", False, True)
        line(b"AA" + bytes([first]) + b"=", False, True)
        line(b"AAA" + bytes([first]), False, True)
