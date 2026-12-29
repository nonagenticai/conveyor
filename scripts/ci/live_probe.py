#!/usr/bin/env python3
"""Produce a `live-probe/v1` receipt from a real probe of a live surface (B3).

`scripts/verify-project.py` (`evaluate_live_probe`) and `scripts/ci/claim_truth.py`
(`_live_probe_receipt_problem`) accept a behavioural check only when a receipt proves a
probe was actually taken at the snapshot commit: `proven: true`, a 40-hex `commit`, a
`snapshot.git_sha`, a non-empty `read_back`, the probed `surface`/`url`, the `scenario_keys`
it covers and the scratch `tenant` it ran on. No producer existed, so there were zero
`live-probe.json` receipts in the tree.

This script is that producer. It probes one URL, records what the surface actually
returned (status, content type, body prefix) and writes the receipt to
`docs/evidence/rework/<KEY>/live-probe.json`.

- A 2xx response with a non-empty body (and, when `--expect-status` is given, that exact
  status) is `proven: true` and exit 0.
- Anything else (non-2xx, empty body, connection error, timeout) writes `proven: false`
  with `status: "failed"` and exits 1 — the receipt records the failure honestly, it is
  never fabricated into a pass.
- `--tenant nonagentic` is refused (exit 2, nothing written): a probe must run on a scratch
  tenant, never the programme tenant.
- Invalid inputs (bad URL, non-40-hex sha, bad scenario key) exit 2 and write nothing.

The probe itself is stdlib-only (`urllib.request`); the offline fixture
(`scripts/ci/tests/evidence_producers.sh B3.1/B3.2`) drives it against a local HTTP server.
"""

from __future__ import annotations

import argparse
import datetime
import json
import re
import sys
import urllib.error
import urllib.request
from pathlib import Path

SCHEMA = "live-probe/v1"
PROGRAMME_TENANT = "nonagentic"
HEX40 = re.compile(r"^[0-9a-f]{40}$")
KEY_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]*$")
VERIFY_ID_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._:/-]*$")
MAX_BODY_CHARS = 4000
DEFAULT_TIMEOUT = 15.0
# The public edge refuses the default Python-urllib User-Agent (Cloudflare 1010); name the client.
DEFAULT_USER_AGENT = "conveyor-live-probe/1"


def snapshot_sha_from_tree(tree_root: Path) -> str:
    """The design-pack snapshot `git_sha` the receipt binds to, or '' when absent."""
    manifest = tree_root / "docs" / "design" / "data" / "manifest.json"
    if not manifest.is_file():
        return ""
    try:
        document = json.loads(manifest.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError):
        return ""
    if not isinstance(document, dict):
        return ""
    return str(document.get("git_sha") or "").strip()


def validate_inputs(
    *,
    project: str,
    url: str,
    scenario_keys: list[str],
    tenant: str,
    snapshot_sha: str,
    commit: str,
) -> list[str]:
    """Everything wrong with the producer's inputs; empty when the probe may run."""
    problems: list[str] = []
    if not KEY_RE.fullmatch(str(project or "")):
        problems.append(f"project {project!r} is not a valid manifest key")
    if not re.match(r"^https?://[^\s/]+", str(url or "")):
        problems.append(f"url {url!r} is not an http(s) URL")
    if not scenario_keys:
        problems.append("at least one --scenario-key is required")
    for key in scenario_keys:
        if not VERIFY_ID_RE.fullmatch(str(key or "")):
            problems.append(f"scenario key {key!r} is not a valid @verify id")
    if not str(tenant or "").strip():
        problems.append("a scratch --tenant is required")
    elif str(tenant).strip() == PROGRAMME_TENANT:
        problems.append(
            f"tenant {PROGRAMME_TENANT!r} is the programme tenant: probe a scratch tenant"
        )
    if not HEX40.fullmatch(str(snapshot_sha or "")):
        problems.append(f"snapshot sha {snapshot_sha!r} is not a 40-hex commit")
    if not HEX40.fullmatch(str(commit or "")):
        problems.append(f"commit {commit!r} is not a 40-hex commit")
    return problems


def build_receipt(
    *,
    project: str,
    url: str,
    method: str,
    tenant: str,
    scenario_keys: list[str],
    snapshot_sha: str,
    commit: str,
    http_status: int | None,
    content_type: str,
    body: str,
    error: str | None,
    probed_at: str,
) -> dict:
    """The `live-probe/v1` document for one probe outcome (pure; no I/O)."""
    body_text = body if isinstance(body, str) else ""
    status_ok = isinstance(http_status, int) and 200 <= http_status < 300
    proven = error is None and status_ok and bool(body_text.strip())
    return {
        "schema": SCHEMA,
        "project": project,
        "commit": commit,
        "head_sha": commit,
        "snapshot": {"git_sha": snapshot_sha},
        "surface": url,
        "url": url,
        "method": method,
        "tenant": tenant,
        "scenario_keys": list(scenario_keys),
        "proven": proven,
        "status": "passed" if proven else "failed",
        "http_status": http_status,
        "error": error,
        "read_back": {
            "status": http_status,
            "content_type": content_type,
            "body": body_text[:MAX_BODY_CHARS],
        },
        "probed_at": probed_at,
    }


def probe_url(
    url: str,
    *,
    method: str = "GET",
    headers: dict[str, str] | None = None,
    timeout: float = DEFAULT_TIMEOUT,
) -> dict:
    """Issue one HTTP request and report exactly what came back (never raises on HTTP)."""
    request_headers = dict(headers or {})
    if not any(key.lower() == "user-agent" for key in request_headers):
        request_headers["User-Agent"] = DEFAULT_USER_AGENT
    request = urllib.request.Request(url, method=method, headers=request_headers)
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            raw = response.read(MAX_BODY_CHARS * 4)
            charset = response.headers.get_content_charset() or "utf-8"
            body = raw.decode(charset, "replace")
            return {
                "http_status": int(response.status),
                "content_type": str(response.headers.get("Content-Type") or ""),
                "body": body,
                "error": None,
            }
    except urllib.error.HTTPError as error:
        try:
            raw = error.read(MAX_BODY_CHARS * 4)
            body = raw.decode("utf-8", "replace")
        except OSError:
            body = ""
        return {
            "http_status": int(error.code),
            "content_type": str(error.headers.get("Content-Type") or "") if error.headers else "",
            "body": body,
            "error": f"HTTP {error.code}",
        }
    except (urllib.error.URLError, OSError, ValueError) as error:
        return {
            "http_status": None,
            "content_type": "",
            "body": "",
            "error": f"{type(error).__name__}: {error}",
        }


def receipt_path(tree_root: Path, project: str) -> Path:
    return tree_root / "docs" / "evidence" / "rework" / project / "live-probe.json"


def _parse_headers(items: list[str]) -> tuple[dict[str, str], list[str]]:
    headers: dict[str, str] = {}
    problems: list[str] = []
    for item in items or []:
        name, sep, value = str(item).partition(":")
        if not sep or not name.strip():
            problems.append(f"header {item!r} is not 'Name: value'")
            continue
        headers[name.strip()] = value.strip()
    return headers, problems


def self_test() -> int:
    """Pure checks on the receipt shape (no network)."""
    sha = "a" * 40
    good = build_receipt(
        project="FIXTURE",
        url="http://127.0.0.1:1/ok",
        method="GET",
        tenant="scratch-fixture",
        scenario_keys=["FIX.B3.1"],
        snapshot_sha=sha,
        commit=sha,
        http_status=200,
        content_type="application/json",
        body='{"status":"ok"}',
        error=None,
        probed_at="2026-12-27T00:00:00Z",
    )
    bad = build_receipt(
        project="FIXTURE",
        url="http://127.0.0.1:1/ok",
        method="GET",
        tenant="scratch-fixture",
        scenario_keys=["FIX.B3.1"],
        snapshot_sha=sha,
        commit=sha,
        http_status=503,
        content_type="text/plain",
        body="down",
        error="HTTP 503",
        probed_at="2026-12-27T00:00:00Z",
    )
    problems: list[str] = []
    if good["proven"] is not True or good["status"] != "passed":
        problems.append("a 2xx probe with a body must be proven")
    if bad["proven"] is not False or bad["status"] != "failed":
        problems.append("a non-2xx probe must not be proven")
    if not good["read_back"] or good["read_back"]["status"] != 200:
        problems.append("the receipt must record its read_back")
    refusal = validate_inputs(
        project="FIXTURE",
        url="http://127.0.0.1:1/ok",
        scenario_keys=["FIX.B3.1"],
        tenant=PROGRAMME_TENANT,
        snapshot_sha=sha,
        commit=sha,
    )
    if not refusal:
        problems.append("the programme tenant must be refused")
    for problem in problems:
        print(f"live_probe self-test FAIL: {problem}", file=sys.stderr)
    if not problems:
        print("live_probe self-test ok")
    return 1 if problems else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Probe a live surface and write a live-probe/v1 receipt"
    )
    parser.add_argument("--project", required=False, help="manifest key the receipt is for")
    parser.add_argument("--url", help="the live surface URL to probe")
    parser.add_argument(
        "--scenario-key",
        action="append",
        default=[],
        dest="scenario_keys",
        help="the @verify scenario key this probe exercises (repeatable)",
    )
    parser.add_argument("--tenant", help="the scratch tenant the probe ran on")
    parser.add_argument("--commit", default="", help="commit the probe was taken at (default: snapshot sha)")
    parser.add_argument("--snapshot-sha", default="", help="design-pack snapshot git_sha (default: manifest.json)")
    parser.add_argument("--method", default="GET")
    parser.add_argument("--header", action="append", default=[], help="request header 'Name: value' (repeatable)")
    parser.add_argument("--expect-status", type=int, default=None)
    parser.add_argument("--timeout", type=float, default=DEFAULT_TIMEOUT)
    parser.add_argument("--tree-root", type=Path, default=Path.cwd())
    parser.add_argument("--out", type=Path, default=None)
    parser.add_argument("--probed-at", default="")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    if not args.project or not args.url:
        print("live_probe: --project and --url are required", file=sys.stderr)
        return 2
    tree_root = args.tree_root.resolve()
    snapshot_sha = str(args.snapshot_sha or "").strip() or snapshot_sha_from_tree(tree_root)
    commit = str(args.commit or "").strip() or snapshot_sha
    headers, header_problems = _parse_headers(args.header)
    problems = header_problems + validate_inputs(
        project=args.project,
        url=args.url,
        scenario_keys=args.scenario_keys,
        tenant=str(args.tenant or ""),
        snapshot_sha=snapshot_sha,
        commit=commit,
    )
    if problems:
        for problem in problems:
            print(f"live_probe: {problem}", file=sys.stderr)
        return 2
    outcome = probe_url(
        args.url, method=args.method, headers=headers, timeout=args.timeout
    )
    if args.expect_status is not None and outcome["http_status"] != args.expect_status:
        outcome["error"] = (
            f"expected HTTP {args.expect_status}, got {outcome['http_status']}"
        )
    probed_at = args.probed_at or datetime.datetime.now(datetime.timezone.utc).strftime(
        "%Y-%m-%dT%H:%M:%SZ"
    )
    receipt = build_receipt(
        project=args.project,
        url=args.url,
        method=args.method,
        tenant=str(args.tenant).strip(),
        scenario_keys=list(args.scenario_keys),
        snapshot_sha=snapshot_sha,
        commit=commit,
        http_status=outcome["http_status"],
        content_type=outcome["content_type"],
        body=outcome["body"],
        error=outcome["error"],
        probed_at=probed_at,
    )
    out_path = args.out if args.out is not None else receipt_path(tree_root, args.project)
    out_path = out_path if out_path.is_absolute() else (tree_root / out_path)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(receipt, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    if receipt["proven"]:
        print(
            f"live_probe: {args.project} proven at {args.url} (HTTP {receipt['http_status']}) "
            f"commit {commit} -> {out_path}"
        )
        return 0
    reason = receipt["error"] or f"HTTP {receipt['http_status']} with empty body"
    print(
        f"live_probe: {args.project} NOT proven at {args.url}: {reason} -> {out_path}",
        file=sys.stderr,
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
