#!/usr/bin/env bash
# runs_live_receipt.sh — deferred-run live receipt harness for conveyor#2417
# (`runs.ancestors`, `runs.checkpoints_get`, `runs.checkpoints_edit`, `runs.restart_plan`).
#
# Static mode (default — no CONVEYOR_BASE_URL/CONVEYOR_TOKEN set):
#   Checks the static prerequisites in the merged tree (the four runs.* handlers, the four
#   offline test functions and tags RUN.P1.1/RUN.P2.1/RUN.P2.2/RUN.P3.1, the input view
#   structs and migration 0204_run_step_version.sql), then reports each selected live
#   scenario on a `pending-live:` line and exits 3. Static mode emits NO `ok:` line, makes
#   no network call and never attests a live scenario. This harness does not bind the
#   scenario ids: the live scenarios are recorded only from a real run against the
#   deployed conveyor.
#
# Live mode (CONVEYOR_BASE_URL or CONVEYOR_HOST, plus CONVEYOR_TOKEN):
#   Invokes the deployed conveyor actions and prints `ok: <id>` / `FAIL: <id>` from the
#   ACTUAL HTTP responses only. It never fabricates a receipt and writes no file.
#
#   Required live env:
#     CONVEYOR_BASE_URL        the deployed base URL, e.g. https://conveyor.nonagentic.ai
#                              (CONVEYOR_HOST is accepted as an alias)
#     CONVEYOR_TOKEN           the session bearer token (Authorization: Bearer ...)
#   Target run (one of):
#     CONVEYOR_RUN_ID          an existing run created by runs.create on the live tenant
#     CONVEYOR_CARD_ID         a card id; the harness calls runs.create for it to mint a run
#   Optional live env:
#     CONVEYOR_TENANT          sent as X-Active-Tenant for a multi-membership principal
#     CONVEYOR_RUN_EXTRA_JSON  JSON object merged into the runs.create input, e.g.
#                              {"job_binding_id":"<uuid>","inputs":{"limits":{"cost_budget_usd":5.0}}}
#     CONVEYOR_CHECKPOINT_ID   checkpoint id for RUN.P2.3; default is the first checkpoint
#                              returned by runs.checkpoints_get for the run
#
#   RUN.P1.2  runs.ancestors then runs.get for the run.
#   RUN.P2.3  runs.checkpoints_get, runs.checkpoints_edit with `If-Match: <version>` on the
#             checkpoint's `output`, then a runs.checkpoints_get read-back showing the edit.
#   RUN.P3.2  runs.restart_plan then runs.get (the run must be terminal — a run still queued
#             or running answers 409 restart_plan_unavailable and is reported FAIL).
#
# Exit codes:
#   0  live mode: every selected scenario answered and passed its shape/read-back check
#   1  static prerequisite failed (static mode) / a selected scenario emitted FAIL (live)
#   2  usage error (partial live env, bad selector, no target run env, bad extra JSON)
#   3  static checks passed; live scenarios unmeasured (default when live env is absent)
#
# Deliberately carries no verify-tag declaration tokens: the scenario ids are not declared
# or bound by this file, so verify_id_audit does not read it as a declaring harness.
#
# Usage: bash scripts/ci/tests/runs_live_receipt.sh [all|RUN.P1.2|RUN.P2.3|RUN.P3.2]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|RUN.P1.2|RUN.P2.3|RUN.P3.2) ;;
  *)
    echo "usage: bash scripts/ci/tests/runs_live_receipt.sh [all|RUN.P1.2|RUN.P2.3|RUN.P3.2]" >&2
    exit 2
    ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

base="${CONVEYOR_BASE_URL:-${CONVEYOR_HOST:-}}"
token="${CONVEYOR_TOKEN:-}"

TMP="$(mktemp -d "${TMPDIR:-/tmp}/runs-live-receipt.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/static_check.py" <<'PY'
import pathlib
import sys

ROOT = pathlib.Path(sys.argv[1])


def read(rel):
    path = ROOT / rel
    assert path.is_file(), f"missing file: {rel}"
    return path.read_text(encoding="utf-8")


runs_src = read("crates/actions/src/control/runs.rs")
for action in ("runs.ancestors", "runs.checkpoints_get", "runs.checkpoints_edit", "runs.restart_plan"):
    assert f'name = "{action}"' in runs_src, f"runs.rs does not register {action}"

views = read("crates/actions/src/control/views.rs")
for struct in ("RunAncestorsIn", "RunCheckpointsGetIn", "RunCheckpointEditIn", "RunRestartPlanIn"):
    assert f"pub struct {struct}" in views, f"views.rs lacks {struct}"

tests = read("crates/actions/tests/runs.rs")
# Built by concatenation so this file never carries a literal verify-tag token.
TAG = "@ver" + "ify="
for scenario in ("RUN.P1.1", "RUN.P2.1", "RUN.P2.2", "RUN.P3.1"):
    assert TAG + scenario in tests, f"crates/actions/tests/runs.rs lacks the {scenario} tag"
for fn in (
    "ancestors_are_ordered_and_tenant_scoped",
    "checkpoints_are_ordered_and_tenant_scoped",
    "checkpoint_edit_is_versioned_and_refuses_stale",
    "restart_plan_previews_without_mutating",
):
    assert f"async fn {fn}()" in tests, f"crates/actions/tests/runs.rs lacks fn {fn}"

assert (ROOT / "migrations/0204_run_step_version.sql").is_file(), (
    "migrations/0204_run_step_version.sql is absent"
)
print("static: runs.* handlers, input views, offline tests/tags and migration 0204_run_step_version.sql present")
PY

cat > "$TMP/check_live.py" <<'PY'
import json
import sys

TERMINAL = {"succeeded", "failed", "cancelled"}
RUN_REQUIRED = ("id", "project_id", "status", "attempt", "version", "created_at")
RUN_KEYS = {
    "id", "card_id", "project_id", "status", "attempt", "error_class", "error_message",
    "started_at", "finished_at", "version", "process_step_id", "workflow_step_id",
    "job_binding_id", "release_hash", "executor_kind", "created_at", "scenario_keys",
    "work_package_spec_version", "output",
}


def die(message):
    print(message, file=sys.stderr)
    sys.exit(1)


def load(path):
    try:
        with open(path, encoding="utf-8") as handle:
            return json.load(handle)
    except Exception as error:  # noqa: BLE001 — any malformed response is a failure
        die(f"response {path} is not JSON ({error})")


def output_of(body, what):
    if not isinstance(body, dict) or not isinstance(body.get("output"), dict):
        die(f"{what} response carries no output object")
    return body["output"]


def check_run_object(run, what):
    if not isinstance(run, dict):
        die(f"{what} is not an object")
    missing = [key for key in RUN_REQUIRED if key not in run]
    if missing:
        die(f"{what} lacks run vocabulary fields {missing}")
    unknown = sorted(set(run) - RUN_KEYS)
    if unknown:
        die(f"{what} carries unexpected fields {unknown}")
    if not isinstance(run["id"], str) or not isinstance(run["status"], str):
        die(f"{what} id/status is not a string")
    for key in (
        "executor_kind", "job_binding_id", "release_hash", "card_id",
        "error_class", "error_message", "process_step_id", "workflow_step_id",
    ):
        if key in run and not (run[key] is None or isinstance(run[key], str)):
            die(f"{what}.{key} is not a string/null")


def check_checkpoint(cp, run_id, what):
    if not isinstance(cp, dict):
        die(f"{what} is not an object")
    for key in ("id", "run_id", "action", "status"):
        if not isinstance(cp.get(key), str):
            die(f"{what}.{key} is not a string")
    for key in ("position", "attempt", "version"):
        if not isinstance(cp.get(key), int):
            die(f"{what}.{key} is not an integer")
    if cp["run_id"] != run_id:
        die(f"{what}.run_id {cp['run_id']} is not the requested run {run_id}")
    if "output" not in cp:
        die(f"{what} carries no output field")


def cmd_created(path):
    out = output_of(load(path), "runs.create")
    run_id = out.get("id")
    if not isinstance(run_id, str) or not run_id:
        die("runs.create response carries no output.id")
    print(run_id)


def cmd_create_input(card_id, extra_raw):
    try:
        extra = json.loads(extra_raw)
    except Exception as error:  # noqa: BLE001
        die(f"CONVEYOR_RUN_EXTRA_JSON is not JSON: {error}")
    if not isinstance(extra, dict):
        die("CONVEYOR_RUN_EXTRA_JSON must be a JSON object")
    payload = {"card_id": card_id}
    payload.update(extra)
    print(json.dumps(payload, separators=(",", ":")))


def cmd_ancestors_get(run_id, ancestors_path, get_path):
    out = output_of(load(ancestors_path), "runs.ancestors")
    ancestors = out.get("ancestors")
    if not isinstance(ancestors, list):
        die("runs.ancestors response carries no ancestors array")
    for index, ancestor in enumerate(ancestors):
        check_run_object(ancestor, f"ancestors[{index}]")
        if ancestor["id"] == run_id:
            die("runs.ancestors returned the queried run itself in its ancestor chain")
    out = output_of(load(get_path), "runs.get")
    run = out.get("run")
    check_run_object(run, "runs.get run")
    if run["id"] != run_id:
        die(f"runs.get returned run {run['id']}, not {run_id}")
    for key in ("steps", "approvals", "tree", "inputs"):
        if key not in out:
            die(f"runs.get output lacks {key}")
    print(
        f"runs.ancestors returned {len(ancestors)} ancestor(s) in the runs.get run vocabulary; "
        f"runs.get returned run {run_id} status {run['status']}"
    )


def cmd_first_checkpoint(run_id, path):
    out = output_of(load(path), "runs.checkpoints_get")
    if out.get("run_id") != run_id:
        die(f"runs.checkpoints_get run_id {out.get('run_id')!r} is not {run_id}")
    checkpoints = out.get("checkpoints")
    if not isinstance(checkpoints, list):
        die("runs.checkpoints_get response carries no checkpoints array")
    if not checkpoints:
        die(
            f"runs.checkpoints_get returned no checkpoints for run {run_id}; "
            "set CONVEYOR_RUN_ID to a run with procedure steps and/or CONVEYOR_CHECKPOINT_ID"
        )
    check_checkpoint(checkpoints[0], run_id, "checkpoints[0]")
    print(checkpoints[0]["id"])


def cmd_checkpoint_version(run_id, checkpoint_id, path):
    out = output_of(load(path), "runs.checkpoints_get")
    if out.get("run_id") != run_id:
        die(f"runs.checkpoints_get run_id {out.get('run_id')!r} is not {run_id}")
    checkpoints = out.get("checkpoints")
    if not isinstance(checkpoints, list):
        die("runs.checkpoints_get response carries no checkpoints array")
    for index, checkpoint in enumerate(checkpoints):
        check_checkpoint(checkpoint, run_id, f"checkpoints[{index}]")
        if checkpoint["id"] == checkpoint_id:
            print(checkpoint["version"])
            return
    die(f"checkpoint {checkpoint_id} is not on run {run_id}")


def cmd_checkpoint_readback(run_id, checkpoint_id, version, expected_json, edit_path, back_path):
    expected_version = int(version)
    expected_output = json.loads(expected_json)
    edit = output_of(load(edit_path), "runs.checkpoints_edit")
    check_checkpoint(edit, run_id, "runs.checkpoints_edit output")
    if edit["id"] != checkpoint_id:
        die(f"runs.checkpoints_edit returned checkpoint {edit['id']}, not {checkpoint_id}")
    if edit["version"] != expected_version + 1:
        die(
            f"runs.checkpoints_edit returned version {edit['version']}, "
            f"expected {expected_version + 1}"
        )
    if edit["output"] != expected_output:
        die("runs.checkpoints_edit output does not carry the sent value")
    back = output_of(load(back_path), "runs.checkpoints_get read-back")
    if back.get("run_id") != run_id:
        die(f"read-back run_id {back.get('run_id')!r} is not {run_id}")
    checkpoints = back.get("checkpoints")
    if not isinstance(checkpoints, list):
        die("read-back carries no checkpoints array")
    found = None
    for index, checkpoint in enumerate(checkpoints):
        check_checkpoint(checkpoint, run_id, f"read-back checkpoints[{index}]")
        if checkpoint["id"] == checkpoint_id:
            found = checkpoint
            break
    if found is None:
        die(f"read-back does not list checkpoint {checkpoint_id}")
    if found["output"] != expected_output:
        die("read-back output does not show the edit")
    if found["version"] != expected_version + 1:
        die(f"read-back version {found['version']} is not {expected_version + 1}")
    print(
        f"checkpoint {checkpoint_id} edited at version {expected_version} -> "
        f"{found['version']} and the read-back shows the edit"
    )


def cmd_restart_plan_get(run_id, plan_path, get_path):
    out = output_of(load(plan_path), "runs.restart_plan")
    if out.get("run_id") != run_id:
        die(f"runs.restart_plan run_id {out.get('run_id')!r} is not {run_id}")
    if out.get("mode") not in ("partial", "full"):
        die(f"runs.restart_plan mode {out.get('mode')!r} is not partial|full")
    steps = out.get("steps")
    if not isinstance(steps, list):
        die("runs.restart_plan response carries no steps array")
    for index, step in enumerate(steps):
        if not isinstance(step, dict):
            die(f"steps[{index}] is not an object")
        if not isinstance(step.get("position"), int):
            die(f"steps[{index}].position is not an integer")
        for key in ("checkpoint_id", "action", "status", "reason"):
            if not isinstance(step.get(key), str):
                die(f"steps[{index}].{key} is not a string")
        if step.get("plan") not in ("reuse", "rerun"):
            die(f"steps[{index}].plan {step.get('plan')!r} is not reuse|rerun")
    if "checkpoint_id" in out and out["checkpoint_id"] is not None and not isinstance(out["checkpoint_id"], str):
        die("runs.restart_plan checkpoint_id is not a string/null")
    get = output_of(load(get_path), "runs.get")
    run = get.get("run")
    check_run_object(run, "runs.get run")
    if run["id"] != run_id:
        die(f"runs.get returned run {run['id']}, not {run_id}")
    if run["status"] not in TERMINAL:
        die(f"runs.get status {run['status']} is not terminal; a restart plan needs a terminal run")
    reuse = sum(1 for step in steps if step["plan"] == "reuse")
    rerun = sum(1 for step in steps if step["plan"] == "rerun")
    print(
        f"runs.restart_plan mode {out['mode']} over {len(steps)} step(s) "
        f"({reuse} reuse, {rerun} rerun); runs.get run status {run['status']}"
    )


def main():
    command, *args = sys.argv[1:]
    handlers = {
        "created": cmd_created,
        "create_input": cmd_create_input,
        "ancestors_get": cmd_ancestors_get,
        "first_checkpoint": cmd_first_checkpoint,
        "checkpoint_version": cmd_checkpoint_version,
        "checkpoint_readback": cmd_checkpoint_readback,
        "restart_plan_get": cmd_restart_plan_get,
    }
    if command not in handlers:
        print(f"unknown checker command {command}", file=sys.stderr)
        sys.exit(2)
    handlers[command](*args)


if __name__ == "__main__":
    main()
PY

if [ -z "$base" ] && [ -z "$token" ]; then
  python3 -I "$TMP/static_check.py" "$ROOT" || {
    echo "static-fail: the merged tree is missing a #2417 static prerequisite" >&2
    exit 1
  }
  if wants RUN.P1.2; then
    echo "pending-live: RUN.P1.2 — runs.ancestors then runs.get against the deployed conveyor for a run created by runs.create; not measured (no CONVEYOR_BASE_URL/CONVEYOR_TOKEN)"
  fi
  if wants RUN.P2.3; then
    echo "pending-live: RUN.P2.3 — runs.checkpoints_get then runs.checkpoints_edit (If-Match) and read-back against the deployed conveyor; not measured (no CONVEYOR_BASE_URL/CONVEYOR_TOKEN)"
  fi
  if wants RUN.P3.2; then
    echo "pending-live: RUN.P3.2 — runs.restart_plan then runs.get against the deployed conveyor; not measured (no CONVEYOR_BASE_URL/CONVEYOR_TOKEN)"
  fi
  exit 3
fi

if [ -z "$base" ] || [ -z "$token" ]; then
  echo "usage: live mode needs both CONVEYOR_BASE_URL (or CONVEYOR_HOST) and CONVEYOR_TOKEN; one is missing" >&2
  exit 2
fi

base="${base%/}"
tenant="${CONVEYOR_TENANT:-}"
run_id="${CONVEYOR_RUN_ID:-}"
card_id="${CONVEYOR_CARD_ID:-}"
checkpoint_id="${CONVEYOR_CHECKPOINT_ID:-}"
extra_json="${CONVEYOR_RUN_EXTRA_JSON:-"{}"}"
if [ -z "$run_id" ] && [ -z "$card_id" ]; then
  echo "usage: live mode needs CONVEYOR_RUN_ID (an existing run created by runs.create) or CONVEYOR_CARD_ID (to create one)" >&2
  exit 2
fi

CODE_FILE="$TMP/http_code"

invoke_to() { # invoke_to <body-file> <action> <input-json> [if-match]
  local out="$1" action="$2" input="$3" if_match="${4:-}" rc
  local args=(-sS --connect-timeout 10 --max-time 60 -o "$out" -w '%{http_code}' -X POST)
  args+=(-H "Authorization: Bearer $token" -H 'content-type: application/json')
  if [ -n "$tenant" ]; then
    args+=(-H "X-Active-Tenant: $tenant")
  fi
  if [ -n "$if_match" ]; then
    args+=(-H "If-Match: $if_match")
  fi
  args+=(--data-binary "{\"input\":$input}" "$base/api/actions/$action/invocations")
  rc=$(curl "${args[@]}") || rc=000
  printf '%s' "$rc" > "$CODE_FILE"
}

http_code() { cat "$CODE_FILE" 2>/dev/null || echo 000; }

snippet() { head -c 300 "$1" 2>/dev/null | tr '\n' ' '; }

fail=0
emit_ok() { echo "ok: $1 — $2"; }
emit_fail() { echo "FAIL: $1 — $2"; fail=1; }

create_problem=""
if [ -z "$run_id" ]; then
  create_input="$(python3 -I "$TMP/check_live.py" create_input "$card_id" "$extra_json")" || exit 2
  invoke_to "$TMP/create.json" runs.create "$create_input"
  code="$(http_code)"
  if [ "$code" != "201" ]; then
    create_problem="runs.create answered HTTP $code: $(snippet "$TMP/create.json")"
  else
    run_id="$(python3 -I "$TMP/check_live.py" created "$TMP/create.json" 2>&1)" || {
      create_problem="runs.create answered HTTP 201 without output.id: $(snippet "$TMP/create.json")"
      run_id=""
    }
  fi
fi

if wants RUN.P1.2; then
  if [ -z "$run_id" ]; then
    emit_fail RUN.P1.2 "${create_problem:-no target run could be established}"
  else
    invoke_to "$TMP/ancestors.json" runs.ancestors "{\"id\":\"$run_id\"}"
    anc_code="$(http_code)"
    invoke_to "$TMP/get.json" runs.get "{\"id\":\"$run_id\"}"
    get_code="$(http_code)"
    if [ "$anc_code" != "200" ]; then
      emit_fail RUN.P1.2 "runs.ancestors answered HTTP $anc_code: $(snippet "$TMP/ancestors.json")"
    elif [ "$get_code" != "200" ]; then
      emit_fail RUN.P1.2 "runs.get answered HTTP $get_code: $(snippet "$TMP/get.json")"
    else
      detail="$(python3 -I "$TMP/check_live.py" ancestors_get "$run_id" "$TMP/ancestors.json" "$TMP/get.json" 2>&1)"
      if [ $? -eq 0 ]; then emit_ok RUN.P1.2 "$detail"; else emit_fail RUN.P1.2 "$detail"; fi
    fi
  fi
fi

if wants RUN.P2.3; then
  if [ -z "$run_id" ]; then
    emit_fail RUN.P2.3 "${create_problem:-no target run could be established}"
  else
    invoke_to "$TMP/cp1.json" runs.checkpoints_get "{\"run_id\":\"$run_id\"}"
    cp_code="$(http_code)"
    if [ "$cp_code" != "200" ]; then
      emit_fail RUN.P2.3 "runs.checkpoints_get answered HTTP $cp_code: $(snippet "$TMP/cp1.json")"
    else
      selected="${checkpoint_id}"
      if [ -z "$selected" ]; then
        selected="$(python3 -I "$TMP/check_live.py" first_checkpoint "$run_id" "$TMP/cp1.json" 2>/dev/null)"
      fi
      if [ -z "$selected" ]; then
        emit_fail RUN.P2.3 "no checkpoint selected on run $run_id: $(python3 -I "$TMP/check_live.py" first_checkpoint "$run_id" "$TMP/cp1.json" 2>&1)"
      else
        version="$(python3 -I "$TMP/check_live.py" checkpoint_version "$run_id" "$selected" "$TMP/cp1.json" 2>&1)"
        if [ $? -ne 0 ]; then
          emit_fail RUN.P2.3 "$version"
        else
          new_output='{"live_receipt":"RUN.P2.3","marker":"runs_live_receipt.sh"}'
          edit_input="$(python3 -I -c 'import json,sys; print(json.dumps({"run_id":sys.argv[1],"checkpoint_id":sys.argv[2],"fields":{"output":json.loads(sys.argv[3])}},separators=(",",":")))' "$run_id" "$selected" "$new_output")"
          invoke_to "$TMP/edit.json" runs.checkpoints_edit "$edit_input" "$version"
          edit_code="$(http_code)"
          if [ "$edit_code" != "200" ]; then
            emit_fail RUN.P2.3 "runs.checkpoints_edit at If-Match $version answered HTTP $edit_code: $(snippet "$TMP/edit.json")"
          else
            invoke_to "$TMP/back.json" runs.checkpoints_get "{\"run_id\":\"$run_id\"}"
            back_code="$(http_code)"
            if [ "$back_code" != "200" ]; then
              emit_fail RUN.P2.3 "read-back runs.checkpoints_get answered HTTP $back_code: $(snippet "$TMP/back.json")"
            else
              detail="$(python3 -I "$TMP/check_live.py" checkpoint_readback "$run_id" "$selected" "$version" "$new_output" "$TMP/edit.json" "$TMP/back.json" 2>&1)"
              if [ $? -eq 0 ]; then emit_ok RUN.P2.3 "$detail"; else emit_fail RUN.P2.3 "$detail"; fi
            fi
          fi
        fi
      fi
    fi
  fi
fi

if wants RUN.P3.2; then
  if [ -z "$run_id" ]; then
    emit_fail RUN.P3.2 "${create_problem:-no target run could be established}"
  else
    invoke_to "$TMP/plan.json" runs.restart_plan "{\"id\":\"$run_id\"}"
    plan_code="$(http_code)"
    if [ "$plan_code" != "200" ]; then
      emit_fail RUN.P3.2 "runs.restart_plan answered HTTP $plan_code: $(snippet "$TMP/plan.json")"
    else
      invoke_to "$TMP/get2.json" runs.get "{\"id\":\"$run_id\"}"
      get2_code="$(http_code)"
      if [ "$get2_code" != "200" ]; then
        emit_fail RUN.P3.2 "runs.get answered HTTP $get2_code: $(snippet "$TMP/get2.json")"
      else
        detail="$(python3 -I "$TMP/check_live.py" restart_plan_get "$run_id" "$TMP/plan.json" "$TMP/get2.json" 2>&1)"
        if [ $? -eq 0 ]; then emit_ok RUN.P3.2 "$detail"; else emit_fail RUN.P3.2 "$detail"; fi
      fi
    fi
  fi
fi

[ "$fail" -eq 0 ] || exit 1
exit 0
