#!/usr/bin/env bash
# conveyor#3177 — T6: the GitHub channel harness.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/github_channel.sh <GHCHP1.1|GHCHP1.2|GHCHP2.1|GHCHP2.2|GHCHP3.1>
#   bash scripts/ci/tests/github_channel.sh            # every scenario
#
# @verify=GHCHP1.1  the sync records issue, branch, PR, check-run and merge facts keyed by
#                   GitHub identifiers and SHAs and returns the counts it wrote
# @verify=GHCHP1.2  a repeated sync is idempotent and a changed fact updates its row while the
#                   previous fact is retained as history
# @verify=GHCHP2.1  a step claiming a passing CI verdict is refused when the synced check failed
# @verify=GHCHP2.2  a merge step is accepted only when the synced PR is merged at that SHA
# @verify=GHCHP3.1  a unit's GitHub state is read from the synced rows without fetching or
#                   reading a committed registry file
#
# Offline and non-compiling: no network, no clock, no database. It verifies the committed Rust
# actions, GitHub client reads, migration, store, registry mirrors and the executed Rust
# integration tests in `crates/actions/tests/github_channel.rs` (run by CI's shards).
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 2

ALL_IDS=(GHCHP1.1 GHCHP1.2 GHCHP2.1 GHCHP2.2 GHCHP3.1)
if [ "$#" -gt 0 ]; then
  case "$1" in
    GHCHP1.1|GHCHP1.2|GHCHP2.1|GHCHP2.2|GHCHP3.1) IDS=("$1") ;;
    -h|--help) sed -n '2,18p' "$0"; exit 0 ;;
    *) printf 'github_channel: unknown scenario %s (expected one of %s)\n' \
         "$1" "${ALL_IDS[*]}" >&2; exit 2 ;;
  esac
else
  IDS=("${ALL_IDS[@]}")
fi

pass=0
fail=0
for id in "${IDS[@]}"; do
  if python3 -I - "$id" <<'PY'
import json
import re
import sys
from pathlib import Path

root = Path(".")
sid = sys.argv[1]
errors: list[str] = []


def read(path: str) -> str:
    p = root / path
    if not p.is_file():
        errors.append(f"{path} is missing")
        return ""
    return p.read_text(encoding="utf-8")


def need(text: str, needle: str, where: str) -> None:
    if needle not in text:
        errors.append(f"{where} is missing {needle!r}")


def need_re(text: str, pattern: str, where: str) -> None:
    if not re.search(pattern, text, re.S):
        errors.append(f"{where} does not match /{pattern}/")


def action_attr(text: str, name: str) -> str:
    marker = f'name = "{name}"'
    at = text.find(marker)
    if at < 0:
        return ""
    start = text.rfind("#[crate::action(", 0, at)
    end = text.find(")]", at)
    if start < 0 or end < 0:
        return ""
    return text[start : end + 2]


def fn_body(text: str, name: str) -> str:
    marker = f"async fn {name}("
    at = text.find(marker)
    if at < 0:
        marker = f"fn {name}("
        at = text.find(marker)
    if at < 0:
        return ""
    end = text.find("\n}\n", at)
    return text[at : end + 3] if end >= 0 else text[at:]


def fail_if_errors() -> None:
    if errors:
        for error in errors:
            print(f"  {error}", file=sys.stderr)
        sys.exit(1)


dev = read("crates/actions/src/development.rs")
github = read("crates/actions/src/integrations/github.rs")
store_mod = read("crates/store/src/github_channel.rs")
migration = read("migrations/0236_github_channel.sql")
rust_test = read("crates/actions/tests/github_channel.rs")
migrate_rs = read("crates/store/src/migrate.rs")

if sid == "GHCHP1.1":
    attr = action_attr(dev, "development_projects.sync_github")
    if not attr:
        errors.append("development_projects.sync_github is not registered in development.rs")
    else:
        need(attr, 'scopes = ["projects:write"]', "sync_github action")
        need(attr, 'effect = "write"', "sync_github action")
        need(attr, 'tenancy = "tenant"', "sync_github action")
    for method in ("pub async fn issues(", "pub async fn branches_with_heads(",
                   "pub async fn pull_requests(", "pub async fn check_runs_for("):
        need(github, method, "crates/actions/src/integrations/github.rs")
    for table in ("github_issue_fact", "github_branch_fact", "github_pull_request_fact",
                  "github_check_run_fact", "github_merge_fact"):
        need(migration, f"CREATE TABLE {table} (", "migrations/0236_github_channel.sql")
        need(migration, f"ALTER TABLE {table} ENABLE ROW LEVEL SECURITY;",
             "migrations/0236_github_channel.sql")
        need(migration, f"ALTER TABLE {table} FORCE ROW LEVEL SECURITY;",
             "migrations/0236_github_channel.sql")
    for key in (
        "UNIQUE (tenant_id, repository_id, number)",
        "UNIQUE (tenant_id, repository_id, name)",
        "UNIQUE (tenant_id, repository_id, github_id)",
        "UNIQUE (tenant_id, repository_id, merge_sha)",
        "merge_sha ~ '^[0-9a-f]{40}$'",
        "head_sha ~ '^[0-9a-f]{7,64}$'",
    ):
        need(migration, key, "migrations/0236_github_channel.sql")
    need(migrate_rs, '(236, "github channel".to_owned())', "crates/store/src/migrate.rs")
    need(store_mod, "pub async fn sync_facts_tx(", "crates/store/src/github_channel.rs")
    for table in ("github_issue_fact", "github_branch_fact", "github_pull_request_fact",
                  "github_check_run_fact", "github_merge_fact"):
        need(store_mod, f"INSERT INTO {table}", "crates/store/src/github_channel.rs")
    body = fn_body(dev, "development_projects_sync_github")
    if not body:
        errors.append("development_projects_sync_github handler is missing")
    else:
        for needle in ("repository_read_client", ".issues(", ".branches_with_heads(",
                       ".pull_requests(", ".check_runs_for(", "sync_facts_tx",
                       "credential_secret_id", '"repository_credential_missing"',
                       "issues: counts.issues", "branches: counts.branches",
                       "pull_requests: counts.pull_requests", "check_runs: counts.check_runs",
                       "merges: counts.merges"):
            need(body, needle, "development_projects_sync_github body")
    need(rust_test, "async fn ghchp1_1_sync_records_issue_branch_pr_check_and_merge_facts",
         "crates/actions/tests/github_channel.rs")
    for table in ("github_issue_fact", "github_branch_fact", "github_pull_request_fact",
                  "github_check_run_fact", "github_merge_fact"):
        need(rust_test, f'count(&pg, "{table}", repository_id)', "github_channel test")
    actions = json.loads(read("docs/design/data/actions.json") or '{"actions": []}')
    names = set(actions.get("actions", []))
    for name in ("development_projects.sync_github", "development_projects.github_state"):
        if name not in names:
            errors.append(f"docs/design/data/actions.json is missing {name}")
        need(read("crates/actions/tests/registry.rs"), f'"{name}"', "crates/actions/tests/registry.rs")
        need(read("crates/actions/tests/parity_http_mcp.rs"), f'"{name}"',
             "crates/actions/tests/parity_http_mcp.rs")
    lock = json.loads(read("served-spec.lock.json") or '{"operations": {}}')
    ops = lock.get("operations", {})
    for name in ("development_projects.sync_github", "development_projects.github_state"):
        key = f"POST /api/actions/{name}/invocations"
        if key not in ops:
            errors.append(f"served-spec.lock.json is missing {key}")

elif sid == "GHCHP1.2":
    need(migration, "CREATE TABLE github_fact_history (", "migrations/0236_github_channel.sql")
    need(migration, "ALTER TABLE github_fact_history ENABLE ROW LEVEL SECURITY;",
         "migrations/0236_github_channel.sql")
    need(migration, "ALTER TABLE github_fact_history FORCE ROW LEVEL SECURITY;",
         "migrations/0236_github_channel.sql")
    for needle in ("previous      jsonb NOT NULL", "current       jsonb NOT NULL",
                   "fact_kind     text NOT NULL",
                   "CHECK (fact_kind IN ('issue', 'branch', 'pull_request', 'check_run', 'merge'))"):
        need(migration, needle, "migrations/0236_github_channel.sql")
    need(store_mod, "INSERT INTO github_fact_history", "crates/store/src/github_channel.rs")
    need(store_mod, "Some(old) if old == *fact => Ok(WriteOutcome {",
         "crates/store/src/github_channel.rs")
    for fact in ("upsert_issue_tx", "upsert_branch_tx", "upsert_pull_request_tx",
                 "upsert_check_run_tx", "upsert_merge_tx"):
        need(store_mod, f"async fn {fact}(", "crates/store/src/github_channel.rs")
    # Every changed-fact branch writes history and updates the current row in place.
    history_calls = len(re.findall(r"history_tx\(", store_mod))
    if history_calls < 6:
        errors.append(f"github_channel store calls history_tx only {history_calls} times (expected >= 6)")
    if len(re.findall(r"UPDATE github_(?:issue|branch|pull_request|check_run|merge)_fact", store_mod)) < 5:
        errors.append("github_channel store does not update every changed fact row in place")
    need(dev, "pub history: i64,", "DevelopmentGithubSyncOut")
    need(dev, "pub updated: i64,", "DevelopmentGithubSyncOut")
    need(dev, "pub inserted: i64,", "DevelopmentGithubSyncOut")
    need(rust_test, "async fn ghchp1_2_repeated_sync_is_idempotent_and_retains_history",
         "crates/actions/tests/github_channel.rs")
    for needle in (
        'assert_eq!(second["check_runs"], 1',
        'assert_eq!(second["updated"], 1',
        'assert_eq!(second["history"], 1',
        'assert_eq!(count(&pg, "github_check_run_fact", repository_id).await, 2)',
        'assert_eq!(previous["conclusion"], "failure"',
        'assert_eq!(current["conclusion"], "success"',
    ):
        need(rust_test, needle, "crates/actions/tests/github_channel.rs")
    need(dev, '"kind": "check_runs",', "development.rs github_fact")

elif sid == "GHCHP2.1":
    handler = fn_body(dev, "development_projects_record_step")
    verify = fn_body(dev, "verify_step_against_github_facts")
    if not handler:
        errors.append("development_projects_record_step handler is missing")
    else:
        need(handler, "verify_step_against_github_facts", "record_step handler")
        need(handler, "&evidence", "record_step handler")
        if "verify_step_against_github_facts" in handler and "store::development::record_step_tx" in handler:
            if handler.index("verify_step_against_github_facts") > handler.index(
                "store::development::record_step_tx"
            ):
                errors.append("record_step verifies against GitHub facts after writing the row")
    if not verify:
        errors.append("verify_step_against_github_facts is missing")
    else:
        for needle in (
            "Step::Ci =>",
            "check_runs_for_sha_tx",
            "synced_ci_verdict",
            '"github_fact_mismatch"',
            "409",
        ):
            need(verify, needle, "verify_step_against_github_facts")
    need(dev, "fn synced_ci_verdict(", "crates/actions/src/development.rs")
    need(dev, "const FAILING_CHECK_CONCLUSIONS", "crates/actions/src/development.rs")
    need(dev, '"failure",', "crates/actions/src/development.rs")
    need(dev, "if runs.is_empty() {\n        return None;", "crates/actions/src/development.rs")
    need(store_mod, "pub async fn check_runs_for_sha_tx(",
         "crates/store/src/github_channel.rs")
    need(rust_test, "async fn ghchp2_1_ci_passing_claim_refused_when_synced_check_failed",
         "crates/actions/tests/github_channel.rs")
    for needle in (
        'assert_eq!(refusal.status, 409',
        'assert_eq!(refusal.code, "github_fact_mismatch"',
        "assert_eq!(ci_rows, 0);",
    ):
        need(rust_test, needle, "crates/actions/tests/github_channel.rs")

elif sid == "GHCHP2.2":
    verify = fn_body(dev, "verify_step_against_github_facts")
    if not verify:
        errors.append("verify_step_against_github_facts is missing")
    else:
        for needle in (
            "Step::Merge =>",
            "merge_by_sha_tx",
            '"github_fact_mismatch"',
            '"kind": "merge"',
            '"merge_sha": merge.merge_sha',
            '"head_sha": merge.head_sha',
            '"pull_number": merge.pull_number',
        ):
            need(verify, needle, "verify_step_against_github_facts")
    handler = fn_body(dev, "development_projects_record_step")
    if not handler:
        errors.append("development_projects_record_step handler is missing")
    else:
        if "&input.evidence,\n        Some(ctx.actor_id)" in handler:
            errors.append("record_step still writes the unverified input evidence")
        if "store::development::record_step_tx" in handler:
            errors.append("record_step writes the step row directly instead of record_step_row")
        need(handler, "&evidence,\n        \"development_projects.record_step\",",
             "record_step handler")
        need(handler, "synced_head != Some(ci_head)", "record_step merge head check")
    # The row write lives in the shared `record_step_row`; it must persist the verified
    # `evidence` (not `input.evidence`) with the caller's actor id.
    writer = fn_body(dev, "record_step_row")
    if not writer:
        errors.append("record_step_row is missing")
    else:
        need(writer, "store::development::record_step_tx(", "record_step_row")
        need(writer, "evidence,\n        Some(ctx.actor_id)",
             "record_step_row verified evidence write")
    need(store_mod, "pub async fn merge_by_sha_tx(", "crates/store/src/github_channel.rs")
    need(migration, "CONSTRAINT github_merge_fact_merge_sha_key UNIQUE (tenant_id, repository_id, merge_sha)",
         "migrations/0236_github_channel.sql")
    need(rust_test, "async fn ghchp2_2_merge_step_accepted_only_for_synced_merge_sha",
         "crates/actions/tests/github_channel.rs")
    for needle in (
        'merged["evidence"]["github_fact"]["kind"], "merge"',
        'merged["evidence"]["github_fact"]["merge_sha"], merge_sha',
        'merged["evidence"]["github_fact"]["pull_number"], 4002',
        'assert_eq!(refusal.code, "github_fact_mismatch"',
        "assert_eq!(merge_rows, 1);",
    ):
        need(rust_test, needle, "crates/actions/tests/github_channel.rs")

elif sid == "GHCHP3.1":
    attr = action_attr(dev, "development_projects.github_state")
    if not attr:
        errors.append("development_projects.github_state is not registered in development.rs")
    else:
        need(attr, 'scopes = ["projects:read"]', "github_state action")
        need(attr, 'effect = "read"', "github_state action")
        need(attr, 'tenancy = "tenant"', "github_state action")
    body = fn_body(dev, "development_projects_github_state")
    if not body:
        errors.append("development_projects_github_state handler is missing")
    else:
        for needle in (
            "issue_by_number_tx",
            "list_pull_requests_tx",
            "list_branches_tx",
            "list_check_runs_tx",
            "list_merges_tx",
            "issue: issue.map(",
            "pull_requests: related_pulls",
            "checks: checks",
            "merges: merges",
        ):
            need(body, needle, "development_projects_github_state body")
        for forbidden in (
            "repository_read_client",
            "GitHub",
            "github_failure",
            "check_runs_for",
            "std::fs",
            "read_to_string",
            "include_str",
            "issues.json",
            "api.github.com",
        ):
            if forbidden in body:
                errors.append(f"github_state must read only synced rows; found {forbidden!r}")
    for fn in ("list_branches_tx", "list_check_runs_tx", "list_merges_tx",
               "list_pull_requests_tx", "issue_by_number_tx"):
        need(store_mod, f"pub async fn {fn}(", "crates/store/src/github_channel.rs")
    need(rust_test, "async fn ghchp3_1_unit_state_read_from_synced_rows_without_github",
         "crates/actions/tests/github_channel.rs")
    for needle in (
        "github_api_base: \"http://127.0.0.1:9\"",
        "stub.calls().len(),\n        calls_before,",
        '"the read must not call GitHub"',
        'state["issue"]["number"], 3177',
        'state["checks"].as_array()',
        'state["pull_requests"].as_array()',
        'state["branches"].as_array()',
    ):
        need(rust_test, needle, "crates/actions/tests/github_channel.rs")

else:
    errors.append(f"unhandled scenario id {sid!r}")

fail_if_errors()
PY
  then
    printf 'ok: %s\n' "$id"
    pass=$((pass + 1))
  else
    printf 'FAIL: %s\n' "$id"
    fail=$((fail + 1))
  fi
done

if [ "$fail" -ne 0 ]; then
  printf 'FAIL: github_channel (%d passed, %d failed)\n' "$pass" "$fail" >&2
  exit 1
fi
exit 0
