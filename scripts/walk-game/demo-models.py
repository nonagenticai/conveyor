#!/usr/bin/env python3
"""Repack the CC0 character and monitor GLBs for the game's web asset path.

Usage: python3 demo-models.py INPUT_DIRECTORY OUTPUT_DIRECTORY
Then simplify both humanoids with gltf-transform as documented in the asset record.
Input files and source links are recorded in web/assets/models/demo.LICENSE.md.
"""

import io
import json
import struct
import sys
from pathlib import Path

from PIL import Image


def image_bytes(data, name):
    with Image.open(io.BytesIO(data)) as image:
        image.thumbnail((512, 512), Image.Resampling.LANCZOS)
        alpha = image.convert("RGBA").getchannel("A")
        output = io.BytesIO()
        if alpha.getextrema() != (255, 255):
            image.convert("RGBA").save(output, format="PNG", optimize=True)
            mime = "image/png"
        else:
            normal = "normal" in name.lower()
            image.convert("RGB").save(
                output, format="JPEG", quality=86 if normal else 82,
                subsampling=0 if normal else 2, optimize=True,
            )
            mime = "image/jpeg"
        return output.getvalue(), mime


def pack(source, destination):
    original = source.read_bytes()
    magic, version, length, json_length, json_kind = struct.unpack_from("<4sIIII", original)
    if (magic, version, length, json_kind) != (b"glTF", 2, len(original), 0x4E4F534A):
        raise ValueError(f"{source} is not a binary glTF 2.0 asset")
    document = json.loads(original[20:20 + json_length])
    binary = memoryview(original)[28 + json_length:]
    if source.stem == "sam":
        document["animations"] = document["animations"][:4]
    images = {image["bufferView"]: image for image in document.get("images", [])}
    for node in document["nodes"]:
        if node.get("name") == "Phone":
            node.pop("mesh", None)
            node.pop("skin", None)
    if source.stem == "monitor":
        monitor_screen = document["materials"][2]
        monitor_screen["emissiveFactor"] = [0.09, 0.30, 0.35]
        monitor_screen["pbrMetallicRoughness"]["baseColorFactor"] = [0.07, 0.19, 0.22, 1.0]
    packed = bytearray()
    for index, view in enumerate(document["bufferViews"]):
        offset = view.get("byteOffset", 0)
        data = binary[offset:offset + view["byteLength"]]
        if image := images.get(index):
            data, image["mimeType"] = image_bytes(data, image.get("name", ""))
        view["byteOffset"] = len(packed)
        view["byteLength"] = len(data)
        packed.extend(data)
        packed.extend(b"\0" * (-len(packed) % 4))
    document["buffers"][0]["byteLength"] = len(packed)
    metadata = json.dumps(document, separators=(",", ":")).encode()
    metadata += b" " * (-len(metadata) % 4)
    with destination.open("wb") as file:
        file.write(struct.pack("<4sIIII", b"glTF", 2, 28 + len(metadata) + len(packed), len(metadata), 0x4E4F534A))
        file.write(metadata)
        file.write(struct.pack("<II", len(packed), 0x004E4942))
        file.write(packed)


if __name__ == "__main__":
    inputs, outputs = map(Path, sys.argv[1:])
    for name in ("sam", "maya", "monitor"):
        pack(inputs / f"{name}.glb", outputs / f"demo-{name}.glb")
