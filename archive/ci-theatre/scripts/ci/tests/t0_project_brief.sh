#!/usr/bin/env bash
# #2150 — the T0 project brief is authored to the output standard and published as the expected
# `project-brief` output of project T0. Every assertion names its drift; a failure exits non-zero.
#
# @verify=T0BRIEF.1 — the committed brief carries the template's eight required headings and every
#   repository path it cites (derived from its backticked spans) resolves.
# @verify=T0BRIEF.2 — the live read-back receipt shows a published `project-brief` row whose
#   content hash equals the committed brief.
# @verify=T0BRIEF.3 — the published-output index carries exactly one entry for the document.
#
# Run (CI uses the receipt mode, which reads the committed live read-back):
#   bash scripts/ci/tests/t0_project_brief.sh
#   bash scripts/ci/tests/t0_project_brief.sh --receipt docs/evidence/closure-residuals/t0-project-brief.json
# Deployment-gated (re-probes the live site; deliberately NOT in the CI gate list — the runner
# has no route to the public site):
#   bash scripts/ci/tests/t0_project_brief.sh --live
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

brief=docs/plans/inception/T0/00-project-brief.md
receipt=""
live=0
while [ "$#" -gt 0 ]; do
  case "$1" in
    --receipt) receipt="${2:-}"; shift 2 ;;
    --live) live=1; shift ;;
    *) echo "usage: $0 [--receipt FILE] [--live]" >&2; exit 2 ;;
  esac
done

pass=0; fail=0
chk() {
  if [ "$2" = "$3" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL [$1] want='$3' got='$2'"; fi
}
bump() { if [ "$1" -eq 0 ]; then pass=$((pass+1)); else fail=$((fail+1)); fi; }

[ -f "$brief" ] || { echo "FAIL [brief] $brief is absent"; exit 1; }

# T0BRIEF.1 — the eight headings the output standard requires for a project-brief.
for heading in Outcome Boundary 'Reuse sources' 'Inception units' Dependencies Acceptance Capabilities Plan; do
  chk "heading: $heading" "$(grep -cE "^## ${heading}$" "$brief")" 1
done

# T0BRIEF.1 — every repository path the brief cites resolves. The paths are DERIVED from the
# brief's backticked spans (a span with a `/`, no space, not a `#` reference), so a new or wrong
# citation is checked without editing this list. A floor guards a silent zero-match.
python3 -I - "$brief" <<'PY'
import os, re, sys

text = open(sys.argv[1], encoding="utf-8").read()
spans = sorted(set(re.findall(r"`([^`]+)`", text)))
paths = [s for s in spans if "/" in s and " " not in s and not s.startswith("#")]
if len(paths) < 8:
    print(f"FAIL [cited paths] expected the brief to cite repository paths; found {len(paths)}")
    sys.exit(1)
missing = [p for p in paths if not os.path.exists(p)]
if missing:
    print("FAIL [cited paths] absent: " + ", ".join(missing))
    sys.exit(1)
print(f"ok   [cited paths] {len(paths)} derived path-like spans resolve")
PY
bump $?

# T0BRIEF.1 — the brief names its live document.
chk "live document line" "$(grep -cE '^- \*\*Published document:\*\* `[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}`' "$brief")" 1

# The shared receipt assertions: the committed live read-back is internally consistent with the
# brief and records one index entry and two literal id occurrences (the id and its page path).
check_receipt() {
  python3 -I - "$1" "$brief" <<'PY'
import hashlib, json, sys

receipt = json.load(open(sys.argv[1], encoding="utf-8"))
brief_path = sys.argv[2]
body = open(brief_path, "rb").read()
digest = hashlib.sha256(body).hexdigest()
ok = True


def check(name: str, condition: bool, detail: str = "") -> None:
    global ok
    if condition:
        print(f"ok   [{name}]")
    else:
        ok = False
        print(f"FAIL [{name}] {detail}")


doc_id = str(receipt.get("doc_id", ""))
check("T0BRIEF.2 schema", receipt.get("schema") == "t0-project-brief/v1", receipt.get("schema"))
check("T0BRIEF.2 category", receipt.get("category") == "project-brief", receipt.get("category"))
check("T0BRIEF.2 published", bool(receipt.get("published_at")), receipt.get("published_at"))
check("T0BRIEF.2 body hash", receipt.get("body_sha256") == digest,
      f"receipt={receipt.get('body_sha256')} brief={digest}")
check("T0BRIEF.2 named in the brief", bool(doc_id) and doc_id in open(brief_path, encoding="utf-8").read(),
      f"doc_id={doc_id}")
check("T0BRIEF.3 one index entry", receipt.get("outputs_index_entries") == 1,
      receipt.get("outputs_index_entries"))
check("T0BRIEF.3 literal occurrences", receipt.get("outputs_index_id_occurrences") == 2,
      receipt.get("outputs_index_id_occurrences"))
check("T0BRIEF.3 output page", str(receipt.get("output_page", "")).endswith(f"output-{doc_id}.html"),
      receipt.get("output_page"))
sys.exit(0 if ok else 1)
PY
}

if [ -n "$receipt" ]; then
  [ -f "$receipt" ] || { echo "FAIL [receipt] $receipt is absent"; exit 1; }
  check_receipt "$receipt"; bump $?
fi

# T0BRIEF.2/T0BRIEF.3 — the deployment-gated live arm: curl the two live routes (Cloudflare
# refuses a bare Python user-agent) and assert one index entry and the eight rendered headings.
if [ "$live" -eq 1 ]; then
  doc=$(sed -nE 's/^- \*\*Published document:\*\* `([0-9a-f-]{36})`.*/\1/p' "$brief" | head -1)
  idx=$(mktemp); page=$(mktemp); trap 'rm -f "$idx" "$page"' EXIT
  code_idx=$(curl -sS --max-time 60 --retry 2 --retry-all-errors -o "$idx" -w '%{http_code}' \
    "https://conveyor.nonagentic.ai/design/docs/outputs.js") || code_idx=000
  code_page=$(curl -sS --max-time 60 --retry 2 --retry-all-errors -o "$page" -w '%{http_code}' \
    "https://conveyor.nonagentic.ai/design/docs/output-${doc}.html") || code_page=000
  python3 -I - "$idx" "$page" "$doc" "$code_idx" "$code_page" <<'PY'; bump $?
import json, re, sys

idx_path, page_path, doc, code_idx, code_page = sys.argv[1:6]
text = open(idx_path, encoding="utf-8").read()
payload = text.removeprefix("window.CONVEYOR_OUTPUTS = ").strip().rstrip(";")
index = json.loads(payload)
entries = [o for o in index.get("outputs", []) if o.get("id") == doc]
required = {"Outcome", "Boundary", "Reuse sources", "Inception units", "Dependencies", "Acceptance", "Capabilities", "Plan"}
page = open(page_path, encoding="utf-8", errors="replace").read()
headings = set(re.findall(r"<h2[^>]*>([^<]+)</h2>", page))
ok = (
    code_idx == "200"
    and len(entries) == 1
    and entries[0].get("path") == f"docs/output-{doc}.html"
    and code_page == "200"
    and required <= headings
)
detail = (f"index_http={code_idx} entries={len(entries)} page_http={code_page} "
          f"headings_present={sorted(required & headings)}")
print(("ok   " if ok else "FAIL ") + "[live] " + detail)
sys.exit(0 if ok else 1)
PY
fi

echo "t0_project_brief: $pass passed; $fail failed"
[ "$fail" -eq 0 ]
