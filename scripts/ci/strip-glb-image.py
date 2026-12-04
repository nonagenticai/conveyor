#!/usr/bin/env python3
"""Remove a glTF binary's embedded base-colour image, in place.

LOOK-2 (#1407) dresses every character with a flat cloth colour at runtime, so the character
model's embedded JPEG stripe map was dead weight twice over: 157 KB inside the asset, and the
`jpeg` decoder it forced into the wasm build. This script rewrites the .glb without the image,
without the textures that referenced it, and without the material's base-colour texture slot.

It only handles the layout this repository actually has: one image, its bufferView last in the
BIN chunk, and nothing else referencing either. Anything else exits non-zero rather than
producing a subtly broken mesh — a model that fails to load is a silent hole in the game.
"""

from __future__ import annotations

import json
import struct
import sys

GLB_MAGIC = 0x46546C67
CHUNK_JSON = 0x4E4F534A
CHUNK_BIN = 0x004E4942
HEADER = 12


def read_glb(blob: bytes) -> tuple[dict, bytes]:
    magic, version, length = struct.unpack_from("<III", blob, 0)
    if magic != GLB_MAGIC or version != 2:
        raise SystemExit(f"not a glTF 2 binary: magic={magic:#x} version={version}")
    if length != len(blob):
        raise SystemExit(f"header length {length} != file length {len(blob)}")
    offset = HEADER
    chunks: list[tuple[int, int, int]] = []
    while offset < len(blob):
        size, kind = struct.unpack_from("<II", blob, offset)
        chunks.append((kind, offset + 8, size))
        offset += 8 + size
    if len(chunks) != 2 or chunks[0][0] != CHUNK_JSON or chunks[1][0] != CHUNK_BIN:
        raise SystemExit("expected exactly one JSON chunk and one BIN chunk")
    document = json.loads(blob[chunks[0][1] : chunks[0][1] + chunks[0][2]].decode("utf-8"))
    return document, blob[chunks[1][1] : chunks[1][1] + chunks[1][2]]


def write_glb(document: dict, binary: bytes) -> bytes:
    text = json.dumps(document, separators=(",", ":")).encode("utf-8")
    text += b" " * (-len(text) % 4)
    binary = binary + b"\x00" * (-len(binary) % 4)
    total = HEADER + 8 + len(text) + 8 + len(binary)
    out = struct.pack("<III", GLB_MAGIC, 2, total)
    out += struct.pack("<II", len(text), CHUNK_JSON) + text
    out += struct.pack("<II", len(binary), CHUNK_BIN) + binary
    return out


def strip(blob: bytes) -> bytes:
    document, binary = read_glb(blob)
    images = document.get("images")
    if not images:
        raise SystemExit("the file carries no image: already stripped")
    if len(images) != 1:
        raise SystemExit(f"expected one image, found {len(images)}")
    image = images[0]
    if "uri" in image:
        raise SystemExit("the image is an external uri, not an embedded bufferView")
    index = image["bufferView"]
    view = document["bufferViews"][index]
    start, length = view["byteOffset"], view["byteLength"]
    if index != len(document["bufferViews"]) - 1:
        raise SystemExit("the image's bufferView is not the last one; indices would shift")
    if start + length > len(binary):
        raise SystemExit("the image runs past the BIN chunk")
    if any(view["byteOffset"] >= start for view in document["bufferViews"][:index]):
        raise SystemExit("another bufferView sits at or after the image; it is not the tail")

    # Nothing may reference the image, its texture or its sampler once they are gone.
    for texture_index in range(len(document.get("textures", []))):
        if document["textures"][texture_index].get("source") == 0 and texture_index != 0:
            raise SystemExit("more than one texture references the image")
    for material in document.get("materials", []):
        pbr = material.get("pbrMetallicRoughness", {})
        if pbr.get("baseColorTexture", {}).get("index") == 0:
            pbr.pop("baseColorTexture")
        elif pbr.get("baseColorTexture") is not None:
            raise SystemExit("a material references a texture this script would leave dangling")
        for slot in ("metallicRoughnessTexture", "normalTexture", "occlusionTexture", "emissiveTexture"):
            if material.get(slot, {}).get("index") == 0:
                raise SystemExit(f"a material's {slot} references the image")

    del document["bufferViews"][index]
    document.pop("images", None)
    document.pop("textures", None)
    document.pop("samplers", None)
    binary = binary[:start]
    document["buffers"] = [{"byteLength": len(binary)}]
    return write_glb(document, binary)


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print(f"usage: {argv[0]} <model.glb>", file=sys.stderr)
        return 2
    path = argv[1]
    with open(path, "rb") as handle:
        before = handle.read()
    after = strip(before)
    with open(path, "wb") as handle:
        handle.write(after)
    print(f"{path}: {len(before)} -> {len(after)} bytes (removed {len(before) - len(after)})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
