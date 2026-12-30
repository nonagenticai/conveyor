#!/usr/bin/env bash
# merge_proven.sh — acceptance for #2684 P1, #2829 and #2844: the fail-closed merge-queue proof
# lookup, which must prove every classic required context at the exact merged SHA, including the
# sibling `web-gate` and `walk-gate` merge_group workflows, and must accept the designed
# merge_group job-level skip of `image`/`service-image` (#2674/#2844) while a red, cancelled or
# missing job stays unproven.
# @verify=ci-flow.push-proof.1
# @verify=ci-flow.push-proof.2
# @verify=MERGEPROOF.1
# @verify=MERGEPROOF.2
# @verify=MERGEPROOF.3
# @verify=ci-flow.merge-proven-skip.1
# @verify=ci-flow.merge-proven-skip.2
# @verify=ci-flow.merge-proven-skip.3
# @verify=ci-flow.affected-shards.7 — the marked full eight-shard merge_group plan is proven;
#                                      missing/unknown marker, unplanned/fewer/red/extra shards
#                                      are false; the generated-only all-skipped path stays
#                                      proven; a pre-marker capture is not proven.
# @verify=ci-flow.sibling-proven.1
# @verify=ci-flow.sibling-proven.3
# @verify=ci-flow.sibling-proven.5
# @verify=ci-followup.queue-alarm.3 — a cancelled merge_group run at the push SHA or a cancelled
#                                      required context returns false and names the unproven item
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/merge-proven.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

python3 - "$tmp" <<'PY'
import io, json, sys
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path.cwd() / "scripts" / "ci"))
import merge_proven

self_test_out = io.StringIO()
with redirect_stdout(self_test_out):
    self_test_rc = merge_proven.self_test()
if self_test_rc != 0:
    print(f"merge_proven --self-test failed: {self_test_out.getvalue().strip()}",
          file=sys.stderr)
    raise SystemExit(1)

tmp = Path(sys.argv[1])
sha = "a" * 40
other_sha = "b" * 40
ci_jobs = [
    {"name": n, "conclusion": "success"}
    for n in ("checks", "policy", "secret-scan", "no-private-refs", "checks-fast", "checks-lint",
              "checks-merge", "checks-build", "checks-doc",
              "image", "service-image", "design-pack", "design-precheck")
] + [{"name": "shard-plan (full)", "conclusion": "success"}] \
  + [{"name": f"checks-shard ({i})", "conclusion": "success"} for i in range(1, 9)]
green = {"id": 1, "head_sha": sha, "status": "completed", "conclusion": "success", "jobs": ci_jobs}
web_green = {
    "id": 2, "head_sha": sha, "status": "completed", "conclusion": "success",
    "jobs": [{"name": "classify", "conclusion": "success"},
             {"name": "web-gate", "conclusion": "success"}],
}
walk_green = {
    "id": 3, "head_sha": sha, "status": "completed", "conclusion": "success",
    "jobs": [{"name": "classify", "conclusion": "success"},
             {"name": "walk-gate", "conclusion": "success"}],
}

def write(name, data):
    path = tmp / name
    path.write_text(json.dumps(data))
    return path

def replace_job(run, job, conclusion):
    return {**run, "jobs": [{**j, "conclusion": conclusion} if j["name"] == job else j
                            for j in run["jobs"]]}

green_path = write("green.json", green)
web_green_path = write("web-green.json", web_green)
walk_green_path = write("walk-green.json", walk_green)
write("red.json", {**green, "conclusion": "failure"})
write("cancelled-run.json", {**green, "conclusion": "cancelled"})
write("cancelled-checks.json", replace_job(green, "checks", "cancelled"))
write("other.json", {**green, "head_sha": other_sha})
write("badfast.json", replace_job(green, "checks-fast", "failure"))
write("badlint.json", replace_job(green, "checks-lint", "failure"))
write("badimage.json", replace_job(green, "image", "failure"))
write("badservice.json", replace_job(green, "service-image", "failure"))
write("cancelledimage.json", replace_job(green, "image", "cancelled"))
write("designed-skip.json", replace_job(
    replace_job(green, "image", "skipped"), "service-image", "skipped"))

def without_job(run, job):
    return {**run, "jobs": [j for j in run["jobs"] if j["name"] != job]}

def with_jobs(run, jobs):
    return {**run, "jobs": jobs}

write("extra-shard.json", with_jobs(
    green, green["jobs"] + [{"name": "checks-shard (9)", "conclusion": "success"}]))
write("missing-lint.json", without_job(green, "checks-lint"))
write("missing-shard.json", without_job(green, "checks-shard (8)"))
write("red-shard.json", replace_job(green, "checks-shard (2)", "failure"))
write("no-marker.json", without_job(green, "shard-plan (full)"))
write("unknown-marker.json", with_jobs(green, [
    {**j, "name": "shard-plan (affected:9)"} if j["name"] == "shard-plan (full)" else j
    for j in green["jobs"]
]))
write("fewer-full.json", with_jobs(green, [
    j for j in green["jobs"] if j["name"] not in ("checks-shard (7)", "checks-shard (8)")
]))
write("generated.json", with_jobs(green, [
    {**j, "conclusion": "skipped"}
    if (j["name"] in ("checks-fast", "checks-lint", "checks-build", "checks-doc")
        or j["name"].startswith("checks-shard")) else j
    for j in green["jobs"]
]))
write("skipped-build.json", replace_job(green, "checks-build", "skipped"))
write("skipped-doc.json", replace_job(green, "checks-doc", "skipped"))

web_red_gate = write("web-red-gate.json", replace_job(web_green, "web-gate", "failure"))
web_other_sha = write("web-other-sha.json", {**web_green, "head_sha": other_sha})
web_failed_run = write(
    "web-failed-run.json", {**web_green, "conclusion": "failure"})
walk_red_gate = write("walk-red-gate.json", replace_job(walk_green, "walk-gate", "failure"))
walk_other_sha = write("walk-other-sha.json", {**walk_green, "head_sha": other_sha})
broken = write("broken.json", {})
(tmp / "unreadable.json").write_text("{not json")

def run(ci, web, walk, at=sha):
    args = ["--run-json", str(ci), "--sha", at]
    if web is not None:
        args += ["--web-run-json", str(web)]
    if walk is not None:
        args += ["--walk-run-json", str(walk)]
    out, err = io.StringIO(), io.StringIO()
    with redirect_stdout(out), redirect_stderr(err):
        rc = merge_proven.main(args)
    return rc, out.getvalue().strip(), err.getvalue().strip()

# MERGEPROOF.2 — all nine required contexts green at the same SHA is proven.
rc, out, err = run(green_path, web_green_path, walk_green_path)
assert rc == 0 and out == "true", (rc, out, err)
print("ok: ci-flow.push-proof.1 a green queue run at the SHA returns true")
print("ok: MERGEPROOF.2 all nine required contexts green at the same SHA returns true")

# ci-flow.merge-proven-skip.1 — the merge queue skips image/service-image by design (#2674).
rc, out, err = run(tmp / "designed-skip.json", web_green_path, walk_green_path)
assert rc == 0 and out == "true", (rc, out, err)
print("ok: ci-flow.merge-proven-skip.1 the designed merge_group skip of image and service-image is proven")

# #1893: the full eight-shard plan is proven; generated-only all-skipped stays proven.
rc, out, err = run(green_path, web_green_path, walk_green_path)
assert rc == 0 and out == "true", ("full plan", rc, out, err)
print("ok: ci-flow.affected-shards.7 a marked full eight-shard plan with its planned shards is proven")
rc, out, err = run(tmp / "generated.json", web_green_path, walk_green_path)
assert rc == 0 and out == "true", ("generated-only", rc, out, err)
print("ok: ci-flow.affected-shards.7 the generated-only all-skipped marked plan remains proven")

# MERGEPROOF.1 — a red web-gate at the same SHA is not proven and names web-gate.
rc, out, err = run(green_path, web_red_gate, walk_green_path)
assert rc == 0 and out == "false" and "web-gate" in err, (rc, out, err)
rc, out, err = run(green_path, web_green_path, walk_red_gate)
assert rc == 0 and out == "false" and "walk-gate" in err, (rc, out, err)
print("ok: MERGEPROOF.1 a red web-gate or walk-gate at the same SHA returns false and names it")

# MERGEPROOF.3 — missing, other-SHA, red-run, red-ci or unreadable input fails closed.
negative = [
    ("red ci run conclusion", (tmp / "red.json", web_green_path, walk_green_path), 0),
    ("ci run at another SHA", (tmp / "other.json", web_green_path, walk_green_path), 0),
    ("red checks-fast", (tmp / "badfast.json", web_green_path, walk_green_path), 0),
    ("red checks-lint", (tmp / "badlint.json", web_green_path, walk_green_path), 0),
    ("missing checks-lint", (tmp / "missing-lint.json", web_green_path, walk_green_path), 0),
    ("skipped checks-build outside generated-only",
     (tmp / "skipped-build.json", web_green_path, walk_green_path), 0),
    ("skipped checks-doc outside generated-only",
     (tmp / "skipped-doc.json", web_green_path, walk_green_path), 0),
    ("red image", (tmp / "badimage.json", web_green_path, walk_green_path), 0),
    ("red service-image", (tmp / "badservice.json", web_green_path, walk_green_path), 0),
    ("cancelled image", (tmp / "cancelledimage.json", web_green_path, walk_green_path), 0),
    ("missing web run", (green_path, None, walk_green_path), 0),
    ("missing walk run", (green_path, web_green_path, None), 0),
    ("web run at another SHA", (green_path, web_other_sha, walk_green_path), 0),
    ("failed web run conclusion", (green_path, web_failed_run, walk_green_path), 0),
    ("walk run at another SHA", (green_path, web_green_path, walk_other_sha), 0),
    ("missing plan marker", (tmp / "no-marker.json", web_green_path, walk_green_path), 0),
    ("unknown plan marker", (tmp / "unknown-marker.json", web_green_path, walk_green_path), 0),
    ("full plan with an extra unplanned shard",
     (tmp / "extra-shard.json", web_green_path, walk_green_path), 0),
    ("full plan missing a planned shard",
     (tmp / "missing-shard.json", web_green_path, walk_green_path), 0),
    ("full plan with a red planned shard",
     (tmp / "red-shard.json", web_green_path, walk_green_path), 0),
    ("full plan with fewer than eight shards",
     (tmp / "fewer-full.json", web_green_path, walk_green_path), 0),
    ("unreadable web run", (green_path, tmp / "unreadable.json", walk_green_path), 2),
    ("missing ci run file", (tmp / "absent.json", web_green_path, walk_green_path), 2),
]
for label, (ci, web, walk), want_rc in negative:
    rc, out, err = run(ci, web, walk)
    assert rc == want_rc and out == "false", (label, rc, out, err)
    if want_rc == 0 and web is None:
        assert "web" in err, (label, err)
    if want_rc == 0 and walk is None:
        assert "walk" in err, (label, err)
print("ok: ci-flow.push-proof.2 a red, wrong-SHA or missing-checks-fast run returns false")
print("ok: ci-flow.merge-proven-skip.2 a red, cancelled or missing image/service-image is not proven")
print("ok: MERGEPROOF.3 missing, other-SHA, red or unreadable required input returns false")

# ci-followup.queue-alarm.3 — cancellation of the merge_group run or of a required context is
# never merge-proven; both return false and name the unproven run/context.
rc, out, err = run(tmp / "cancelled-run.json", web_green_path, walk_green_path)
assert rc == 0 and out == "false" and "cancelled" in err and "merge_group run conclusion" in err, \
    ("cancelled merge_group run", rc, out, err)
rc, out, err = run(tmp / "cancelled-checks.json", web_green_path, walk_green_path)
assert rc == 0 and out == "false" and "checks" in err and "cancelled" in err, \
    ("cancelled required context", rc, out, err)
print("ok: ci-followup.queue-alarm.3 a cancelled merge_group run or cancelled required context returns false naming the reason")

# ci-flow.merge-proven-skip.3 — the captured live merge_group run 49750978760 (head 5bf209fce9)
# predates the #2805 plan marker, so under the fail-closed rule it is NOT proven (missing
# `shard-plan` marker); the recorded capture is kept unedited as that negative case, while the
# marked designed-skip run above proves image/service-image skips. Evidence is never rewritten.
fixtures = Path("scripts/ci/tests/fixtures/merge_proven")
live_sha = "5bf209fce928dc6d1620036d64d7ac6b48e8a487"
rc, out, err = run(
    fixtures / "ci_run_49750978760.json",
    fixtures / "web_run_49750978701.json",
    fixtures / "walk_run_49750978848.json",
    at=live_sha,
)
assert rc == 0 and out == "false" and "shard-plan" in err, (rc, out, err)
print("ok: ci-flow.merge-proven-skip.3 the pre-marker live run is not proven without its plan marker; marked designed-skip runs are proven")
PY

# ---- docs-only merge_queue proof (CI-LATENCY.1) ---------------------------------------------
python3 - "$tmp" <<'PY'
import io, json, sys
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path.cwd() / "scripts" / "ci"))
import merge_proven

tmp = Path(sys.argv[1])
sha = "a" * 40
def job(name, conclusion="success"):
    return {"name": name, "conclusion": conclusion}
def run_capture(name, jobs):
    path = tmp / name
    path.write_text(json.dumps({"id": 77, "head_sha": sha, "status": "completed",
                                "conclusion": "success", "jobs": jobs}))
    return path
base_jobs = [
    job("checks"), job("policy"), job("secret-scan"), job("no-private-refs"),
    job("checks-merge"), job("shard-plan (docs-only)", "skipped"),
    *[job(f"checks-shard ({n})", "skipped") for n in range(1, 9)],
    job("checks-fast", "skipped"), job("checks-lint", "skipped"), job("checks-build", "skipped"),
    job("checks-doc", "skipped"), job("design-pack", "skipped"),
    job("design-precheck", "skipped"), job("image", "skipped"), job("service-image", "skipped"),
]
web = tmp / "docs-web.json"
web.write_text(json.dumps({"id": 2, "head_sha": sha, "conclusion": "success",
                           "jobs": [{"name": "web-gate", "conclusion": "success"}]}))
walk = tmp / "docs-walk.json"
walk.write_text(json.dumps({"id": 3, "head_sha": sha, "conclusion": "success",
                            "jobs": [{"name": "walk-gate", "conclusion": "success"}]}))
def run(ci):
    out, err = io.StringIO(), io.StringIO()
    with redirect_stdout(out), redirect_stderr(err):
        rc = merge_proven.main(
            ["--run-json", str(ci), "--sha", sha,
             "--web-run-json", str(web), "--walk-run-json", str(walk)])
    return rc, out.getvalue().strip(), err.getvalue().strip()

ok = run_capture("docs-only.json", base_jobs)
rc, out, err = run(ok)
assert rc == 0 and out == "true", (rc, out, err)
print("ok: CI-LATENCY.1 docs-only queue run with the skipped docs-only marker is proven")

no_marker = run_capture("docs-only-no-marker.json", [j for j in base_jobs if j["name"] != "shard-plan (docs-only)"])
rc, out, err = run(no_marker)
assert rc == 0 and out == "false" and "shard-plan" in err, (rc, out, err)
bad_marker = run_capture("docs-only-bad-marker.json", [
    {**j, "name": "shard-plan (docs-only-typo)"} if j["name"] == "shard-plan (docs-only)" else j
    for j in base_jobs])
rc, out, err = run(bad_marker)
assert rc == 0 and out == "false" and "shard-plan" in err, (rc, out, err)
bad_shard = run_capture("docs-only-bad-shard.json", [
    {**j, "conclusion": "failure"} if j["name"] == "checks-shard (1)" else j for j in base_jobs])
rc, out, err = run(bad_shard)
assert rc == 0 and out == "false" and "checks-shard" in err, (rc, out, err)
print("ok: CI-LATENCY.1 a docs-only skip without a valid docs-only marker or with a red shard is not proven")
PY

# ---- #2852: proven main pushes skip the heavy web/walk suites; web classifies the whole stack --
job_block() {
  awk -v job="$1" '$0 ~ "^  " job ":$" {f=1; next} f && /^  [A-Za-z0-9_-]+:$/ {exit} f' "$2"
}
mergeproven_block() {
  awk '/^      - id: mergeproven$/ { f=1 } f && /^      - / && !/^      - id: mergeproven$/ { exit } f' "$1"
}

proven_step_gaps() { # <workflow> <gate-job> -> missing parts, one per line
  local wf="$1" gate="$2" out="" step cls perm
  step="$(mergeproven_block "$wf")"
  cls="$(job_block "$gate" "$wf")"
  if ! grep -qF -- '- id: mergeproven' "$wf"; then
    out+="the gate job has no mergeproven step; "
  fi
  if ! grep -qF "github.event_name == 'push' && github.ref == 'refs/heads/main'" <<<"$step"; then
    out+="the mergeproven step has no push-main guard; "
  fi
  if ! grep -qF 'python3 scripts/ci/merge_proven.py --repo "$REPO" --sha "$SHA"' <<<"$step"; then
    out+="the mergeproven step does not call merge_proven.py; "
  fi
  if ! grep -qF 'merge_proven=false' <<<"$step"; then
    out+="the mergeproven step is not fail-closed false; "
  fi
  if ! grep -qF 'merge_proven: ${{ steps.mergeproven.outputs.merge_proven }}' <<<"$cls"; then
    out+="the gate job has no merge_proven output; "
  fi
  for perm in 'contents: read' 'pull-requests: read' 'actions: read'; do
    if ! grep -qF "$perm" <<<"$cls"; then
      out+="the gate job lacks the '$perm' permission; "
    fi
  done
  printf '%s' "$out"
}

web_gaps() {
  local wf=".github/workflows/web.yml" out="" gate
  out+="$(proven_step_gaps "$wf" web-gate)"
  gate="$(job_block web-gate "$wf")"
  if grep -qE '^  (classify|web):$' "$wf"; then
    out+="web.yml still has a separate classify/web job; "
  fi
  if ! grep -qF 'id: changed' <<<"$gate" || ! grep -qF 'id: mergeproven' <<<"$gate"; then
    out+="web-gate does not own the classifier steps; "
  fi
  if ! grep -qF "steps.changed.outputs.ui == 'true'" <<<"$gate"; then
    out+="web-gate lost its ui condition; "
  fi
  if ! grep -qF "steps.mergeproven.outputs.merge_proven == 'true'" <<<"$gate"; then
    out+="web-gate has no proven push skip; "
  fi
  if ! grep -qF 'ui: ${{ steps.changed.outputs.ui }}' <<<"$gate"; then
    out+="web-gate lost its ui output; "
  fi
  if ! grep -qF 'run: bash scripts/ci/web-gate-decision.sh' <<<"$gate"; then
    out+="web-gate does not run the gate decision script; "
  fi
  if ! grep -qF 'MQ_BASE_REF: ${{ github.event.merge_group.base_ref }}' "$wf"; then
    out+="classify does not read merge_group.base_ref; "
  fi
  if ! grep -qF 'git merge-base "origin/$mq_base" "$MQ_HEAD"' "$wf"; then
    out+="merge_group classify is not diffed from the base branch merge-base; "
  fi
  if grep -qF 'diff_range="${MQ_BASE}..${MQ_HEAD}"' "$wf"; then
    out+="merge_group classify still diffs MQ_BASE..MQ_HEAD; "
  fi
  printf '%s' "$out"
}

walk_gaps() {
  local wf=".github/workflows/walk.yml" out="" gate
  out+="$(proven_step_gaps "$wf" walk-gate)"
  gate="$(job_block walk-gate "$wf")"
  if grep -qE '^  (classify|census|walk):$' "$wf"; then
    out+="walk.yml still has a separate classify/census/walk job; "
  fi
  if ! grep -qF 'id: changed' <<<"$gate" || ! grep -qF 'id: mergeproven' <<<"$gate"; then
    out+="walk-gate does not own the classifier steps; "
  fi
  if ! grep -qF "steps.changed.outputs.walk == 'true'" <<<"$gate"; then
    out+="walk-gate lost its walk condition; "
  fi
  if ! grep -qF "steps.mergeproven.outputs.merge_proven == 'true'" <<<"$gate"; then
    out+="walk-gate has no proven push skip; "
  fi
  if ! grep -qF 'walk: ${{ steps.changed.outputs.walk }}' <<<"$gate"; then
    out+="walk-gate lost its walk output; "
  fi
  if ! grep -qF 'run: bash scripts/ci/walk-gate-decision.sh' <<<"$gate"; then
    out+="walk-gate does not run the gate decision script; "
  fi
  # The live corpus must not come back as something the gate waits for (owner decision 2026-12-28).
  if grep -qE '^    needs:' <<<"$gate"; then
    out+="walk-gate depends on another job; "
  fi
  printf '%s' "$out"
}

doc_gaps() {
  local doc="docs/plans/03-DELIVERY.md" out="" budget flat
  budget="$(awk '/^## CI budget$/{f=1; next} f && /^## /{exit} f' "$doc")"
  flat="$(printf '%s\n' "$budget" | tr '\n' ' ' | tr -s ' ')"
  if ! grep -qF 'skips the heavy `web` and `walk` suites' <<<"$flat"; then
    out+="CI budget does not state the proven push skips the web and walk suites; "
  fi
  if ! grep -qF 'same-SHA merge-group proof' <<<"$flat"; then
    out+="CI budget does not state the web/walk gates pass on the same-SHA merge-group proof; "
  fi
  if ! grep -qF 'The `web` classifier also diffs the whole queue group from the base branch merge-base' <<<"$flat"; then
    out+="CI budget does not state the web classifier diffs the whole queue group; "
  fi
  if grep -qF "classifier's identical change is deferred" "$doc"; then
    out+="the stale deferred web-classifier line is back; "
  fi
  printf '%s' "$out"
}

web_missing="$(web_gaps)"
if [ -n "$web_missing" ]; then
  echo "FAIL: ci-flow.sibling-proven.1 $web_missing" >&2
  exit 1
fi
echo "ok: ci-flow.sibling-proven.1 web.yml looks up merge_proven on push main, skips web when proven and diffs merge_group from the merge-base"

walk_missing="$(walk_gaps)"
if [ -n "$walk_missing" ]; then
  echo "FAIL: ci-flow.sibling-proven.3 $walk_missing" >&2
  exit 1
fi
echo "ok: ci-flow.sibling-proven.3 walk.yml looks up merge_proven on push main and skips census/walk when proven"

doc_missing="$(doc_gaps)"
if [ -n "$doc_missing" ]; then
  echo "FAIL: ci-flow.sibling-proven.5 $doc_missing" >&2
  exit 1
fi
echo "ok: ci-flow.sibling-proven.5 CI budget names the proven web/walk skip and the whole-group web classify"
