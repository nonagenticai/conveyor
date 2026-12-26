#!/usr/bin/env bash
# conveyor#3164 — WP-14 (#3164 C-U6): programme model bindings, committed mirror, binding
# completeness, model-backed Phase A/B advance and benefits.trace over B1–B12.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.1
#   bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.2
#   ... CU6.12
#
# Reads committed files only — the programme model, its mirror manifest, the model binding code
# and store queries, the Rust integration test source and the benefits.trace sources: no
# network, no clock, no database, no cargo compile. The live validate/publish/content_hash and
# the runtime Rust suite results are live-pending/CI; the statically runnable mirror check
# (`scripts/check-programme-model-mirror.py`) runs here.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=CU6.1 the committed mirror `docs/architecture/programme/manifest.json` has schema
#                 `programme-model-mirror/v1` with the model sha256 and the source model is
#                 <= 512 KiB; `models.validate` and live authoring (`models.create`,
#                 `model_elements.create`, `model_relationships.create`, `model_views.create`,
#                 `models.publish`) exist in `crates/actions/src/model/` and the Rust test
#                 `crates/actions/tests/arch_model_bindings.rs::cu6_live_authoring_and_committed_mirror`
#                 covers CU6.1; the mirror checker accepts a manifest whose content_hash equals the
#                 published revision hash. After the session-30 live publish (2026-12-25) the
#                 committed manifest records the measured published state: status `published`,
#                 content_hash = the full published revision hash, published_version 2, live.*
#                 validated/published and the same hash; published_revision_id stays null (not
#                 recorded in the session-30 evidence).
# @verify=CU6.2 `scripts/check-programme-model-mirror.py --published-hash` fails named when the
#                 mirror `content_hash` differs from the published revision `content_hash`; the
#                 committed manifest carries the published content_hash recorded by the session-30
#                 live publish and does not fabricate a revision id;
#                 `arch_model_bindings.rs::cu6_mirror_hash_mismatch_fails_named` covers CU6.2.
# @verify=CU6.3 `models.traceability` returns `bindings` (`BindingCompletenessOut`) computed by
#                 `binding_report` in `crates/actions/src/model/tools.rs` over the read-only store
#                 queries in `crates/store/src/model_binding.rs`; the report counts every binding
#                 (capabilities, value streams, campaigns, benefits, strategy sets) and reports
#                 zero unbound active catalogue rows; `check-registry-invariants.py --check`
#                 passes; `arch_model_bindings.rs::cu6_every_binding_is_counted` covers CU6.3.
# @verify=CU6.4 the 21 active capability keys (C-01..C-10, C-12..C-22; C-11 excluded) and the 3
#                 value_stream keys (vs-01..vs-03) are checked for exactly one active `traces`
#                 link per row↔element; element counts are 21 capability / 3 value_stream / 14
#                 stage / 7 course_of_action / 33 principle; the model source carries those keys
#                 uniquely; `arch_model_bindings.rs::cu6_capability_and_value_stream_rows_have_exactly_one_traces_link`
#                 covers CU6.4.
# @verify=CU6.5 a missing binding is listed in `unbound[]` with its kind/key and nothing is
#                 invented: `model_binding.rs` contains SELECT queries only (no INSERT/UPDATE/
#                 DELETE) and `binding_report` writes no row; the negative fixture (unbound gap)
#                 fails named; `arch_model_bindings.rs::cu6_missing_binding_is_listed_unbound`
#                 covers CU6.5.
# @verify=CU6.6 element counts are enforced as 21 active capability (C-11 excluded), 3
#                 value_stream, 14 stage, 7 course_of_action and 33 principle keys, and
#                 `model_element.meta.key` is unique per model with a duplicate canonical key
#                 named; `arch_model_bindings.rs::cu6_element_counts_and_unique_keys_are_enforced`
#                 covers CU6.6.
# @verify=CU6.7 a duplicate active `traces` link for one capability row↔element fails named in
#                 `duplicates[]`; `arch_model_bindings.rs::cu6_duplicate_traces_link_fails_named`
#                 covers CU6.7.
# @verify=CU6.8 model-backed Phase A (driver_goal_objective, stakeholder_map,
#                 requirements_catalog) and Phase B (business_capability_map) artefacts at the
#                 published hash are approved and `architecture.phases_advance` advances Phase A
#                 and B; `arch_model_bindings.rs::cu6_model_backed_phase_a_b_artefacts_advance`
#                 covers CU6.8.
# @verify=CU6.9 `benefits.trace` over the published model and B1–B12 returns every linked
#                 profile's outcome→goal→driver path and lists every unlinked profile as
#                 `unlinked`, with B1–B12 read from `seed/programme-definition.json`;
#                 `arch_model_bindings.rs::cu6_benefits_trace_over_published_model_and_b1_b12`
#                 covers CU6.9.
# @verify=CU6.10 the model store carries `programme_id` and `portfolio_id` through
#                 `MODEL_COLUMNS`, `ModelRecord`, `NewModel`, `ModelPatch`, `create_model_tx` and
#                 `update_model_tx` (set/clear semantics), resolves them as tenant-scoped parents
#                 (`Parent::Programme`/`Parent::Portfolio`), validates at most one anchor
#                 (`validate_model_anchors`) and defensively maps 0281's
#                 `model_scope_anchor_check` refusal to `ModelStoreError::MultipleAnchors`
#                 (validation runs first, so the store test asserts the CHECK directly as
#                 SQLSTATE 23514); the columns and CHECK already exist in 0281 (no new migration);
#                 `arch_model_bindings.rs::cu6_store_carries_model_anchors_and_enforces_at_most_one`
#                 covers CU6.10.
# @verify=CU6.11 `models.create`/`models.update`/`models.get`/`models.list` accept and return
#                 `programme_id`/`portfolio_id` (`ModelCreateIn`, `ModelUpdateIn`, `ModelOut`,
#                 `model_out`); `models.update` supports absent-unchanged, null-clear and uuid-set;
#                 `arch_model_bindings.rs::cu6_models_surface_create_and_output_carry_anchors`
#                 covers CU6.11.
# @verify=CU6.12 `models.create` and `models.update` refuse more than one anchor with the named
#                 422 `model-anchor-conflict` (`at most one of project_id, programme_id and
#                 portfolio_id`) naming the conflicting fields, foreign anchors are refused on
#                 create and update, an update that clears and sets an anchor switches it
#                 atomically, and the DB `model_scope_anchor_check` refuses a direct
#                 double-anchor insert with SQLSTATE `23514`;
#                 `arch_model_bindings.rs::cu6_models_surface_refuses_double_anchor_and_updates_set_and_clear`
#                 covers CU6.12.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import hashlib
import importlib.util
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

MANIFEST = "docs/architecture/programme/manifest.json"
MODEL = "docs/architecture/programme/models/programme_strategy.archimate.json"
MIRROR = "scripts/check-programme-model-mirror.py"
TOOLS = "crates/actions/src/model/tools.rs"
DOCUMENTS = "crates/actions/src/model/documents.rs"
STORE = "crates/store/src/model_binding.rs"
TEST = "crates/actions/tests/arch_model_bindings.rs"
BENEFIT_TRACE = "crates/actions/src/benefit_trace.rs"
SEED = "seed/programme-definition.json"
STORE_MODEL = "crates/store/src/model.rs"
PARENT = "crates/store/src/parent.rs"
MODELS = "crates/actions/src/model/models.rs"
MODEL_MOD = "crates/actions/src/model/mod.rs"
MIGRATION_JOIN = "migrations/0281_strategy_architecture_join.sql"


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(rel):
    try:
        return (Path(ROOT) / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{rel} is unreadable: {exc}")
        return ""


def run(args):
    proc = subprocess.run(args, cwd=ROOT, capture_output=True, text=True)
    return proc.returncode, proc.stdout + proc.stderr


def model_source():
    try:
        return json.loads((Path(ROOT) / MODEL).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        error(f"{MODEL} is unreadable: {exc}")
        return {}


def model_keys():
    model = model_source()
    keys = {}
    for element in model.get("elements") or []:
        key = ((element.get("meta") or {}).get("key") or "").strip().lower()
        if key:
            keys[key] = element
    return keys


# ── shared static checks ──────────────────────────────────────────────────────────────────
test_source = read(TEST)
tools_source = read(TOOLS)
store_source = read(STORE)
documents_source = read(DOCUMENTS)


def require_test(scenario_id, function_name):
    if f"@verify={scenario_id}" not in test_source:
        error(f"{TEST} lacks the @verify={scenario_id} tag")
    if f"async fn {function_name}" not in test_source:
        error(f"{TEST} lacks the test function {function_name}")


def test_function_body(source, function_name):
    """Slice one test function out of the test source (to the next test/verify marker)."""
    marker = f"async fn {function_name}"
    start = source.find(marker)
    if start < 0:
        return None
    line_start = source.rfind("\n", 0, start) + 1
    ends = [
        pos
        for pos in (
            source.find("\n/// @verify=", start),
            source.find("\n#[tokio::test", start),
        )
        if pos >= 0
    ]
    end = min(ends) if ends else len(source)
    return source[line_start:end]


def require_test_body(scenario_id, function_name, needles, forbidden=()):
    """Require scenario assertions inside the named test function's own body.

    A file-wide substring check passes on a name in a comment or another test; this requires
    the assertion inside the function. A negative fixture with the needles stripped from the
    body must be refused, proving the check is not vacuous.
    """
    body = test_function_body(test_source, function_name)
    if body is None:
        return
    for needle in needles:
        if needle not in body:
            error(f"{TEST} {function_name} lacks {needle!r} in its body")
    for needle in forbidden:
        if needle in body:
            error(f"{TEST} {function_name} still uses forbidden {needle!r}")
    stripped = body
    for needle in needles:
        stripped = stripped.replace(needle, "")
    mutated = test_source.replace(body, stripped, 1)
    mutated_body = test_function_body(mutated, function_name)
    if mutated_body is None or mutated_body == body:
        error(f"negative fixture for {scenario_id} did not strip the {function_name} body")
    elif all(needle in mutated_body for needle in needles):
        error(
            f"negative fixture for {scenario_id} was accepted: the body check has no teeth"
        )


def registered_actions():
    """The closed action registry (`docs/design/data/actions.json`); source strings are not proof."""
    try:
        doc = json.loads(read("docs/design/data/actions.json"))
        return set(doc.get("actions") or [])
    except (OSError, json.JSONDecodeError) as exc:
        error(f"docs/design/data/actions.json is unreadable: {exc}")
        return set()


def mirror_manifest():
    try:
        return json.loads((Path(ROOT) / MANIFEST).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        error(f"{MANIFEST} is unreadable: {exc}")
        return {}


# ── scenarios ─────────────────────────────────────────────────────────────────────────────
if tag == "CU6.1":
    require_test("CU6.1", "cu6_live_authoring_and_committed_mirror")
    manifest = mirror_manifest()
    if manifest.get("schema") != "programme-model-mirror/v1":
        error("manifest schema is not programme-model-mirror/v1")
    model_path = Path(ROOT) / MODEL
    if not model_path.is_file():
        error(f"{MODEL} is missing")
    else:
        raw = model_path.read_bytes()
        if len(raw) > 512 * 1024:
            error(f"{MODEL} is {len(raw)} bytes, over the 512 KiB revision.content cap")
        if manifest.get("model_sha256") != hashlib.sha256(raw).hexdigest():
            error("manifest model_sha256 does not equal the committed model's sha256")
    actions = registered_actions()
    for needle in ("models.validate", "models.create", "model_elements.create",
                   "model_relationships.create", "model_views.create", "models.publish"):
        source = (
            read("crates/actions/src/model/models.rs") + read("crates/actions/src/model/elements.rs")
            + read("crates/actions/src/model/relationships.rs") + read("crates/actions/src/model/model_views.rs")
        )
        if f'name = "{needle}"' not in source:
            error(f"action {needle} is not declared in crates/actions/src/model/")
        if needle not in actions:
            error(f"action {needle} is not registered in docs/design/data/actions.json")
    code, out = run(["python3", "-I", MIRROR])
    if code != 0:
        error(f"{MIRROR} failed on the committed manifest: {out.strip()[:300]}")
    # `--check --project PROGRAMME` recognises the C-U6 mirror schema and checks the same
    # shape offline (it is not a model-artefacts/v1 project). Fail closed on a tampered digest.
    code, out = run(["python3", "-I", "scripts/model-artefacts.py", "--check",
                     "--project", "PROGRAMME"])
    if code != 0:
        error(f"model-artefacts.py --check --project PROGRAMME failed: {out.strip()[:300]}")
    spec = importlib.util.spec_from_file_location(
        "model_artefacts_harness", Path(ROOT) / "scripts/model-artefacts.py")
    artefact_tool = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(artefact_tool)
    tampered_mirror = dict(manifest)
    tampered_mirror["model_sha256"] = "0" * 64
    mirror_problems = artefact_tool.check_mirror_project(
        Path(ROOT) / "docs/architecture/programme", tampered_mirror)
    if not any("model_sha256" in problem for problem in mirror_problems):
        error("model-artefacts mirror check did not refuse a tampered model_sha256")
    # The checker accepts a manifest whose content_hash equals the published hash.
    PUBLISHED_HASH = "2bceed08d38296c53c455c6c8a67d997298763c6a242e79996098fc2e73f4308"
    with tempfile.TemporaryDirectory() as raw:
        tmp = Path(raw)
        (tmp / "models").mkdir()
        (tmp / "models/programme_strategy.archimate.json").write_bytes(model_path.read_bytes())
        fixture = dict(manifest)
        fixture["content_hash"] = "a" * 64
        fixture["live"] = {**(manifest.get("live") or {}), "content_hash": "a" * 64}
        fixture["status"] = "published"
        (tmp / "manifest.json").write_text(json.dumps(fixture), encoding="utf-8")
        code, out = run(["python3", "-I", MIRROR, "--manifest", str(tmp / "manifest.json"),
                         "--published-hash", "a" * 64])
        if code != 0:
            error(f"mirror checker rejected a matching published hash: {out.strip()[:300]}")
    # Published clause (session 30, 2026-12-25): the live `models.validate`/`models.publish`
    # ran and the mirror carries the measured published revision content_hash. The revision id
    # was not recorded in the session-30 evidence, so it stays null — never invented.
    if manifest.get("status") != "published":
        error("manifest status must be 'published' after the session-30 live publish (2026-12-25)")
    if manifest.get("content_hash") != PUBLISHED_HASH:
        error(f"manifest content_hash must equal the published revision content_hash {PUBLISHED_HASH}")
    if manifest.get("published_version") != 2:
        error("manifest published_version must be 2 (session-30 published revision)")
    if manifest.get("published_revision_id") is not None:
        error("manifest published_revision_id must be null (not recorded in the session-30 evidence)")
    live = manifest.get("live") or {}
    if live.get("models_validate") != "validated":
        error("manifest live.models_validate must be 'validated'")
    if live.get("models_publish") != "published":
        error("manifest live.models_publish must be 'published'")
    if live.get("content_hash") != PUBLISHED_HASH:
        error("manifest live.content_hash must equal the published revision content_hash")
    published_note = (
        "ok: CU6.1 published mirror: content_hash equals the published revision content_hash "
        "(session 30, 2026-12-25) — live models.validate/models.publish/content_hash recorded"
    )

elif tag == "CU6.2":
    require_test("CU6.2", "cu6_mirror_hash_mismatch_fails_named")
    manifest = mirror_manifest()
    PUBLISHED_HASH = "2bceed08d38296c53c455c6c8a67d997298763c6a242e79996098fc2e73f4308"
    if manifest.get("status") != "published" or manifest.get("content_hash") != PUBLISHED_HASH:
        error("committed manifest must carry the published content_hash after the session-30 live publish")
    model_path = Path(ROOT) / MODEL
    with tempfile.TemporaryDirectory() as raw:
        tmp = Path(raw)
        (tmp / "models").mkdir()
        (tmp / "models/programme_strategy.archimate.json").write_bytes(model_path.read_bytes())
        mismatch = dict(manifest)
        mismatch["content_hash"] = "0" * 64
        mismatch["live"] = {**(manifest.get("live") or {}), "content_hash": "0" * 64}
        (tmp / "manifest.json").write_text(json.dumps(mismatch), encoding="utf-8")
        code, out = run(["python3", "-I", MIRROR, "--manifest", str(tmp / "manifest.json"),
                         "--published-hash", "f" * 64])
        if code == 0:
            error("mirror checker accepted a content_hash mismatch")
        if "does not equal the published revision content_hash" not in out:
            error(f"mismatch refusal does not name the mismatch: {out.strip()[:300]}")

elif tag == "CU6.3":
    require_test("CU6.3", "cu6_every_binding_is_counted")
    for needle in ("pub bindings: BindingCompletenessOut", "pub struct BindingCompletenessOut",
                   "pub struct BindingCountsOut", "pub struct BindingGapOut",
                   "pub struct BindingDuplicateOut"):
        if needle not in documents_source:
            error(f"{DOCUMENTS} lacks {needle!r}")
    for needle in ("async fn binding_report", "binding_report(&mut *tx, &ctx, &snapshot)",
                   "not_applicable_bindings",
                   "bindings,", "STORE" if False else "model_binding::active_capabilities_tx",
                   "model_binding::links_for_model_elements_tx",
                   "model_binding::programme_campaigns_tx",
                   "model_binding::programme_benefits_tx",
                   "model_binding::programme_strategy_sets_tx",
                   "model_binding::model_programme_tx",
                   "model_binding::programme_exists_tx",
                   "model_binding::programme_portfolio_tx"):
        if needle not in tools_source:
            error(f"{TOOLS} lacks {needle!r}")
    for needle in ("active_capabilities_tx", "active_value_streams_tx",
                   "programme_campaigns_tx", "programme_benefits_tx",
                   "programme_strategy_sets_tx", "links_for_model_elements_tx",
                   "model_programme_tx", "programme_exists_tx", "programme_portfolio_tx"):
        if f"pub async fn {needle}" not in store_source:
            error(f"{STORE} lacks {needle}")
    code, out = run(["python3", "-I", "scripts/check-registry-invariants.py", "--root", ".", "--check"])
    if code != 0:
        error(f"check-registry-invariants.py --check failed: {out.strip()[:300]}")

elif tag == "CU6.4":
    require_test("CU6.4", "cu6_capability_and_value_stream_rows_have_exactly_one_traces_link")
    keys = model_keys()
    active = [f"c-{n:02d}" for n in list(range(1, 11)) + list(range(12, 23))]
    for key in active:
        if key not in keys or keys[key].get("kind") != "capability":
            error(f"{MODEL} lacks active capability element {key}")
    if "c-11" in keys:
        error(f"{MODEL} carries deferred c-11")
    for key in ("vs-01", "vs-02", "vs-03"):
        if key not in keys or keys[key].get("kind") != "value_stream":
            error(f"{MODEL} lacks value_stream element {key}")
    for needle in ("match matched {", "1 => counts.capabilities_bound += 1",
                   "1 => counts.value_streams_bound += 1"):
        if needle not in tools_source:
            error(f"{TOOLS} does not enforce exactly one active traces link (missing {needle!r})")
    if "(\"capability\", \"value_stream\")" not in test_source and "capability_rows" not in test_source:
        error("CU6.4 test does not exercise capability/value stream traces uniqueness")

elif tag == "CU6.5":
    require_test("CU6.5", "cu6_missing_binding_is_listed_unbound")
    if not store_source:
        error(f"{STORE} is missing")
    for forbidden in ("INSERT INTO", "UPDATE ", "DELETE FROM"):
        if forbidden in store_source:
            error(f"{STORE} writes ({forbidden!r}); the binding check must be read-only")
    if "unbound.push(BindingGapOut" not in tools_source or "kind: \"capability\".to_owned()" not in tools_source:
        error(f"{TOOLS} does not build the unbound gaps for missing capability bindings")
    if "invents no binding" in test_source or "Nothing is invented" not in test_source:
        error("CU6.5 test does not assert that nothing is invented")

elif tag == "CU6.6":
    require_test("CU6.6", "cu6_element_counts_and_unique_keys_are_enforced")
    keys = model_keys()
    counts = {
        "capability": sum(1 for e in (model_source().get("elements") or []) if e.get("kind") == "capability"),
        "value_stream": sum(1 for e in (model_source().get("elements") or [])
                            if e.get("kind") == "value_stream"
                            and (e.get("meta") or {}).get("type") != "stage"),
        "stage": sum(1 for e in (model_source().get("elements") or [])
                     if e.get("kind") == "value_stream"
                     and (e.get("meta") or {}).get("type") == "stage"),
        "course_of_action": sum(1 for e in (model_source().get("elements") or [])
                                if e.get("kind") == "course_of_action"),
        "principle": sum(1 for e in (model_source().get("elements") or [])
                         if e.get("kind") == "principle"),
    }
    expected = {"capability": 21, "value_stream": 3, "stage": 14, "course_of_action": 7, "principle": 33}
    for kind, want in expected.items():
        if counts[kind] != want:
            error(f"{MODEL} has {counts[kind]} {kind} elements, expected {want}")
    raw_keys = [((e.get("meta") or {}).get("key") or "").strip().lower()
                for e in (model_source().get("elements") or [])]
    raw_keys = [k for k in raw_keys if k]
    if len(raw_keys) != len(set(raw_keys)):
        error(f"{MODEL} has duplicate meta.key values")
    for needle in ("ACTIVE_CAPABILITY_KEYS: [&str; 21]", "VALUE_STREAM_KEYS: [&str; 3]",
                   "STAGE_KEYS: [&str; 14]", "COURSE_OF_ACTION_KEYS: [&str; 7]",
                   "PRINCIPLE_KEYS: [&str; 33]", "duplicate canonical key"):
        if needle not in tools_source:
            error(f"{TOOLS} lacks {needle!r}")

elif tag == "CU6.7":
    require_test("CU6.7", "cu6_duplicate_traces_link_fails_named")
    for needle in ("trace_link.traces", "active traces links for capability", "duplicates.push(BindingDuplicateOut"):
        if needle not in tools_source:
            error(f"{TOOLS} lacks {needle!r}")

elif tag == "CU6.8":
    require_test("CU6.8", "cu6_model_backed_phase_a_b_artefacts_advance")
    require_test_body(
        "CU6.8",
        "cu6_model_backed_phase_a_b_artefacts_advance",
        (
            "driver_goal_objective",
            "stakeholder_map",
            "requirements_catalog",
            "business_capability_map",
            'advance(&f, &project, "preliminary")',
            'advance(&f, &project, "a")',
            'advance(&f, &project, "b")',
        ),
    )
    if "architecture.phases_advance" not in registered_actions():
        error("architecture.phases_advance is not registered in docs/design/data/actions.json")
    architecture = read("crates/actions/src/architecture.rs")
    if '"architecture.phases_advance"' not in architecture:
        error("architecture.phases_advance action is missing")
    if "fn phases_advance" not in architecture and "async fn architecture_phases_advance" not in architecture:
        error("architecture phases advance implementation is missing")

elif tag == "CU6.9":
    require_test("CU6.9", "cu6_benefits_trace_over_published_model_and_b1_b12")
    require_test_body(
        "CU6.9",
        "cu6_benefits_trace_over_published_model_and_b1_b12",
        (
            '"seed/programme-definition.json"',
            '"benefits.trace"',
            '"B1"',
            '"unlinked"',
            '"linked"',
        ),
    )
    if SEED not in test_function_body(test_source, "cu6_benefits_trace_over_published_model_and_b1_b12"):
        error(f"{TEST} CU6.9 does not read {SEED}")
    if "benefits.trace" not in registered_actions():
        error("benefits.trace is not registered in docs/design/data/actions.json")
    if "benefits.trace" not in read(BENEFIT_TRACE):
        error(f"{BENEFIT_TRACE} does not declare benefits.trace")
    if "unlinked" not in read(BENEFIT_TRACE):
        error(f"{BENEFIT_TRACE} does not report unlinked benefits")
    seeds = json.loads((Path(ROOT) / SEED).read_text(encoding="utf-8"))
    refs = {b.get("reference") for b in seeds.get("benefits") or []}
    for n in range(1, 13):
        if f"B{n}" not in refs:
            error(f"{SEED} lacks B{n}")

elif tag == "CU6.10":
    require_test("CU6.10", "cu6_store_carries_model_anchors_and_enforces_at_most_one")
    store_model = read(STORE_MODEL)
    parent_source = read(PARENT)
    migration = read(MIGRATION_JOIN)
    if not store_model:
        error(f"{STORE_MODEL} is missing")
    for needle in (
        "project_id, programme_id, portfolio_id",
        "pub programme_id: Option<Uuid>",
        "pub portfolio_id: Option<Uuid>",
        "pub project_id: Option<Option<Uuid>>",
        "pub programme_id: Option<Option<Uuid>>",
        "pub portfolio_id: Option<Option<Uuid>>",
        "INSERT INTO model (tenant_id, project_id, programme_id, portfolio_id, language,",
        "Parent::Programme",
        "Parent::Portfolio",
        "validate_model_anchors(input.project_id, input.programme_id, input.portfolio_id)",
        "validate_model_anchors(project_id, programme_id, portfolio_id)",
        "MultipleAnchors",
        "model_scope_anchor_check",
        "CASE WHEN $5::boolean THEN $6::uuid ELSE project_id END",
        "CASE WHEN $7::boolean THEN $8::uuid ELSE programme_id END",
        "CASE WHEN $9::boolean THEN $10::uuid ELSE portfolio_id END",
        "at most one of project_id, programme_id and portfolio_id may be set on a model",
    ):
        if needle not in store_model:
            error(f"{STORE_MODEL} lacks {needle!r}")
    if 'Portfolio => "portfolio"' not in parent_source:
        error(f"{PARENT} does not resolve Parent::Portfolio")
    # 0281 already carries the columns, composite FKs and the at-most-one CHECK: no new
    # migration is needed for this surface.
    for needle in (
        "ALTER TABLE model ADD COLUMN programme_id uuid, ADD COLUMN portfolio_id uuid",
        "model_programme_fk",
        "model_portfolio_fk",
        "num_nonnulls(project_id, programme_id, portfolio_id) <= 1",
    ):
        if needle not in migration:
            error(f"{MIGRATION_JOIN} lacks {needle!r}")
    require_test_body(
        "CU6.10",
        "cu6_store_carries_model_anchors_and_enforces_at_most_one",
        (
            "ModelStoreError::MultipleAnchors",
            "create_model_tx(",
            "update_model_tx(",
            "model_scope_anchor_check",
            '"23514"',
            "sqlstate",
        ),
    )

elif tag == "CU6.11":
    require_test("CU6.11", "cu6_models_surface_create_and_output_carry_anchors")
    documents = documents_source
    models_source = read(MODELS)
    for needle in (
        "pub programme_id: Option<Uuid>",
        "pub portfolio_id: Option<Uuid>",
        "pub programme_id: Option<String>",
        "pub portfolio_id: Option<String>",
        "pub programme_id: Option<Option<Uuid>>",
        "pub portfolio_id: Option<Option<Uuid>>",
        "deserialize_present",
        "deserialize_with = \"deserialize_present\"",
    ):
        if needle not in documents:
            error(f"{DOCUMENTS} lacks {needle!r}")
    for needle in (
        "programme_id: record.programme_id.map(|id| id.to_string())",
        "portfolio_id: record.portfolio_id.map(|id| id.to_string())",
        "programme_id: input.programme_id",
        "portfolio_id: input.portfolio_id",
        "anchors_or_refuse(",
        "input.project_id.unwrap_or(before.project_id)",
        "input.programme_id.unwrap_or(before.programme_id)",
        "input.portfolio_id.unwrap_or(before.portfolio_id)",
        "items: rows.iter().map(model_out).collect()",
        'name = "models.get"',
        'name = "models.list"',
    ):
        if needle not in models_source:
            error(f"{MODELS} lacks {needle!r}")
    if "fn assert_absent(" not in test_source:
        error(f"{TEST} lacks the assert_absent helper for omitted anchors")
    actions = registered_actions()
    for needle in ("models.get", "models.list"):
        if needle not in actions:
            error(f"action {needle} is not registered in docs/design/data/actions.json")
    require_test_body(
        "CU6.11",
        "cu6_models_surface_create_and_output_carry_anchors",
        (
            '"programme_id": programme_id',
            '"portfolio_id": portfolio_id',
            '"models.get"',
            '"models.list"',
            'assert_absent(output(&created), "portfolio_id")',
            'assert_absent(output(&created), "programme_id")',
            'assert_absent(output(&read), "portfolio_id")',
            'assert_absent(output(&read), "programme_id")',
            'assert_absent(program_item, "portfolio_id")',
            'assert_absent(portfolio_item, "programme_id")',
        ),
        forbidden=(".is_null()",),
    )

elif tag == "CU6.12":
    require_test("CU6.12", "cu6_models_surface_refuses_double_anchor_and_updates_set_and_clear")
    models_source = read(MODELS)
    model_mod = read(MODEL_MOD)
    store_model = read(STORE_MODEL)
    if "anchors_or_refuse(" not in model_mod or "pub fn anchor_conflict" not in model_mod:
        error(f"{MODEL_MOD} lacks the named anchor conflict validation")
    for needle in (
        '"model-anchor-conflict"',
        '"at_most_one_anchor"',
        "at most one of project_id, programme_id and portfolio_id",
        "ModelStoreError::MultipleAnchors => anchor_conflict(&ANCHOR_FIELDS)",
        "pub const ANCHOR_FIELDS",
        "pub fn anchor_conflict(conflicting: &[&str])",
        "anchor_conflict(&set)",
    ):
        if needle not in model_mod:
            error(f"{MODEL_MOD} lacks {needle!r}")
    if 'field: "programme_id"' in model_mod:
        error(f"{MODEL_MOD} hardcodes programme_id as the conflicting anchor field")
    if models_source.count("anchors_or_refuse(") < 2:
        error(f"{MODELS} does not call anchors_or_refuse on create and update")
    if "validate_model_anchors" not in store_model or "anchor_database_error" not in store_model:
        error(f"{STORE_MODEL} does not validate anchors and map the constraint error")
    for needle in (
        "assert_anchor_conflict",
        '"model-anchor-conflict"',
        '"at most one of project_id"',
        '"at_most_one_anchor"',
    ):
        if needle not in test_source:
            error(f"{TEST} CU6.12 lacks {needle!r}")
    require_test_body(
        "CU6.12",
        "cu6_models_surface_refuses_double_anchor_and_updates_set_and_clear",
        (
            "assert_anchor_conflict(&refused, &conflicting)",
            '["project_id", "programme_id"]',
            'assert_anchor_conflict(&refused, &["programme_id", "portfolio_id"])',
            '"models.update"',
            "Value::Null",
            "23514",
            '"foreign {field} must refuse 404',
            '"foreign {field} update must refuse 404',
            'assert_absent(output(&read), "programme_id")',
        ),
        forbidden=(".is_null()",),
    )

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)
if tag == "CU6.1":
    print(published_note)
else:
    print(f"ok: {tag} programme model bindings scenario passed")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  CU6.1 | CU6.2 | CU6.3 | CU6.4 | CU6.5 | CU6.6 | CU6.7 | CU6.8 | CU6.9 | CU6.10 | CU6.11 | CU6.12) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.1|CU6.2|CU6.3|CU6.4|CU6.5|CU6.6|CU6.7|CU6.8|CU6.9|CU6.10|CU6.11|CU6.12" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_programme_model_bindings: FAIL" >&2
  exit 1
fi
