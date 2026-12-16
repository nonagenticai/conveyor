#!/usr/bin/env python3
"""Migrate Common Practice book assets into conveyor documents/storage, idempotently.

Reads the existing asset bucket/source ONCE, records a checksum manifest, then imports each
entry through the conveyor `book.asset_import` action (idempotent by checksum). A replay with
`--from-manifest` never touches the source directory and imports zero new rows; the server
manifest `(product, language, kind, sha256)` is the idempotency key. Optionally verifies the
signed-URL delivery read (`book.delivery_read`) and the eight editions (`book.editions_list`).

    python3 -I scripts/book_migrate_assets.py --source-dir /path/to/book-common-practice \\
        --manifest build/book-assets-manifest.json --base-url http://localhost:8080 --token-file /tmp/t
    python3 -I scripts/book_migrate_assets.py --from-manifest build/book-assets-manifest.json \\
        --base-url http://localhost:8080 --token-file /tmp/t
    python3 -I scripts/book_migrate_assets.py --self-test

The source bucket layout is `<lang>.epub` and `<lang>.mp3` for the eight language codes.
Python 3 stdlib only.
"""

from __future__ import annotations

import argparse
import base64
import datetime as dt
import hashlib
import json
import pathlib
import re
import sys
import tempfile
import urllib.error
import urllib.request

SCHEMA = "book-asset-manifest/v1"
LANG_CODES = ("en", "nl", "pl", "fr", "es", "de", "ar", "he")
ASSET_RE = re.compile(r"^([a-z]{2})\.(epub|mp3)$")
BUCKET_DEFAULT = "book-common-practice"
PRODUCT_DEFAULT = "common-practice"


def lang_kind(name: str) -> tuple[str, str] | None:
    match = ASSET_RE.match(name)
    if not match:
        return None
    language, extension = match.groups()
    if language not in LANG_CODES:
        return None
    return language, ("epub" if extension == "epub" else "audio")


def discover_assets(
    source_dir: pathlib.Path, product_key: str, bucket: str
) -> dict:
    """Read the source bucket/source directory ONCE and hash every recognised asset."""
    if not source_dir.is_dir():
        raise SystemExit(f"book-migrate-assets: source directory {source_dir} does not exist")
    entries = []
    ignored = []
    for path in sorted(source_dir.iterdir()):
        if not path.is_file():
            ignored.append(path.name)
            continue
        parsed = lang_kind(path.name)
        if parsed is None:
            ignored.append(path.name)
            continue
        language, asset_kind = parsed
        payload = path.read_bytes()
        entries.append(
            {
                "language": language,
                "asset_kind": asset_kind,
                "source_bucket": bucket,
                "source_key": path.name,
                "content_sha256": hashlib.sha256(payload).hexdigest(),
                "byte_len": len(payload),
            }
        )
    if not entries:
        raise SystemExit(f"book-migrate-assets: no <lang>.epub or <lang>.mp3 files in {source_dir}")
    return {
        "schema": SCHEMA,
        "product_key": product_key,
        "source_bucket": bucket,
        "source": str(source_dir),
        "recorded_at": dt.datetime.now(dt.timezone.utc).replace(microsecond=0).isoformat(),
        "entries": entries,
        "ignored": ignored,
    }


def read_manifest(path: pathlib.Path) -> dict:
    if not path.is_file():
        raise SystemExit(f"book-migrate-assets: manifest {path} does not exist")
    document = json.loads(path.read_text(encoding="utf-8"))
    if document.get("schema") != SCHEMA:
        raise SystemExit(f"book-migrate-assets: manifest schema is {document.get('schema')!r}")
    if not isinstance(document.get("entries"), list) or not document["entries"]:
        raise SystemExit("book-migrate-assets: manifest has no entries")
    return document


def write_manifest(path: pathlib.Path, document: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")


def action_url(base_url: str, action: str) -> str:
    return f"{base_url.rstrip('/')}/api/actions/{action}/invocations"


def post_action(base_url: str, token: str, action: str, payload: dict) -> tuple[int, dict]:
    request = urllib.request.Request(
        action_url(base_url, action),
        data=json.dumps({"input": payload}).encode("utf-8"),
        method="POST",
        headers={
            "content-type": "application/json",
            "authorization": f"Bearer {token}",
        },
    )
    try:
        with urllib.request.urlopen(request, timeout=60) as response:
            status = response.status
            raw = response.read()
    except urllib.error.HTTPError as error:
        status = error.code
        raw = error.read()
    try:
        document = json.loads(raw.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError):
        document = {"raw": raw.decode("utf-8", errors="replace")}
    return status, document


def output_of(document: dict) -> dict:
    if isinstance(document.get("output"), dict):
        return document["output"]
    return document if isinstance(document, dict) else {}


def import_entries(
    entries: list[dict],
    product_key: str,
    source_dir: pathlib.Path | None,
    base_url: str,
    token: str,
) -> dict:
    imported = 0
    replayed = 0
    failures = []
    for entry in entries:
        payload = {
            "product_key": product_key,
            "language": entry["language"],
            "asset_kind": entry["asset_kind"],
            "source_bucket": entry["source_bucket"],
            "source_key": entry["source_key"],
            "content_sha256": entry["content_sha256"],
            "byte_len": entry["byte_len"],
        }
        if source_dir is not None:
            asset = source_dir / entry["source_key"]
            if not asset.is_file():
                failures.append(f"{entry['source_key']}: missing from source directory")
                continue
            raw = asset.read_bytes()
            if hashlib.sha256(raw).hexdigest() != entry["content_sha256"]:
                failures.append(f"{entry['source_key']}: checksum changed since the manifest was recorded")
                continue
            payload["content_base64"] = base64.b64encode(raw).decode("ascii")
        else:
            # Replay from the manifest: the server already holds the bytes for a known checksum;
            # a new checksum cannot be imported without bytes.
            payload["content_base64"] = None
        status, document = post_action(base_url, token, "book.asset_import", payload)
        if status not in (200, 201):
            failures.append(f"{entry['source_key']}: HTTP {status}: {document}")
            continue
        body = output_of(document)
        if body.get("imported") is True:
            imported += 1
        else:
            replayed += 1
    return {"imported": imported, "replayed": replayed, "failures": failures}


def verify_editions(base_url: str, token: str, product_key: str, language: str) -> dict:
    status, document = post_action(
        base_url, token, "book.editions_list", {"product_key": product_key, "language": language}
    )
    if status not in (200, 201):
        raise SystemExit(f"book-migrate-assets: book.editions_list answered HTTP {status}: {document}")
    editions = output_of(document).get("editions", [])
    if len(editions) != 1 or editions[0].get("epub_present") is not True:
        raise SystemExit(
            f"book-migrate-assets: edition {language} is not present after import: {editions}"
        )
    return editions[0]


def verify_delivery(base_url: str, token: str, handle: str) -> dict:
    status, document = post_action(
        base_url, token, "book.delivery_read", {"h": handle, "include_bytes": False}
    )
    if status not in (200, 201):
        raise SystemExit(
            f"book-migrate-assets: book.delivery_read answered HTTP {status}: {document}"
        )
    output = output_of(document)
    for field in ("document_id", "content_type", "content_hash", "filename"):
        if not output.get(field):
            raise SystemExit(f"book-migrate-assets: delivery read is missing {field}: {output}")
    return output


def self_test() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        source = pathlib.Path(tmp) / "bucket"
        source.mkdir()
        epub = b"PK\x03\x04epub fixture"
        audio = b"ID3\x04\x00\x00audio fixture"
        (source / "en.epub").write_bytes(epub)
        (source / "nl.mp3").write_bytes(audio)
        (source / "notes.txt").write_text("ignored", encoding="utf-8")
        manifest_path = pathlib.Path(tmp) / "manifest.json"

        manifest = discover_assets(source, PRODUCT_DEFAULT, BUCKET_DEFAULT)
        write_manifest(manifest_path, manifest)
        assert len(manifest["entries"]) == 2, manifest
        assert manifest["ignored"] == ["notes.txt"], manifest
        by_key = {entry["source_key"]: entry for entry in manifest["entries"]}
        assert by_key["en.epub"]["content_sha256"] == hashlib.sha256(epub).hexdigest()
        assert by_key["nl.mp3"]["asset_kind"] == "audio"
        assert by_key["nl.mp3"]["byte_len"] == len(audio)

        # A second read of the same source produces the same checksum manifest.
        again = discover_assets(source, PRODUCT_DEFAULT, BUCKET_DEFAULT)
        assert [(e["language"], e["asset_kind"], e["content_sha256"], e["byte_len"]) for e in again["entries"]] == [
            (e["language"], e["asset_kind"], e["content_sha256"], e["byte_len"])
            for e in manifest["entries"]
        ]

        # Simulate the server's idempotent importer: keyed by (product, language, kind, sha256).
        imported_store: dict[tuple[str, str, str, str], str] = {}

        def fake_import(product: str, payload: dict) -> dict:
            key = (
                product,
                payload["language"],
                payload["asset_kind"],
                payload["content_sha256"],
            )
            if key in imported_store:
                return {"status": 200, "output": {"imported": False, "document_id": imported_store[key]}}
            imported_store[key] = f"doc-{len(imported_store) + 1}"
            return {"status": 200, "output": {"imported": True, "document_id": imported_store[key]}}

        def run_import(entries: list[dict]) -> tuple[int, int]:
            fresh = replay = 0
            for entry in entries:
                result = fake_import(PRODUCT_DEFAULT, entry)
                if result["output"]["imported"]:
                    fresh += 1
                else:
                    replay += 1
            return fresh, replay

        loaded = read_manifest(manifest_path)
        assert run_import(loaded["entries"]) == (2, 0)
        assert run_import(loaded["entries"]) == (0, 2), "replay must import zero new rows"
        assert len(imported_store) == 2

        # A source replay reads the bytes once and verifies the manifest checksum before import.
        verify = []
        for entry in loaded["entries"]:
            raw = (source / entry["source_key"]).read_bytes()
            assert hashlib.sha256(raw).hexdigest() == entry["content_sha256"]
            verify.append(len(raw))
        assert verify == [len(epub), len(audio)]
    print("book-migrate-assets: self-test OK (manifest, checksums, idempotent replay)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--source-dir", type=pathlib.Path, help="existing book asset bucket directory")
    parser.add_argument("--manifest", type=pathlib.Path, help="checksum manifest path to write/read")
    parser.add_argument("--from-manifest", type=pathlib.Path, help="replay imports from a recorded manifest")
    parser.add_argument("--product-key", default=PRODUCT_DEFAULT)
    parser.add_argument("--bucket", default=BUCKET_DEFAULT)
    parser.add_argument("--base-url", help="conveyor base URL; absent means manifest-only (dry run)")
    parser.add_argument("--token-file", type=pathlib.Path, help="file containing the bearer token")
    parser.add_argument("--token", help="bearer token (prefer --token-file)")
    parser.add_argument("--editions-language", help="verify this language's edition after import")
    parser.add_argument("--delivery-handle", help="verify a signed delivery handle with book.delivery_read")
    args = parser.parse_args()

    if args.self_test:
        return self_test()
    if args.from_manifest:
        manifest = read_manifest(args.from_manifest)
        manifest_path = args.manifest
        source_dir = None
    else:
        if not args.source_dir:
            parser.error("one of --source-dir, --from-manifest or --self-test is required")
        manifest = discover_assets(args.source_dir, args.product_key, args.bucket)
        manifest_path = args.manifest or (args.source_dir.parent / "book-assets-manifest.json")
        write_manifest(manifest_path, manifest)
        source_dir = args.source_dir
    print(
        f"book-migrate-assets: manifest {manifest_path} — {len(manifest['entries'])} entries"
    )

    token = args.token
    if args.token_file:
        token = args.token_file.read_text(encoding="utf-8").strip()
    if args.base_url and token:
        result = import_entries(
            manifest["entries"],
            manifest.get("product_key", args.product_key),
            source_dir,
            args.base_url,
            token,
        )
        print(
            f"book-migrate-assets: imported {result['imported']}, "
            f"replayed {result['replayed']}, failures {len(result['failures'])}"
        )
        if result["failures"]:
            for failure in result["failures"]:
                print(f"FAIL: {failure}", file=sys.stderr)
            return 1
        if args.editions_language:
            edition = verify_editions(
                args.base_url,
                token,
                manifest.get("product_key", args.product_key),
                args.editions_language,
            )
            print(
                f"book-migrate-assets: edition {args.editions_language} epub_present="
                f"{edition.get('epub_present')} audio_present={edition.get('audio_present')}"
            )
        if args.delivery_handle:
            delivery = verify_delivery(args.base_url, token, args.delivery_handle)
            print(
                f"book-migrate-assets: delivery read {delivery.get('filename')} "
                f"({delivery.get('content_type')}, sha256 {delivery.get('content_hash')})"
            )
    else:
        print("book-migrate-assets: manifest-only (supply --base-url and --token-file to import)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
