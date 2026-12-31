#!/usr/bin/env bash
# Fixture matrix for the record-hygiene unit (conveyor#2653).
#
# @verify=REC.1 the deferred duplicate ADRs are gone and the record gates still pass
# @verify=REC.2 the shortcut register states the published truth
#
# REC.1 does not assert that the live design-pack docs index is regenerated at PR head: the
# deleted deferred rows leave that index only when the post-merge design-pack publish runs on a
# main push. At PR head this test proves the source tree, the ADR register and record-freshness;
# the snapshot-dependent register check also runs when docs/design/data is materialised (CI's
# design-pack job, which lists this file in scripts/ci/design-pack.sh).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() {
  [ -z "$only" ] && return 0
  [ "$1" = "$only" ] && return 0
  case "$1" in
    "$only"[a-z]) return 0 ;;
  esac
  return 1
}

# ---------------------------------------------------------------- REC.1
if runs REC.1; then
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  if [ -e docs/decisions/deferred ]; then
    bad "REC.1 docs/decisions/deferred still exists"
  # Frozen archive material is historical retention, never read by the live tree: closed issue
  # text and retired harnesses quote the path without being a live source reference.
  elif git grep -n 'decisions/deferred' -- . ':!scripts/ci/tests/record_hygiene.sh' \
      ':!archive' >"$tmp/refs" 2>&1; then
    bad "REC.1 a decisions/deferred reference remains: $(head -3 "$tmp/refs")"
  elif ! python3 -I - "$tmp/deferred" <<'PY'
import re
import subprocess
import sys
from pathlib import Path

out = Path(sys.argv[1])
files = subprocess.check_output(["git", "ls-files", "-z"]).decode("utf-8").split("\0")
# A deferred decision path is either a slash-separated literal or adjacent path components in
# code (the old governance-chain shape ROOT / "docs" / "decisions" / "deferred" / ...). The
# code-file line scan also refuses an unquoted re-introduction next to `decisions`.
literal = re.compile(r"decisions[\\/]+deferred")
component = re.compile(
    r"""["']decisions["']\s*(?:/|,|\+)\s*["']deferred["']"""
    r"""|["']deferred["']\s*(?:/|,|\+)\s*["']decisions["']"""
)
code_ext = (".py", ".sh", ".rs", ".js", ".cjs", ".mjs", ".ts", ".yml", ".yaml", ".toml")
decisions_word = re.compile(r"\bdecisions\b")
deferred_word = re.compile(r"\bdeferred\b")
hits = []
for rel in files:
    if (
        not rel
        or rel == "scripts/ci/tests/record_hygiene.sh"
        or rel.startswith("archive/")
    ):
        continue
    try:
        raw = Path(rel).read_bytes()
    except OSError:
        continue
    if b"\0" in raw[:4096]:
        continue
    text = raw.decode("utf-8", "ignore")
    code = rel.endswith(code_ext) and not rel.startswith("docs/evidence/")
    for number, line in enumerate(text.splitlines(), 1):
        if (
            literal.search(line)
            or component.search(line)
            or (code and decisions_word.search(line) and deferred_word.search(line))
        ):
            hits.append(f"{rel}:{number}: {line.strip()[:160]}")
out.write_text("\n".join(hits) + ("\n" if hits else ""), encoding="utf-8")
raise SystemExit(1 if hits else 0)
PY
  then
    bad "REC.1 a path-component deferred reference remains: $(head -5 "$tmp/deferred" 2>/dev/null | tr '\n' ' ')"
  elif grep -q 'DECISION_0031_DEFERRED\|docs/decisions/deferred/' scripts/ci/record-freshness.py; then
    bad "REC.1 record-freshness.py still carries the deferred exemption"
  elif [ ! -s docs/decisions/0031-package-a-bcm-and-homepage-gate.md ]; then
    bad "REC.1 the live ADR 0031 is missing"
  else
    adr_rc=0
    bash scripts/ci/tests/adr_landing.sh >"$tmp/adr" 2>&1 || adr_rc=$?
    reg_rc=0
    python3 -I scripts/seed-adr-register.py --check >"$tmp/reg" 2>&1 || reg_rc=$?
    ref_rc=0
    python3 -I scripts/ci/record-freshness.py --check-references >"$tmp/refs-check" 2>&1 || ref_rc=$?
    hyg_rc=0
    python3 -I scripts/ci/record-freshness.py --check-hygiene >"$tmp/hyg" 2>&1 || hyg_rc=$?
    snap_rc=0
    if [ -f docs/design/data/artefacts.json ] && [ -f docs/design/data/programme.json ]; then
      bash scripts/ci/tests/seed_adr_register.sh >"$tmp/seed" 2>&1 || snap_rc=$?
    else
      echo "record_hygiene: REC.1 snapshot-dependent ADR register check skipped (docs/design/data absent)"
    fi
    if [ "$adr_rc" -eq 0 ] && [ "$reg_rc" -eq 0 ] && grep -q 'check: OK' "$tmp/reg" &&
       [ "$ref_rc" -eq 0 ] && [ "$hyg_rc" -eq 0 ] && [ "$snap_rc" -eq 0 ]; then
      ok "REC.1 the deferred duplicate ADRs are gone and the record gates still pass"
    else
      bad "REC.1 a record gate failed: adr=$adr_rc register=$reg_rc refs=$ref_rc hygiene=$hyg_rc snapshot=$snap_rc: $(tail -n 2 "$tmp/adr" "$tmp/reg" "$tmp/refs-check" "$tmp/hyg" "$tmp/seed" 2>/dev/null | tr '\n' ' ')"
    fi
  fi
fi

# ---------------------------------------------------------------- REC.2
if runs REC.2; then
  old="the 66 documents are published by the post-deploy run; the register records the gap until then"
  new="the 73/73 documents were published by the 2026-12-09 post-deploy run; no publish gap remains (#1982)"
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  committed_json=docs/evidence/choice-analysis/shortcut-register.json
  committed_md=docs/evidence/choice-analysis/shortcut-register.md
  if grep -qF "$old" scripts/build-choice-analysis.py "$committed_json" "$committed_md"; then
    bad "REC.2 the stale deploy-gated wording is still present"
  elif ! grep -qF "$new" scripts/build-choice-analysis.py; then
    bad "REC.2 build-choice-analysis.py does not carry the measured wording"
  elif ! grep -qF "$new" "$committed_json" || ! grep -qF "$new" "$committed_md"; then
    bad "REC.2 the committed shortcut register was not regenerated with the measured wording"
  elif ! python3 -I scripts/build-choice-analysis.py --self-test >"$tmp/bca" 2>&1; then
    bad "REC.2 the choice-analysis self-test failed: $(tail -n 2 "$tmp/bca")"
  elif [ -f docs/design/data/programme.json ] && [ -f docs/design/data/msp.json ] &&
       [ -f docs/design/data/architecture.json ] && [ -f docs/design/data/artefacts.json ]; then
    # The live snapshot is materialised: rebuild the register from it and compare the committed
    # files byte-for-byte after dropping the wall-clock generated_at field.
    build_rc=0
    python3 -I scripts/build-choice-analysis.py --write --snapshot docs/design/data \
      --issues docs/evidence/choice-analysis/issues.json --out-dir "$tmp/real" \
      >"$tmp/bca-real" 2>&1 || build_rc=$?
    cmp_rc=0
    if [ "$build_rc" -eq 0 ]; then
      python3 -I - "$committed_json" "$committed_md" "$tmp/real" >"$tmp/bca-cmp" 2>&1 <<'PY' || cmp_rc=$?
import json
import sys
from pathlib import Path

committed_json, committed_md, rebuilt = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
old_register = json.loads(committed_json.read_text(encoding="utf-8"))
new_register = json.loads((rebuilt / "shortcut-register.json").read_text(encoding="utf-8"))
old_register.pop("generated_at", None)
new_register.pop("generated_at", None)
if old_register != new_register:
    raise SystemExit(
        "committed shortcut register differs from the live rebuild: "
        f"metrics committed={old_register.get('metrics')} rebuilt={new_register.get('metrics')}; "
        f"findings committed={len(old_register.get('findings') or [])} "
        f"rebuilt={len(new_register.get('findings') or [])}"
    )
if committed_md.read_text(encoding="utf-8") != (rebuilt / "shortcut-register.md").read_text(encoding="utf-8"):
    raise SystemExit("committed shortcut-register.md differs from the live rebuild")
PY
    fi
    if [ "$build_rc" -eq 0 ] && [ "$cmp_rc" -eq 0 ] &&
       grep -qF "$new" "$tmp/real/shortcut-register.json" &&
       grep -q 'determination:deploy_gated_categories' "$tmp/real/shortcut-register.md"; then
      ok "REC.2 the shortcut register states the published truth (live snapshot rebuild matches the committed register)"
    else
      bad "REC.2 the live rebuild does not match the committed register: build=$build_rc compare=$cmp_rc $(tail -n 3 "$tmp/bca-real" "$tmp/bca-cmp" 2>/dev/null | tr '\n' ' ')"
    fi
  else
    echo "record_hygiene: REC.2 live snapshot absent; running the fixture fallback"
    mkdir -p "$tmp/snapshot"
    python3 -I - "$tmp/snapshot" <<'PY'
import json
import sys
from pathlib import Path

d = Path(sys.argv[1])
(d / "programme.json").write_text(json.dumps({"projects": [
    {"id": "p1", "key": "P0", "name": "fixture", "status": "closed", "programme_id": "p1"}
]}), encoding="utf-8")
(d / "msp.json").write_text(json.dumps({
    "tranches": [{"id": "t1", "number": 1, "state": "complete"}],
    "tranche_reviews": [], "tranche_reconciliation": [], "benefit_links": [],
    "benefit_realisation": [], "register_items": [], "wbs_nodes": [],
}), encoding="utf-8")
(d / "architecture.json").write_text(json.dumps(
    {"contracts": [], "compliance_reviews": [], "waivers": [], "artifacts": []}), encoding="utf-8")
(d / "artefacts.json").write_text(json.dumps({"governed_assets": [], "documents": []}), encoding="utf-8")
PY
    out=$(python3 -I scripts/build-choice-analysis.py --check --snapshot "$tmp/snapshot" \
      --issues docs/evidence/choice-analysis/issues.json 2>&1) || true
    if printf '%s\n' "$out" | grep -qF "$new" &&
       printf '%s\n' "$out" | grep -q 'determination:deploy_gated_categories' &&
       ! printf '%s\n' "$out" | grep -qF "$old"; then
      ok "REC.2 the shortcut register states the published truth"
    else
      bad "REC.2 the rebuild does not state the measured truth"
    fi
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "record_hygiene: FAILED" >&2
  exit 1
fi
[ -n "$only" ] || echo "record_hygiene: all fixtures passed"
exit 0
