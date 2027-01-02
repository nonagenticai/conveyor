#!/usr/bin/env bash
# Work-package PR CI budget harness (ADR 0043, issue #3832).
#
# Proves, offline, the workflow concurrency/supersession contract for the work-package PR CI
# budget (one ci-public pull_request run per work-package PR plus one merge_group validation
# and at most one fix run), the manual-only preflight trigger (branch pushes run no compile),
# the same-head body-edit dedupe, the superseded web run guard and the required-check parity.
# No network, no compile, seconds.
#
# Usage: bash scripts/ci/tests/work_package_ci_budget.sh [WPCB.1..WPCB.6|all]
#
# @verify=WPCB.1 a new push on the same wp/**/issue/** PR branch supersedes the in-flight pull_request run; edited runs never cancel the code suite
# @verify=WPCB.2 push-to-main and merge_group runs are never cancelled by workflow concurrency
# @verify=WPCB.3 preflight.yml is manual workflow_dispatch only (no branch push trigger) with the pin unchanged
# @verify=WPCB.4 a body-edit run skips pr-contract only when an in-flight code run (classify completed) at the same head will read the live body
# @verify=WPCB.5 a superseded web pull_request run skips the Playwright suite via the head-freshness guard
# @verify=WPCB.6 the harness is wired into ci_wiring and the eight required contexts are unchanged
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

ONLY="${1:-all}"
case "$ONLY" in
  all|WPCB.1|WPCB.2|WPCB.3|WPCB.4|WPCB.5|WPCB.6) ;;
  *) echo "work_package_ci_budget: unknown scenario $ONLY (want WPCB.1..WPCB.6)" >&2; exit 2 ;;
esac
want() { [ "$ONLY" = "all" ] || [ "$ONLY" = "$1" ]; }

TMP="$(mktemp -d "${TMPDIR:-/tmp}/work_package_ci_budget.XXXXXX")"
cleanup() { cd /; rm -rf "$TMP"; }
trap cleanup EXIT

fail=0
pass() { printf 'ok: %s\n' "$1"; }
bad() { printf 'FAIL: %s\n' "$1"; fail=1; }

# ── shared: ci-public concurrency expression evaluator ─────────────────────────────────────
cat >"$TMP/concurrency.py" <<'PY'
"""Evaluate the ci-public.yml workflow concurrency expression for fixture contexts."""
import re
import sys
from pathlib import Path


def top_block(text, key):
    lines = text.splitlines()
    start = next((i for i, l in enumerate(lines) if l.rstrip() == f"{key}:"), None)
    if start is None:
        return []
    end = next(
        (i for i in range(start + 1, len(lines)) if lines[i] and not lines[i][0].isspace()),
        len(lines),
    )
    return lines[start:end]


def scalar(block, key):
    pat = re.compile(rf"^\s*{re.escape(key)}:\s*(.*?)\s*$")
    for line in block:
        m = pat.match(line)
        if m:
            return m.group(1)
    return None


TOKEN_RE = re.compile(
    r"\s*(?:(&&|\|\||==|!=|[()!])|'([^']*)'|([A-Za-z_][A-Za-z0-9_.\-]*)|([0-9]+))"
)


def tokens(expr):
    pos = 0
    out = []
    while pos < len(expr):
        m = TOKEN_RE.match(expr, pos)
        if not m:
            raise ValueError(f"unknown token at {pos}: {expr[pos:pos + 20]!r}")
        op, string, ident, num = m.groups()
        if op is not None:
            out.append(("op", op))
        elif string is not None:
            out.append(("str", string))
        elif ident is not None:
            out.append(("id", ident))
        else:
            out.append(("num", int(num)))
        pos = m.end()
    return out


def truthy(value):
    if value is None or value is False:
        return False
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        return value != 0
    if isinstance(value, str):
        return value != ""
    return bool(value)


def eval_expr(expr, ctx):
    stream = tokens(expr)
    i = 0

    def peek():
        return stream[i] if i < len(stream) else None

    def take():
        nonlocal i
        tok = stream[i]
        i += 1
        return tok

    def primary():
        tok = peek()
        if tok is None:
            raise ValueError("expression ended early")
        kind, val = tok
        if kind == "op" and val == "(":
            take()
            res = parse_or()
            if take() != ("op", ")"):
                raise ValueError("unbalanced parentheses")
            return res
        if kind == "op" and val == "!":
            take()
            return not truthy(primary())
        if kind == "str":
            take()
            return val
        if kind == "num":
            take()
            return val
        if kind == "id":
            take()
            if val == "true":
                return True
            if val == "false":
                return False
            if val not in ctx:
                raise ValueError(f"unknown identifier {val!r}")
            return ctx[val]
        raise ValueError(f"unexpected token {tok!r}")

    def parse_cmp():
        left = primary()
        while peek() in (("op", "=="), ("op", "!=")):
            op = take()[1]
            right = primary()
            left = (left == right) if op == "==" else (left != right)
        return left

    def parse_and():
        left = parse_cmp()
        while peek() == ("op", "&&"):
            take()
            right = parse_cmp()
            left = right if truthy(left) else left
        return left

    def parse_or():
        left = parse_and()
        while peek() == ("op", "||"):
            take()
            right = parse_and()
            left = left if truthy(left) else right
        return left

    result = parse_or()
    if i != len(stream):
        raise ValueError(f"trailing tokens: {stream[i:]}")
    return result


def interpolate(template, ctx):
    return re.sub(
        r"\$\{\{\s*(.*?)\s*\}\}",
        lambda m: str(eval_expr(m.group(1), ctx)),
        template,
    )


def toggle(template, ctx):
    if template is None:
        return None
    if template.startswith("${{") and template.endswith("}}"):
        return truthy(eval_expr(template[3:-2].strip(), ctx))
    return {"true": True, "false": False}.get(template)


def ctx(event, ref, run_id, action="synchronize"):
    return {
        "github.event_name": event,
        "github.ref": ref,
        "github.run_id": run_id,
        "github.event.action": action,
        "github.event.pull_request.head.repo.full_name": "nonagenticai/conveyor",
    }


if __name__ == "__main__":
    mode = sys.argv[1]
    wf = Path(sys.argv[2]).read_text(encoding="utf-8")
    block = top_block(wf, "concurrency")
    group = scalar(block, "group")
    cancel = scalar(block, "cancel-in-progress")
    if not group or not cancel:
        print("missing concurrency group/cancel", file=sys.stderr)
        sys.exit(1)

    def g(event, ref, rid, action="synchronize"):
        return interpolate(group, ctx(event, ref, rid, action))

    def c(event, ref, rid, action="synchronize"):
        return toggle(cancel, ctx(event, ref, rid, action))

    out = []
    if mode == "WPCB.1":
        for ref in ("refs/heads/wp/T0-01a20255-demo", "refs/heads/issue/3832-ci-budget", "refs/pull/7/merge"):
            a, b = g("pull_request", ref, 1), g("pull_request", ref, 2)
            if a != b:
                out.append(f"pull_request {ref}: two code runs use different groups ({a!r}/{b!r})")
            if c("pull_request", ref, 1) is not True:
                out.append(f"pull_request {ref}: cancel-in-progress is not true")
        ed1 = g("pull_request", "refs/heads/wp/T0-01a20255-demo", 1, "edited")
        ed2 = g("pull_request", "refs/heads/wp/T0-01a20255-demo", 2, "edited")
        code = g("pull_request", "refs/heads/wp/T0-01a20255-demo", 1)
        if ed1 == ed2:
            out.append(f"edited runs share a group ({ed1!r})")
        if ed1 == code:
            out.append(f"edited run shares the code-suite group ({ed1!r})")
        if c("pull_request", "refs/heads/wp/T0-01a20255-demo", 1, "edited") is not False:
            out.append("edited run can cancel the in-flight code suite")
    elif mode == "WPCB.2":
        for event, ref in (
            ("push", "refs/heads/main"),
            ("merge_group", "gh-readonly-queue/main/pr-1-aaaa"),
            ("workflow_dispatch", "refs/heads/main"),
        ):
            g1, g2 = g(event, ref, 21), g(event, ref, 22)
            if g1 == g2:
                out.append(f"{event} {ref}: runs share one group ({g1!r})")
            if c(event, ref, 21) is not False:
                out.append(f"{event} {ref}: cancel-in-progress is not false")
    if out:
        print("\n".join(out), file=sys.stderr)
        sys.exit(1)
PY

run_concurrency() { # <mode>
  if python3 -I "$TMP/concurrency.py" "$1" .github/workflows/ci-public.yml; then
    return 0
  fi
  return 1
}

if want WPCB.1; then
  if run_concurrency WPCB.1; then
    pass "WPCB.1 same-branch pull_request supersession uses one group with cancel-in-progress; edited runs stay isolated"
  else
    bad "WPCB.1 concurrency supersession contract failed"
  fi
fi

if want WPCB.2; then
  if run_concurrency WPCB.2 && bash scripts/ci/tests/workflow_cancel_guard.sh >/dev/null 2>&1; then
    pass "WPCB.2 push-main and merge_group runs keep per-run groups with cancel-in-progress false; cancel guard passes"
  else
    bad "WPCB.2 default-branch/merge_group no-cancel contract failed"
  fi
fi

if want WPCB.3; then
  if python3 -I - <<'PY'
import json
import re
import sys
from pathlib import Path

problems = []
preflight = Path(".github/workflows/preflight.yml").read_text(encoding="utf-8")


def on_block(text):
    m = re.search(r"(?ms)^on:\s*\n(.*?)(?=^\S|\Z)", text)
    return m.group(1) if m else ""


def has_push(text):
    return re.search(r"(?m)^  push:\s*$", on_block(text)) is not None


if has_push(preflight):
    problems.append("preflight.yml still has a push trigger (branch pushes must not run compile)")
if not re.search(r"(?m)^  workflow_dispatch:\s*$", on_block(preflight)):
    problems.append("preflight.yml lost its manual workflow_dispatch trigger")

# Mutation control: adding a push trigger to the real text must make the same predicate fail.
mut = preflight.replace("on:\n  workflow_dispatch:", "on:\n  workflow_dispatch:\n  push:\n    branches: ['issue/**']")
if not has_push(mut):
    problems.append("mutation control: adding push to preflight was not observable")

manifest = json.loads(Path("scripts/ci/workflow-pins.json").read_text(encoding="utf-8"))
sha = manifest["pins"]["nonagenticai/ci-workflows/.github/workflows/rust-preflight.yml"]["current_sha"]
if f"nonagenticai/ci-workflows/.github/workflows/rust-preflight.yml@{sha}" not in preflight:
    problems.append("preflight.yml pin differs from scripts/ci/workflow-pins.json current_sha")

gates = json.loads(Path("scripts/ci/workflow_gates.json").read_text(encoding="utf-8"))
entry = gates.get("workflows", {}).get("preflight.yml", {})
reason = entry.get("reason", "")
if entry.get("class") != "non-pr-event" or entry.get("required_contexts") != []:
    problems.append("workflow_gates.json preflight entry is not a non-required non-pr-event")
if "workflow_dispatch" not in reason or "issue/**" in reason:
    problems.append("workflow_gates.json preflight reason does not describe manual dispatch only")

if problems:
    print("\n".join(problems), file=sys.stderr)
    sys.exit(1)
PY
  then
    pass "WPCB.3 preflight.yml is manual workflow_dispatch only (no branch push trigger) with the pin unchanged"
  else
    bad "WPCB.3 preflight manual-dispatch contract failed"
  fi
fi

# Extract a workflow step's run: | block by a literal needle (id/name line).
extract_step() { # <workflow> <needle> <out>
  python3 -I - "$1" "$2" "$3" <<'PY'
import re
import sys
from pathlib import Path

wf, needle, out = Path(sys.argv[1]).read_text(encoding="utf-8").splitlines(), sys.argv[2], Path(sys.argv[3])
start = next((i for i, l in enumerate(wf) if needle in l), None)
if start is None:
    raise SystemExit(f"anchor {needle!r} not found")
end = len(wf)
for j in range(start + 1, len(wf)):
    if re.match(r"^      - ", wf[j]) or re.match(r"^  [A-Za-z0-9_-]+:\s*$", wf[j]):
        end = j
        break
block = wf[start:end]
run_i = next((i for i, l in enumerate(block) if l.strip() == "run: |"), None)
if run_i is None:
    raise SystemExit(f"no run: | block under {needle!r}")
indent = len(block[run_i]) - len(block[run_i].lstrip())
body = []
for line in block[run_i + 1:]:
    if line.strip() == "":
        body.append("")
        continue
    if len(line) - len(line.lstrip()) <= indent:
        break
    body.append(line[indent + 2:])
out.write_text("\n".join(body) + "\n", encoding="utf-8")
PY
}

if want WPCB.4; then
  extract_step .github/workflows/ci-public.yml 'id: in_flight' "$TMP/dedupe.sh"
  dedupe_gaps="$(python3 -I - <<'PY'
import re
from pathlib import Path
lines = Path(".github/workflows/ci-public.yml").read_text(encoding="utf-8").splitlines()
start = next((i for i, l in enumerate(lines) if l.rstrip() == "  pr-contract:"), None)
end = next((i for i in range(start + 1, len(lines)) if re.match(r"^  [A-Za-z0-9_-]+:\s*$", lines[i])), len(lines)) if start is not None else 0
block = "\n".join(lines[start:end])
gaps = []
if "id: in_flight" not in block:
    gaps.append("pr-contract has no in_flight dedupe step")
if block.count("if: ${{ steps.in_flight.outputs.redundant != 'true' }}") < 3:
    gaps.append("checkout/snapshot/contract steps are not all gated on redundant != true")
if "actions: read" not in block:
    gaps.append("pr-contract lacks actions: read for the in-flight lookup")
print("; ".join(gaps), end="")
PY
)"
  if [ -n "$dedupe_gaps" ]; then
    bad "WPCB.4 $dedupe_gaps"
  else
    fakebin="$TMP/fake-gh-dedupe"
    mkdir -p "$fakebin"
    cat >"$fakebin/gh" <<'SH'
#!/usr/bin/env bash
if [ -n "${FAKE_GH_FAIL:-}" ]; then exit 1; fi
url=""
for a in "$@"; do case "$a" in repos/*) url="$a" ;; esac; done
case "$url" in
  *"/runs?"*) printf '%s\n' ${FAKE_RUNS:-} ;;
  *"/actions/runs/"*"/jobs?"*)
    rid=$(printf '%s' "$url" | sed -E 's#.*/actions/runs/([0-9]+)/jobs.*#\1#')
    var="FAKE_JOBS_${rid}"
    if [ -n "${!var:-}" ]; then printf '%s' "${!var}"; else printf '{"jobs":[]}'; fi ;;
  *) exit 1 ;;
esac
SH
    chmod +x "$fakebin/gh"
    run_dedupe() { # env assignments...
      : >"$TMP/out"
      env REPO=o/r PR_NUMBER=1 HEAD_SHA=aaa RUN_ID=555 GH_TOKEN=x GITHUB_OUTPUT="$TMP/out" \
        PATH="$fakebin:$PATH" "$@" bash "$TMP/dedupe.sh" >/dev/null 2>&1
      sed -n 's/^redundant=//p' "$TMP/out" | tail -1
    }
    jobs_code_queued='{"jobs":[{"name":"classify","status":"completed","conclusion":"success"},{"name":"checks-fast","status":"queued"},{"name":"pr-contract","status":"queued"}]}'
    jobs_code_running='{"jobs":[{"name":"classify","status":"completed","conclusion":"success"},{"name":"checks-fast","status":"in_progress"},{"name":"pr-contract","status":"in_progress"}]}'
    # The classify-window state: an edited peer's classify is still queued, so its code jobs
    # look queued exactly like a code suite. Two edited peers starting together must NOT skip.
    jobs_edited_classify_window='{"jobs":[{"name":"classify","status":"queued"},{"name":"checks-fast","status":"queued"},{"name":"pr-contract","status":"queued"}]}'
    jobs_edited='{"jobs":[{"name":"classify","status":"completed","conclusion":"success"},{"name":"checks-fast","status":"completed","conclusion":"skipped"},{"name":"pr-contract","status":"completed"}]}'
    jobs_no_contract='{"jobs":[{"name":"classify","status":"completed","conclusion":"success"},{"name":"checks-build","status":"queued"}]}'
    ok4=1
    if [ "$(run_dedupe FAKE_RUNS="100" FAKE_JOBS_100="$jobs_code_queued")" != "true" ]; then
      echo "FAIL: WPCB.4 in-flight code run with queued pr-contract not marked redundant" >&2; ok4=0
    fi
    if [ "$(run_dedupe FAKE_RUNS="100" FAKE_JOBS_100="$jobs_code_running")" != "false" ]; then
      echo "FAIL: WPCB.4 in-progress pr-contract must run the contract" >&2; ok4=0
    fi
    if [ "$(run_dedupe FAKE_RUNS="100" FAKE_JOBS_100="$jobs_edited_classify_window")" != "false" ]; then
      echo "FAIL: WPCB.4 an edited peer still in its classify window must not suppress the contract" >&2; ok4=0
    fi
    if [ "$(run_dedupe FAKE_RUNS="100" FAKE_JOBS_100="$jobs_edited")" != "false" ]; then
      echo "FAIL: WPCB.4 an edited peer run must not suppress the contract" >&2; ok4=0
    fi
    if [ "$(run_dedupe FAKE_RUNS="100" FAKE_JOBS_100="$jobs_no_contract")" != "true" ]; then
      echo "FAIL: WPCB.4 active code run with no pr-contract job yet not marked redundant" >&2; ok4=0
    fi
    if [ "$(run_dedupe FAKE_RUNS="555")" != "false" ]; then
      echo "FAIL: WPCB.4 self run must not mark redundant" >&2; ok4=0
    fi
    if [ "$(run_dedupe FAKE_GH_FAIL=1)" != "false" ]; then
      echo "FAIL: WPCB.4 lookup failure must fail open (redundant=false)" >&2; ok4=0
    fi
    if [ "$ok4" -eq 1 ]; then
      pass "WPCB.4 body-edit run skips pr-contract only when an in-flight code run at the same head will read the live body"
    else
      bad "WPCB.4 body-edit dedupe behaviour failed"
    fi
  fi
fi

if want WPCB.5; then
  extract_step .github/workflows/web.yml 'name: superseded pull_request head guard' "$TMP/web-fresh.sh"
  fresh_gaps="$(python3 -I - <<'PY'
from pathlib import Path
s = Path(".github/workflows/web.yml").read_text(encoding="utf-8")
gaps = []
for needle in (
    "SUPERSEDED: ${{ steps.freshness.outputs.superseded }}",
    "superseded by a newer pull_request head; ui=false for this old commit",
    "steps.changed.outputs.ui == 'true'",
):
    if needle not in s:
        gaps.append(f"web.yml lacks {needle!r}")
print("; ".join(gaps), end="")
PY
)"
  if [ -n "$fresh_gaps" ]; then
    bad "WPCB.5 $fresh_gaps"
  else
    fakebin="$TMP/fake-gh-web"
    mkdir -p "$fakebin"
    cat >"$fakebin/gh" <<'SH'
#!/usr/bin/env bash
if [ -n "${FAKE_GH_FAIL:-}" ]; then exit 1; fi
printf '%s\n' "${FAKE_CURRENT_SHA:-}"
SH
    chmod +x "$fakebin/gh"
    run_fresh() { # env assignments...
      : >"$TMP/out"
      env REPO=o/r PR_NUMBER=1 HEAD_SHA=aaa GH_TOKEN=x GITHUB_OUTPUT="$TMP/out" \
        PATH="$fakebin:$PATH" "$@" bash "$TMP/web-fresh.sh" >/dev/null 2>&1
      sed -n 's/^superseded=//p' "$TMP/out" | tail -1
    }
    ok5=1
    [ "$(run_fresh FAKE_CURRENT_SHA=aaa)" = "false" ] || { echo "FAIL: WPCB.5 current head not fresh" >&2; ok5=0; }
    [ "$(run_fresh FAKE_CURRENT_SHA=bbb)" = "true" ] || { echo "FAIL: WPCB.5 moved head not superseded" >&2; ok5=0; }
    [ "$(run_fresh FAKE_GH_FAIL=1)" = "false" ] || { echo "FAIL: WPCB.5 lookup error not fail-open" >&2; ok5=0; }
    if [ "$ok5" -eq 1 ]; then
      pass "WPCB.5 superseded web pull_request run reports superseded and keeps the suite off; lookup errors fail open"
    else
      bad "WPCB.5 web freshness guard behaviour failed"
    fi
  fi
fi

if want WPCB.6; then
  ok6=1
  python3 -I scripts/ci/check-workflow-gates.py --check >/dev/null 2>&1 || {
    echo "FAIL: WPCB.6 check-workflow-gates.py --check failed" >&2; ok6=0
  }
  python3 -I - <<'PY' || ok6=0
import json
import sys
from pathlib import Path

gates = json.loads(Path("scripts/ci/workflow_gates.json").read_text(encoding="utf-8"))["workflows"]
contexts = set()
for entry in gates.values():
    contexts.update(entry.get("required_contexts") or [])
want = {
    "checks", "checks-fast", "secret-scan", "no-private-refs",
    "image", "service-image", "web-gate", "walk-gate",
}
if contexts != want:
    print(f"FAIL: WPCB.6 required contexts changed: {sorted(contexts)} != {sorted(want)}", file=sys.stderr)
    sys.exit(1)
wiring = Path("scripts/ci/tests/ci_wiring.sh").read_text(encoding="utf-8")
if "bash scripts/ci/tests/work_package_ci_budget.sh" not in wiring:
    print("FAIL: WPCB.6 ci_wiring.sh does not run the work_package_ci_budget harness", file=sys.stderr)
    sys.exit(1)
delivery = Path("docs/plans/03-DELIVERY.md").read_text(encoding="utf-8")
for needle in ("Project PR CI budget", "wp/<project-key>-<wp8>-<slug>", "wp/**"):
    if needle not in delivery:
        print(f"FAIL: WPCB.6 03-DELIVERY.md lacks {needle!r}", file=sys.stderr)
        sys.exit(1)
skill = Path(".claude/skills/conveyor-ci-flow/SKILL.md").read_text(encoding="utf-8")
for needle in ("Project PR budget", "wp/<project-key>-<wp8>-<slug>", "wp/**"):
    if needle not in skill:
        print(f"FAIL: WPCB.6 conveyor-ci-flow skill lacks {needle!r}", file=sys.stderr)
        sys.exit(1)
PY
  if [ "$ok6" -eq 1 ]; then
    pass "WPCB.6 harness wired into ci_wiring; workflow-gates inventory passes with the same eight required contexts; docs name the budget and wp/**"
  else
    bad "WPCB.6 harness wiring/required-check parity failed"
  fi
fi

[ "$fail" -eq 0 ] || exit 1
