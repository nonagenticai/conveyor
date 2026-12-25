#!/usr/bin/env bash
# conveyor#3340 — CADR.1–CADR.4: `campaign.create` validates the anchor relations (project in
# programme, strategy-set anchor consistency, course-of-action model anchor) and writes
# nothing on refusal; matching anchors still create the campaign and its `realises` trace link.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_campaign_anchor_validation.sh CADR.1
#   ... CADR.4
#
# Reads committed source/test files only: no network, no clock, no database, no cargo compile.
# The Rust test target `campaign_join` runs under preflight/CI; this harness proves the source
# surface and each scenario's test binding exist and are wired.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=CADR.1 `campaign.create` compares the project's `programme_id` with the campaign's
#                 `programme_id` through `project_anchor_tx` and refuses 422
#                 `anchor_mismatch` naming the project before any insert;
#                 `campaign_join.rs::campaign_create_refuses_a_project_not_in_the_named_programme`
#                 covers it.
# @verify=CADR.2 `campaign.create` compares the strategy set's programme/portfolio anchor with
#                 the campaign programme and that programme's portfolio
#                 (`strategy_set_anchor_tx`, `programme_portfolio_tx`) and refuses 422
#                 `anchor_mismatch` naming the strategy set;
#                 `campaign_create_refuses_a_strategy_set_anchored_elsewhere` covers it.
# @verify=CADR.3 `campaign.create` compares the course-of-action model's programme/portfolio
#                 anchor with the campaign programme/portfolio (`model_anchors_tx`) and
#                 refuses 422 `anchor_mismatch` naming the model;
#                 `campaign_create_refuses_a_model_anchored_elsewhere` covers it.
# @verify=CADR.4 with matching programme, project, strategy-set and model anchors the campaign
#                 row stores all three anchors and the `campaign → model_element` `realises`
#                 trace link is written;
#                 `campaign_create_accepts_matching_programme_portfolio_and_model_anchors`
#                 covers it.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import sys
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

ACTION = "crates/actions/src/campaign.rs"
STORE = "crates/store/src/campaign.rs"
TEST = "crates/actions/tests/campaign_join.rs"


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(rel):
    try:
        return (Path(ROOT) / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{rel} is unreadable: {exc}")
        return ""


action = read(ACTION)
store = read(STORE)
test = read(TEST)

create_start = action.find("async fn campaign_create(")
create_end = action.find("/// Read one campaign with its joins", create_start)
create = action[create_start:create_end] if create_start >= 0 else ""
insert_pos = create.find("insert_campaign_tx(")
if insert_pos < 0:
    error(f"{ACTION}: campaign_create has no insert_campaign_tx call")


def check_test(scenario_id, function_name):
    if f"@verify={scenario_id}" not in test:
        error(f"{TEST} lacks @verify={scenario_id}")
    if f"async fn {function_name}" not in test:
        error(f"{TEST} lacks test {function_name}")


if tag in ("CADR.1", "CADR.2", "CADR.3"):
    for needle in (
        "anchor_mismatch",
        "project_anchor_tx",
        "programme_portfolio_tx",
        "strategy_set_anchor_tx",
        "model_anchors_tx",
    ):
        if needle not in create:
            error(f"{ACTION} campaign_create lacks {needle!r}")
    if insert_pos >= 0:
        for needle in (
            "project_anchor.programme_id != Some(input.programme_id)",
            "set_programme != input.programme_id",
            "set_portfolio != programme_portfolio",
            "model_programme != input.programme_id",
            "model_portfolio != programme_portfolio",
        ):
            pos = create.find(needle)
            if pos < 0:
                error(f"{ACTION} campaign_create lacks the anchor comparison {needle!r}")
            elif pos > insert_pos:
                error(f"{ACTION}: {needle!r} runs after insert_campaign_tx (a refused write)")
    for helper in ("pub async fn project_anchor_tx", "pub async fn programme_portfolio_tx",
                   "pub async fn model_anchors_tx", "pub async fn strategy_set_anchor_tx"):
        if helper not in store:
            error(f"{STORE} lacks {helper}")
    for helper in ("FROM project", "FROM programme", "FROM model", "FROM strategy_set"):
        if helper not in store:
            error(f"{STORE} anchor helper query lacks {helper!r}")

if tag == "CADR.1":
    check_test("CADR.1", "campaign_create_refuses_a_project_not_in_the_named_programme")
    if "not in programme" not in create:
        error(f"{ACTION} project anchor refusal does not name the mismatch")
    if "wrote a campaign or trace link" not in test:
        error(f"{TEST} CADR.1 does not assert no rows were written")

elif tag == "CADR.2":
    check_test("CADR.2", "campaign_create_refuses_a_strategy_set_anchored_elsewhere")
    if "is anchored to programme" not in create or "is anchored to portfolio" not in create:
        error(f"{ACTION} strategy-set anchor refusals do not name the programme/portfolio mismatch")
    if "portfolio_set" not in test:
        error(f"{TEST} CADR.2 does not exercise the portfolio-anchored strategy set")

elif tag == "CADR.3":
    check_test("CADR.3", "campaign_create_refuses_a_model_anchored_elsewhere")
    if "course-of-action model" not in create:
        error(f"{ACTION} model anchor refusal does not name the course-of-action model")
    if "UPDATE model SET programme_id" not in test:
        error(f"{TEST} CADR.3 does not anchor the model to another programme")

elif tag == "CADR.4":
    check_test("CADR.4", "campaign_create_accepts_matching_programme_portfolio_and_model_anchors")
    if "in the named programme" in create:
        error("unexpected refusal text")
    if "realises link is written" not in test:
        error(f"{TEST} CADR.4 does not assert the realises trace link")
    if "insert_campaign_tx(" not in create or '"realises".to_owned()' not in create:
        error(f"{ACTION} campaign_create lost the campaign insert or realises trace link")

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)
print(f"ok: {tag} campaign anchor validation passed")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  CADR.1 | CADR.2 | CADR.3 | CADR.4) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_campaign_anchor_validation.sh CADR.1|CADR.2|CADR.3|CADR.4" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_campaign_anchor_validation: FAIL" >&2
  exit 1
fi
