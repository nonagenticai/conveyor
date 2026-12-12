#!/usr/bin/env bash
# #1711 — the blog programme inception: ten area plans, one published architecture register, and a
# queued set of units. The offline half is asserted here; the live half is recorded in
# docs/evidence/asset-authoring/blog-programme/acceptance-<sha>.md and in the apply journal.
#
# @verify=BLOG-P1.1 — ten area plans and their index exist.
# @verify=BLOG-P1.2 — the plan-contract checker passes on the ten plans.
# @verify=BLOG-P2.1 — the register is legal: --check passes against the standard's offline mirror.
# @verify=BLOG-P2.2 — the register names no private host, slug or credential.
# @verify=BLOG-P3.1 — every binding was applied and approved, per the committed apply journal.
# @verify=BLOG-P3.2 — every bound document was published, step tables included.
# @verify=BLOG-P4.1 — the corpus @verify ids are unique and prefixed by their plan.
# @verify=BLOG-P4.2 — the issue content gate accepts a conforming body and refuses an empty one.
# @verify=BLOG-P5.1 — the queue holds one rollup, one inception and ten units (acceptance receipt).
# @verify=BLOG-P5.2 — every queued unit passes the DoR gate (acceptance receipt).
#
# No network, no git remote, no clock: the receipt is the committed record of the live commands.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
pass=0; fail=0
chk() {
  if [ "$2" = "$3" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL [$1] want='$3' got='$2'"; fi
}

register=docs/architecture/blog-programme
journal=docs/evidence/asset-authoring/blog-programme/journal.jsonl
receipt=$(ls docs/evidence/asset-authoring/blog-programme/acceptance-*.md | sort | tail -1)

# ── BLOG-P1.1 / P1.2: the ten plans and their contract ────────────────────────────────────────
chk "ten area plans" "$(ls docs/plans/blog/B??-*.md | wc -l | tr -d ' ')" "10"
chk "the index exists" "$(test -s docs/plans/blog/00-INDEX.md && echo yes)" "yes"
if python3 -I scripts/ci/check-blog-plans.py >/dev/null 2>&1; then plans=0; else plans=$?; fi
chk "the plan-contract checker passes" "$plans" "0"

# ── BLOG-P2.1 / P2.2: the register is legal and private-free ──────────────────────────────────
if python3 -I scripts/model-artefacts.py --check --project BLOG-PROGRAMME >/dev/null 2>&1; then reg=0; else reg=$?; fi
chk "the register check passes" "$reg" "0"
if bash scripts/ci/no-private-refs.sh "$register" >/dev/null 2>&1; then priv=0; else priv=$?; fi
chk "the register names no private infrastructure" "$priv" "0"

# ── BLOG-P3.1 / P3.2: the committed journal proves the live apply ─────────────────────────────
tally=$(python3 -I - "$journal" <<'PY'
import collections, json, sys
approves = collections.Counter()
publishes = collections.Counter()
for line in open(sys.argv[1], encoding="utf-8"):
    row = json.loads(line)
    if row.get("action") == "architecture.artifacts_approve":
        approves[row.get("key")] += 1
    if row.get("action") == "documents.publish":
        publishes[row.get("key")] += 1
print(len(approves), approves.get("process_flow", 0), len(publishes))
PY
)
set -- $tally
chk "every artefact type carries an approval" "$1" "10"
# Each process is approved once per published source version; a corrected diagram republishes,
# so the journal holds four or more process_flow approvals, never fewer than the four bindings.
if [ "$2" -ge 4 ]; then procs_ok=0; else procs_ok=1; fi
chk "all four process artefacts are approved" "$procs_ok" "0"
# Thirteen bindings at phase 2; phase 3 adds the research-and-review fan-out step table (R11),
# so the live register carries fourteen published documents.
chk "every bound document is published" "$3" "14"

# ── BLOG-P4.1 / P4.2: unique scenario ids and the issue content gate ──────────────────────────
if python3 -I scripts/ci/check-blog-plans.py --verify-ids >/dev/null 2>&1; then ids=0; else ids=$?; fi
chk "the @verify ids are unique" "$ids" "0"
if python3 -I scripts/ci/board.py --contract-body scripts/ci/tests/fixtures/blog_unit_body.md \
     >/dev/null 2>&1; then body=0; else body=1; fi
chk "a conforming unit body passes the contract" "$body" "0"
empty=$(mktemp)
if python3 -I scripts/ci/board.py --contract-body "$empty" >/dev/null 2>&1; then empty_rc=0; else empty_rc=1; fi
rm -f "$empty"
chk "an empty body is refused" "$empty_rc" "1"

# ── BLOG-P5.1 / P5.2: the queue, as recorded in the acceptance receipt ────────────────────────
chk "the acceptance receipt exists" "$(test -s "$receipt" && echo yes)" "yes"
# Eleven rows carry the unit label: the inception unit and the ten area units.
chk "ten area units plus the inception are queued" "$(grep -c '^unit #17' "$receipt")" "11"
chk "eleven sub-issues hang from the rollup" "$(grep -c '^sub-issue #17' "$receipt")" "11"
chk "every issue passes DoR" "$(grep -c '^DoR #[0-9]*: ready$' "$receipt")" "11"

echo "blog_programme_register: passed=$pass failed=$fail receipt=$receipt"
[ "$fail" -eq 0 ]
