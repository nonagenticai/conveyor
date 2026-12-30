#!/usr/bin/env bash
# Offline harness for the work-package lineage backfill tool (ADR 0043, issue #3833).
#
# Pure and offline: temporary plan/registry/gh-pr/gh-issue fixtures and the tool
# `scripts/ci/wp_backfill.py`. A fake `gh` shim records every write call; no network.
#
# @verify=WPB.1 a unit issue with an explicit project label and work-package reference maps deterministically
# @verify=WPB.2 an ambiguous match is reported and never guessed
# @verify=WPB.3 no-match and stale work-package references are reported honestly
# @verify=WPB.4 PR Closes evidence resolves PRs and conflicting closures are ambiguous
# @verify=WPB.5 the report accounts for all 294 work packages and is reproducible offline
# @verify=WPB.6 apply is explicit and idempotent and never rewrites bodies
# @verify=WPB.7 closed superseded, decision and record issues are never touched
# @verify=WPB.8 the harness runs all scenarios offline and is wired
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "wp_backfill.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-all}"
case "$only" in
  all|WPB.1|WPB.2|WPB.3|WPB.4|WPB.5|WPB.6|WPB.7|WPB.8) ;;
  *) echo "wp_backfill.sh: unknown scenario $only (want WPB.1..WPB.8 or all)" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

M="python3 -I scripts/ci/wp_backfill.py"
P_ONE="11111111-1111-4111-8111-111111111111"
P_TWO="22222222-2222-4222-8222-222222222222"
P_OTHER="33333333-3333-4333-8333-333333333333"
P_FOUR="44444444-4444-4444-8444-444444444444"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/wp-backfill.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# EVERY scenario runs with a fake `gh` first in PATH: no scenario may ever reach a real GitHub.
# The shim only records its argv; any unexpected call is caught by the per-scenario log check.
fake_bin="$tmp/fake-bin"
mkdir -p "$fake_bin"
cat >"$fake_bin/gh" <<'SH'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"${FAKE_GH_LOG:?}"
exit 0
SH
chmod +x "$fake_bin/gh"
export PATH="$fake_bin:$PATH"
export FAKE_GH_LOG="$tmp/fake-gh.log"
: >"$FAKE_GH_LOG"
if [ "$(command -v gh 2>/dev/null || true)" != "$fake_bin/gh" ]; then
  echo "wp_backfill.sh: fake gh is not first in PATH (got '$(command -v gh 2>/dev/null || true)')" >&2
  exit 2
fi

# fixture_plan DIR — two projects, four work packages (two share a topic), two typed needs edges.
fixture_plan() {
  python3 - "$1/plan.json" <<'PY'
import json, sys
plan = {
    "schema": "conveyor-remediation-plan/v1",
    "measured_at": "2026-12-26",
    "projects": [
        {"id": "proj-t1", "key": "T1", "name": "First project", "tranche": 2,
         "status": "active", "declared_outputs": ["T1:alpha", "T1:beta", "T1:delta"]},
        {"id": "proj-t2", "key": "T2", "name": "Second project", "tranche": 3,
         "status": "active", "declared_outputs": ["T2:gamma"]},
    ],
    "wbs_nodes": [
        {"id": "11111111-1111-4111-8111-111111111111", "kind": "work_package",
         "project_id": "proj-t1", "project_key": "T1",
         "title": "T1 — architecture contract and scope baseline",
         "outputs": ["T1:alpha"], "requirements": ["RQ-01"], "scenarios": ["T1.1"],
         "status": "open", "parent_id": "phase-t1"},
        {"id": "22222222-2222-4222-8222-222222222222", "kind": "work_package",
         "project_id": "proj-t1", "project_key": "T1",
         "title": "T1 — shared delivery topic phrase",
         "outputs": ["T1:beta"], "requirements": ["RQ-02"], "scenarios": ["T1.1"],
         "status": "open", "parent_id": "phase-t1"},
        {"id": "44444444-4444-4444-8444-444444444444", "kind": "work_package",
         "project_id": "proj-t1", "project_key": "T1",
         "title": "T1 — shared delivery topic phrase",
         "outputs": ["T1:delta"], "requirements": ["RQ-04"], "scenarios": ["T1.1"],
         "status": "open", "parent_id": "phase-t1"},
        {"id": "33333333-3333-4333-8333-333333333333", "kind": "work_package",
         "project_id": "proj-t2", "project_key": "T2",
         "title": "T2 — second project contract",
         "outputs": ["T2:gamma"], "requirements": ["RQ-03"], "scenarios": ["T2.1"],
         "status": "open", "parent_id": "phase-t2"},
    ],
    "wbs_dependencies": [
        {"from": "11111111-1111-4111-8111-111111111111", "to": "33333333-3333-4333-8333-333333333333", "kind": "needs"},
        {"from": "22222222-2222-4222-8222-222222222222", "to": "33333333-3333-4333-8333-333333333333", "kind": "needs"},
    ],
}
json.dump(plan, open(sys.argv[1], "w"))
PY
}

fixture_registry() { # DIR ISSUES_JSON
  python3 - "$1/registry.json" "$2" <<'PY'
import json, sys
issues = json.loads(sys.argv[2])
doc = {
    "schema": "issue-registry/v1",
    "provenance": {"tenant": "fixture", "source": "fixture", "generated_at": "2026-12-26T00:00:00Z"},
    "issues": issues,
}
json.dump(doc, open(sys.argv[1], "w"))
PY
}

gh_issue() { # number title state labels_csv [body]
  python3 - "$1" "$2" "$3" "$4" "${5:-}" <<'PY'
import json, sys
number, title, state, labels, body = int(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5]
print(json.dumps({
    "number": number, "title": title, "state": state, "stateReason": "",
    "labels": [{"name": label} for label in labels.split(",") if label],
    "body": body, "createdAt": "2026-12-26T00:00:00Z",
}))
PY
}

registry_issue() { # number title state labels_csv [prs_csv]
  python3 - "$1" "$2" "$3" "$4" "${5:-}" <<'PY'
import json, sys
number, title, state, labels, prs = int(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5]
print(json.dumps({
    "number": number, "title": title, "state": state,
    "labels": [{"name": label} for label in labels.split(",") if label],
    "prs": [{"number": int(p), "state": "MERGED"} for p in prs.split(",") if p],
    "createdAt": "2026-12-26T00:00:00Z",
}))
PY
}

py_assert() { # file expression label
  local file="$1" expr="$2" label="$3"
  if python3 - "$file" "$expr" <<'PY'
import json, sys
payload = json.load(open(sys.argv[1], encoding="utf-8"))
ok = bool(eval(sys.argv[2], {"p": payload}))
raise SystemExit(0 if ok else 1)
PY
  then
    return 0
  fi
  bad "$label: assertion failed: $expr"
  return 1
}

# ---------------------------------------------------------------- WPB.1 deterministic match
s_wpb1() {
  local d="$tmp/wpb1"
  mkdir -p "$d"
  fixture_plan "$d"
  reg="$(registry_issue 100 'T1 — anchor candidate' OPEN 'unit,T1')"
  fixture_registry "$d" "[$reg]"
  gh_issue 100 'T1 — anchor candidate' OPEN 'unit,T1' "covers $P_ONE work package" >"$d/gh-issues.json"
  $M --plan "$d/plan.json" --issues "$d/registry.json" --gh-issues "$d/gh-issues.json" --report "$d/out.json" >/dev/null 2>"$d/err"
  local rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPB.1 tool exited $rc: $(head -c 300 "$d/err")"
    return
  fi
  py_assert "$d/out.json" 'p["summary"]["projects"] == 2 and p["summary"]["work_packages"] == 4 and p["summary"]["typed_needs_edges"] == 2' "WPB.1 plan counts" || return
  py_assert "$d/out.json" 'p["summary"]["work_packages_anchored"] == 1 and p["summary"]["work_packages_needing_anchor_issue"] == 3' "WPB.1 anchor counts" || return
  py_assert "$d/out.json" 'any(r["number"] == 100 and r.get("project") == "T1" and r.get("project_signal") == "project_label" and r.get("work_package") == "11111111-1111-4111-8111-111111111111" and r.get("work_package_signal") == "wp_uuid" for r in p["issues"]["matched"])' "WPB.1 exact mapping" || return
  py_assert "$d/out.json" 'next(w for w in p["work_packages"] if w["id"] == "11111111-1111-4111-8111-111111111111")["anchor_issues"] == [100] and next(w for w in p["work_packages"] if w["id"] == "11111111-1111-4111-8111-111111111111")["anchor_status"] == "anchored"' "WPB.1 anchored WP" || return
  $M --plan "$d/plan.json" --issues "$d/registry.json" --gh-issues "$d/gh-issues.json" --json >"$d/out2.json" 2>/dev/null
  if python3 - "$d/out.json" "$d/out2.json" <<'PY'
import json, sys
a = json.load(open(sys.argv[1])); b = json.load(open(sys.argv[2]))
raise SystemExit(0 if a["issues"] == b["issues"] and a["summary"] == b["summary"] else 1)
PY
  then
    ok "WPB.1 deterministic match (project label + wp uuid -> exact project and work package; WP1 anchored, 3 need anchor; repeatable)"
  else
    bad "WPB.1 deterministic match: repeated runs differ"
  fi
}

# ---------------------------------------------------------------- WPB.2 ambiguity refused
s_wpb2() {
  local d="$tmp/wpb2"
  mkdir -p "$d"
  fixture_plan "$d"
  local multi topic
  multi="$(registry_issue 200 'T1 — multi label item' OPEN 'unit,T1,T2')"
  topic="$(registry_issue 201 'T1 — ambiguous topic' OPEN 'unit,T1')"
  fixture_registry "$d" "[$multi,$topic]"
  gh_issue 201 'T1 — ambiguous topic' OPEN 'unit,T1' "mentions the shared delivery topic phrase in prose" >"$d/gh-issues.json"
  $M --plan "$d/plan.json" --issues "$d/registry.json" --gh-issues "$d/gh-issues.json" --report "$d/out.json" >/dev/null 2>"$d/err"
  local rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPB.2 tool exited $rc: $(head -c 300 "$d/err")"
    return
  fi
  py_assert "$d/out.json" 'any(r["number"] == 200 and r.get("reason") == "multiple_project_labels" and r.get("candidates") == ["T1", "T2"] and "project" not in r for r in p["issues"]["ambiguous"])' "WPB.2 project ambiguity" || return
  py_assert "$d/out.json" 'any(r["number"] == 201 and r.get("project") == "T1" and "work_package" not in r and r.get("work_package_status") == "ambiguous" and r.get("work_package_reason") == "multiple_work_packages" and sorted(r.get("work_package_candidates") or []) == ["22222222-2222-4222-8222-222222222222", "44444444-4444-4444-8444-444444444444"] for r in p["issues"]["matched"])' "WPB.2 work-package ambiguity" || return
  py_assert "$d/out.json" 'p["summary"]["unit_issues_ambiguous"] == 1 and p["summary"]["unit_issues_ambiguous_work_package"] == 1 and p["summary"]["work_packages_anchored"] == 0' "WPB.2 counts" || return
  ok "WPB.2 ambiguous match (two project labels refused; topic shared by two work packages refused)"
}

# ---------------------------------------------------------------- WPB.3 no-match + stale label
s_wpb3() {
  local d="$tmp/wpb3"
  mkdir -p "$d"
  fixture_plan "$d"
  local loose stale
  loose="$(registry_issue 300 'Loose item with no project signal' OPEN 'unit')"
  stale="$(registry_issue 301 'Carries a stale work package label' OPEN "unit,wp:aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa")"
  fixture_registry "$d" "[$loose,$stale]"
  gh_issue 300 'Loose item with no project signal' OPEN 'unit' 'nothing to match here' >"$d/gh-issues.json"
  gh_issue 301 'Carries a stale work package label' OPEN "unit,wp:aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa" 'no project text' >>"$d/gh-issues-tmp.json"
  # combine both gh issue rows into a JSON array
  printf '[' >"$d/gh-all.json"
  sed -e 's/^//' "$d/gh-issues.json" >>"$d/gh-all.json"
  printf ',' >>"$d/gh-all.json"
  cat "$d/gh-issues-tmp.json" >>"$d/gh-all.json"
  printf ']\n' >>"$d/gh-all.json"
  $M --plan "$d/plan.json" --issues "$d/registry.json" --gh-issues "$d/gh-all.json" --report "$d/out.json" >/dev/null 2>"$d/err"
  local rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPB.3 tool exited $rc: $(head -c 300 "$d/err")"
    return
  fi
  py_assert "$d/out.json" 'any(r["number"] == 300 and r.get("reason") == "no_project_signal" and r.get("work_package_status") == "unmatched" and r.get("work_package_reason") == "no_work_package_signal" for r in p["issues"]["unmatched"])' "WPB.3 no-match reason" || return
  py_assert "$d/out.json" 'any(r["number"] == 301 and r.get("work_package_reason") == "stale_wp_label" and r.get("work_package_status") == "unmatched" and "work_package" not in r and "wp:aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa" in (r.get("work_package_detail") or []) for r in p["issues"]["unmatched"])' "WPB.3 stale wp label" || return
  py_assert "$d/out.json" 'p["summary"]["stale_wp_label_issues"] == 1 and p["summary"]["work_packages_anchored"] == 0 and p["summary"]["work_packages_needing_anchor_issue"] == 4 and len(p["work_package_coverage"]["needs_anchor"]) == 4' "WPB.3 coverage" || return
  ok "WPB.3 no-match and stale reference reported honestly (no_project_signal; stale_wp_label; all 4 WPs need an anchor)"
}

# ---------------------------------------------------------------- WPB.4 PR Closes evidence
s_wpb4() {
  local d="$tmp/wpb4"
  mkdir -p "$d"
  fixture_plan "$d"
  local i100 i101
  i100="$(registry_issue 100 'T1 — closed by PR' CLOSED 'unit,T1' 200)"
  i101="$(registry_issue 101 'T2 — other project' CLOSED 'unit,T2')"
  fixture_registry "$d" "[$i100,$i101]"
  gh_issue 100 'T1 — closed by PR' CLOSED 'unit,T1' "work package $P_ONE" >"$d/gh-issues.json"
  gh_issue 101 'T2 — other project' CLOSED 'unit,T2' 'ordinary' >>"$d/gh-issues-2.json"
  printf '[' >"$d/gh-all.json"
  cat "$d/gh-issues.json" >>"$d/gh-all.json"
  printf ',' >>"$d/gh-all.json"
  cat "$d/gh-issues-2.json" >>"$d/gh-all.json"
  printf ']\n' >>"$d/gh-all.json"
  cat >"$d/gh-prs.json" <<JSON
[
  {"number": 200, "title": "PR for 100", "body": "Closes #100", "headRefName": "issue/100-pr", "state": "MERGED", "mergedAt": "2026-12-26T00:00:00Z", "closingIssuesReferences": [{"number": 100}], "labels": [], "createdAt": "2026-12-26T00:00:00Z", "url": "https://example.invalid/200"},
  {"number": 201, "title": "conflicting PR", "body": "Closes #100\nCloses #101", "headRefName": "issue/100-conflict", "state": "MERGED", "mergedAt": "2026-12-26T00:00:00Z", "closingIssuesReferences": [{"number": 100}, {"number": 101}], "labels": [], "createdAt": "2026-12-26T00:00:00Z", "url": "https://example.invalid/201"},
  {"number": 202, "title": "branch PR", "body": "", "headRefName": "wp/T1-22222222-shared-slug", "state": "OPEN", "mergedAt": null, "closingIssuesReferences": [], "labels": [], "createdAt": "2026-12-26T00:00:00Z", "url": "https://example.invalid/202"}
]
JSON
  $M --plan "$d/plan.json" --issues "$d/registry.json" --gh-issues "$d/gh-all.json" --gh-prs "$d/gh-prs.json" --report "$d/out.json" >/dev/null 2>"$d/err"
  local rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPB.4 tool exited $rc: $(head -c 300 "$d/err")"
    return
  fi
  py_assert "$d/out.json" 'any(r["number"] == 200 and r.get("project") == "T1" and r.get("project_signal") == "closes_issue_project" and r.get("work_package") == "11111111-1111-4111-8111-111111111111" for r in p["prs"]["matched"])' "WPB.4 closes maps PR" || return
  py_assert "$d/out.json" 'any(r["number"] == 201 and r.get("reason") == "pr_close_projects_disagree" and r.get("candidates") == ["T1", "T2"] for r in p["prs"]["ambiguous"])' "WPB.4 conflicting Closes ambiguous" || return
  py_assert "$d/out.json" 'any(r["number"] == 202 and r.get("project") == "T1" and r.get("project_signal") == "branch_wp" and r.get("work_package") == "22222222-2222-4222-8222-222222222222" and r.get("work_package_signal") == "wp_branch" for r in p["prs"]["matched"])' "WPB.4 branch maps WP" || return
  ok "WPB.4 PR Closes evidence (single project matched, conflict ambiguous, wp branch resolves the work package)"
}

# ---------------------------------------------------------------- WPB.5 report reproducible
s_wpb5() {
  local d="$tmp/wpb5"
  mkdir -p "$d"
  fixture_plan "$d"
  local reg
  reg="$(registry_issue 100 'T1 — anchor candidate' OPEN 'unit,T1')"
  fixture_registry "$d" "[$reg]"
  gh_issue 100 'T1 — anchor candidate' OPEN 'unit,T1' "work package $P_ONE" >"$d/gh-issues.json"
  $M --plan "$d/plan.json" --issues "$d/registry.json" --gh-issues "$d/gh-issues.json" --report "$d/report.json" >/dev/null 2>"$d/err" || {
    bad "WPB.5 fixture report failed: $(head -c 300 "$d/err")"; return; }
  if ! $M --plan "$d/plan.json" --issues "$d/registry.json" --gh-issues "$d/gh-issues.json" --report-check "$d/report.json" >/dev/null 2>"$d/check.err"; then
    bad "WPB.5 fixture report-check refused an identical report: $(head -c 300 "$d/check.err")"
    return
  fi
  python3 - "$d/report.json" "$d/bad.json" <<'PY'
import json, sys
r = json.load(open(sys.argv[1]))
r["summary"]["work_packages_anchored"] = 99
json.dump(r, open(sys.argv[2], "w"))
PY
  if $M --plan "$d/plan.json" --issues "$d/registry.json" --gh-issues "$d/gh-issues.json" --report-check "$d/bad.json" >/dev/null 2>&1; then
    bad "WPB.5 report-check accepted a tampered report"
    return
  fi

  # The committed report over the real A3 plan and live issue registry. It is a dated snapshot:
  # when the registry has advanced since it was generated, the exact-digest equality check does
  # not apply (the inputs differ); the accounting invariants must hold either way.
  local report="docs/evidence/architecture/wp-backfill-2026-12-26.json"
  if [ ! -f "$report" ]; then
    bad "WPB.5 committed report $report missing"
    return
  fi
  python3 - "$report" <<'PY' || return
import json, sys
r = json.load(open(sys.argv[1], encoding="utf-8"))
s = r["summary"]
assert s["projects"] == 80, s["projects"]
assert s["work_packages"] == 294, s["work_packages"]
assert s["typed_needs_edges"] == 3155, s["typed_needs_edges"]
assert s["work_packages_anchored"] + s["work_packages_needing_anchor_issue"] == 294
assert len(r["work_packages"]) == 294
assert len(r["work_package_coverage"]["anchored"]) == s["work_packages_anchored"]
assert len(r["work_package_coverage"]["needs_anchor"]) == s["work_packages_needing_anchor_issue"]
assert s["unit_issues_matched_to_project"] + s["unit_issues_ambiguous"] + s["unit_issues_unmatched"] == s["unit_issues"]
assert s["unit_issues_matched_to_work_package"] == 0
assert s["stale_wp_label_issues"] == 2
assert s["prs_matched_to_project"] + s["prs_ambiguous"] + s["prs_unmatched"] == s["prs"]
PY
  if [ $? -ne 0 ]; then
    bad "WPB.5 committed report numbers are inconsistent"
    return
  fi
  local same_digest
  same_digest="$(python3 - "$report" docs/plans/architecture/a3-remediation-plan.json docs/design/data/programme.json <<'PY'
import hashlib, json, sys
r = json.load(open(sys.argv[1], encoding="utf-8"))
def digest(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()
ok = (r["inputs"]["plan"]["sha256"] == digest(sys.argv[2])
      and r["inputs"]["issues"]["sha256"] == digest(sys.argv[3]))
print("yes" if ok else "no")
PY
)"
  if [ "$same_digest" = "yes" ]; then
    if ! $M --plan docs/plans/architecture/a3-remediation-plan.json --issues docs/design/data/programme.json --report-check "$report" >"$d/real.out" 2>"$d/real.err"; then
      bad "WPB.5 committed report differs from a fresh dry-run: $(head -c 400 "$d/real.err")"
      return
    fi
    ok "WPB.5 current-registry report (294 WPs accounted; committed report equals fresh dry-run over the same plan+registry; sums hold)"
  else
    ok "WPB.5 current-registry report (294 WPs accounted, sums hold; registry advanced since the report snapshot so exact-digest equality is not applicable)"
  fi
}

# ---------------------------------------------------------------- WPB.6 apply idempotent
s_wpb6() {
  local d="$tmp/wpb6"
  mkdir -p "$d"
  fixture_plan "$d"
  local reg conflict
  reg="$(registry_issue 102 'T1 — clean label apply' OPEN 'unit')"
  conflict="$(registry_issue 103 'T1 — conflicting wp label' OPEN "unit,wp:bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb")"
  fixture_registry "$d" "[$reg,$conflict]"
  gh_issue 102 'T1 — clean label apply' OPEN 'unit' "work package $P_ONE" >"$d/g102.json"
  gh_issue 102 'T1 — clean label apply' OPEN "unit,T1,wp:$P_ONE" "work package $P_ONE" >"$d/g102-added.json"
  gh_issue 103 'T1 — conflicting wp label' OPEN "unit,wp:bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb" "work package $P_ONE" >"$d/g103.json"
  python3 - "$d" <<'PY'
import json, sys
d = sys.argv[1]
g102 = json.load(open(f"{d}/g102.json"))
g102a = json.load(open(f"{d}/g102-added.json"))
g103 = json.load(open(f"{d}/g103.json"))
json.dump([g102, g103], open(f"{d}/gh-issues.json", "w"))
json.dump([g102a, g103], open(f"{d}/gh-issues-added.json", "w"))
PY
  local log="$FAKE_GH_LOG"
  : >"$log"

  # dry-run default: no gh write call, one planned change; the conflicting wp label skips 103
  if ! $M --plan "$d/plan.json" --issues "$d/registry.json" --gh-issues "$d/gh-issues.json" --repo fixture/repo --report "$d/dry.json" >/dev/null 2>"$d/dry.err"; then
    bad "WPB.6 dry-run failed: $(head -c 300 "$d/dry.err")"
    return
  fi
  if [ -s "$log" ]; then
    bad "WPB.6 dry-run called gh: $(head -c 200 "$log")"
    return
  fi
  py_assert "$d/dry.json" 'p["apply"]["dry_run"] is True and len(p["apply"]["planned"]) == 1 and p["apply"]["planned"][0]["number"] == 102 and p["apply"]["planned"][0]["add_labels"] == ["T1", "wp:11111111-1111-4111-8111-111111111111"] and p["apply"]["applied"] == []' "WPB.6 dry-run plan" || return
  py_assert "$d/dry.json" 'any(x["number"] == 103 and x["reason"] == "existing_wp_label" for x in p["apply"]["skipped_other"])' "WPB.6 conflicting wp label skipped whole candidate" || return

  # first apply: one gh issue edit with both labels, no body edit, no call for 103
  if ! $M --plan "$d/plan.json" --issues "$d/registry.json" --gh-issues "$d/gh-issues.json" --repo fixture/repo --apply --report "$d/applied.json" >/dev/null 2>"$d/apply.err"; then
    bad "WPB.6 apply failed: $(head -c 300 "$d/apply.err")"
    return
  fi
  if [ "$(wc -l <"$log" | tr -d ' ')" != "1" ] || ! grep -Fqx 'issue edit 102 --repo fixture/repo --add-label T1 --add-label wp:11111111-1111-4111-8111-111111111111' "$log"; then
    bad "WPB.6 first apply calls unexpected: $(cat "$log" 2>/dev/null | head -c 300)"
    return
  fi
  if grep -Eq -- '--body|body-file|--title' "$log"; then
    bad "WPB.6 apply attempted a body/title rewrite: $(head -c 300 "$log")"
    return
  fi
  py_assert "$d/applied.json" 'len(p["apply"]["applied"]) == 1 and p["apply"]["applied"][0]["added"] == ["T1", "wp:11111111-1111-4111-8111-111111111111"] and p["apply"]["dry_run"] is False' "WPB.6 applied record" || return

  # second apply against the post-apply state: zero gh calls (idempotent)
  : >"$log"
  if ! $M --plan "$d/plan.json" --issues "$d/registry.json" --gh-issues "$d/gh-issues-added.json" --repo fixture/repo --apply --report "$d/again.json" >/dev/null 2>"$d/again.err"; then
    bad "WPB.6 second apply failed: $(head -c 300 "$d/again.err")"
    return
  fi
  if [ -s "$log" ]; then
    bad "WPB.6 second apply was not idempotent: $(head -c 200 "$log")"
    return
  fi
  py_assert "$d/again.json" 'p["apply"]["planned"] == [] and p["apply"]["applied"] == []' "WPB.6 idempotent record" || return
  ok "WPB.6 guarded apply (dry-run makes no gh call; --apply adds only the missing labels; conflicting wp label skips the candidate; second apply is a no-op; no body rewrite)"
}

# ---------------------------------------------------------------- WPB.7 protected issues
s_wpb7() {
  local d="$tmp/wpb7"
  mkdir -p "$d"
  fixture_plan "$d"
  local s301 s302 s303 s304 s305 s306 s307
  s301="$(registry_issue 301 'T1 — superseded legacy item' CLOSED 'unit')"
  s302="$(registry_issue 302 'T1 — decision item' CLOSED 'unit')"
  s303="$(registry_issue 303 'record: T1 snapshot' CLOSED 'unit')"
  s304="$(registry_issue 304 'T1 — ordinary closed item' CLOSED 'unit')"
  s305="$(registry_issue 305 'T1 — ordinary open item' OPEN 'unit')"
  s306="$(registry_issue 306 'T1 — missing state item' '' 'unit')"
  s307="$(registry_issue 307 'T1 — unknown state item' MYSTERY 'unit')"
  fixture_registry "$d" "[$s301,$s302,$s303,$s304,$s305,$s306,$s307]"
  gh_issue 301 'T1 — superseded legacy item' CLOSED 'unit' 'superseded by #999' >"$d/a.json"
  gh_issue 302 'T1 — decision item' CLOSED 'unit' '<!-- decision -->' >"$d/b.json"
  gh_issue 303 'record: T1 snapshot' CLOSED 'unit' 'declares T1:alpha output' >"$d/c.json"
  gh_issue 304 'T1 — ordinary closed item' CLOSED 'unit' 'ordinary work' >"$d/d.json"
  gh_issue 305 'T1 — ordinary open item' OPEN 'unit' 'ordinary work' >"$d/e.json"
  gh_issue 306 'T1 — missing state item' '' 'unit' 'ordinary work' >"$d/f.json"
  gh_issue 307 'T1 — unknown state item' MYSTERY 'unit' 'ordinary work' >"$d/g.json"
  python3 - "$d" <<'PY'
import json, sys
d = sys.argv[1]
rows = [json.load(open(f"{d}/{x}.json")) for x in "abcdefg"]
json.dump(rows, open(f"{d}/gh-issues.json", "w"))
PY
  $M --plan "$d/plan.json" --issues "$d/registry.json" --gh-issues "$d/gh-issues.json" --report "$d/out.json" >/dev/null 2>"$d/err"
  local rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPB.7 tool exited $rc: $(head -c 300 "$d/err")"
    return
  fi
  py_assert "$d/out.json" 'any(x["number"] == 301 and x["reason"] == "superseded" for x in p["apply"]["skipped_protected"]) and any(x["number"] == 302 and x["reason"] == "decision" for x in p["apply"]["skipped_protected"]) and any(x["number"] == 303 and x["reason"] == "record" for x in p["apply"]["skipped_protected"])' "WPB.7 protected reasons" || return
  py_assert "$d/out.json" 'any(x["number"] == 304 and x["reason"] == "closed_issue" for x in p["apply"]["skipped_closed"])' "WPB.7 closed skipped" || return
  py_assert "$d/out.json" 'any(x["number"] == 306 and x["reason"] == "state_not_open" and x.get("state") == "missing" for x in p["apply"]["skipped_other"]) and any(x["number"] == 307 and x["reason"] == "state_not_open" and x.get("state") == "MYSTERY" for x in p["apply"]["skipped_other"])' "WPB.7 missing/unknown state refused" || return
  py_assert "$d/out.json" '[x["number"] for x in p["apply"]["planned"]] == [305]' "WPB.7 only open ordinary planned" || return
  ok "WPB.7 protected/state issues (closed superseded/decision/record never touched; ordinary closed excluded; missing/unknown state refused; only the explicit OPEN ordinary issue planned)"
}

# ---------------------------------------------------------------- WPB.8 offline harness + wiring
s_wpb8() {
  if [ ! -f scripts/ci/wp_backfill.py ] || [ ! -f scripts/ci/tests/wp_backfill.sh ]; then
    bad "WPB.8 wp_backfill tool or harness file missing"
    return
  fi
  if ! python3 -I -c "import ast; ast.parse(open('scripts/ci/wp_backfill.py', encoding='utf-8').read())"; then
    bad "WPB.8 wp_backfill.py does not parse"
    return
  fi
  if ! bash -n scripts/ci/tests/wp_backfill.sh; then
    bad "WPB.8 wp_backfill.sh does not parse"
    return
  fi
  if ! grep -q 'job_fixture wp_backfill scripts/ci/tests/wp_backfill.sh' scripts/ci/early-gate.sh; then
    bad "WPB.8 early-gate.sh does not run the wp_backfill fixture"
    return
  fi
  local ids
  ids="$(grep -o '@verify=WPB\.[0-9]*' scripts/ci/tests/wp_backfill.sh | sed 's/@verify=//' | sort -u | tr '\n' ' ')"
  if [ "$ids" != "WPB.1 WPB.2 WPB.3 WPB.4 WPB.5 WPB.6 WPB.7 WPB.8 " ]; then
    bad "WPB.8 harness header declares unexpected ids: $ids"
    return
  fi
  ok "WPB.8 offline harness and wiring (WPB.1-WPB.7 scenarios run with a fake gh only; early-gate.sh carries the path-gated fixture; no PR CI job wiring)"
}

for id in WPB.1 WPB.2 WPB.3 WPB.4 WPB.5 WPB.6 WPB.7 WPB.8; do
  wants "$id" || continue
  : >"$FAKE_GH_LOG"
  case "$id" in
    WPB.1) s_wpb1 ;;
    WPB.2) s_wpb2 ;;
    WPB.3) s_wpb3 ;;
    WPB.4) s_wpb4 ;;
    WPB.5) s_wpb5 ;;
    WPB.6) s_wpb6 ;;
    WPB.7) s_wpb7 ;;
    WPB.8) s_wpb8 ;;
  esac
  if [ "$id" != "WPB.6" ] && [ -s "$FAKE_GH_LOG" ]; then
    bad "$id called gh unexpectedly: $(head -c 300 "$FAKE_GH_LOG")"
  fi
done
if [ "$fail" -ne 0 ]; then
  exit 1
fi
exit 0
