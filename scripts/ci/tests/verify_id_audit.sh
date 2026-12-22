#!/usr/bin/env bash
# verify_id_audit.sh — the fixture matrix for scripts/ci/verify_id_audit.py (conveyor#3333).
#
# The detector answers one question per declared `@verify` id: can this harness's verdict lines
# actually carry it, the way scripts/ci/scenario_attest.py reads them? This matrix proves the
# detector red-before on the incident shape (a fixture that passes and emits a description-only
# verdict line — PR #3321's PROGVAL.6), binds lettered sub-cases exactly as
# `_harness_id_matches` does, refuses fixture data as declarations, and never over-claims: an
# emission it cannot resolve statically is reported unresolved, never missing.
#
# Offline, no network, no git writes: every fixture is a temp file removed on exit.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

AUDIT="python3 -I scripts/ci/verify_id_audit.py"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/verify-id-audit.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# @verify=VIDAUDIT.1
# The red-before arc: plant the incident shape — a declared id whose verdict line carries only
# description text — the detector flags it and strict mode exits 1; the same fixture with the id
# added to its verdict line audits clean. This is PR #3321's PROGVAL.6 fixture, pre- and post-fix.
cat >"$TMP/planted.sh" <<'SH'
#!/usr/bin/env bash
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# @verify=PLANT.1
if true; then
  ok "a to-fill programme row exits 1 and names the field"
else
  bad "a to-fill programme row exited non-zero"
fi
exit "$fail"
SH
out=$($AUDIT --fail-on missing-id "$TMP/planted.sh" 2>&1); rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"missing-id PLANT.1"* ]]; then
  ok "VIDAUDIT.1 a planted id-less verdict line is flagged missing-id and strict mode exits 1"
else
  bad "VIDAUDIT.1 the planted id-less fixture was not flagged (rc=$rc): $out"
fi
sed -i.bak 's/ok "a to-fill programme row exits 1 and names the field"/ok "PLANT.1 a to-fill programme row exits 1 and names the field"/' "$TMP/planted.sh"
sed -i.bak 's/bad "a to-fill programme row exited non-zero"/bad "PLANT.1 a to-fill programme row exited non-zero"/' "$TMP/planted.sh"
out=$($AUDIT --fail-on missing-id "$TMP/planted.sh" 2>&1); rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == *"1 emitted"* ]]; then
  ok "VIDAUDIT.1 the same fixture with the id on its verdict line audits clean"
else
  bad "VIDAUDIT.1 the restored fixture did not audit clean (rc=$rc): $out"
fi

# @verify=VIDAUDIT.2
# A harness that carries its ids passes; a lettered sub-case binds to its bare id exactly as the
# attester binds it; a one-digit id does not absorb a two-digit one; and `@verify` tokens that
# are fixture data inside a heredoc are never counted as declarations.
cat >"$TMP/clean.sh" <<'SH'
#!/usr/bin/env bash
ok() { echo "ok: $1"; }
# @verify=CLEAN.1
ok "CLEAN.1 the fixture ran"
# @verify=SUB.1
ok "SUB.1a the first half passed"
ok "SUB.1b the second half passed"
# @verify=SUB.2
ok "SUB.20 a different id entirely"
exit 0
SH
out=$($AUDIT "$TMP/clean.sh" 2>&1); rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == *"2 emitted"* ]] && [[ "$out" == *"missing-id SUB.2"* ]]; then
  ok "VIDAUDIT.2 clean fixtures pass, a lettered sub-case binds, and SUB.2 is not absorbed by SUB.20"
else
  bad "VIDAUDIT.2 the clean/sub-case fixture audited wrong (rc=$rc): $out"
fi
cat >"$TMP/data.sh" <<'SH'
#!/usr/bin/env bash
# A harness that writes fixture bodies carries @verify tokens as data, not declarations.
cat <<'BODY'
## Parts and acceptance criteria
### P1 — one
# @verify=DATA.1
ok "DATA.1 a fixture line inside a heredoc"
BODY
exit 0
SH
out=$($AUDIT "$TMP/data.sh" 2>&1)
if [[ "$out" == *"0 declared"* ]]; then
  ok "VIDAUDIT.2 @verify tokens inside a heredoc are fixture data, not declarations"
else
  bad "VIDAUDIT.2 heredoc fixture data was counted as a declaration: $out"
fi

# @verify=VIDAUDIT.3
# Class honesty: an id that flows through a resolvable variable is emitted; one that flows through
# an unresolvable variable or parameter is unresolved — never missing-id; an unreadable verdict
# format is format-unreadable; a file with no verdict channel at all is an exit-code witness.
cat >"$TMP/vars.sh" <<'SH'
#!/usr/bin/env bash
ok() { echo "ok: $1"; }
ID=VAR.1
# @verify=VAR.1
ok "$ID the fixture ran"
# @verify=UNRES.1
CASE="$1"
ok "$CASE the fixture ran"
exit 0
SH
out=$($AUDIT "$TMP/vars.sh" 2>&1)
if [[ "$out" == *"1 emitted"* ]] && [[ "$out" == *"unresolved-site UNRES.1"* ]] \
   && [[ "$out" != *"missing-id VAR.1"* ]] && [[ "$out" != *"missing-id UNRES.1"* ]]; then
  ok "VIDAUDIT.3 a resolvable variable emits; an unresolvable one is unresolved, never missing"
else
  bad "VIDAUDIT.3 the variable fixture audited wrong: $out"
fi
cat >"$TMP/fmt.sh" <<'SH'
#!/usr/bin/env bash
fails=0
pass() { printf 'ok - %s: %s\n' "$1" "$2"; }
# @verify=FMT.1
pass "FMT.1" "the fixture ran"
exit "$fails"
SH
out=$($AUDIT "$TMP/fmt.sh" 2>&1)
if [[ "$out" == *"format-unreadable FMT.1"* ]]; then
  ok "VIDAUDIT.3 a verdict format ID_LINE_RE cannot read is format-unreadable"
else
  bad "VIDAUDIT.3 the unreadable-format fixture audited wrong: $out"
fi
cat >"$TMP/witness.sh" <<'SH'
#!/usr/bin/env bash
# @verify=EXITW.1 the runner that executes this file witnesses the id; the proof is the exit code.
grep -q "x" /dev/null 2>&1 || true
exit 0
SH
out=$($AUDIT "$TMP/witness.sh" 2>&1)
if [[ "$out" == *"exit-code-witness EXITW.1"* ]]; then
  ok "VIDAUDIT.3 a file with no verdict channel is an exit-code witness"
else
  bad "VIDAUDIT.3 the witness fixture audited wrong: $out"
fi

# @verify=VIDAUDIT.4
# The corpus measurement is reproducible and total: two runs over scripts/ci/tests are
# byte-identical, every declared id carries exactly one class, and this very file — whose planted
# fixtures live in heredocs — declares exactly its four scenario ids, all emitted.
$AUDIT --json scripts/ci/tests >"$TMP/run1.json" 2>"$TMP/run1.err" || {
  bad "VIDAUDIT.4 the first corpus run failed: $(tail -1 "$TMP/run1.err")"
}
$AUDIT --json scripts/ci/tests >"$TMP/run2.json" 2>"$TMP/run2.err" || {
  bad "VIDAUDIT.4 the second corpus run failed: $(tail -1 "$TMP/run2.err")"
}
if cmp -s "$TMP/run1.json" "$TMP/run2.json"; then
  ok "VIDAUDIT.4 two corpus runs are byte-identical"
else
  bad "VIDAUDIT.4 the corpus run is not deterministic"
fi
totality=$(python3 -I - "$TMP/run1.json" <<'PY'
import json, sys
record = json.load(open(sys.argv[1]))
classes = {"emitted", "missing-id", "unresolved-variable", "unresolved-site",
           "format-unreadable", "exit-code-witness"}
rows = sum(len(f["rows"]) for f in record["files"])
ok_classes = all(row["class"] in classes for f in record["files"] for row in f["rows"])
self_entry = next((f for f in record["files"] if f["file"].endswith("verify_id_audit.sh")), None)
self_ok = (
    self_entry is not None
    and self_entry["declared"] == 4
    and all(row["class"] == "emitted" for row in self_entry["rows"])
)
print(f"{rows == record['declared_total'] and ok_classes and self_ok}")
PY
)
if [ "$totality" = "True" ]; then
  ok "VIDAUDIT.4 every declared id carries one class and this file declares exactly its four ids, all emitted"
else
  bad "VIDAUDIT.4 the corpus run is not total or this file's own declarations are not clean: $totality"
fi

exit "$fail"