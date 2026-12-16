#!/usr/bin/env python3
"""Book-fulfillment parity harness — offline against recorded fixtures, or a live read-only probe.

The Stage 8 parity checklist names nine endpoint families that `book-fulfillment` serves today:
`POST /api/requests`, `GET/POST /api/downloads/*`, `GET /api/languages`, `GET /api/stats`,
`GET /admin/requests` and `POST /internal/interview-event`. This harness records their current
behaviour as JSON fixtures under `fixtures/book-fulfillment/` and checks the fixture set offline.

    python3 -I scripts/book_parity_probe.py --check
    python3 -I scripts/book_parity_probe.py --record https://book-fulfillment.example
    python3 -I scripts/book_parity_probe.py --record http://... --admin-token T --probe-email you@example.com

`--check` (the default) never opens a socket: it validates the recorded fixtures, their endpoint
coverage, and every parity invariant the deletion gate asserts (non-mutating read, atomic
consume, second consume refused, expired refused, audio non-consuming, 8 editions with presence,
public counters without PII, admin last_email_error, idempotent interview event). `--record`
probes the live service read-only unless an explicit `--probe-email` / `--internal-token` /
`--request-id` opts into a mutating endpoint.

Python 3 stdlib only.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import pathlib
import sys
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
FIXTURE_DIR = ROOT / "fixtures" / "book-fulfillment"
SCHEMA = "book-fulfillment-parity/v1"
LANG_CODES = ["en", "nl", "pl", "fr", "es", "de", "ar", "he"]

REQUIRED_CASES = {
    "POST /api/requests": [
        "invalid_json",
        "invalid_email",
        "invalid_language",
        "issued",
        "duplicate_within_10m",
        "waitlist_edition_not_ready",
        "waitlist_duplicate",
        "rate_limited",
        "storage_unavailable",
    ],
    "GET/POST /api/downloads/*": [
        "get_issued",
        "get_consumed",
        "get_expired",
        "get_unknown",
        "consume_ok",
        "consume_second_refused",
        "consume_expired_refused",
        "consume_epub_not_ready",
        "file_stream_epub",
        "file_stream_expired_handle",
        "audio_ready_existing_token",
        "audio_not_ready_existing_token",
        "audio_expired_token",
        "get_issued_after_audio_mint",
    ],
    "GET /api/languages": ["languages_list"],
    "GET /api/stats": ["stats_public_counters"],
    "GET /admin/requests": [
        "unauthorized",
        "invalid_language_filter",
        "invalid_state_filter",
        "rows_include_last_email_error",
    ],
    "POST /internal/interview-event": [
        "unconfigured",
        "unauthorized",
        "invalid_request_id",
        "invalid_event",
        "invalid_event_key",
        "unknown_request",
        "complete_recorded",
        "complete_deduped",
    ],
}

ENDPOINT_FAMILIES = [
    ("POST /api/requests", "POST", lambda p: p == "/api/requests"),
    ("GET /api/downloads/:token", "GET", lambda p: p.startswith("/api/downloads/") and not p.startswith("/api/downloads/file")),
    ("POST /api/downloads/:token/consume", "POST", lambda p: p.startswith("/api/downloads/") and p.endswith("/consume")),
    ("GET /api/downloads/file?h=", "GET", lambda p: p.startswith("/api/downloads/file")),
    ("POST /api/downloads/:token/audio", "POST", lambda p: p.startswith("/api/downloads/") and p.endswith("/audio")),
    ("GET /api/languages", "GET", lambda p: p == "/api/languages"),
    ("GET /api/stats", "GET", lambda p: p == "/api/stats"),
    ("GET /admin/requests", "GET", lambda p: p.startswith("/admin/requests")),
    ("POST /internal/interview-event", "POST", lambda p: p == "/internal/interview-event"),
]


def has_key_recursive(value: object, key: str) -> bool:
    if isinstance(value, dict):
        if key in value:
            return True
        return any(has_key_recursive(v, key) for v in value.values())
    if isinstance(value, list):
        return any(has_key_recursive(v, key) for v in value)
    return False


def load_fixtures(directory: pathlib.Path) -> tuple[list[tuple[pathlib.Path, dict]], list[str]]:
    failures: list[str] = []
    loaded: list[tuple[pathlib.Path, dict]] = []
    if not directory.is_dir():
        return [], [f"fixture directory {directory} does not exist"]
    for path in sorted(directory.glob("*.json")):
        try:
            document = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            failures.append(f"{path.name}: invalid JSON ({error})")
            continue
        if document.get("schema") != SCHEMA:
            failures.append(f"{path.name}: schema is {document.get('schema')!r}, expected {SCHEMA!r}")
        if not isinstance(document.get("cases"), list) or not document["cases"]:
            failures.append(f"{path.name}: cases must be a non-empty array")
        loaded.append((path, document))
    return loaded, failures


def cases_by_name(loaded: list[tuple[pathlib.Path, dict]]) -> dict[str, dict]:
    import collections

    counts: collections.Counter[str] = collections.Counter()
    for _, document in loaded:
        for case in document.get("cases", []):
            if "name" in case:
                counts[case["name"]] += 1
    out: dict[str, dict] = {}
    for path, document in loaded:
        for case in document.get("cases", []):
            if "name" in case:
                key = f"{path.stem}:{case['name']}" if counts[case["name"]] > 1 else case["name"]
                out[key] = case
    return out


def validate(loaded: list[tuple[pathlib.Path, dict]]) -> list[str]:
    failures: list[str] = []
    all_cases: list[dict] = []
    for path, document in loaded:
        for index, case in enumerate(document.get("cases", [])):
            if "request" not in case or "response" not in case:
                failures.append(f"{path.name}#{index}: a case needs request and response")
                continue
            request = case["request"]
            if not isinstance(request.get("method"), str) or not isinstance(request.get("path"), str):
                failures.append(f"{path.name}#{index}: request needs method and path")
            if not isinstance(case["response"].get("status"), int):
                failures.append(f"{path.name}#{index}: response.status must be an integer")
            all_cases.append(case)

    # Every endpoint family in the parity checklist must have at least one recorded case.
    for label, method, predicate in ENDPOINT_FAMILIES:
        if not any(
            case["request"].get("method") == method and predicate(case["request"].get("path", ""))
            for case in all_cases
        ):
            failures.append(f"endpoint coverage: no recorded case for {label}")

    # Required named scenarios per fixture family.
    by_name = cases_by_name(loaded)
    family_stems = {
        "GET /admin/requests": "admin_requests",
        "POST /internal/interview-event": "interview_event",
    }
    for family, names in REQUIRED_CASES.items():
        stem = family_stems.get(family)
        for name in names:
            if name in by_name:
                continue
            if stem and f"{stem}:{name}" in by_name:
                continue
            failures.append(f"{family}: recorded case {name!r} is missing")

    # Languages: eight editions, each with readiness, public response has no PII.
    languages = by_name.get("languages_list", {}).get("response", {})
    if languages.get("status") != 200:
        failures.append("languages_list: status is not 200")
    langs = languages.get("body", {}).get("languages", [])
    if [row.get("code") for row in langs] != LANG_CODES:
        failures.append(f"languages_list: expected the eight codes {LANG_CODES}, got {[r.get('code') for r in langs]}")
    for row in langs:
        if not isinstance(row.get("ready"), bool):
            failures.append(f"languages_list: edition {row.get('code')} has no boolean ready presence")
        if not all(isinstance(row.get(field), str) and row[field] for field in ("label", "native", "flag", "dir", "cta")):
            failures.append(f"languages_list: edition {row.get('code')} is missing display metadata")
    if has_key_recursive(languages.get("body", {}), "email"):
        failures.append("languages_list: public response carries an email field")

    # Stats: aggregate counters, no PII.
    stats = by_name.get("stats_public_counters", {}).get("response", {})
    if stats.get("status") != 200:
        failures.append("stats_public_counters: status is not 200")
    totals = stats.get("body", {}).get("totals", {})
    for key in ("requests", "downloads", "audiobook_downloads", "interviews"):
        if not isinstance(totals.get(key), int):
            failures.append(f"stats_public_counters: totals.{key} is not an integer")
    if has_key_recursive(stats.get("body", {}), "email"):
        failures.append("stats_public_counters: public counters carry an email field")
    if has_key_recursive(stats.get("body", {}), "reader"):
        failures.append("stats_public_counters: public counters carry reader PII")

    # Requests: dedupe, waitlist, caps.
    def response_status(name: str) -> int | None:
        return by_name.get(name, {}).get("response", {}).get("status")

    if response_status("invalid_email") != 400:
        failures.append("invalid_email: expected 400")
    if response_status("invalid_language") != 400:
        failures.append("invalid_language: expected 400")
    if by_name.get("issued", {}).get("response", {}).get("body", {}).get("ok") is not True:
        failures.append("issued: expected ok true")
    duplicate = by_name.get("duplicate_within_10m", {}).get("response", {})
    if duplicate.get("status") != 200 or duplicate.get("body", {}).get("duplicate") is not True:
        failures.append("duplicate_within_10m: expected 200 duplicate true")
    waitlist = by_name.get("waitlist_edition_not_ready", {}).get("response", {})
    if waitlist.get("status") != 200 or waitlist.get("body", {}).get("state") != "waitlist":
        failures.append("waitlist_edition_not_ready: expected 200 state waitlist")
    wait_dup = by_name.get("waitlist_duplicate", {}).get("response", {}).get("body", {})
    if wait_dup.get("state") != "waitlist" or wait_dup.get("duplicate") is not True:
        failures.append("waitlist_duplicate: expected state waitlist duplicate true")
    if response_status("rate_limited") != 429:
        failures.append("rate_limited: expected 429")
    if response_status("storage_unavailable") != 503:
        failures.append("storage_unavailable: expected 503")

    # Downloads: non-mutating read, atomic consume, second/expired refused, signed handle, audio.
    def body(name: str) -> dict:
        return by_name.get(name, {}).get("response", {}).get("body", {})

    if body("get_issued").get("state") != "issued":
        failures.append("get_issued: expected state issued")
    if response_status("get_consumed") != 410 or body("get_consumed").get("state") != "consumed":
        failures.append("get_consumed: expected 410 state consumed")
    if response_status("get_expired") != 410 or body("get_expired").get("state") != "expired":
        failures.append("get_expired: expected 410 state expired")
    if response_status("get_unknown") != 410:
        failures.append("get_unknown: expected 410")
    consume = by_name.get("consume_ok", {}).get("response", {})
    if consume.get("status") != 200 or consume.get("body", {}).get("state") != "consumed":
        failures.append("consume_ok: expected 200 state consumed")
    url = consume.get("body", {}).get("download_url", "")
    if "h=" not in url:
        failures.append("consume_ok: download_url carries no signed handle")
    if consume.get("body", {}).get("filename") != "common-practice-en.epub":
        failures.append("consume_ok: unexpected filename")
    if response_status("consume_second_refused") != 410:
        failures.append("consume_second_refused: expected 410")
    if response_status("consume_expired_refused") != 410:
        failures.append("consume_expired_refused: expected 410")
    not_ready = by_name.get("consume_epub_not_ready", {}).get("response", {})
    if not_ready.get("status") != 200 or not_ready.get("body", {}).get("state") != "not_ready":
        failures.append("consume_epub_not_ready: expected 200 state not_ready")
    stream = by_name.get("file_stream_epub", {}).get("response", {})
    headers = {k.lower(): v for k, v in stream.get("headers", {}).items()}
    if stream.get("status") != 200 or headers.get("content-type") != "application/epub+zip":
        failures.append("file_stream_epub: expected 200 application/epub+zip")
    if "attachment" not in headers.get("content-disposition", ""):
        failures.append("file_stream_epub: expected attachment content-disposition")
    if response_status("file_stream_expired_handle") != 410:
        failures.append("file_stream_expired_handle: expected 410")
    audio = by_name.get("audio_ready_existing_token", {}).get("response", {})
    if audio.get("status") != 200 or audio.get("body", {}).get("state") != "ready":
        failures.append("audio_ready_existing_token: expected 200 state ready")
    if "h=" not in audio.get("body", {}).get("audio_download_url", ""):
        failures.append("audio_ready_existing_token: audio_download_url carries no signed handle")
    audio_not_ready = by_name.get("audio_not_ready_existing_token", {}).get("response", {})
    if audio_not_ready.get("status") != 200 or audio_not_ready.get("body", {}).get("state") != "not_ready":
        failures.append("audio_not_ready_existing_token: expected 200 state not_ready")
    if response_status("audio_expired_token") != 410:
        failures.append("audio_expired_token: expected 410")
    after_audio = body("get_issued_after_audio_mint")
    if after_audio.get("state") != "issued":
        failures.append("get_issued_after_audio_mint: audio mint must not consume the token")

    # Admin: auth, filters, last email error visible.
    if response_status("admin_requests:unauthorized") != 401:
        failures.append("admin unauthorized: expected 401")
    if response_status("invalid_language_filter") != 400:
        failures.append("invalid_language_filter: expected 400")
    if response_status("invalid_state_filter") != 400:
        failures.append("invalid_state_filter: expected 400")
    rows = by_name.get("rows_include_last_email_error", {}).get("response", {}).get("body", {}).get("rows", [])
    if not rows or not all("last_email_error" in row for row in rows):
        failures.append("rows_include_last_email_error: admin rows do not expose last_email_error")

    # Interview event: idempotent per ending, owner notified once.
    if response_status("unconfigured") != 503:
        failures.append("interview unconfigured: expected 503")
    if response_status("interview_event:unauthorized") != 401:
        failures.append("interview unauthorized: expected 401")
    if response_status("invalid_request_id") != 400:
        failures.append("invalid_request_id: expected 400")
    if response_status("invalid_event") != 400:
        failures.append("invalid_event: expected 400")
    if response_status("invalid_event_key") != 400:
        failures.append("invalid_event_key: expected 400")
    if response_status("unknown_request") != 404:
        failures.append("unknown_request: expected 404")
    if response_status("complete_recorded") != 200:
        failures.append("complete_recorded: expected 200")
    deduped = by_name.get("complete_deduped", {}).get("response", {})
    if deduped.get("status") != 200 or deduped.get("body", {}).get("deduped") is not True:
        failures.append("complete_deduped: expected 200 deduped true")

    return failures


def http_json(base: str, method: str, path: str, headers: dict[str, str] | None = None, body: object | None = None):
    url = base.rstrip("/") + path
    data = None
    request_headers = dict(headers or {})
    if body is not None:
        data = json.dumps(body).encode("utf-8")
        request_headers.setdefault("content-type", "application/json")
    request = urllib.request.Request(url, data=data, method=method, headers=request_headers)
    try:
        with urllib.request.urlopen(request, timeout=15) as response:
            raw = response.read()
            status = response.status
            response_headers = {k.lower(): v for k, v in response.headers.items()}
    except urllib.error.HTTPError as error:
        raw = error.read()
        status = error.code
        response_headers = {k.lower(): v for k, v in error.headers.items()}
    except OSError as error:
        raise SystemExit(f"book-parity-probe: cannot reach {url}: {error}")
    try:
        parsed = json.loads(raw.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError):
        parsed = raw.decode("utf-8", errors="replace")
    return status, response_headers, parsed


def record_live(args: argparse.Namespace) -> int:
    base = args.record
    now = dt.datetime.now(dt.timezone.utc).replace(microsecond=0).isoformat()
    meta = {
        "schema": SCHEMA,
        "recorded_at": now,
        "source": f"live probe {base}",
    }
    probes = [
        ("languages.json", "GET /api/languages", "languages_list", "GET", "/api/languages", {}),
        ("stats.json", "GET /api/stats", "stats_public_counters", "GET", "/api/stats", {}),
    ]
    for filename, endpoint, name, method, path, headers in probes:
        status, response_headers, parsed = http_json(base, method, path, headers)
        body = parsed if isinstance(parsed, (dict, list)) else {"text": parsed}
        document = {
            **meta,
            "endpoint": endpoint,
            "cases": [
                {
                    "name": name,
                    "request": {"method": method, "path": path},
                    "response": {"status": status, "headers": response_headers, "body": body},
                }
            ],
        }
        (FIXTURE_DIR / filename).write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
        print(f"recorded {endpoint} -> {filename} (status {status})")
    # Optional side-effecting probes are never implicit.
    if args.probe_email:
        status, response_headers, parsed = http_json(
            base,
            "POST",
            "/api/requests",
            body={"email": args.probe_email, "language": args.probe_language},
        )
        document = {
            **meta,
            "endpoint": "POST /api/requests",
            "cases": [
                {
                    "name": "live_probe_request",
                    "request": {
                        "method": "POST",
                        "path": "/api/requests",
                        "body": {"email": args.probe_email, "language": args.probe_language},
                    },
                    "response": {"status": status, "headers": response_headers, "body": parsed},
                }
            ],
        }
        (FIXTURE_DIR / "requests-live.json").write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
        print(f"recorded live POST /api/requests (status {status})")
    if args.admin_token:
        status, response_headers, parsed = http_json(
            base,
            "GET",
            "/admin/requests",
            headers={"authorization": f"Bearer {args.admin_token}"},
        )
        document = {
            **meta,
            "endpoint": "GET /admin/requests",
            "cases": [
                {
                    "name": "live_probe_admin_requests",
                    "request": {"method": "GET", "path": "/admin/requests"},
                    "response": {"status": status, "headers": response_headers, "body": parsed},
                }
            ],
        }
        (FIXTURE_DIR / "admin-requests-live.json").write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
        print(f"recorded live GET /admin/requests (status {status})")
    if args.internal_token and args.request_id:
        status, response_headers, parsed = http_json(
            base,
            "POST",
            "/internal/interview-event",
            headers={"authorization": f"Bearer {args.internal_token}"},
            body={"request_id": args.request_id, "status": "complete", "event_key": "probe:complete:0"},
        )
        document = {
            **meta,
            "endpoint": "POST /internal/interview-event",
            "cases": [
                {
                    "name": "live_probe_interview_event",
                    "request": {
                        "method": "POST",
                        "path": "/internal/interview-event",
                        "body": {"request_id": args.request_id, "status": "complete", "event_key": "probe:complete:0"},
                    },
                    "response": {"status": status, "headers": response_headers, "body": parsed},
                }
            ],
        }
        (FIXTURE_DIR / "interview-event-live.json").write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
        print(f"recorded live POST /internal/interview-event (status {status})")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="offline: validate the recorded fixtures")
    parser.add_argument("--record", metavar="BASE_URL", help="probe a live book-fulfillment base URL and write fixtures")
    parser.add_argument("--admin-token", help="with --record: Bearer token for /admin/requests")
    parser.add_argument("--probe-email", help="with --record: opt in to POST /api/requests for this address")
    parser.add_argument("--probe-language", default="en", help="with --probe-email: language to request")
    parser.add_argument("--internal-token", help="with --record --request-id: Bearer token for /internal/interview-event")
    parser.add_argument("--request-id", help="with --record --internal-token: request id to send a complete event for")
    parser.add_argument("--fixtures", type=pathlib.Path, default=FIXTURE_DIR)
    args = parser.parse_args()
    if args.record:
        return record_live(args)
    loaded, failures = load_fixtures(args.fixtures)
    failures += validate(loaded)
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        print(f"book-parity-probe: {len(failures)} failure(s)", file=sys.stderr)
        return 1
    total_cases = sum(len(document.get("cases", [])) for _, document in loaded)
    print(
        f"book-parity-probe: {len(loaded)} fixture files, {total_cases} cases, "
        f"all {len(ENDPOINT_FAMILIES)} endpoint families and parity invariants hold (offline)"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
