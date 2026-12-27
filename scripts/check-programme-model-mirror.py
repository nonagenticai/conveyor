#!/usr/bin/env python3
"""C-U6 (conveyor#3164): check the committed programme model mirror manifest.

The mirror is `docs/architecture/programme/manifest.json`; its `model_sha256` is the committed
model source digest and its `content_hash` is the published model revision `content_hash`
returned by `models.publish`. Since session 30 (2026-12-25) the model is published
(`status: published`, version 2) and the manifest carries the full published `content_hash`;
while a publish is pending the hash is null and the manifest is checked for shape and source
integrity only. When `--published-hash <hash>` is supplied (the snapshot check), a different or
absent `content_hash` fails named.

    python3 -I scripts/check-programme-model-mirror.py
    python3 -I scripts/check-programme-model-mirror.py --published-hash <64-hex>
    python3 -I scripts/check-programme-model-mirror.py --manifest <path> --published-hash <hex>

Exit 0: the mirror matches. Exit 1: a named refusal. Exit 2: usage.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_MANIFEST = ROOT / "docs" / "architecture" / "programme" / "manifest.json"
SCHEMA = "programme-model-mirror/v1"
HEX = set("0123456789abcdef")


def fail(message: str) -> int:
    print(f"FAIL: {message}", file=sys.stderr)
    return 1


def check_hex(value: str) -> bool:
    return len(value) == 64 and all(character in HEX for character in value)


def main() -> int:
    parser = argparse.ArgumentParser(description="check the programme model mirror manifest")
    parser.add_argument("--manifest", type=Path, default=DEFAULT_MANIFEST)
    parser.add_argument("--published-hash", default=None)
    args = parser.parse_args()

    manifest_path = args.manifest if args.manifest.is_absolute() else ROOT / args.manifest
    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    except OSError as error:
        return fail(f"cannot read {manifest_path}: {error}")
    except json.JSONDecodeError as error:
        return fail(f"{manifest_path} is not JSON: {error}")
    if manifest.get("schema") != SCHEMA:
        return fail(f"{manifest_path}: schema must be {SCHEMA}")

    model_rel = manifest.get("model")
    if not isinstance(model_rel, str) or not model_rel:
        return fail(f"{manifest_path}: model is required")
    model_path = manifest_path.parent / model_rel
    if not model_path.is_file():
        return fail(f"{manifest_path}: model {model_rel} does not exist")
    actual_sha = hashlib.sha256(model_path.read_bytes()).hexdigest()
    if manifest.get("model_sha256") != actual_sha:
        return fail(
            f"{manifest_path}: model_sha256 {manifest.get('model_sha256')!r} does not equal "
            f"the committed model's sha256 {actual_sha}"
        )

    content_hash = manifest.get("content_hash")
    if content_hash is not None and not (
        isinstance(content_hash, str) and check_hex(content_hash)
    ):
        return fail(
            f"{manifest_path}: content_hash must be a 64-character lowercase hex digest or null"
        )
    status = manifest.get("status")
    if content_hash is not None:
        if status != "published":
            return fail(
                f"{manifest_path}: a manifest carrying a content_hash must record status "
                f"'published' (got {status!r})"
            )
    elif status == "published":
        return fail(
            f"{manifest_path}: status 'published' requires the full published content_hash"
        )

    if args.published_hash is not None:
        if not check_hex(args.published_hash):
            print("usage: --published-hash must be a 64-character lowercase hex digest", file=sys.stderr)
            return 2
        if content_hash != args.published_hash:
            shown = "not set (live-pending)" if content_hash is None else content_hash
            return fail(
                f"{manifest_path}: mirror content_hash {shown} does not equal the published "
                f"revision content_hash {args.published_hash}"
            )

    views = manifest.get("bound_views")
    if not isinstance(views, list) or len(views) != 5:
        return fail(
            f"{manifest_path}: bound_views must list the 5 Phase B views "
            f"(got {len(views) if isinstance(views, list) else views!r})"
        )
    for entry in views:
        if not isinstance(entry, dict):
            return fail(f"{manifest_path}: a bound_views entry is not an object")
        for field in ("artifact_type_key", "model", "view", "binding"):
            if not str(entry.get(field) or "").strip():
                return fail(f"{manifest_path}: a bound_views entry has no {field}")
        for field in ("model", "binding"):
            path = ROOT / entry[field]
            if not path.is_file():
                return fail(f"{manifest_path}: bound view path {entry[field]} does not exist")

    state = "live-pending" if content_hash is None else f"published content_hash={content_hash[:12]}…"
    print(f"check-programme-model-mirror: ok ({state}, model sha256 {actual_sha[:12]}…)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
