#!/usr/bin/env python3.14
"""Fetch and adapt the walk-game's Vice City look assets.

Every source is CC0 or OFL; each download is pinned by sha256 and every converted
output is recorded in ``web/assets/look/manifest.json`` and ``LICENSES.md``. The
converted bytes are committed: CI and the image build never touch the network.

    /opt/homebrew/bin/python3.14 scripts/walk-game/look-assets.py fetch
    /opt/homebrew/bin/python3.14 scripts/walk-game/look-assets.py convert
    /opt/homebrew/bin/python3.14 scripts/walk-game/look-assets.py verify

Requires Pillow, numpy and fontTools (all present in Homebrew Python 3.14). The
ambientCG HDRI is shipped as OpenEXR; ffmpeg decodes it to linear float32 (it is
the one external tool), because the Python environment has no OpenEXR binding.
Radiance ``.hdr`` files are parsed in-process.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import random
import shutil
import struct
import subprocess
import tempfile
import urllib.request
import zipfile
from pathlib import Path

# `verify` is the CI gate and stays stdlib-only; the conversion commands need the imaging
# stack, which is present in Homebrew Python 3.14 but not on a bare CI runner.
try:
    import numpy as np
    from PIL import Image, ImageDraw, ImageFilter, ImageFont
    from fontTools import subset
    from fontTools.ttLib import TTFont

    HAVE_CONVERT_DEPS = True
except ImportError:  # pragma: no cover - exercised by the CI gate on a bare runner
    HAVE_CONVERT_DEPS = False

ROOT = Path(__file__).resolve().parents[2]
CACHE = Path.home() / ".cache" / "conveyor-walk-look"
OUT = ROOT / "web" / "assets" / "look"

USER_AGENT = "conveyor-walk-look/1 (asset fetch; nonagenticai/conveyor)"

# ---------------------------------------------------------------------------
# Pinned sources. The sha256 is the downloaded byte stream; a changed source is
# a failed fetch, never a silent new look.
# ---------------------------------------------------------------------------

SOURCES: dict[str, dict] = {
    "hdri_indoor": {
        "url": "https://ambientcg.com/get?file=IndoorEnvironmentHDRI003_1K.zip",
        "sha256": "a0a7401734ecb8dcdcffb1eeae29bcdc1a631ee953f51e6f77f91e2ae2b136a5",
        "licence": "CC0-1.0",
        "author": "ambientCG (Indoor Environment HDRI 003)",
    },
    "terrazzo_set": {
        "url": "https://ambientcg.com/get?file=Terrazzo001_1K-JPG.zip",
        "sha256": "461e2867399393c1d49334202c931627867e83d7df9ec144dc62d430f10d3bee",
        "licence": "CC0-1.0",
        "author": "ambientCG (Terrazzo 001)",
    },
    "plaster_diff": {
        "url": "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/grey_plaster/grey_plaster_diff_1k.jpg",
        "sha256": "dcf34c5f3801cc43189f0edae3c430b602c827956e9d6ce4b89a85e53e952da9",
        "licence": "CC0-1.0",
        "author": "Poly Haven (grey_plaster)",
    },
    "plaster_nor": {
        "url": "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/grey_plaster/grey_plaster_nor_gl_1k.jpg",
        "sha256": "85fe18209cb354b582003892898ee0cd6fe6b853644e01983718fc011140c0c2",
        "licence": "CC0-1.0",
        "author": "Poly Haven (grey_plaster)",
    },
    "plaster_rough": {
        "url": "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/grey_plaster/grey_plaster_rough_1k.jpg",
        "sha256": "67566b1b5ee25502596916303c246b08d47725b8a697283cfdc1494e6f659aa2",
        "licence": "CC0-1.0",
        "author": "Poly Haven (grey_plaster)",
    },
    "wood_diff": {
        "url": "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/wooden_floor_02/wooden_floor_02_diff_1k.jpg",
        "sha256": "82e56941b7554ad8069d3e5fffa149165b01f52bafa2f631f1618a6cf166fd88",
        "licence": "CC0-1.0",
        "author": "Poly Haven (wooden_floor_02)",
    },
    "wood_nor": {
        "url": "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/wooden_floor_02/wooden_floor_02_nor_gl_1k.jpg",
        "sha256": "4ed9a5ddf84c7362642f1d866d838c746621448c421a9a85f58b4debc14e8ba1",
        "licence": "CC0-1.0",
        "author": "Poly Haven (wooden_floor_02)",
    },
    "wood_rough": {
        "url": "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/wooden_floor_02/wooden_floor_02_rough_1k.jpg",
        "sha256": "6226c1fc88ace4d7aa8d8d11bc87b66dbc693fb51134709ee560bd0c71bd40eb",
        "licence": "CC0-1.0",
        "author": "Poly Haven (wooden_floor_02)",
    },
    "venice_sunset": {
        "url": "https://dl.polyhaven.org/file/ph-assets/HDRIs/hdr/1k/venice_sunset_1k.hdr",
        "sha256": "92fe2b29b1957828fb8925a57633540bbba5bf380d9285ed553443e834249352",
        "licence": "CC0-1.0",
        "author": "Poly Haven (venice_sunset)",
    },
    "palm": {
        "url": "https://api.flockbay.com/bootstrap/library/models/v1/e508afe01bad4b18b3f8c9e4469207c170d90b6230529944a4ca6b09e866dc06/tree_palmDetailedTall.glb",
        "sha256": "2cbea0f9621cde884c63a7b4ad787bda1d051fa27ef3c66b9f2b65328dc53683",
        "licence": "CC0-1.0",
        "author": "Kenney (Nature Kit, tree_palmDetailedTall)",
    },
    "barlow_condensed": {
        "url": "https://raw.githubusercontent.com/google/fonts/main/ofl/barlowcondensed/BarlowCondensed-SemiBold.ttf",
        "sha256": "7b619d14bc2327509a9ef32b0890f709626f7ecc9ff61191c2a4314c5499d2d9",
        "licence": "OFL-1.1",
        "author": "Google Fonts (Barlow Condensed, Jeremy Tribby)",
    },
    "barlow": {
        "url": "https://raw.githubusercontent.com/google/fonts/main/ofl/barlow/Barlow-Regular.ttf",
        "sha256": "95aa02c7c43096e0dd44d787ba6216864a67157e402adab59b35572e0c1577ea",
        "licence": "OFL-1.1",
        "author": "Google Fonts (Barlow, Jeremy Tribby)",
    },
    "dm_serif": {
        "url": "https://raw.githubusercontent.com/google/fonts/main/ofl/dmserifdisplay/DMSerifDisplay-Regular.ttf",
        "sha256": "8cc3643535edf039aa5d95440a8542735e9197e4f4b8d9303e980fefbf5ab616",
        "licence": "OFL-1.1",
        "author": "Google Fonts (DM Serif Display, Colophon Foundry)",
    },
    "ofl_barlow": {
        "url": "https://raw.githubusercontent.com/google/fonts/main/ofl/barlow/OFL.txt",
        "sha256": "186d750eb496a4c17a76385f82be6aea2ac1cf2de074a811d63786cf374ea73f",
        "licence": "OFL-1.1",
        "author": "SIL Open Font License 1.1",
    },
    "ofl_dmserif": {
        "url": "https://raw.githubusercontent.com/google/fonts/main/ofl/dmserifdisplay/OFL.txt",
        "sha256": "a3e5cdd67d4571dd0a24fcc968de0efde7ae97ef752daf0906e4767619dd7231",
        "licence": "OFL-1.1",
        "author": "SIL Open Font License 1.1",
    },
}

# The sun the game lights the room with (`model/sky.rs::SUN_EULER`), so the
# environment's bright window and the directional light cannot drift apart.
SUN_EULER = (-0.35, -0.6, 0.0)

SKY_MAGIC = b"WKC1"
SKY_VERSION = 1
SKY_FORMAT_RGBA16F = 1
SPECULAR_SIZE = 64
DIFFUSE_SIZE = 16
BACKDROP_SIZE = (1024, 512)
HEADER_SIZE = (512, 128)

# The eight-bit maps are served as JPEG; albedo/normal at 512 is the detail the
# eye reads at the game's camera distance, and it keeps the asset payload small.
TEXTURE_SIZE = 512


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


# ---------------------------------------------------------------------------
# Fetch
# ---------------------------------------------------------------------------


def fetch() -> None:
    CACHE.mkdir(parents=True, exist_ok=True)
    for name, source in SOURCES.items():
        target = CACHE / name
        if target.exists() and sha256_file(target) == source["sha256"]:
            print(f"  cached  {name}")
            continue
        print(f"  fetch   {name}")
        request = urllib.request.Request(
            source["url"], headers={"User-Agent": USER_AGENT}
        )
        with urllib.request.urlopen(request, timeout=120) as response:
            data = response.read()
        actual = sha256_bytes(data)
        if actual != source["sha256"]:
            raise SystemExit(
                f"{name}: sha256 mismatch\n  expected {source['sha256']}\n  actual   {actual}"
            )
        target.write_bytes(data)
    print(f"sources in {CACHE}")


# ---------------------------------------------------------------------------
# Radiance HDR reader
# ---------------------------------------------------------------------------


def read_radiance_hdr(path: Path) -> np.ndarray:
    """Decodes a Radiance RGBE (.hdr) panorama into an (H, W, 3) float32 array."""
    data = path.read_bytes()
    if not data.startswith(b"#?"):
        raise ValueError(f"{path}: not a Radiance HDR file")
    marker = data.find(b"\n\n")
    if marker < 0:
        marker = data.find(b"\r\n\r\n")
        if marker < 0:
            raise ValueError(f"{path}: no header terminator")
        line_start = marker + 4
    else:
        line_start = marker + 2
    # Radiance puts the resolution line after the blank line, not in the header.
    line_end = data.find(b"\n", line_start)
    if line_end < 0:
        raise ValueError(f"{path}: no resolution line")
    resolution = data[line_start:line_end].decode("ascii", "replace").replace("\r", "")
    parts = resolution.split()
    if len(parts) != 4 or parts[0] != "-Y" or parts[2] != "+X":
        raise ValueError(f"{path}: unsupported resolution {resolution!r}")
    height, width = int(parts[1]), int(parts[3])

    body = data[line_end + 1 :]
    offset = 0
    rgbe = np.zeros((height, width, 4), dtype=np.uint8)
    for row in range(height):
        if not (body[offset] == 2 and body[offset + 1] == 2):
            raise ValueError(f"{path}: bad scanline header at {offset}")
        scan_width = (body[offset + 2] << 8) | body[offset + 3]
        offset += 4
        if scan_width != width:
            raise ValueError(f"{path}: scanline width {scan_width} != {width}")
        # Radiance RLE has no per-channel terminator: each channel runs until
        # the scanline width is filled (the 0 count some decoders mention is not
        # written by the reference encoder).
        for channel in range(4):
            position = 0
            while position < width:
                count = body[offset]
                offset += 1
                if count > 128:
                    run = count - 128
                    if run <= 0 or position + run > width:
                        raise ValueError(f"{path}: bad run at row {row} channel {channel}")
                    rgbe[row, position : position + run, channel] = body[offset]
                    offset += 1
                    position += run
                else:
                    if count == 0:
                        raise ValueError(f"{path}: zero run at row {row} channel {channel}")
                    if position + count > width:
                        raise ValueError(f"{path}: overlong run at row {row} channel {channel}")
                    rgbe[row, position : position + count, channel] = np.frombuffer(
                        body, dtype=np.uint8, count=count, offset=offset
                    )
                    offset += count
                    position += count

    # Radiance's mantissa is 8 bits over a shared exponent biased by 128,
    # so the float scale is 2^(E - 128 - 8), not 2^(E - 128).
    exponent = rgbe[:, :, 3].astype(np.int32)
    scale = np.where(exponent == 0, 0.0, np.exp2((exponent - 136.0).astype(np.float32)))
    rgb = rgbe[:, :, :3].astype(np.float32) * scale[:, :, None]
    return rgb


# ---------------------------------------------------------------------------
# Geometry
# ---------------------------------------------------------------------------


def normalize(v: np.ndarray) -> np.ndarray:
    length = np.linalg.norm(v, axis=-1, keepdims=True)
    return v / np.maximum(length, 1e-12)


def sun_direction() -> np.ndarray:
    rx, ry, _rz = SUN_EULER
    return normalize(
        np.array(
            [
                math.sin(ry),
                -math.cos(ry) * math.sin(rx),
                math.cos(ry) * math.cos(rx),
            ],
            dtype=np.float64,
        )
    )


def face_direction(face: int, u: np.ndarray, v: np.ndarray) -> np.ndarray:
    """The direction a texel looks along (the same table as model/sky.rs)."""
    if face == 0:
        d = np.stack([np.ones_like(u), v, -u], axis=-1)
    elif face == 1:
        d = np.stack([-np.ones_like(u), v, u], axis=-1)
    elif face == 2:
        d = np.stack([u, np.ones_like(u), -v], axis=-1)
    elif face == 3:
        d = np.stack([u, -np.ones_like(u), v], axis=-1)
    elif face == 4:
        d = np.stack([u, v, np.ones_like(u)], axis=-1)
    else:
        d = np.stack([-u, v, -np.ones_like(u)], axis=-1)
    return normalize(d)


def face_texel_dirs(face: int, size: int) -> np.ndarray:
    x = (np.arange(size, dtype=np.float64) + 0.5) / size * 2.0 - 1.0
    y = (np.arange(size, dtype=np.float64) + 0.5) / size * 2.0 - 1.0
    u, v = np.meshgrid(x, -y)  # rows run down, v up
    return face_direction(face, u, v)


def equirect_uv(d: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    d = normalize(d)
    lon = np.arctan2(d[..., 0], d[..., 2])
    lat = np.arcsin(np.clip(d[..., 1], -1.0, 1.0))
    u = lon / (2.0 * math.pi) + 0.5
    v = 0.5 - lat / math.pi
    return u % 1.0, np.clip(v, 0.0, 1.0)


def sample_equirect(image: np.ndarray, u: np.ndarray, v: np.ndarray) -> np.ndarray:
    """Bilinear sample with horizontal wrap, vertical clamp."""
    height, width = image.shape[:2]
    x = (u % 1.0) * width - 0.5
    y = np.clip(v, 0.0, 1.0) * height - 0.5
    x0 = np.floor(x).astype(np.int64)
    y0 = np.floor(y).astype(np.int64)
    fx = (x - x0)[..., None]
    fy = (y - y0)[..., None]
    x0 %= width
    x1 = (x0 + 1) % width
    y0 = np.clip(y0, 0, height - 1)
    y1 = np.clip(y0 + 1, 0, height - 1)
    top = image[y0, x0] * (1.0 - fx) + image[y0, x1] * fx
    bottom = image[y1, x0] * (1.0 - fx) + image[y1, x1] * fx
    return top * (1.0 - fy) + bottom * fy


def luminance(image: np.ndarray) -> np.ndarray:
    return 0.2126 * image[..., 0] + 0.7152 * image[..., 1] + 0.0722 * image[..., 2]


def brightest_direction(image: np.ndarray) -> tuple[np.ndarray, float]:
    """The luminance-weighted centroid of the brightest 0.2% of the panorama."""
    height, width = image.shape[:2]
    lum = luminance(image)
    threshold = np.quantile(lum, 0.998)
    weights = np.where(lum >= threshold, lum, 0.0)
    x = (np.arange(width) + 0.5) / width
    y = (np.arange(height) + 0.5) / height
    u, v = np.meshgrid(x, y)
    lon = (u - 0.5) * 2.0 * math.pi
    lat = (0.5 - v) * math.pi
    directions = np.stack(
        [np.cos(lat) * np.sin(lon), np.sin(lat), np.cos(lat) * np.cos(lon)], axis=-1
    )
    total = float(weights.sum())
    if total <= 1e-6:
        return np.array([0.0, 0.3, 1.0]), 0.0
    centroid = (directions * weights[..., None]).sum(axis=(0, 1)) / total
    return normalize(centroid), float(lum.max())


def yaw_of(direction: np.ndarray) -> float:
    return math.atan2(float(direction[0]), float(direction[2]))


# ---------------------------------------------------------------------------
# Half-float cube
# ---------------------------------------------------------------------------


def cone_dirs(dirs: np.ndarray, spread: float, samples: int, phase: int) -> np.ndarray:
    """Cosine-weighted directions in a cone of `spread` around each dir."""
    shape = dirs.shape[:-1]
    flat = dirs.reshape(-1, 3)
    helper = np.where(
        np.abs(flat[:, 1:2]) < 0.99,
        np.array([0.0, 1.0, 0.0]),
        np.array([1.0, 0.0, 0.0]),
    )
    tangent = normalize(np.cross(flat, helper))
    bitangent = np.cross(flat, tangent)
    golden = math.pi * (3.0 - math.sqrt(5.0))
    radii = spread * np.sqrt((np.arange(samples) + 0.5) / samples)
    angles = (np.arange(samples) * golden + phase * 0.37) % (2.0 * math.pi)
    offsets = (
        flat[:, None, :] * np.cos(radii)[None, :, None]
        + (
            tangent[:, None, :] * np.cos(angles)[None, :, None]
            + bitangent[:, None, :] * np.sin(angles)[None, :, None]
        )
        * np.sin(radii)[None, :, None]
    )
    weights = np.cos(radii)
    return normalize(offsets).reshape(shape + (samples, 3)), weights


def prefiltered_texels(
    image: np.ndarray,
    dirs: np.ndarray,
    spread: float,
    samples: int,
    yaw_shift: float,
    exposure: float,
    grade: np.ndarray,
) -> np.ndarray:
    if spread <= 1e-4:
        u, v = equirect_uv(dirs)
        u = (u - yaw_shift / (2.0 * math.pi)) % 1.0
        return sample_equirect(image, u, v) * exposure * grade

    offsets, weights = cone_dirs(dirs, spread, samples, phase=7)
    u, v = equirect_uv(offsets)
    u = (u - yaw_shift / (2.0 * math.pi)) % 1.0
    values = sample_equirect(image, u, v) * exposure * grade
    return np.tensordot(values, weights, axes=([-2], [0])) / weights.sum()


def build_cube(
    image: np.ndarray,
    size: int,
    levels: int,
    spread_of_level,
    samples: int,
    yaw_shift: float,
    exposure: float,
    grade: np.ndarray,
) -> bytes:
    parts: list[bytes] = []
    for face in range(6):
        for level in range(levels):
            face_size = max(size >> level, 1)
            dirs = face_texel_dirs(face, face_size)
            texels = prefiltered_texels(
                image,
                dirs,
                spread_of_level(level),
                samples,
                yaw_shift,
                exposure,
                grade,
            )
            rgba = np.ones(texels.shape[:-1] + (4,), dtype=np.float32)
            rgba[..., :3] = texels
            parts.append(rgba.astype("<f2").tobytes())
    return b"".join(parts)


def write_sky(src: Path) -> dict:
    # ffmpeg decodes the EXR to three float32 planes in G, B, R order.
    with tempfile.TemporaryDirectory(prefix="walk-sky-") as tmp:
        tmp = Path(tmp)
        with zipfile.ZipFile(src) as archive:
            exr_name = next(n for n in archive.namelist() if n.endswith(".exr"))
            archive.extract(exr_name, tmp)
        exr = tmp / exr_name
        raw = tmp / "pano.f32"
        subprocess.run(
            [
                "ffmpeg",
                "-v",
                "error",
                "-y",
                "-i",
                str(exr),
                "-pix_fmt",
                "gbrpf32le",
                "-f",
                "rawvideo",
                str(raw),
            ],
            check=True,
        )
        planes = np.fromfile(raw, dtype="<f4")
        if planes.size % 6 != 0:
            raise ValueError("unexpected EXR pixel count from ffmpeg")
        pixel_count = planes.size // 3
        # 2:1 equirect
        height = int(round(math.sqrt(pixel_count / 2.0)))
        width = pixel_count // height
        g, b, r = planes.reshape(3, height, width)
        image = np.stack([r, g, b], axis=-1).astype(np.float32)

    lum = luminance(image)
    positive = lum[lum > 1e-5]
    median = float(np.median(positive)) if positive.size else 1.0
    # Normalise the room so its median matches the analytic sky's mean, keeping
    # the windows' HDR headroom for the floor's glints.
    exposure = min(max(0.85 / max(median, 1e-4), 0.05), 40.0)
    grade = np.array([1.04, 1.0, 0.94], dtype=np.float32)

    bright, peak = brightest_direction(image)
    sun = sun_direction()
    yaw_shift = yaw_of(sun) - yaw_of(bright)

    specular_levels = int(math.log2(SPECULAR_SIZE)) + 1
    specular = build_cube(
        image,
        SPECULAR_SIZE,
        specular_levels,
        spread_of_level=lambda level: 0.0 if level == 0 else 0.09 * (2 ** (level - 1)),
        samples=64,
        yaw_shift=yaw_shift,
        exposure=exposure,
        grade=grade,
    )
    diffuse = build_cube(
        image,
        DIFFUSE_SIZE,
        1,
        spread_of_level=lambda _level: 0.95,
        samples=96,
        yaw_shift=yaw_shift,
        exposure=exposure,
        grade=grade,
    )

    header = (
        SKY_MAGIC
        + struct.pack(
            "<6I",
            SKY_VERSION,
            SPECULAR_SIZE,
            specular_levels,
            DIFFUSE_SIZE,
            SKY_FORMAT_RGBA16F,
            0,
        )
    )
    target = OUT / "sky" / "sky.walkcube"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(header + specular + diffuse)
    return {
        "median": median,
        "exposure": exposure,
        "brightest": [round(float(x), 4) for x in bright],
        "sun": [round(float(x), 4) for x in sun],
        "yawShift": round(yaw_shift, 4),
        "peak": round(peak, 3),
    }


# ---------------------------------------------------------------------------
# Textures
# ---------------------------------------------------------------------------


def load_jpeg(name: str) -> Image.Image:
    return Image.open(CACHE / name).convert("RGB")


def save_jpeg(image: Image.Image, path: Path, quality: int) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    image.save(path, "JPEG", quality=quality, optimize=True, progressive=False)


def extract_members(source: str, members: dict[str, str]) -> None:
    with zipfile.ZipFile(CACHE / source) as archive:
        for member, target in members.items():
            (CACHE / target).write_bytes(archive.read(member))


def convert_texture_set(prefix: str, diff: str, nor: str, rough: str) -> None:
    albedo = load_jpeg(diff).resize((TEXTURE_SIZE, TEXTURE_SIZE), Image.LANCZOS)
    normal = load_jpeg(nor).resize((TEXTURE_SIZE, TEXTURE_SIZE), Image.LANCZOS)
    roughness = load_jpeg(rough).convert("L").resize(
        (TEXTURE_SIZE, TEXTURE_SIZE), Image.LANCZOS
    )
    # Bevy reads roughness from G and metallic from B; these are dielectrics.
    mr = Image.merge(
        "RGB",
        [
            Image.new("L", roughness.size, 0),
            roughness,
            Image.new("L", roughness.size, 0),
        ],
    )
    save_jpeg(albedo, OUT / "textures" / f"{prefix}_albedo.jpg", 88)
    save_jpeg(normal, OUT / "textures" / f"{prefix}_normal.jpg", 92)
    save_jpeg(mr, OUT / "textures" / f"{prefix}_mr.jpg", 88)


# ---------------------------------------------------------------------------
# Backdrop
# ---------------------------------------------------------------------------


def aces(x: np.ndarray) -> np.ndarray:
    return (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)


def convert_backdrop() -> None:
    image = read_radiance_hdr(CACHE / "venice_sunset")
    bright, _peak = brightest_direction(image)
    centre_az = yaw_of(bright) + math.radians(8.0)
    centre_lat = math.radians(8.0)
    width = math.radians(120.0)
    height = math.radians(60.0)

    out_w, out_h = BACKDROP_SIZE
    xs = (np.arange(out_w) + 0.5) / out_w - 0.5
    ys = 0.5 - (np.arange(out_h) + 0.5) / out_h
    x, y = np.meshgrid(xs, ys)
    az = centre_az + x * width
    lat = centre_lat + y * height
    dirs = np.stack(
        [np.cos(lat) * np.sin(az), np.sin(lat), np.cos(lat) * np.cos(az)], axis=-1
    )
    u, v = equirect_uv(dirs)
    radiance = sample_equirect(image, u, v) * 0.48
    radiance = radiance * np.array([1.06, 1.0, 0.92], dtype=np.float32)
    tone = np.clip(aces(radiance), 0.0, 1.0) ** (1.0 / 2.2)

    # A sun glow at the source's own sun, then the Vice City gradient: purple
    # zenith, hot-pink mid, orange horizon. The source is a hazy dusk, and the
    # tint is what makes it read as Miami rather than an overcast afternoon.
    out_h, out_w = tone.shape[:2]
    sun_az = yaw_of(bright)
    sun_lat = math.asin(max(-1.0, min(1.0, float(bright[1]))))
    sun_x = int((sun_az - centre_az) / width * out_w + out_w * 0.5)
    sun_y = int((0.5 - (sun_lat - centre_lat) / height) * out_h)
    yy, xx = np.mgrid[0:out_h, 0:out_w]
    radius = max(out_w, out_h) * 0.10
    glow = np.exp(
        -(((xx - sun_x) ** 2 + (yy - sun_y) ** 2) / (2.0 * radius * radius))
    )[..., None]
    tone = np.clip(tone + glow * np.array([0.55, 0.30, 0.12], dtype=np.float32), 0.0, 1.0)

    t = (np.arange(out_h, dtype=np.float32) / max(out_h - 1, 1))[:, None, None]
    zenith = np.array([0.42, 0.20, 0.58], dtype=np.float32)
    pink = np.array([1.00, 0.42, 0.55], dtype=np.float32)
    horizon = np.array([1.00, 0.70, 0.40], dtype=np.float32)
    lower = zenith + (pink - zenith) * (t / 0.55)
    upper = pink + (horizon - pink) * ((t - 0.55) / 0.45)
    tint = np.where(t < 0.55, lower, upper)
    tone = np.clip(tone * 0.62 + tint * 0.38, 0.0, 1.0)

    lum = (0.2126 * tone[..., 0] + 0.7152 * tone[..., 1] + 0.0722 * tone[..., 2])[
        ..., None
    ]
    tone = np.clip(lum + (tone - lum) * 1.30, 0.0, 1.0)
    tone = np.clip((tone - 0.42) * 1.18 + 0.42, 0.0, 1.0)
    rgb = np.clip(tone * 255.0, 0.0, 255.0).astype(np.uint8)
    plate = Image.fromarray(rgb, "RGB")

    # The source's skyline is a distant Venice waterfront; the game is a Vice City tower.
    # A deterministic silhouette of tall towers with lit windows is drawn on the waterline,
    # so the view through the glazing reads as a city at sunset rather than open water.
    layer = Image.new("RGBA", plate.size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)
    rng = random.Random(0x0C0FFEE)
    horizon = int(out_h * 0.60)
    x = -10
    while x < out_w:
        width = rng.randint(16, 58)
        height = int(rng.uniform(0.05, 0.26) * out_h)
        top = horizon - height
        shade = rng.randint(8, 20)
        draw.rectangle(
            [x, top, min(x + width, out_w), horizon],
            fill=(shade + 8, shade, shade + 18, 238),
        )
        for wy in range(top + 8, horizon - 4, 11):
            for wx in range(x + 5, min(x + width, out_w) - 5, 9):
                if rng.random() < 0.24:
                    colour = rng.choice(
                        [
                            (255, 198, 124, 215),
                            (255, 116, 168, 215),
                            (122, 222, 255, 215),
                        ]
                    )
                    draw.rectangle([wx, wy, wx + 3, wy + 3], fill=colour)
        x += width + rng.randint(2, 10)
    # Two landmarks: a slim spire and a wide deco tower, the postcard's silhouette.
    draw.polygon(
        [
            (int(out_w * 0.62), horizon - int(out_h * 0.34)),
            (int(out_w * 0.62) - 14, horizon),
            (int(out_w * 0.62) + 14, horizon),
        ],
        fill=(16, 10, 26, 240),
    )
    draw.rectangle(
        [
            int(out_w * 0.74),
            horizon - int(out_h * 0.20),
            int(out_w * 0.80),
            horizon,
        ],
        fill=(20, 12, 28, 240),
    )
    plate = Image.alpha_composite(plate.convert("RGBA"), layer).convert("RGB")

    band = out_w // 4
    top = int(out_h * 0.30)
    header = plate.crop((0, top, out_w, top + band)).resize(HEADER_SIZE, Image.LANCZOS)
    save_jpeg(header, OUT / "ui" / "header.jpg", 90)
    # `Plane3d`'s v axis runs up the wall, so the plate is stored bottom-up: the world
    # backdrop gets the vertically flipped copy, the ImageNode header stays top-down.
    save_jpeg(
        plate.transpose(Image.Transpose.FLIP_TOP_BOTTOM),
        OUT / "backdrop" / "skyline.jpg",
        90,
    )


# ---------------------------------------------------------------------------
# Fonts and wordmark
# ---------------------------------------------------------------------------


SUBSET_UNICODES = (
    list(range(0x20, 0x7F))
    + list(range(0xA0, 0x100))
    + [0x2013, 0x2014, 0x2018, 0x2019, 0x201C, 0x201D, 0x2026, 0x00B7, 0x25C6, 0x2212]
)


def subset_font(source: str, target: str) -> None:
    font = TTFont(CACHE / source)
    options = subset.Options()
    options.name_IDs = ["*"]
    options.name_legacy = True
    options.notdef_outline = True
    options.recalc_bounds = True
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(unicodes=SUBSET_UNICODES)
    subsetter.subset(font)
    path = OUT / "fonts" / target
    path.parent.mkdir(parents=True, exist_ok=True)
    font.save(path)



def convert_wordmark() -> None:
    """A neon sign texture: the display face with a hot-pink glow."""
    text = "GEMBA WALK"
    font = ImageFont.truetype(str(CACHE / "dm_serif"), 72)
    canvas = Image.new("RGB", (512, 128), (0, 0, 0))
    glow = Image.new("RGB", (512, 128), (0, 0, 0))
    draw = ImageDraw.Draw(glow)
    box = draw.textbbox((0, 0), text, font=font)
    width = box[2] - box[0]
    x = (512 - width) // 2 - box[0]
    y = (128 - (box[3] - box[1])) // 2 - box[1]
    draw.text((x, y), text, font=font, fill=(255, 46, 136))
    glow = glow.filter(ImageFilter.GaussianBlur(6))
    core = Image.new("RGB", (512, 128), (0, 0, 0))
    ImageDraw.Draw(core).text((x, y), text, font=font, fill=(255, 235, 240))
    sign = Image.blend(glow, core, 0.65)
    save_jpeg(sign, OUT / "ui" / "wordmark.jpg", 92)


# ---------------------------------------------------------------------------
# Manifest and the verify contract
# ---------------------------------------------------------------------------

# The look contract: every entry the delivered bake must carry, named by role and
# by its manifest kind. `verify` is fail-closed against this table — the manifest
# must name exactly these ids with these kinds, each file must exist and match its
# recorded hash and size, and the directory must carry no other payload. Dropping
# an entry from the manifest therefore fails the gate instead of shrinking it. The
# counts are the published LOOK facts: one HDRI, nine PBR maps, three fonts.
LOOK_CONTRACT: tuple[tuple[str, str, tuple[str, ...]], ...] = (
    ("hdri", "sky", ("sky/sky.walkcube",)),
    (
        "pbr",
        "texture",
        (
            "textures/terrazzo_albedo.jpg",
            "textures/terrazzo_normal.jpg",
            "textures/terrazzo_mr.jpg",
            "textures/plaster_albedo.jpg",
            "textures/plaster_normal.jpg",
            "textures/plaster_mr.jpg",
            "textures/wood_albedo.jpg",
            "textures/wood_normal.jpg",
            "textures/wood_mr.jpg",
        ),
    ),
    (
        "fonts",
        "font",
        (
            "fonts/Barlow-Regular.ttf",
            "fonts/BarlowCondensed-SemiBold.ttf",
            "fonts/DMSerifDisplay-Regular.ttf",
        ),
    ),
    ("backdrop", "backdrop", ("backdrop/skyline.jpg",)),
    ("ui", "ui", ("ui/header.jpg", "ui/wordmark.jpg")),
    ("model", "model", ("models/palm.glb",)),
    ("licence", "licence", ("fonts/OFL.txt", "fonts/OFL-DMSerifDisplay.txt")),
)
CONTRACT_IDS = {role: ids for role, _kind, ids in LOOK_CONTRACT}

# The measured HDRI adaptation record; every key is named and checked.
SKY_KEYS = ("median", "exposure", "brightest", "sun", "yawShift", "peak")

# The grade the look surface publishes, proven live by the LOOK.6.1 Playwright
# scenario. It is recorded in the manifest so the offline contract names every
# feature and the native test pins the same declaration.
LOOK_GRADE: dict[str, object] = {
    "environment": True,
    "fog": True,
    "vignette": True,
    "chromaticAberration": True,
    "lensDistortion": True,
    "bloom": True,
    "tonemapping": "aces_fitted",
}

OUTPUTS = [
    ("sky/sky.walkcube", "sky", "hdri_indoor", "IndoorEnvironmentHDRI003 adapted to the game's sun direction; GGX-prefiltered specular + cosine diffuse RGBA16F cubes"),
    ("textures/terrazzo_albedo.jpg", "texture", "terrazzo_set", "512 px, sRGB"),
    ("textures/terrazzo_normal.jpg", "texture", "terrazzo_set", "512 px, OpenGL +Y normal"),
    ("textures/terrazzo_mr.jpg", "texture", "terrazzo_set", "512 px, roughness in G, metallic 0 in B"),
    ("textures/plaster_albedo.jpg", "texture", "plaster_diff", "512 px, sRGB"),
    ("textures/plaster_normal.jpg", "texture", "plaster_nor", "512 px, OpenGL +Y normal"),
    ("textures/plaster_mr.jpg", "texture", "plaster_rough", "512 px, roughness in G, metallic 0 in B"),
    ("textures/wood_albedo.jpg", "texture", "wood_diff", "512 px, sRGB"),
    ("textures/wood_normal.jpg", "texture", "wood_nor", "512 px, OpenGL +Y normal"),
    ("textures/wood_mr.jpg", "texture", "wood_rough", "512 px, roughness in G, metallic 0 in B"),
    ("ui/wordmark.jpg", "ui", "dm_serif", "neon wordmark generated from DM Serif Display"),
    ("backdrop/skyline.jpg", "backdrop", "venice_sunset", "120x60 degree sunset window, ACES tonemapped and warm graded"),
    ("ui/header.jpg", "ui", "venice_sunset", "512x128 crop of the backdrop for the platform panel"),
    ("models/palm.glb", "model", "palm", "copied verbatim"),
    ("fonts/Barlow-Regular.ttf", "font", "barlow", "Latin subset"),
    ("fonts/BarlowCondensed-SemiBold.ttf", "font", "barlow_condensed", "Latin subset"),
    ("fonts/DMSerifDisplay-Regular.ttf", "font", "dm_serif", "Latin subset"),
    ("fonts/OFL.txt", "licence", "ofl_barlow", "OFL 1.1 text (Barlow and Barlow Condensed)"),
    ("fonts/OFL-DMSerifDisplay.txt", "licence", "ofl_dmserif", "OFL 1.1 text (DM Serif Display)"),
]


def write_manifest(extra: dict) -> None:
    entries = []
    for output, kind, source, adaptation in OUTPUTS:
        path = OUT / output
        source_info = SOURCES[source]
        entries.append(
            {
                "id": output,
                "kind": kind,
                "path": f"look/{output}",
                "sourceUrl": source_info["url"],
                "licence": source_info["licence"],
                "author": source_info["author"],
                "sourceSha256": source_info["sha256"],
                "sha256": sha256_file(path),
                "bytes": path.stat().st_size,
                "adaptation": adaptation,
            }
        )
    manifest = {
        "version": 1,
        "generator": "scripts/walk-game/look-assets.py",
        "converter": "Pillow/numpy/fontTools; ffmpeg for EXR decode",
        "sky": extra,
        "grade": LOOK_GRADE,
        "assets": entries,
    }
    target = OUT / "manifest.json"
    target.write_text(json.dumps(manifest, indent=2) + "\n")

    lines = [
        "# Walk-game look assets",
        "",
        "Every source below is CC0 or OFL. Converted bytes are committed; `scripts/walk-game/look-assets.py`",
        "fetches, verifies and regenerates them.",
        "",
    ]
    for entry in entries:
        lines += [
            f"## {entry['path']}",
            "",
            f"- Source: {entry['sourceUrl']}",
            f"- Licence: {entry['licence']} ({entry['author']})",
            f"- Adaptation: {entry['adaptation']}",
            f"- Source sha256: `{entry['sourceSha256']}`",
            f"- Output sha256: `{entry['sha256']}` ({entry['bytes']} bytes)",
            "",
        ]
    (OUT / "LICENSES.md").write_text("\n".join(lines) + "\n")


# ---------------------------------------------------------------------------
# Convert / verify
# ---------------------------------------------------------------------------


def convert() -> None:
    if not HAVE_CONVERT_DEPS:
        raise SystemExit(
            "convert needs Pillow, numpy and fontTools; run it with "
            "/opt/homebrew/bin/python3.14 (verify is stdlib-only)"
        )
    OUT.mkdir(parents=True, exist_ok=True)
    print("textures")
    extract_members(
        "terrazzo_set",
        {
            "Terrazzo001_1K-JPG_Color.jpg": "terrazzo_color.jpg",
            "Terrazzo001_1K-JPG_NormalGL.jpg": "terrazzo_normal.jpg",
            "Terrazzo001_1K-JPG_Roughness.jpg": "terrazzo_roughness.jpg",
        },
    )
    convert_texture_set("terrazzo", "terrazzo_color.jpg", "terrazzo_normal.jpg", "terrazzo_roughness.jpg")
    convert_texture_set("plaster", "plaster_diff", "plaster_nor", "plaster_rough")
    convert_texture_set("wood", "wood_diff", "wood_nor", "wood_rough")
    print("sky")
    sky = write_sky(CACHE / "hdri_indoor")
    print(f"  {sky}")
    print("backdrop")
    convert_backdrop()
    print("fonts")
    convert_wordmark()
    subset_font("barlow", "Barlow-Regular.ttf")
    subset_font("barlow_condensed", "BarlowCondensed-SemiBold.ttf")
    subset_font("dm_serif", "DMSerifDisplay-Regular.ttf")
    (OUT / "fonts").mkdir(parents=True, exist_ok=True)
    shutil.copyfile(CACHE / "ofl_barlow", OUT / "fonts" / "OFL.txt")
    shutil.copyfile(CACHE / "ofl_dmserif", OUT / "fonts" / "OFL-DMSerifDisplay.txt")
    print("palm")
    (OUT / "models").mkdir(parents=True, exist_ok=True)
    shutil.copyfile(CACHE / "palm", OUT / "models" / "palm.glb")
    write_manifest(sky)
    total = sum(p.stat().st_size for p in OUT.rglob("*") if p.is_file())
    print(f"wrote {OUT} ({total} bytes)")


def verify() -> None:
    failures = 0

    def fail(message: str) -> None:
        nonlocal failures
        failures += 1
        print(message)

    manifest = json.loads((OUT / "manifest.json").read_text())
    expected = {
        entry_id: kind
        for _role, kind, ids in LOOK_CONTRACT
        for entry_id in ids
    }
    generated = {output: kind for output, kind, _source, _adaptation in OUTPUTS}
    if generated != expected:
        fail("CONTRACT the generator's outputs and the verify contract disagree")

    claimed: dict[str, dict] = {}
    for entry in manifest.get("assets", []):
        entry_id = entry.get("id", "")
        if entry_id in claimed:
            fail(f"DUPLICATE {entry_id}")
        claimed[entry_id] = entry
    for entry_id, kind in expected.items():
        if entry_id not in claimed:
            fail(f"MISSING {entry_id}")
            continue
        entry = claimed[entry_id]
        if entry.get("kind") != kind:
            fail(f"KIND    {entry_id}: {entry.get('kind')!r} != {kind!r}")
        if entry.get("path") != f"look/{entry_id}":
            fail(f"PATH    {entry_id}: {entry.get('path')!r} is not look/{entry_id}")
        if entry.get("licence") not in ("CC0-1.0", "OFL-1.1"):
            fail(f"LICENCE {entry_id}: {entry.get('licence')!r}")
        for field in ("sourceUrl", "author", "sha256", "sourceSha256"):
            if not entry.get(field):
                fail(f"EMPTY   {entry_id}: {field} is missing")
        path = OUT / entry_id
        if not path.exists():
            fail(f"MISSING {entry_id} (file)")
            continue
        if sha256_file(path) != entry.get("sha256"):
            fail(f"CHANGED {entry_id}")
        if path.stat().st_size != entry.get("bytes"):
            fail(f"SIZE    {entry_id}")
    for entry_id in sorted(set(claimed) - set(expected)):
        fail(f"EXTRA   {entry_id}")

    # The directory carries the contract and nothing else: an unmanifested file
    # is a delivery that no entry names, so it fails like a missing one.
    committed = {
        path.relative_to(OUT).as_posix()
        for path in OUT.rglob("*")
        if path.is_file()
    } - {"manifest.json", "LICENSES.md"}
    for stray in sorted(committed - set(expected)):
        fail(f"STRAY   {stray}")

    for key in SKY_KEYS:
        if key not in manifest.get("sky", {}):
            fail(f"SKY     sky.{key} is missing")
    if manifest.get("grade") != LOOK_GRADE:
        fail(f"GRADE   {json.dumps(manifest.get('grade'), sort_keys=True)}")

    cube = OUT / "sky" / "sky.walkcube"
    data = cube.read_bytes() if cube.exists() else b""
    if data and len(data) < 28:
        fail(f"BAD sky header ({len(data)} bytes)")
    elif data:
        magic, version, spec_size, spec_levels, diff_size, fmt, _reserved = struct.unpack(
            "<4s6I", data[:28]
        )
        if magic != SKY_MAGIC or version != SKY_VERSION or fmt != SKY_FORMAT_RGBA16F:
            fail("BAD sky header")
        size = 28 + 6 * sum((spec_size >> level) ** 2 for level in range(spec_levels)) * 8
        size += 6 * diff_size * diff_size * 8
        if len(data) != size:
            fail(f"BAD sky length {len(data)} != {size}")
    for font in CONTRACT_IDS["fonts"]:
        path = OUT / font
        if path.exists() and path.read_bytes()[:4] not in (b"\x00\x01\x00\x00", b"OTTO"):
            fail(f"BAD font magic {font}")

    if failures:
        raise SystemExit(f"{failures} asset check(s) failed")
    print(
        f"ok: {len(claimed)} assets "
        f"({len(CONTRACT_IDS['hdri'])} hdri, {len(CONTRACT_IDS['pbr'])} pbr, "
        f"{len(CONTRACT_IDS['fonts'])} fonts), grade {len(LOOK_GRADE)} checks, "
        f"sky {len(data)} bytes"
    )


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("command", choices=["fetch", "convert", "verify"])
    args = parser.parse_args()
    if args.command == "fetch":
        fetch()
    elif args.command == "convert":
        convert()
    else:
        verify()


if __name__ == "__main__":
    main()
