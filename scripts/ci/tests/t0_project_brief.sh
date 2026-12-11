#!/usr/bin/env bash
# #2150 — the T0 project brief is authored to the output standard and published as the expected
# `project-brief` output of project T0. Every assertion names its drift; a failure exits non-zero.
#
# @verify=T0BRIEF.1 — the committed brief carries the template's eight required headings and every
#   repository path it cites exists.
# @verify=T0BRIEF.2 — the live read-back receipt shows a published `project-brief` row whose
#   content hash equals the committed brief.
# @verify=T0BRIEF.3 — the read-only snapshot's outputs index carries the document's output page.
#
# Run: bash scripts/ci/tests/t0_project_brief.sh
#      bash scripts/ci/tests/t0_project_brief.sh --receipt docs/evidence/closure-residuals/t0-project-brief.json
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

brief=docs/plans/inception/T0/00-project-brief.md
receipt=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --receipt) receipt="${2:-}"; shift 2 ;;
    *) echo "usage: $0 [--receipt FILE]" >&2; exit 2 ;;
  esac
done

pass=0; fail=0
chk() {
  if [ "$2" = "$3" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL [$1] want='$3' got='$2'"; fi
}

[ -f "$brief" ] || { echo "FAIL [brief] $brief is absent"; exit 1; }

# T0BRIEF.1 — the eight headings the output standard requires for a project-brief.
for heading in Outcome Boundary 'Reuse sources' 'Inception units' Dependencies Acceptance Capabilities Plan; do
  chk "heading: $heading" "$(grep -cE "^## ${heading}$" "$brief")" 1
done

# T0BRIEF.1 — every repository path the brief cites resolves in this tree.
for path in \
  migrations/0040_organisation.sql \
  crates/domain/src/executor.rs \
  crates/domain/src/organisation.rs \
  crates/store/src/organisation.rs \
  crates/actions/src/organisation.rs \
  crates/store/tests/organisation.rs \
  crates/actions/tests/sop_ingestion.rs \
  seed/organisation.json \
  docs/architecture/t0/manifest.json \
  acceptance/programme/T0.toml \
  docs/SPEC_V2.md \
  docs/plans/04-TOOL-ESTATE-INVENTORY.md; do
  if [ -e "$path" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL [cited path] $path is absent"; fi
done

# T0BRIEF.1 — the brief names its live document.
chk "live document line" "$(grep -cE '^- \*\*Published document:\*\* `[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}`' "$brief")" 1

if [ -n "$receipt" ]; then
  if [ ! -f "$receipt" ]; then echo "FAIL [receipt] $receipt is absent"; exit 1; fi
  if python3 -I - "$receipt" "$brief" <<'PY'
import hashlib, json, sys

receipt_path, brief_path = sys.argv[1], sys.argv[2]
receipt = json.load(open(receipt_path, encoding="utf-8"))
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
check("T0BRIEF.2 named in the brief", doc_id and doc_id in open(brief_path, encoding="utf-8").read(),
      f"doc_id={doc_id}")
check("T0BRIEF.3 outputs index", receipt.get("outputs_index_contains") is True,
      receipt.get("outputs_index_contains"))
check("T0BRIEF.3 output page", str(receipt.get("output_page", "")).endswith(f"output-{doc_id}.html"),
      receipt.get("output_page"))
sys.exit(0 if ok else 1)
PY
  then pass=$((pass+1)); else fail=$((fail+1)); fi
fi

echo "t0_project_brief: $pass passed; $fail failed"
[ "$fail" -eq 0 ]
