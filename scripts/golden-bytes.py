#!/usr/bin/env python3
"""The served golden-byte manifest: generate, verify, check and self-test.

WHY THIS FILE EXISTS
--------------------
`docs/SPEC.md` §9 "Verification" requires rendered artefacts as **checked-in golden bytes plus a
SHA-256 manifest**. The inference router has such a harness (`apps/inference-router/contract/
golden/`) for its upstream contract; the conveyor server's own public surface had none — the
spec-audit register measured that absence. This tool is the generator and the verifier for the
served surface: canonical, unauthenticated, read-only responses captured as body files with their
sha256 in `golden/served/manifest.json`, and a verifier that fails on any status, content-type or
body-byte drift.

WHY THE ODD BITS
----------------
- **The named revision is not the caller's commit.** The manifest names the revision the bytes
  were *served by*, read from the live `/design/data/snapshot.js` stamp (`git_sha`,
  `deployed_at`). A verifier run at a later deployment compares bytes and reports the move;
  `--require-revision` is the release-time strict form.
- **One normalisation, typed.** A problem+json body carries `request_id`, a per-request UUID
  (`crates/api/src/request_id.rs`), so it can never be byte-identical between two fetches. The
  target's canonicalisation drops it; the manifest records that exclusion with its reason. Every
  other target is raw bytes.
- **The live snapshot is not a target.** `/design/data/snapshot.js` is ~19 MB of live record
  state that changes on publish and on live activity. It names the revision and is excluded from
  the byte set with that typed reason.

USAGE
-----
    python3 -I scripts/golden-bytes.py generate --base-url https://conveyor.nonagentic.ai --out golden/served
    python3 -I scripts/golden-bytes.py verify --base-url https://conveyor.nonagentic.ai \
        --manifest golden/served/manifest.json --require-revision
    python3 -I scripts/golden-bytes.py manifest-check --manifest golden/served/manifest.json
    python3 -I scripts/golden-bytes.py selftest

`verify` exits 1 on any drift and names the target; `manifest-check` and `selftest` are offline
(the self-test serves its own fixtures on 127.0.0.1).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import socket
import sys
import tempfile
import threading
import uuid
from dataclasses import dataclass
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen

SCHEMA = "conveyor-golden-bytes/v1"
STAMP_PATH = "/design/data/snapshot.js"
USER_AGENT = "conveyor-golden-bytes/1"
SHA_RE = re.compile(r"^[0-9a-f]{40,64}$")

# The typed exclusions every manifest carries. A field is either normalised before hashing
# (`normalised`) or declared outside the byte set (`not-a-target` / `not-compared`) with why.
EXCLUSIONS = (
    {
        "field": "request_id",
        "scope": "problem+json bodies",
        "kind": "normalised",
        "reason": "a per-request UUID minted by crates/api/src/request_id.rs; it differs on "
        "every request and is dropped before hashing",
    },
    {
        "field": STAMP_PATH,
        "scope": "target set",
        "kind": "not-a-target",
        "reason": "the live record snapshot (~19 MB) changes on publish and live activity; it "
        "is read only to name the deployed revision",
    },
    {
        "field": "every response header except content-type",
        "scope": "response headers",
        "kind": "not-compared",
        "reason": "date, x-request-id, cf-ray, x-envoy-upstream-service-time and the other edge "
        "headers are transport metadata, not served bytes; status and content-type are compared",
    },
)


@dataclass(frozen=True)
class Target:
    name: str
    path: str
    status: int
    content_type: str
    canonicalisation: str  # "raw" | "json-drop-request-id"


TARGETS = (
    # Public, read-only, GET only. A target added here must stay unauthenticated and
    # side-effect free: the verifier sends it to whatever URL it is pointed at.
    Target("health", "/health", 200, "application/json", "raw"),
    Target(
        "actions-unauthorised",
        "/api/actions",
        401,
        "application/problem+json",
        "json-drop-request-id",
    ),
    Target(
        "unknown-route",
        "/api/conveyor-golden-unknown",
        404,
        "application/problem+json",
        "json-drop-request-id",
    ),
    Target("design-index", "/design/", 200, "text/html; charset=utf-8", "raw"),
)


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def base_of(url: str) -> str:
    return url.rstrip("/")


def fetch(url: str, timeout: float = 60.0) -> tuple[int, str, bytes]:
    """GET `url`; an HTTP error status is a response, not an exception."""
    request = Request(url, method="GET", headers={"accept": "*/*", "user-agent": USER_AGENT})
    try:
        with urlopen(request, timeout=timeout) as response:
            return response.status, response.headers.get("content-type", ""), response.read()
    except HTTPError as error:
        return error.code, error.headers.get("content-type", ""), error.read()
    except (URLError, OSError) as error:
        raise RuntimeError(f"GET {url} failed: {error}") from error


def canonicalise(target: Target, body: bytes) -> bytes:
    """The bytes the manifest hashes: raw, or the JSON with the per-request id dropped."""
    if target.canonicalisation == "raw":
        return body
    document = json.loads(body.decode("utf-8"))
    if isinstance(document, dict):
        document.pop("request_id", None)
    return json.dumps(document, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode(
        "utf-8"
    )


def live_revision(base_url: str) -> dict:
    """The deployed revision, from the live snapshot stamp's top-level JSON."""
    _, _, body = fetch(f"{base_url}{STAMP_PATH}", timeout=120.0)
    text = body.decode("utf-8", "replace")
    start, end = text.find("{"), text.rfind("}")
    if start < 0 or end <= start:
        raise RuntimeError(f"{STAMP_PATH} carries no JSON object")
    stamp = json.loads(text[start : end + 1])
    revision = {
        "git_sha": str(stamp.get("git_sha") or ""),
        "deployed_at": str(stamp.get("deployed_at") or ""),
        "source": STAMP_PATH,
    }
    if not SHA_RE.match(revision["git_sha"]) or not revision["deployed_at"]:
        raise RuntimeError(f"{STAMP_PATH} carries no usable git_sha/deployed_at stamp")
    return revision


def capture(base_url: str) -> dict[str, tuple[dict, bytes]]:
    """Every target, canonically captured: name -> (row without sha, canonical bytes)."""
    captured: dict[str, tuple[dict, bytes]] = {}
    problems: list[str] = []
    for target in TARGETS:
        try:
            status, content_type, body = fetch(f"{base_url}{target.path}")
        except RuntimeError as error:
            problems.append(str(error))
            continue
        if status != target.status:
            problems.append(f"{target.name}: expected {target.status}, got {status}")
            continue
        if content_type != target.content_type:
            problems.append(
                f"{target.name}: expected content-type {target.content_type!r}, got {content_type!r}"
            )
            continue
        canonical = canonicalise(target, body)
        captured[target.name] = (
            {
                "name": target.name,
                "method": "GET",
                "path": target.path,
                "status": status,
                "content_type": content_type,
                "canonicalisation": target.canonicalisation,
            },
            canonical,
        )
    if problems:
        raise RuntimeError("; ".join(problems))
    return captured


def load_manifest(path: Path) -> dict:
    document = json.loads(path.read_text(encoding="utf-8"))
    if document.get("schema") != SCHEMA:
        raise RuntimeError(f"{path}: schema is {document.get('schema')!r}, expected {SCHEMA!r}")
    return document


def generate(base_url: str, out: Path) -> int:
    base = base_of(base_url)
    try:
        revision = live_revision(base)
        captured = capture(base)
    except RuntimeError as error:
        print(f"generate: FAIL {error}", file=sys.stderr)
        return 1
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    for name, (row, canonical) in captured.items():
        body_file = f"{name}.body"
        (out / body_file).write_bytes(canonical)
        row.update(
            {
                "body_file": body_file,
                "bytes": len(canonical),
                "sha256": sha256(canonical),
            }
        )
        rows.append(row)
        print(f"generate: {name} {row['status']} {row['bytes']}B sha256={row['sha256'][:16]}…")
    manifest = {
        "schema": SCHEMA,
        "base_url": base,
        "revision": revision,
        "generated_by": "scripts/golden-bytes.py generate",
        "targets": rows,
        "excluded": list(EXCLUSIONS),
    }
    (out / "manifest.json").write_text(
        json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    print(
        f"generate: wrote {out}/manifest.json at revision {revision['git_sha']} "
        f"({revision['deployed_at']})"
    )
    return 0


def verify(base_url: str, manifest_path: Path, require_revision: bool) -> int:
    base = base_of(base_url)
    try:
        manifest = load_manifest(manifest_path)
        captured = capture(base)
    except (RuntimeError, OSError, json.JSONDecodeError) as error:
        print(f"verify: FAIL {error}", file=sys.stderr)
        return 1
    failures: list[str] = []
    expected = {row["name"]: row for row in manifest.get("targets", [])}
    for name in sorted(set(expected) | set(captured)):
        if name not in captured:
            failures.append(f"{name}: not captured (absent or failing)")
            continue
        if name not in expected:
            failures.append(f"{name}: captured but not in the manifest")
            continue
        row, canonical = captured[name]
        want = expected[name]
        if row["status"] != want["status"]:
            failures.append(f"{name}: status {row['status']} != {want['status']}")
        elif row["content_type"] != want["content_type"]:
            failures.append(f"{name}: content-type {row['content_type']!r} != {want['content_type']!r}")
        elif sha256(canonical) != want["sha256"]:
            failures.append(
                f"{name}: body drift sha256={sha256(canonical)} != {want['sha256']} "
                f"({len(canonical)}B vs {want['bytes']}B)"
            )
        else:
            print(f"verify: {name} MATCH sha256={want['sha256'][:16]}…")
    revision = manifest.get("revision", {})
    try:
        live = live_revision(base)
    except RuntimeError as error:
        failures.append(str(error))
        live = {}
    if live:
        if live["git_sha"] != revision.get("git_sha"):
            message = (
                f"revision moved: manifest {revision.get('git_sha')} != live {live['git_sha']}"
            )
            if require_revision:
                failures.append(message)
            else:
                print(f"verify: WARNING {message} (pass --require-revision to fail on it)")
        else:
            print(f"verify: revision {live['git_sha']} ({live['deployed_at']}) as named")
    if failures:
        for failure in failures:
            print(f"verify: FAIL {failure}", file=sys.stderr)
        return 1
    print("verify: PASS every canonical byte matches the checked-in manifest")
    return 0


def manifest_check(manifest_path: Path) -> int:
    try:
        manifest = load_manifest(manifest_path)
    except (RuntimeError, OSError, json.JSONDecodeError) as error:
        print(f"manifest-check: FAIL {error}", file=sys.stderr)
        return 1
    gaps: list[str] = []
    revision = manifest.get("revision", {})
    if not SHA_RE.match(str(revision.get("git_sha") or "")):
        gaps.append("revision.git_sha is not a commit sha")
    if not revision.get("deployed_at"):
        gaps.append("revision.deployed_at is empty")
    rows = manifest.get("targets") or []
    if not rows:
        gaps.append("no targets")
    directory = manifest_path.parent
    for row in rows:
        body_path = directory / str(row.get("body_file") or "")
        if not row.get("body_file") or not body_path.is_file():
            gaps.append(f"{row.get('name')}: body file missing")
            continue
        body = body_path.read_bytes()
        if sha256(body) != row.get("sha256"):
            gaps.append(f"{row.get('name')}: body sha256 does not match the manifest")
        if len(body) != row.get("bytes"):
            gaps.append(f"{row.get('name')}: body length does not match the manifest")
    excluded = manifest.get("excluded") or []
    if not excluded:
        gaps.append("no typed exclusions")
    for exclusion in excluded:
        if not all(exclusion.get(key) for key in ("field", "scope", "kind", "reason")):
            gaps.append(f"exclusion {exclusion!r} lacks a typed field/scope/kind/reason")
    if gaps:
        for gap in gaps:
            print(f"manifest-check: FAIL {gap}", file=sys.stderr)
        return 1
    print(
        f"manifest-check: PASS {len(rows)} targets, revision {revision['git_sha']}, "
        f"{len(excluded)} typed exclusions"
    )
    return 0


# ── the offline self-test: a local fixture server proves generate, verify and the drift arm ──


class Fixture:
    """The mutable fixture state the handler serves; `mutate` changes one served byte."""

    git_sha = "d6b669f44f711bb9d788ce4fa341f1075b759f7a"
    deployed_at = "2026-12-11T20:13:09Z"
    design = b"<!doctype html><title>fixture</title><p>golden</p>"
    mutate = False


class FixtureHandler(BaseHTTPRequestHandler):
    def log_message(self, *args: object) -> None:  # keep the self-test output clean
        pass

    def do_GET(self) -> None:  # noqa: N802 — HTTP verb
        path = self.path
        if path == "/health":
            self.reply(200, "application/json", b'{"status":"ok"}')
        elif path == "/api/actions":
            self.problem(401, "Unauthorized", "unauthorized", "authentication required", path)
        elif path == "/api/conveyor-golden-unknown":
            self.problem(404, "Not Found", "not_found", f"no route for GET {path}", path)
        elif path == "/design/":
            body = Fixture.design
            if Fixture.mutate:
                body = body[:-1] + b"!"
            self.reply(200, "text/html; charset=utf-8", body)
        elif path == STAMP_PATH:
            stamp = {
                "git_sha": Fixture.git_sha,
                "deployed_at": Fixture.deployed_at,
                "generated_at": "2026-12-11T21:00:00+00:00",
            }
            self.reply(
                200,
                "application/javascript; charset=utf-8",
                f"window.CONVEYOR_SNAPSHOT = {json.dumps(stamp)};".encode(),
            )
        else:
            self.problem(404, "Not Found", "not_found", f"no route for GET {path}", path)

    def problem(self, status: int, title: str, kind: str, detail: str, path: str) -> None:
        body = {
            "detail": detail,
            "instance": path,
            "request_id": str(uuid.uuid4()),  # fresh every call, exactly like the real route
            "status": status,
            "title": title,
            "type": kind,
        }
        self.reply(status, "application/problem+json", json.dumps(body).encode())

    def reply(self, status: int, content_type: str, body: bytes) -> None:
        self.send_response(status)
        self.send_header("content-type", content_type)
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def selftest() -> int:
    server = ThreadingHTTPServer(("127.0.0.1", 0), FixtureHandler)
    server.daemon_threads = True
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    base = f"http://127.0.0.1:{server.server_address[1]}"
    checks: list[tuple[str, bool]] = []
    try:
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            manifest_path = out / "manifest.json"
            checks.append(("generate exits 0", generate(base, out) == 0))
            manifest = json.loads(manifest_path.read_text())
            checks.append(("generate names the fixture revision", manifest["revision"]["git_sha"] == Fixture.git_sha))
            checks.append(("generate writes every target", len(manifest["targets"]) == len(TARGETS)))
            checks.append(("generate types every exclusion", len(manifest["excluded"]) == len(EXCLUSIONS)))
            checks.append(
                (
                    "the request_id is dropped and the rest kept",
                    b"request_id" not in (out / "actions-unauthorised.body").read_bytes(),
                )
            )
            checks.append(("manifest-check passes", manifest_check(manifest_path) == 0))
            checks.append(
                (
                    "verify passes across per-request request_ids",
                    verify(base, manifest_path, require_revision=True) == 0,
                )
            )
            Fixture.mutate = True
            checks.append(("a one-byte drift fails verify", verify(base, manifest_path, False) == 1))
            Fixture.mutate = False
            checks.append(("verify recovers on the same bytes", verify(base, manifest_path, False) == 0))
            # A moved revision is a warning by default and a failure under --require-revision.
            Fixture.git_sha = "0" * 40
            checks.append(("a moved revision warns by default", verify(base, manifest_path, False) == 0))
            checks.append(("a moved revision fails under --require-revision", verify(base, manifest_path, True) == 1))
            Fixture.git_sha = "d6b669f44f711bb9d788ce4fa341f1075b759f7a"
            # An offline body edit is refused without any network call.
            body_path = out / "health.body"
            original = body_path.read_bytes()
            body_path.write_bytes(original + b" ")
            checks.append(("manifest-check refuses an edited body", manifest_check(manifest_path) == 1))
            body_path.write_bytes(original)
            checks.append(("manifest-check recovers", manifest_check(manifest_path) == 0))
    finally:
        server.shutdown()
        server.server_close()
    failed = [name for name, ok in checks if not ok]
    for name, ok in checks:
        print(f"selftest: {'PASS' if ok else 'FAIL'} {name}")
    if failed:
        print(f"selftest: FAIL {len(failed)} of {len(checks)} checks", file=sys.stderr)
        return 1
    print(f"selftest: PASS {len(checks)} checks")
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    generator = commands.add_parser("generate", help="capture the canonical bytes and write the manifest")
    generator.add_argument("--base-url", required=True)
    generator.add_argument("--out", type=Path, required=True)
    verifier = commands.add_parser("verify", help="fail on any served-byte drift")
    verifier.add_argument("--base-url", required=True)
    verifier.add_argument("--manifest", type=Path, required=True)
    verifier.add_argument("--require-revision", action="store_true")
    checker = commands.add_parser("manifest-check", help="offline: bodies match their manifest hashes")
    checker.add_argument("--manifest", type=Path, required=True)
    commands.add_parser("selftest", help="offline fixture proof of generate, verify and the drift arm")
    args = parser.parse_args(argv)
    if args.command == "generate":
        return generate(args.base_url, args.out)
    if args.command == "verify":
        return verify(args.base_url, args.manifest, args.require_revision)
    if args.command == "manifest-check":
        return manifest_check(args.manifest)
    return selftest()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
