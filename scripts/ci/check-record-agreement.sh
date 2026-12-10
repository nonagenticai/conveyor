#!/usr/bin/env bash
# check-record-agreement.sh — the canonical standards record and its exports agree (#1776 P2).
#
# The canonical record is the live route's DB `record_snapshot`; `record-live` and the design
# pack are exports of it. The live route sends `X-Record-Version` only when a snapshot is served;
# a fallback (the ref or the baked pack) arrives without it. An export may lag the canonical
# record, but it must never lead it, and both copies must declare the same schema and a
# `summary.artefacts` equal to their own row count.
#
# Usage:
#   scripts/ci/check-record-agreement.sh \
#     --live-url https://conveyor.nonagentic.ai/design/data/standards.json \
#     --fallback-file export.json
#   scripts/ci/check-record-agreement.sh --live-file live.json --fallback-file export.json
#   scripts/ci/check-record-agreement.sh --live-file captured.json --live-headers headers.txt \
#     --fallback-file export.json
#   scripts/ci/check-record-agreement.sh --self-test
#
# `--live-headers` pairs response headers captured beside a body with `--live-file` (a URL fetch
# writes its own). `--json` prints the `record-agreement/v1` envelope on stdout; diagnostics stay
# on stderr. Exit 0 when the copies agree (a canonical lead is legitimate), 1 for a named
# disagreement, 2 when an input could not be read or parsed.
set -euo pipefail

live_url=""
live_file=""
live_headers=""
fallback_url=""
fallback_file=""
json=0
self_test=0
while [ $# -gt 0 ]; do
  case "$1" in
    --live-url) live_url="$2"; shift 2 ;;
    --live-file) live_file="$2"; shift 2 ;;
    --live-headers) live_headers="$2"; shift 2 ;;
    --fallback-url) fallback_url="$2"; shift 2 ;;
    --fallback-file) fallback_file="$2"; shift 2 ;;
    --json) json=1; shift ;;
    --self-test) self_test=1; shift ;;
    -h|--help) sed -n '2,22p' "$0"; exit 0 ;;
    *) echo "check-record-agreement: unknown argument $1" >&2; exit 2 ;;
  esac
done

emit_json_failure() {
  python3 -I -c '
import json
import sys

print(json.dumps({
    "schema": "record-agreement/v1",
    "ok": False,
    "live_count": None,
    "fallback_count": None,
    "lag": None,
    "fallback_only": [],
    "canonical_only": [],
    "reason": sys.argv[1],
}, sort_keys=True))
' "$1"
}

unreadable() {
  # An input that never reached the comparison: unreadable, never a disagreement verdict.
  if [ "$json" = 1 ]; then
    emit_json_failure "$1"
  fi
  echo "check-record-agreement: $1" >&2
  exit 2
}

self_test_run() {
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  want=""
  got=""

  record() { # path, schema, summary total, ids...
    python3 -I - "$@" <<'PY'
import json
import sys

path, schema, total, *identifiers = sys.argv[1:]
with open(path, "w", encoding="utf-8") as handle:
    json.dump({
        "schema": schema,
        "summary": {"artefacts": int(total)},
        "artefacts": [{"id": identifier} for identifier in identifiers],
    }, handle)
PY
  }

  expect() { # expected exit, command...
    want="$1"
    shift
    got=0
    "$@" > "$tmp/out" 2> "$tmp/err" || got=$?
    if [ "$got" -ne "$want" ]; then
      echo "self-test: expected exit $want, got $got: $*" >&2
      cat "$tmp/out" "$tmp/err" >&2
      exit 1
    fi
  }

  fail() {
    echo "self-test: $*" >&2
    cat "$tmp/out" "$tmp/err" >&2
    exit 1
  }

  record "$tmp/live2.json" design-standards/v1 2 alpha beta
  record "$tmp/export1.json" design-standards/v1 1 alpha
  record "$tmp/export2.json" design-standards/v1 2 alpha beta
  record "$tmp/live1.json" design-standards/v1 1 alpha
  record "$tmp/live-summary.json" design-standards/v1 3 alpha beta
  record "$tmp/live-v2.json" design-standards/v2 2 alpha beta
  printf '{not json' > "$tmp/malformed.json"
  # Lowercase version, mixed-case lag: header names are compared case-insensitively.
  printf 'HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nx-record-version: 1864\r\nX-Record-Lag: 63\r\n\r\n' > "$tmp/headers-ok.txt"
  printf 'HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nX-Record-Age-Seconds: 120\r\n\r\n' > "$tmp/headers-missing.txt"

  # A canonical lead is legitimate, and the version/lag headers are parsed.
  expect 0 "$0" --live-file "$tmp/live2.json" --live-headers "$tmp/headers-ok.txt" \
    --fallback-file "$tmp/export1.json"
  grep -q 'X-Record-Lag 63' "$tmp/out" || fail "the parsed X-Record-Lag was not printed"

  # Equal copies pass.
  expect 0 "$0" --live-file "$tmp/live2.json" --fallback-file "$tmp/export2.json"

  # @verify=divergence-exit-1 — a genuine divergence still fails as a divergence (exit 1, the cause named),
  # never as the transfer failure the freshness check now reports with exit 3.
  # An export with rows the canonical record lacks fails and names the export lead.
  expect 1 "$0" --live-file "$tmp/live1.json" --fallback-file "$tmp/export2.json"
  grep -q 'export leads the canonical record' "$tmp/err" || fail "the export lead was not named"

  # A route without X-Record-Version served a fallback, not the canonical snapshot.
  expect 1 "$0" --live-file "$tmp/live2.json" --live-headers "$tmp/headers-missing.txt" \
    --fallback-file "$tmp/export1.json"
  grep -q 'the route served a fallback, not the canonical snapshot' "$tmp/err" ||
    fail "the missing-version refusal did not name the fallback"

  # A summary total disagreeing with its own rows fails.
  expect 1 "$0" --live-file "$tmp/live-summary.json" --fallback-file "$tmp/export2.json"
  grep -q 'summary.artefacts' "$tmp/err" || fail "the summary disagreement was not named"

  # Diverging schemas fail.
  expect 1 "$0" --live-file "$tmp/live-v2.json" --fallback-file "$tmp/export2.json"
  grep -q 'schemas differ' "$tmp/err" || fail "the schema disagreement was not named"

  # Unparseable input is exit 2, never a disagreement verdict.
  expect 2 "$0" --live-file "$tmp/live2.json" --fallback-file "$tmp/malformed.json"

  # --json prints one parseable envelope and keeps its diagnostics on stderr.
  expect 1 "$0" --live-file "$tmp/live1.json" --fallback-file "$tmp/export2.json" --json
  python3 -I - "$tmp/out" <<'PY' || exit 1
import json
import sys

document = json.load(open(sys.argv[1], encoding="utf-8"))
problems = []
if document.get("schema") != "record-agreement/v1":
    problems.append(f"schema is {document.get('schema')!r}")
if document.get("ok") is not False:
    problems.append(f"ok is {document.get('ok')!r}")
if document.get("live_count") != 1 or document.get("fallback_count") != 2:
    problems.append(f"counts are {document.get('live_count')!r}/{document.get('fallback_count')!r}")
if document.get("fallback_only") != ["beta"]:
    problems.append(f"fallback_only is {document.get('fallback_only')!r}")
if "export leads" not in str(document.get("reason")):
    problems.append(f"reason is {document.get('reason')!r}")
if problems:
    print("self-test: bad --json envelope: " + "; ".join(problems), file=sys.stderr)
    sys.exit(1)
PY

  echo "check-record-agreement: self-test ok"
  exit 0
}

if [ "$self_test" = 1 ]; then
  self_test_run
fi

if [ -n "$live_url" ] && [ -n "$live_file" ]; then
  echo "check-record-agreement: name one of --live-url or --live-file" >&2
  exit 2
fi
if [ -z "$live_url" ] && [ -z "$live_file" ]; then
  echo "check-record-agreement: name --live-url or --live-file (or --self-test)" >&2
  exit 2
fi
if [ -n "$fallback_url" ] && [ -n "$fallback_file" ]; then
  echo "check-record-agreement: name one of --fallback-url or --fallback-file" >&2
  exit 2
fi
if [ -z "$fallback_url" ] && [ -z "$fallback_file" ]; then
  echo "check-record-agreement: name --fallback-url or --fallback-file" >&2
  exit 2
fi
if [ -n "$live_headers" ] && [ -n "$live_url" ]; then
  echo "check-record-agreement: --live-headers captures a body; --live-url writes its own" >&2
  exit 2
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

if [ -n "$live_url" ]; then
  live_path="$tmp/live.json"
  headers_path="$tmp/live.headers"
  # The canonical record is ~12 MB; the old 30 s budget timed out (curl exit 28), so allow 180 s.
  curl -fsS --max-time 180 --retry 2 --retry-delay 2 --retry-connrefused \
    -D "$headers_path" -o "$live_path" "$live_url" ||
    unreadable "the canonical URL $live_url did not answer (curl exit $?)"
elif [ -n "$live_headers" ]; then
  live_path="$live_file"
  headers_path="$live_headers"
else
  # A captured body carries no headers: the caller asserts it is the canonical record.
  live_path="$live_file"
  headers_path="-"
fi

if [ -n "$fallback_url" ]; then
  fallback_path="$tmp/fallback.json"
  curl -fsS --max-time 180 --retry 2 --retry-delay 2 --retry-connrefused \
    -o "$fallback_path" "$fallback_url" ||
    unreadable "the export URL $fallback_url did not answer (curl exit $?)"
else
  fallback_path="$fallback_file"
fi

python3 -I - "$live_path" "$fallback_path" "$headers_path" "$json" <<'PY'
import json
import sys

live_path, fallback_path, headers_path, json_mode = (
    sys.argv[1],
    sys.argv[2],
    sys.argv[3],
    sys.argv[4] == "1",
)
SCHEMA = "record-agreement/v1"


def envelope(ok, live_count, fallback_count, lag, fallback_only, canonical_only, reason):
    return {
        "schema": SCHEMA,
        "ok": ok,
        "live_count": live_count,
        "fallback_count": fallback_count,
        "lag": lag,
        "fallback_only": sorted(fallback_only),
        "canonical_only": sorted(canonical_only),
        "reason": reason,
    }


def emit(code, document, human, failures):
    # --json owns stdout; every diagnostic still goes to stderr so stdout stays parseable.
    if json_mode:
        print(json.dumps(document, sort_keys=True))
    else:
        for line in human:
            print(f"check-record-agreement: {line}")
    for line in failures:
        print(f"check-record-agreement: {line}", file=sys.stderr)
    sys.exit(code)


def lag_value(raw):
    if raw is None:
        return None
    try:
        return int(raw, 10)
    except ValueError:
        return raw


def read_headers(path):
    version = None
    lag = None
    try:
        with open(path, encoding="utf-8", errors="replace") as handle:
            lines = handle.readlines()
    except OSError as error:
        return None, None, str(error)
    for line in lines:
        name, separator, value = line.partition(":")
        if not separator:
            continue
        name = name.strip().lower()
        if name == "x-record-version":
            version = value.strip()
        elif name == "x-record-lag":
            lag = value.strip()
    return version, lag, None


def read_record(path, label):
    try:
        with open(path, encoding="utf-8") as handle:
            record = json.load(handle)
    except (OSError, ValueError) as error:
        return None, f"the {label} record {path} is unreadable or unparseable: {error}"
    if not isinstance(record, dict):
        return None, f"the {label} record {path} is not a JSON object"
    if not isinstance(record.get("artefacts"), list):
        return None, f"the {label} record {path} carries no artefacts array"
    return record, None


def artefact_ids(rows):
    values = set()
    for row in rows:
        artefact = row if isinstance(row, dict) else {}
        values.add(str(artefact.get("id") or "?"))
    return values


def delta_line(label, values):
    ordered = sorted(values)
    shown = " ".join(ordered[:20]) if ordered else "-"
    if len(ordered) > 20:
        return f"{label} ids (total {len(ordered)}, first 20): {shown}"
    return f"{label} ids (total {len(ordered)}): {shown}"


if headers_path != "-":
    version, lag_raw, headers_error = read_headers(headers_path)
    if headers_error:
        reason = f"the response headers are unreadable: {headers_error}"
        emit(2, envelope(False, None, None, None, [], [], reason), [], [reason])
    if not version:
        reason = "the route served a fallback, not the canonical snapshot"
        emit(1, envelope(False, None, None, lag_value(lag_raw), [], [], reason), [], [reason])
else:
    lag_raw = None

live, error = read_record(live_path, "canonical")
if error:
    emit(2, envelope(False, None, None, lag_value(lag_raw), [], [], error), [], [error])
fallback, error = read_record(fallback_path, "export")
if error:
    emit(2, envelope(False, None, None, lag_value(lag_raw), [], [], error), [], [error])

live_rows = live["artefacts"]
export_rows = fallback["artefacts"]
fallback_only = artefact_ids(export_rows) - artefact_ids(live_rows)
canonical_only = artefact_ids(live_rows) - artefact_ids(export_rows)

failures = []
if live.get("schema") != fallback.get("schema"):
    failures.append(
        "the record schemas differ: canonical "
        f"{live.get('schema')!r}, export {fallback.get('schema')!r}"
    )
for label, record in (("canonical", live), ("export", fallback)):
    summary = record.get("summary")
    declared = summary.get("artefacts") if isinstance(summary, dict) else None
    if declared != len(record["artefacts"]):
        failures.append(
            f"the {label} record's summary.artefacts ({declared!r}) disagrees with its "
            f"{len(record['artefacts'])} artefact rows"
        )
lead = len(live_rows) - len(export_rows)
if lead < 0:
    failures.append(
        f"the static export leads the canonical record by {-lead} artefacts "
        f"(export {len(export_rows)}, canonical {len(live_rows)})"
    )

human = [
    f"canonical (live) {len(live_rows)} artefacts; "
    f"export (fallback) {len(export_rows)} artefacts; "
    f"X-Record-Lag {lag_raw if lag_raw is not None else 'absent'}",
    delta_line("fallback-only", fallback_only),
    delta_line("canonical-only", canonical_only),
]

if failures:
    code = 1
    ok = False
    reason = "; ".join(failures)
elif lead > 0:
    code = 0
    ok = True
    reason = f"ok: the canonical record leads the export by {lead} artefacts"
    human.append(f"the canonical record leads the export by {lead} artefacts (legitimate)")
else:
    code = 0
    ok = True
    reason = "ok"
    human.append("the record copies agree")

emit(
    code,
    envelope(
        ok,
        len(live_rows),
        len(export_rows),
        lag_value(lag_raw),
        fallback_only,
        canonical_only,
        reason,
    ),
    human,
    failures,
)
PY
