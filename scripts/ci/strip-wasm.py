#!/usr/bin/env python3
"""Strip the `name` custom section from the game wasm.

The release build carries LLVM's name section — 48.55 MB of the 97.7 MB artifact measured on
2026-12-02 (bevy run 46924428178). It is debug metadata the browser never reads; removing it
changes no type, function, table, memory, global, export, element, code or data index, because
custom sections are outside the wasm index space. The F-UI0 byte gate is a transfer budget, so
this metadata is dead weight (14.52 MB gzip -> 10.72 MB gzip measured on that artifact).

Usage: strip-wasm.py <path.wasm>   (rewrites the file in place; idempotent)
"""

import sys


def uleb(data: bytes, i: int) -> tuple[int, int]:
    result = 0
    shift = 0
    while True:
        byte = data[i]
        i += 1
        result |= (byte & 0x7F) << shift
        if not byte & 0x80:
            return result, i
        shift += 7


def enc(value: int) -> bytes:
    out = bytearray()
    while True:
        byte = value & 0x7F
        value >>= 7
        if value:
            out.append(byte | 0x80)
        else:
            out.append(byte)
            return bytes(out)


def main(path: str) -> int:
    data = open(path, "rb").read()
    if data[:4] != b"\0asm":
        print(f"{path}: not a wasm module", file=sys.stderr)
        return 1
    out = bytearray(data[:8])
    i = 8
    removed = 0
    while i < len(data):
        section_id = data[i]
        i += 1
        size, i = uleb(data, i)
        start, end = i, i + size
        keep = True
        if section_id == 0:
            j = start
            name_len, j = uleb(data, j)
            if data[j : j + name_len] == b"name":
                keep = False
        if keep:
            out.append(section_id)
            out.extend(enc(size))
            out.extend(data[start:end])
        else:
            removed += size
        i = end
    if removed == 0:
        print(f"{path}: no name section, unchanged ({len(data)} bytes)")
        return 0
    if len(out) >= len(data):
        print(f"{path}: strip did not shrink the file", file=sys.stderr)
        return 1
    open(path, "wb").write(out)
    print(f"{path}: removed {removed} name-section bytes, {len(data)} -> {len(out)} bytes")
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        sys.exit(2)
    sys.exit(main(sys.argv[1]))
