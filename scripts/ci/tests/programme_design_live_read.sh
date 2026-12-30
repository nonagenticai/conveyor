#!/usr/bin/env bash
# programme_design_live_read.sh — the live read of the published design pack for a project
# (DESIGN-PUBLISH, P0): the page is served, the project's outputs cover the DECLARED set, and
# the provenance is complete.
#
# The expected numbers come from the DECLARED set in the repository — the project's
# `meta.expected_outputs` + `meta.closure_outputs` in seed/programme.json, plus (for P0) the
# `p0` output class in seed/output-standard.json — never copied from the page being checked.
# The live read fetches /design/, /design/docs/outputs.js and the closure-review page(s).
#
# A visit can make the live site rebuild a page for 40-80 s, and a client that gives up cancels the
# rebuild. So a live read is deliberate: it is refused (exit 3, no request sent) unless
# CONVEYOR_LIVE_READ=1 is set, which CI never sets (test_design_live_read.py checks that). It sends
# one request per page, one after another, with no retry and no redirect followed.
#
# Only the base https://conveyor.nonagentic.ai, spelled exactly so, is the live site; proxy and CA
# variables are ignored. CONVEYOR_LIVE_BASE may name another base to test the reader: that prints
# "reader tested on ...", never an `ok: <scenario-id>` line, and exits 4, so no harness, receipt or
# exit-code check can count it as the live proof. Only http://127.0.0.1:<port> needs no opt-in.
#
# It is a live read that can fail: a non-200 page, a missing declared category, fewer outputs
# than the declared set, an output with incomplete provenance (gate, commit, owner), or a
# closure-review page that does not answer 200 with matching data-provenance attributes exits 1
# naming the failed clause.
#
# Usage: bash scripts/ci/tests/programme_design_live_read.sh <scenario-id>
#   The project key is the scenario id before its last dot: DESIGN-PUBLISH.4 -> DESIGN-PUBLISH,
#   P0.4 -> P0. Prints `ok: <scenario-id>` and exits 0 when the live read proves the declared
#   set; exits 1 (naming the clause) otherwise, 2 on usage, 3 when the read is refused,
#   4 when the reader passed on another base, which proves nothing about the live site.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

id="${1:-}"
if [ -z "$id" ]; then
  echo "usage: bash scripts/ci/tests/programme_design_live_read.sh <scenario-id>" >&2
  exit 2
fi

exec python3 -I - "$id" <<'PY'
from __future__ import annotations

import json
import os
import re
import sys
import urllib.error
import urllib.request

SCENARIO_ID = sys.argv[1]
PROJECT = SCENARIO_ID.rsplit(".", 1)[0]
LIVE_BASE = "https://conveyor.nonagentic.ai"
BASE = os.environ.get("CONVEYOR_LIVE_BASE", LIVE_BASE)
IS_LIVE = BASE == LIVE_BASE
UA = {"User-Agent": "conveyor-live-read/1"}
TIMEOUT = 120
FORBIDDEN_OWNERS = {"fr test", "conveyor-e2e"}
UNRECORDED = {"", "unrecorded", "unknown"}

if PROJECT not in ("DESIGN-PUBLISH", "P0"):
    print(f"FAIL: {SCENARIO_ID!r} — project {PROJECT!r} is not DESIGN-PUBLISH or P0", file=sys.stderr)
    sys.exit(2)


def fail(message: str) -> None:
    # One line: served text or an odd base must not be able to print an `ok:` line of its own.
    print(f"FAIL: {SCENARIO_ID} — {' '.join(message.split())}")
    sys.exit(1)


LOCAL = re.fullmatch(r"http://127\.0\.0\.1:[0-9]{1,5}", BASE) is not None
if not LOCAL and os.environ.get("CONVEYOR_LIVE_READ") != "1":
    print(
        f"REFUSED: {SCENARIO_ID} — reading {BASE!r} needs an explicit CONVEYOR_LIVE_READ=1; "
        "no request was sent and nothing is proved",
        file=sys.stderr,
    )
    sys.exit(3)


class NoRedirect(urllib.request.HTTPRedirectHandler):
    """A redirect is a second request, so it is reported as the page's status instead."""

    def redirect_request(self, *_args):
        return None


# The answer must come from the site itself: no proxy, and no CA file named by the environment.
for name in ("SSL_CERT_FILE", "SSL_CERT_DIR"):
    os.environ.pop(name, None)
OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect)


def get(url: str) -> tuple[int, bytes]:
    """GET one URL once. A retry would restart the rebuild that the first request triggered."""
    request = urllib.request.Request(url, headers=UA)
    try:
        with OPENER.open(request, timeout=TIMEOUT) as response:
            return int(response.status), response.read()
    except urllib.error.HTTPError as error:
        return int(error.code), error.read()
    except (urllib.error.URLError, OSError, ValueError) as error:
        fail(f"GET {url} failed: {type(error).__name__}: {error}")
    return 0, b""


# ── the declared set: seed/programme.json + seed/output-standard.json ──────────────────────
seed = json.load(open("seed/programme.json", encoding="utf-8"))
project = next((p for p in seed.get("projects", []) if p.get("key") == PROJECT), None)
if project is None:
    fail(f"seed/programme.json carries no project {PROJECT}")
project_id = str(project.get("id") or "")
meta = project.get("meta") or {}
declared = [str(item) for item in (meta.get("expected_outputs") or [])]
declared += [str(item) for item in (meta.get("closure_outputs") or [])]
if PROJECT == "P0":
    standard = json.load(open("seed/output-standard.json", encoding="utf-8"))
    p0_class = next(
        (c for c in standard.get("classes", [])
         if c.get("name") == "p0" or (c.get("when") or {}).get("key") == "P0"),
        None,
    )
    if p0_class is None:
        fail("seed/output-standard.json carries no p0 output class")
    declared += [str(item) for item in (p0_class.get("now") or [])]
    declared += [str(item) for item in (p0_class.get("closure") or [])]
declared = sorted(set(declared))
if not declared:
    fail(f"{PROJECT} declares no expected/closure output in the seed")

# ── 1. the design page is served ────────────────────────────────────────────────────────────
status, body = get(f"{BASE}/design/")
if status != 200:
    fail(f"page not served: GET {BASE}/design/ returned HTTP {status}")
if not body.strip():
    fail(f"page not served: GET {BASE}/design/ returned an empty body")

# ── 2. the outputs index is served and covers the declared set ──────────────────────────────
status, raw = get(f"{BASE}/design/docs/outputs.js")
if status != 200:
    fail(f"outputs.js not served: HTTP {status}")
text = raw.decode("utf-8", "replace")
marker = text.rfind("window.CONVEYOR_OUTPUTS")
start = text.find("{", marker if marker >= 0 else 0)
end = text.rfind("}")
if marker < 0 or start < 0 or end < start:
    fail("outputs.js carries no CONVEYOR_OUTPUTS assignment")
try:
    index = json.loads(text[start : end + 1])
except json.JSONDecodeError as error:
    fail(f"outputs.js is not JSON: {error}")
outputs = index.get("outputs") if isinstance(index, dict) else None
if not isinstance(outputs, list):
    fail("outputs.js carries no outputs array")

mine = [row for row in outputs if isinstance(row, dict) and row.get("project_id") == project_id]
if not mine:
    fail(f"outputs.js publishes no output for {PROJECT}")

categories = {str(row.get("category") or "") for row in mine}
missing = sorted(set(declared) - categories)
if missing:
    fail(
        f"{PROJECT} publishes no output for {len(missing)} declared categor(ies): "
        + ", ".join(missing)
    )
if len(mine) < len(declared):
    fail(
        f"{PROJECT} publishes {len(mine)} output(s), fewer than the {len(declared)} "
        "declared categories"
    )

# ── 3. provenance is complete on every published output ─────────────────────────────────────
bad_provenance: list[str] = []
for row in mine:
    ident = str(row.get("id") or "?")
    provenance = row.get("provenance") if isinstance(row.get("provenance"), dict) else {}
    gate = str(provenance.get("gate") or "").strip()
    commit = str(provenance.get("commit") or "").strip()
    owner = str(provenance.get("owner") or "").strip()
    if not gate or gate.lower() in UNRECORDED:
        bad_provenance.append(f"{ident}: no recorded gate")
    if not commit or commit.lower() in UNRECORDED:
        bad_provenance.append(f"{ident}: no recorded commit")
    if not owner or owner.lower() in FORBIDDEN_OWNERS:
        bad_provenance.append(f"{ident}: owner {owner!r} is not a real author")
if bad_provenance:
    fail(
        f"{PROJECT} provenance incomplete on {len(bad_provenance)} field(s): "
        + "; ".join(bad_provenance[:5])
    )

# ── 4. closure-review pages answer 200 with matching data-provenance attributes ─────────────
reviews = [row for row in mine if str(row.get("category") or "") == "closure-review"]
if not reviews:
    fail(f"{PROJECT} publishes no closure-review output")
for row in reviews:
    ident = str(row.get("id") or "?")
    path = str(row.get("path") or "")
    if not path:
        fail(f"closure-review {ident} carries no path")
    url = f"{BASE}/design/{path}"
    status, page_raw = get(url)
    if status != 200:
        fail(f"closure-review {ident} page not served: GET {url} returned HTTP {status}")
    page = page_raw.decode("utf-8", "replace")
    provenance = row.get("provenance") if isinstance(row.get("provenance"), dict) else {}
    gate = str(provenance.get("gate") or "")
    commit = str(provenance.get("commit") or "")
    for field, expected in (("gate", gate), ("commit", commit)):
        match = re.search(rf'data-provenance-{field}="([^"]*)"', page)
        if not match:
            fail(f"closure-review {ident} page carries no data-provenance-{field} attribute")
        if match.group(1).strip() != expected:
            fail(
                f"closure-review {ident} page data-provenance-{field} "
                f"{match.group(1)!r} != the index {expected!r}"
            )

summary = (
    f"/design/ 200, {len(mine)} outputs cover the "
    f"{len(declared)} declared categories, provenance complete on {len(mine)}/{len(mine)}, "
    f"{len(reviews)} closure-review page(s) 200 with matching data-provenance"
)
if not IS_LIVE:
    where = f"the bundle at {BASE}" if LOCAL else repr(BASE)
    print(f"reader tested on {where}, not a live proof: {SCENARIO_ID} {PROJECT}: {summary}")
    sys.exit(4)
print(f"ok: {SCENARIO_ID} {PROJECT} live: {summary}")
sys.exit(0)
PY
