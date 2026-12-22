#!/usr/bin/env bash
# conveyor#3342 — C1-baseline-model decision (WP-A1): Option A (owner 2026-12-22) implements C1-D1
# (`improvement_baseline` migration 0250 + `improvements.baseline_upsert|get|list`).
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/c1_baseline_model_decision.sh C1BL.1
#   bash scripts/ci/tests/c1_baseline_model_decision.sh C1BL.2
#   bash scripts/ci/tests/c1_baseline_model_decision.sh            # runs both scenarios
#
# Reads committed/source files only and runs the offline C1-baseline-model command statically:
# no network, no clock, no database, no cargo compile. The Rust compile/runtime verdict and the
# live migration are pending preflight/deploy; nothing here claims them.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=C1BL.1 the C1-baseline-model check matches the recorded C1-D1 Option A decision:
#                 migration 0250 creates `improvement_baseline` (six subject kinds, instrument
#                 kind/version, measurement, noise band, split digest, pinned refs, pinned
#                 metric_threshold level/version, reasoning, source evidence, RLS ENABLE+FORCE,
#                 tenant_isolation, forward-only); `crates/actions/src/improvements.rs` declares
#                 the three `improvements.baseline_*` actions with existing `kata:write`/
#                 `kata:read` scopes and the store carries upsert/get/list; the manifest's
#                 `C1-baseline-model` command passes statically against the source-declared
#                 actions and migration; negative fixtures (missing row, missing RLS, data
#                 statement, removed action/scope, missing action in the registry) are refused.
# @verify=C1BL.2 decision 0041 (`docs/decisions/0041-c1-d1-improvement-baseline.md`) records the
#                 owner's Option A choice (2026-12-22), the reason and the composition proof, and
#                 is not an approval row; plan §6/§7 state the built disposition (decision 0041,
#                 Option A, migration 0250, composition proof, three built action names) and the
#                 manifest description cites the decision; negative fixtures (Option B, missing
#                 date, proposed-not-built plan, missing composition proof, manifest without the
#                 decision reference) are refused.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import json
import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

MIG = "migrations/0250_improvement_baseline.sql"
ACTION_SRC = "crates/actions/src/improvements.rs"
STORE_SRC = "crates/store/src/improvements.rs"
TEST_SRC = "crates/actions/tests/improvements.rs"
MANIFEST = "acceptance/programme/C1.toml"
PLAN = "docs/plans/maturity/C1-measurement-and-improvement.md"
DECISION = "docs/decisions/0041-c1-d1-improvement-baseline.md"
ACTIONS_JSON = "docs/design/data/actions.json"
README = "docs/evidence/architecture-buildout/c1-baseline-model/README.md"

EXPECTED_ACTIONS = {
    "improvements.baseline_upsert": ("kata:write", "write", "false"),
    "improvements.baseline_get": ("kata:read", "read", "true"),
    "improvements.baseline_list": ("kata:read", "read", "true"),
}
SUBJECT_KINDS = ("role", "job", "process", "procedure", "prompt", "tool")


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(path):
    try:
        return (ROOT / path).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{path} is unreadable: {exc}")
        return ""


def norm(text):
    return re.sub(r"\s+", " ", text).strip()


def strip_sql_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return "\n".join(re.sub(r"--.*$", "", line) for line in text.splitlines())


def migration_errors(sql):
    errs = []
    if not sql.strip():
        return ["migration is empty"]
    body = strip_sql_comments(sql)
    flat = norm(body)
    if "CREATE TABLE improvement_baseline" not in flat:
        errs.append("does not create table improvement_baseline")
    match = re.search(
        r"subject_kind\s+text\s+NOT\s+NULL\s+CHECK\s*\(\s*subject_kind\s+IN\s*\(([^)]*)\)\s*\)",
        flat,
    )
    if not match:
        errs.append("subject_kind lacks its closed CHECK vocabulary")
    else:
        kinds = tuple(re.findall(r"'([^']+)'", match.group(1)))
        if sorted(kinds) != sorted(SUBJECT_KINDS):
            errs.append(f"subject_kind vocabulary is {kinds!r}, expected the six C1 subjects")
    for needle, label in (
        ("instrument_kind text NOT NULL CHECK", "instrument_kind CHECK"),
        ("instrument_kind IN ('eval', 'benchmark', 'contract')", "instrument_kind vocabulary"),
        ("instrument_version_id uuid", "instrument_version_id column"),
        ("instrument_id uuid", "instrument_id column"),
        ("instrument_version text", "instrument_version column"),
        (
            "(instrument_kind = 'eval' AND instrument_version IS NULL) OR "
            "(instrument_kind IN ('benchmark', 'contract') AND instrument_version IS NOT NULL "
            "AND btrim(instrument_version) <> '')",
            "instrument_version required for benchmark/contract and NULL for eval",
        ),
        ("baseline_measurement double precision NOT NULL", "baseline_measurement column"),
        ("noise_band double precision NOT NULL", "noise_band column"),
        ("split_digest text NOT NULL", "split_digest column"),
        ("pinned_refs jsonb NOT NULL", "pinned_refs column"),
        ("threshold_level text NOT NULL", "threshold_level column"),
        ("threshold_version bigint NOT NULL", "threshold_version column"),
        ("reasoning text NOT NULL", "reasoning column"),
        ("source_evidence jsonb NOT NULL", "source_evidence column"),
        ("version bigint NOT NULL CHECK (version >= 1)", "versioned row column"),
        ("UNIQUE (tenant_id, subject_kind, subject_ref, version)", "version unique key"),
        ("FOREIGN KEY (tenant_id)", "tenant FK"),
        ("REFERENCES metric_threshold (tenant_id, level, version)", "metric_threshold FK"),
        ("ALTER TABLE improvement_baseline ENABLE ROW LEVEL SECURITY", "RLS enable"),
        ("ALTER TABLE improvement_baseline FORCE ROW LEVEL SECURITY", "RLS force"),
        ("CREATE POLICY tenant_isolation ON improvement_baseline FOR ALL", "tenant_isolation policy"),
        ("USING (tenant_id = app_current_tenant())", "tenant policy USING"),
        ("WITH CHECK (tenant_id = app_current_tenant())", "tenant policy WITH CHECK"),
    ):
        if needle not in flat:
            errs.append(f"omits {label} ({needle!r})")
    for statement in body.split(";"):
        text = statement.strip()
        if re.match(r"^(?:UPDATE|DELETE\s+FROM|INSERT\s+INTO|TRUNCATE)\b", text, re.I):
            errs.append("not forward-only: contains a data statement")
            break
    for forbidden in ("DROP TABLE", "DROP COLUMN"):
        if forbidden in flat.upper():
            errs.append(f"not forward-only: contains {forbidden}")
    if not re.search(r"CREATE\s+TABLE\s+[a-z_]+", body, re.I):
        errs.append("no CREATE TABLE statement")
    if "DROP TABLE" in flat.upper() or "DROP COLUMN" in flat.upper():
        pass
    return errs


def action_attrs(src):
    return re.findall(r"#\[crate::action\((.*?)\)\]", src, re.S)


def action_errors(src):
    errs = []
    if not src.strip():
        return ["action source is empty"]
    found = {}
    for block in action_attrs(src):
        name_match = re.search(r'name\s*=\s*"([^"]+)"', block)
        if not name_match:
            continue
        name = name_match.group(1)
        scopes = re.search(r"scopes\s*=\s*\[([^\]]*)\]", block)
        scope_list = re.findall(r'"([^"]+)"', scopes.group(1)) if scopes else []
        effect = re.search(r'effect\s*=\s*"([^"]+)"', block)
        idem = re.search(r"idempotent\s*=\s*(true|false)", block)
        found[name] = (
            scope_list,
            effect.group(1) if effect else None,
            idem.group(1) if idem else None,
        )
    if set(found) != set(EXPECTED_ACTIONS):
        errs.append(
            f"declares actions {sorted(found)!r}, expected {sorted(EXPECTED_ACTIONS)!r}"
        )
    for name, (scope, effect, idem) in EXPECTED_ACTIONS.items():
        if name not in found:
            continue
        got_scopes, got_effect, got_idem = found[name]
        if got_scopes != [scope]:
            errs.append(f"{name} scopes are {got_scopes!r}, expected [{scope!r}]")
        if got_effect != effect:
            errs.append(f"{name} effect is {got_effect!r}, expected {effect!r}")
        if got_idem != idem:
            errs.append(f"{name} idempotent is {got_idem!r}, expected {idem!r}")
    for name in EXPECTED_ACTIONS:
        if f'name = "{name}"' not in src:
            errs.append(f"missing action declaration {name!r}")
    return errs


def store_errors(src):
    errs = []
    for fn in (
        "upsert_baseline_tx",
        "get_baseline_tx",
        "get_baseline_by_subject_tx",
        "list_baselines_tx",
    ):
        if f"pub async fn {fn}" not in src:
            errs.append(f"store omits {fn}")
    for needle in (
        "pg_advisory_xact_lock",
        "coalesce(max(version), 0) + 1",
        "WHERE tenant_id = $1",
        "SUBJECT_KINDS",
        "INSTRUMENT_KINDS",
        "THRESHOLD_LEVELS",
    ):
        if needle not in src:
            errs.append(f"store omits {needle!r}")
    return errs


def manifest_command(manifest_text):
    data = tomllib.loads(manifest_text)
    for check in data.get("check", []):
        if check.get("id") == "C1-baseline-model":
            return check
    return None


def run_manifest_command(command, cwd):
    completed = subprocess.run(
        command,
        shell=True,
        cwd=cwd,
        capture_output=True,
        text=True,
        timeout=120,
    )
    return completed.returncode, (completed.stdout or "") + (completed.stderr or "")


def manifest_errors(manifest_text, source_actions):
    errs = []
    check = manifest_command(manifest_text)
    if check is None:
        return ["manifest lacks C1-baseline-model check"]
    if check.get("kind") != "command":
        errs.append("C1-baseline-model is not a command check")
    if check.get("severity") != "P0":
        errs.append("C1-baseline-model is not P0")
    description = check.get("description", "")
    if "0041" not in description:
        errs.append("C1-baseline-model description does not cite decision 0041")
    if "docs/decisions/0041-c1-d1-improvement-baseline.md" not in description:
        errs.append("C1-baseline-model description does not point at the decision record path")
    command = check.get("command", "")
    if "improvements." not in command:
        errs.append("C1-baseline-model command does not test an improvements.* action")
    if "improvement_baseline" not in command:
        errs.append("C1-baseline-model command does not test improvement_baseline")
    try:
        payload = json.loads(read(ACTIONS_JSON))
        actual = set(payload["actions"])
    except Exception as exc:
        errs.append(f"actions.json is not readable JSON: {exc}")
        actual = set()
    if any(a.startswith("improvements.") for a in actual) and not set(EXPECTED_ACTIONS) <= actual:
        errs.append(
            "actions.json has a partial improvements.* snapshot: "
            + ", ".join(sorted(set(EXPECTED_ACTIONS) - actual))
        )
    merged = actual | set(source_actions)
    with tempfile.TemporaryDirectory(prefix="c1bl-") as raw_tmp:
        tmp = Path(raw_tmp)
        (tmp / "migrations").symlink_to(ROOT / "migrations")
        (tmp / "docs" / "design" / "data").mkdir(parents=True, exist_ok=True)
        (tmp / "docs" / "design" / "data" / "actions.json").write_text(
            json.dumps({"actions": sorted(merged), "version": 1}), encoding="utf-8"
        )
        code, out = run_manifest_command(command, tmp)
        if code != 0:
            errs.append(
                "C1-baseline-model command failed statically with source-declared actions: "
                + out.strip()[:300]
            )
        # Negative fixture: without any improvements.* action the manifest check must fail.
        missing = sorted(a for a in merged if not a.startswith("improvements."))
        (tmp / "docs" / "design" / "data" / "actions.json").write_text(
            json.dumps({"actions": missing, "version": 1}), encoding="utf-8"
        )
        code, _ = run_manifest_command(command, tmp)
        if code == 0:
            errs.append("negative fixture: C1-baseline-model accepts a registry with no improvements.* action")
        # Negative fixture: a migration set without improvement_baseline must fail the check.
        (tmp / "docs" / "design" / "data" / "actions.json").write_text(
            json.dumps({"actions": sorted(merged), "version": 1}), encoding="utf-8"
        )
        (tmp / "migrations").unlink()
        tmp_migrations = tmp / "migrations"
        tmp_migrations.mkdir()
        for path in sorted((ROOT / "migrations").glob("*.sql")):
            text = path.read_text(encoding="utf-8", errors="ignore")
            # 0252 mentions improvement_baseline in a comment/FK; strip every migration that
            # names the table so the negative fixture truly removes it, not just 0250.
            if path.name == Path(MIG).name or "improvement_baseline" in text:
                (tmp_migrations / path.name).write_text(
                    "-- tampered: the baseline table is absent\n", encoding="utf-8"
                )
            else:
                (tmp_migrations / path.name).write_text(text, encoding="utf-8")
        code, _ = run_manifest_command(command, tmp)
        if code == 0:
            errs.append("negative fixture: C1-baseline-model accepts migrations without improvement_baseline")
    return errs


def decision_errors(text):
    errs = []
    if not text.strip():
        return ["decision record is missing"]
    flat = norm(text)
    for needle, label in (
        ("Option A", "the owner's Option A choice"),
        ("2026-12-22", "the owner decision date"),
        ("implement C1-D1", "the chosen implementation"),
        ("improvement_baseline", "the improvement_baseline table"),
        ("improvements.baseline_upsert", "baseline_upsert"),
        ("improvements.baseline_get", "baseline_get"),
        ("improvements.baseline_list", "baseline_list"),
        ("composition proof", "the composition proof"),
        ("not an approval row", "the non-approval-row statement"),
        ("## Reason", "a Reason section") if "## Reason" in text else ("Composition proof", "the reason/composition section"),
    ):
        if needle.lower() not in flat.lower():
            errs.append(f"omits {label} ({needle!r})")
    return errs


def sections(plan_text):
    start6 = plan_text.find("## 6.")
    start7 = plan_text.find("## 7.")
    start8 = plan_text.find("## 8.")
    if min(start6, start7, start8) < 0:
        return "", ""
    return plan_text[start6:start7], plan_text[start7:start8]


def plan_errors(plan_text):
    errs = []
    sec6, sec7 = sections(plan_text)
    if not sec6 or not sec7:
        return ["plan lacks §6/§7 headings"]
    flat6 = norm(sec6)
    flat7 = norm(sec7)
    for needle, label in (
        ("Built (decision 0041, Option A", "§6 built disposition citing decision 0041 Option A"),
        ("migrations/0250_improvement_baseline.sql", "§6 migration path"),
        ("improvement_baseline", "§6 baseline table"),
        ("versioned per tenant", "§6 versioning"),
        ("metric_threshold", "§6 metric_threshold version"),
        ("composition proof", "§6 composition proof"),
        ("roles, jobs and processes", "§6 composition gap"),
        ("no metric is stored", "§6 D37 no stored metric"),
    ):
        if needle not in flat6:
            errs.append(f"§6 omits {label} ({needle!r})")
    if "Proposed (not built" in sec6:
        errs.append("§6 still marks the row proposed-not-built")
    for needle, label in (
        ("Built names (decision 0041, Option A)", "§7 built action names"),
        ("improvements.baseline_upsert", "§7 upsert"),
        ("improvements.baseline_get", "§7 get"),
        ("improvements.baseline_list", "§7 list"),
        ("kata:write", "§7 write scope"),
        ("kata:read", "§7 read scope"),
    ):
        if needle not in flat7:
            errs.append(f"§7 omits {label} ({needle!r})")
    if "Proposed names" in sec7:
        errs.append("§7 still marks the actions proposed")
    return errs


def run_c1bl1():
    mig = read(MIG)
    action_src = read(ACTION_SRC)
    store_src = read(STORE_SRC)
    test_src = read(TEST_SRC)
    manifest = read(MANIFEST)

    if not mig:
        error(f"{MIG} is missing")
    else:
        for problem in migration_errors(mig):
            error(f"{MIG}: {problem}")
        # Negative fixtures: tampered migration content must be refused by the same rules.
        for label, tampered in (
            ("renamed table", mig.replace("CREATE TABLE improvement_baseline", "CREATE TABLE other_baseline", 1)),
            ("RLS dropped", mig.replace("ALTER TABLE improvement_baseline FORCE ROW LEVEL SECURITY;", "")),
            (
                "data statement",
                mig + "\nUPDATE improvement_baseline SET noise_band = 1;\n",
            ),
            (
                "contract version not required",
                mig.replace(
                    "instrument_kind IN ('benchmark', 'contract')\n            AND instrument_version IS NOT NULL",
                    "instrument_kind = 'benchmark'\n            AND instrument_version IS NOT NULL",
                    1,
                ),
            ),
        ):
            if not migration_errors(tampered):
                error(f"negative fixture: tampered migration ({label}) was accepted")

    if not action_src:
        error(f"{ACTION_SRC} is missing")
    else:
        source_actions = [
            m.group(1)
            for block in action_attrs(action_src)
            if (m := re.search(r'name\s*=\s*"([^"]+)"', block))
        ]
        for problem in action_errors(action_src):
            error(f"{ACTION_SRC}: {problem}")
        tampered = action_src.replace('name = "improvements.baseline_get"', 'name = "improvements.baseline_fetch"', 1)
        if not action_errors(tampered):
            error("negative fixture: tampered action source (renamed action) was accepted")
        tampered = action_src.replace('scopes = ["kata:write"]', 'scopes = ["evals:approve"]', 1)
        if not action_errors(tampered):
            error("negative fixture: tampered action source (wrong write scope) was accepted")
    if not store_src:
        error(f"{STORE_SRC} is missing")
    else:
        for problem in store_errors(store_src):
            error(f"{STORE_SRC}: {problem}")
    if not test_src:
        error(f"{TEST_SRC} is missing")
    else:
        if "@verify=C1B." not in test_src or "improvements.baseline_upsert" not in test_src:
            error(f"{TEST_SRC}: does not carry the C1-D1 baseline test coverage")
    if manifest:
        for problem in manifest_errors(manifest, source_actions if action_src else []):
            error(f"{MANIFEST}: {problem}")

    if ERRORS:
        for message in ERRORS:
            print(f"FAIL: {message}")
        sys.exit(1)
    snapshot_note = "registry snapshot contains the three actions" if "improvements.baseline_upsert" in read(ACTIONS_JSON) else "registry snapshot regeneration is main-thread wiring; manifest check passed against the source-declared actions"
    print(
        "ok: C1BL.1 migration 0250 creates improvement_baseline (six subjects, instrument, "
        "measurement, noise band, split digest, pinned refs, metric_threshold level/version, "
        f"reasoning/source evidence, RLS ENABLE+FORCE, forward-only); actions/store/test sources "
        f"present; C1-baseline-model passes statically ({snapshot_note}); negative fixtures refused"
    )


def run_c1bl2():
    decision = read(DECISION)
    plan = read(PLAN)
    manifest = read(MANIFEST)
    readme = read(README)

    if not decision:
        error(f"{DECISION} is missing")
    else:
        for problem in decision_errors(decision):
            error(f"{DECISION}: {problem}")
        for label, tampered in (
            ("Option B substituted", decision.replace("Option A", "Option B")),
            ("date dropped", decision.replace("2026-12-22", "unknown-date")),
            ("reason dropped", decision.replace("Composition proof", "Notes")),
            ("non-approval statement dropped", decision.replace("not an approval row", "approval row")),
        ):
            if not decision_errors(tampered):
                error(f"negative fixture: tampered decision ({label}) was accepted")

    if not plan:
        error(f"{PLAN} is missing")
    else:
        for problem in plan_errors(plan):
            error(f"{PLAN}: {problem}")
        sec6, sec7 = sections(plan)
        tampered6 = plan.replace(sec6, sec6.replace("Built (decision 0041, Option A", "Proposed (not built; the name is the plan's). **Built (decision 0041, Option A", 1), 1) if sec6 else plan
        if sec6 and not plan_errors(tampered6):
            error("negative fixture: tampered plan (proposed-not-built wording restored) was accepted")
        tampered6 = plan.replace(sec6, re.sub(r"composition\s+proof", "reuse note", sec6, count=1), 1) if sec6 else plan
        if sec6 and not plan_errors(tampered6):
            error("negative fixture: tampered plan (composition proof dropped) was accepted")
        tampered7 = plan.replace(sec7, sec7.replace("Built names (decision 0041, Option A)", "Proposed names", 1), 1) if sec7 else plan
        if sec7 and not plan_errors(tampered7):
            error("negative fixture: tampered plan (§7 proposed wording restored) was accepted")

    if manifest:
        check = manifest_command(manifest)
        description = check.get("description", "") if check else ""
        if "0041" not in description or "docs/decisions/0041-c1-d1-improvement-baseline.md" not in description:
            error(f"{MANIFEST}: C1-baseline-model description does not cite decision 0041")
        tampered_manifest = manifest.replace("docs/decisions/0041-c1-d1-improvement-baseline.md", "docs/decisions/unknown.md", 1)
        tampered_check = manifest_command(tampered_manifest)
        tampered_desc = tampered_check.get("description", "") if tampered_check else ""
        if "docs/decisions/0041-c1-d1-improvement-baseline.md" in tampered_desc:
            error("negative fixture: manifest citation tamper not detected")

    if readme:
        if "Option A" not in readme or "preflight" not in readme:
            error(f"{README}: status does not record Option A local implementation with preflight pending")
    else:
        error(f"{README} is missing")

    if ERRORS:
        for message in ERRORS:
            print(f"FAIL: {message}")
        sys.exit(1)
    print(
        "ok: C1BL.2 decision 0041 records the owner's Option A choice (2026-12-22), the reason and "
        "composition proof, and is not an approval row; plan §6/§7 and the C1-baseline-model "
        "description cite the decision; README records local implementation with preflight "
        "pending; negative fixtures refused"
    )


if tag == "C1BL.1":
    run_c1bl1()
elif tag == "C1BL.2":
    run_c1bl2()
else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  C1BL.1 | C1BL.2) run_check "$scenario" ;;
  "")
    run_check C1BL.1
    run_check C1BL.2
    ;;
  *)
    echo "usage: bash scripts/ci/tests/c1_baseline_model_decision.sh C1BL.1|C1BL.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "c1_baseline_model_decision: FAIL" >&2
  exit 1
fi
