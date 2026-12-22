#!/usr/bin/env bash
# conveyor#3160 — WP-10 (#3160 C-U5): `benefits.trace` read and `benefit_link` text-ref
# resolution.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_benefits_trace.sh CU5.1
#   bash scripts/ci/tests/arch_benefits_trace.sh CU5.2
#   bash scripts/ci/tests/arch_benefits_trace.sh CU5.3
#   bash scripts/ci/tests/arch_benefits_trace.sh CU5.4
#   bash scripts/ci/tests/arch_benefits_trace.sh CU5.5
#
# Reads committed files only — the `benefits.trace` action and its store module, the
# registry mirrors, the campaign join source and the integration-test source: no network, no
# clock, no database, no cargo compile. The Rust suite's runtime verdict is pending
# preflight/CI; the statically runnable check (`check-registry-invariants.py --check`) runs
# here.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=CU5.1 `benefits.trace` is a read action (kind internal, scope portfolio:read,
#                 effect read, idempotent, tenancy tenant) in the new `benefit_trace` module,
#                 registered in the registry mirrors (`actions.json`, `registry.rs`,
#                 `parity_http_mcp.rs`, the api count) with `check-registry-invariants.py
#                 --check` exit 0; its input is `benefit_profile_id`; a linked outcome
#                 (`trace_link` `model_element -> benefit_profile` kind `realises` from an
#                 `outcome` element) walks the model graph (`outcome -[realization]-> goal`,
#                 `driver|principle -[influence]-> goal`, `value_stream -[realization]->
#                 outcome`, `capability -[serving]-> value_stream`, `course_of_action
#                 -[realization]-> goal`, `capability -[realization]-> course_of_action`),
#                 then the `campaign -> model_element` `realises` trace links, the campaign's
#                 strategy set and lead counts; the response returns the outcome, goals,
#                 drivers, principles, capabilities, value streams, campaigns and strategy
#                 sets with ids and kinds; `benefits_trace.rs` covers `cu5_full_path`.
# @verify=CU5.2 a benefit profile with no linked outcome element returns `status:
#                 "unlinked"`, `outcome: null` and an empty `paths` array (no path invented);
#                 the outcome read only follows an existing `realises` trace edge from a
#                 model element of kind `outcome`; `benefits_trace.rs` covers
#                 `cu5_unlinked_empty`.
# @verify=CU5.3 a benefit profile that does not exist in the caller's tenant is refused 404
#                 `not_found` with no path; every `benefits.trace` store query binds
#                 `tenant_id = $1`; `benefits_trace.rs` covers `cu5_foreign_benefit_refused`.
# @verify=CU5.4 `benefit_link` text references resolve at read time: `capability_ref` to a
#                 tenant `capability.code`, `strategic_objective` and `operational_outcome` to
#                 a model element `meta.key` / `meta.id` / `name`; a reference matching zero or
#                 several rows is returned in `unlinked[]` and never guessed; the action and
#                 its store module contain no INSERT/UPDATE/DELETE (no row is rewritten or
#                 backfilled); `benefits_trace.rs` covers `cu5_resolves_text_refs`.
# @verify=CU5.5 the campaign lead counts (`captured`, `qualified`, `handed_over`) are derived
#                 by query from the lead rows through the `campaign.get` join (the latest
#                 `lead_qualification.band = 'qualified'` row per card, `lead_handover`,
#                 `lead` count) and nothing is stored: no count column exists on `campaign`,
#                 the read writes no row and a second call returns the same document;
#                 `benefits_trace.rs` covers `cu5_derived_lead_counts`.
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
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

ACTION_REL = "crates/actions/src/benefit_trace.rs"
STORE_REL = "crates/store/src/benefit_trace.rs"
ACTIONS_LIB_REL = "crates/actions/src/lib.rs"
STORE_LIB_REL = "crates/store/src/lib.rs"
CAMPAIGN_STORE_REL = "crates/store/src/campaign.rs"
TEST_REL = "crates/actions/tests/benefits_trace.rs"
ACTIONS_JSON_REL = "docs/design/data/actions.json"
REGISTRY_RS_REL = "crates/actions/tests/registry.rs"
PARITY_RS_REL = "crates/actions/tests/parity_http_mcp.rs"
API_LIB_REL = "crates/api/src/lib.rs"


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(path):
    try:
        return (ROOT / path).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{path} is unreadable: {exc}")
        return ""


def run(args):
    completed = subprocess.run(args, cwd=str(ROOT), capture_output=True, text=True)
    return completed.returncode, (completed.stdout or "") + (completed.stderr or "")


def norm(text):
    return re.sub(r"\s+", " ", text).strip()


def struct_body(src, name):
    match = re.search(rf"(?:pub\s+)?struct\s+{re.escape(name)}\b[^{{]*\{{", src)
    if not match:
        return None
    index = match.end()
    depth = 1
    position = index
    while position < len(src) and depth:
        if src[position] == "{":
            depth += 1
        elif src[position] == "}":
            depth -= 1
        position += 1
    return src[index : position - 1] if depth == 0 else None


def fn_body(src, name):
    match = re.search(rf"\b(?:async\s+)?fn\s+{re.escape(name)}\s*\(", src)
    if not match:
        return None
    start = src.find("{", match.end())
    if start < 0:
        return None
    depth = 1
    position = start + 1
    while position < len(src) and depth:
        if src[position] == "{":
            depth += 1
        elif src[position] == "}":
            depth -= 1
        position += 1
    return src[start + 1 : position - 1] if depth == 0 else None


def action_attr(src, name):
    match = re.search(
        rf"#\[crate::action\((.*?)\)\]\s*(?:pub\s+)?(?:async\s+)?fn\s+(\w+)", src, re.S
    )
    blocks = re.findall(r"#\[crate::action\((.*?)\)\]", src, re.S)
    for block in blocks:
        if f'name = "{name}"' in block:
            after = src.find(block) + len(block)
            fn_match = re.search(r"fn\s+(\w+)\s*\(", src[after:])
            fn_name = fn_match.group(1) if fn_match else ""
            return block, fn_name
    return None, None


def fn_after_action(src, name):
    block, fn_name = action_attr(src, name)
    if block is None or not fn_name:
        return None
    return fn_body(src, fn_name)


def field_list(body):
    if body is None:
        return []
    fields = []
    for match in re.finditer(r"(?:pub\s+)?(\w+)\s*:", body):
        fields.append(match.group(1))
    return fields


def check_case(fn, *args):
    """Run one check function and return (count, its own errors), leaving ERRORS untouched."""
    before = len(ERRORS)
    count = fn(*args)
    produced = ERRORS[before:]
    del ERRORS[before:]
    return count, produced


# ── CU5.1 ────────────────────────────────────────────────────────────────────────────────
def cu51_errors(action_src, store_src, actions_lib, store_lib, actions_json, registry_src,
                parity_src, api_src, test_src):
    errors = 0
    block, fn_name = action_attr(action_src, "benefits.trace")
    if block is None:
        error("CU5.1 no #[crate::action(name = \"benefits.trace\")] in benefit_trace.rs")
        return 1
    for needle in [
        'kind = "internal"',
        'scopes = ["portfolio:read"]',
        "effect = \"read\"",
        "idempotent = true",
        'tenancy = "tenant"',
    ]:
        if needle not in block:
            error(f"CU5.1 benefits.trace action attribute lacks {needle}")
            errors = 1
    handler = fn_after_action(action_src, "benefits.trace")
    if handler is None:
        error("CU5.1 cannot read the benefits.trace handler body")
        return 1

    if "pub mod benefit_trace;" not in actions_lib:
        error("CU5.1 crates/actions/src/lib.rs does not declare pub mod benefit_trace")
        errors = 1
    if "pub mod benefit_trace;" not in store_lib:
        error("CU5.1 crates/store/src/lib.rs does not declare pub mod benefit_trace")
        errors = 1

    fields = field_list(struct_body(action_src, "BenefitTraceIn"))
    if "benefit_profile_id" not in fields:
        error("CU5.1 BenefitTraceIn has no benefit_profile_id field")
        errors = 1

    out_fields = field_list(struct_body(action_src, "BenefitTraceOut"))
    for required in ["benefit_profile_id", "programme_id", "status", "outcome", "paths",
                     "resolved", "unlinked"]:
        if required not in out_fields:
            error(f"CU5.1 BenefitTraceOut lacks the {required} field")
            errors = 1
    path_fields = field_list(struct_body(action_src, "BenefitTracePathOut"))
    for required in ["outcome", "goals", "drivers", "principles", "capabilities",
                     "value_streams", "campaigns", "strategy_sets"]:
        if required not in path_fields:
            error(f"CU5.1 BenefitTracePathOut lacks the {required} field")
            errors = 1
    node_fields = field_list(struct_body(action_src, "BenefitTraceNodeOut"))
    for required in ["id", "kind", "key", "name"]:
        if required not in node_fields:
            error(f"CU5.1 BenefitTraceNodeOut lacks the {required} field")
            errors = 1

    # The path walks the legal model relationships.
    graph = fn_body(action_src, "outcome_graph") or ""
    for needle in [
        'relationship.kind == "realization"',
        'relationship.kind != "influence"',
        '"driver"',
        '"principle"',
        '"value_stream"',
        '"course_of_action"',
        '"capability"',
        'relationship.kind == "serving"',
    ]:
        if needle not in graph:
            error(f"CU5.1 outcome_graph does not walk {needle}")
            errors = 1

    # The handler reads the outcome trace edges, model graph, campaigns and strategy sets.
    for needle in [
        "outcome_element_ids_tx",
        "load_snapshot_tx",
        "outcome_graph",
        "campaign_ids_realising_tx",
        "get_campaign_join_tx",
    ]:
        if needle not in handler:
            error(f"CU5.1 benefits.trace handler does not call {needle}")
            errors = 1

    # The outcome trace edge is the model_element -> benefit_profile `realises` edge from an
    # outcome element.
    store_norm = norm(store_src)
    for needle in [
        "FROM trace_link tl",
        "JOIN model_element e ON e.tenant_id = tl.tenant_id AND e.id = tl.from_id",
        "tl.from_type = 'model_element'",
        "tl.to_type = 'benefit_profile'",
        "tl.kind = 'realises'",
        "e.kind = 'outcome'",
    ]:
        if needle not in store_norm:
            error(f"CU5.1 store outcome read lacks {needle}")
            errors = 1
    campaigns_norm = norm(store_src)
    for needle in [
        "tl.from_type = 'campaign'",
        "tl.to_type = 'model_element'",
        "tl.kind = 'realises'",
        "JOIN campaign c",
    ]:
        if needle not in campaigns_norm:
            error(f"CU5.1 store campaign read lacks {needle}")
            errors = 1

    # Registry mirrors and the static invariant check.
    try:
        actions = json.loads(actions_json)
        if "benefits.trace" not in actions.get("actions", []):
            error("CU5.1 docs/design/data/actions.json does not list benefits.trace")
            errors = 1
    except json.JSONDecodeError as exc:
        error(f"CU5.1 actions.json is not JSON: {exc}")
        errors = 1
    if '"benefits.trace"' not in registry_src:
        error("CU5.1 registry.rs EXPECTED does not list benefits.trace")
        errors = 1
    if '"benefits.trace"' not in parity_src:
        error("CU5.1 parity_http_mcp.rs has no benefits.trace sample")
        errors = 1
    if "registry.len()" not in api_src:
        error("CU5.1 api registry count missing")
        errors = 1
    code, output = run(["python3", "-I", "scripts/check-registry-invariants.py", "--check"])
    if code != 0:
        error(f"CU5.1 check-registry-invariants.py --check exit {code}: {output.strip()[:300]}")
        errors = 1

    if "@verify=CU5.1" not in test_src:
        error("CU5.1 benefits_trace.rs carries no @verify=CU5.1 tag")
        errors = 1
    if not re.search(r"async\s+fn\s+cu5_full_path\s*\(", test_src):
        error("CU5.1 benefits_trace.rs has no cu5_full_path test")
        errors = 1
    for needle in ["benefits.trace", '"goal"', '"driver"', '"principle"', '"value_stream"',
                   '"campaign"', '"strategy_set"']:
        if needle not in test_src:
            error(f"CU5.1 benefits_trace.rs does not assert {needle}")
            errors = 1
    return errors


# ── CU5.2 ────────────────────────────────────────────────────────────────────────────────
def cu52_errors(action_src, store_src, test_src):
    errors = 0
    handler = fn_after_action(action_src, "benefits.trace") or ""
    for needle in [
        'if paths.is_empty() {',
        '"unlinked"',
        '"linked"',
        "let outcome = paths.first().map(",
        "status,",
        "outcome,",
        "paths,",
    ]:
        if needle not in handler:
            error(f"CU5.2 benefits.trace handler lacks {needle}")
            errors = 1
    # No fallback: the outcome comes from the outcome_element_ids_tx read only.
    outcome_fn = fn_body(store_src, "outcome_element_ids_tx") or ""
    if "trace_link" not in outcome_fn or "'outcome'" not in outcome_fn:
        error("CU5.2 outcome_element_ids_tx does not read the outcome trace edges")
        errors = 1
    for forbidden in ["benefit_link", "strategic_objective", "capability_ref"]:
        if forbidden in outcome_fn:
            error(f"CU5.2 outcome_element_ids_tx guesses via {forbidden}")
            errors = 1
    if "@verify=CU5.2" not in test_src:
        error("CU5.2 benefits_trace.rs carries no @verify=CU5.2 tag")
        errors = 1
    if not re.search(r"async\s+fn\s+cu5_unlinked_empty\s*\(", test_src):
        error("CU5.2 benefits_trace.rs has no cu5_unlinked_empty test")
        errors = 1
    body = fn_body(test_src, "cu5_unlinked_empty") or ""
    for needle in ['json!("unlinked")', 'is_null()', '"paths"']:
        if needle not in body:
            error(f"CU5.2 cu5_unlinked_empty does not assert {needle}")
            errors = 1
    return errors


# ── CU5.3 ────────────────────────────────────────────────────────────────────────────────
def cu53_errors(action_src, store_src, test_src):
    errors = 0
    handler = fn_after_action(action_src, "benefits.trace") or ""
    if "benefit_anchor_tx" not in handler:
        error("CU5.3 benefits.trace does not check the benefit in the caller's tenant")
        errors = 1
    if 'resource_not_found("such benefit profile")' not in handler:
        error("CU5.3 benefits.trace does not refuse a missing/foreign benefit as not-found")
        errors = 1
    anchor = fn_body(store_src, "benefit_anchor_tx") or ""
    anchor_norm = norm(anchor)
    if "WHERE tenant_id = $1 AND id = $2" not in anchor_norm:
        error("CU5.3 benefit_anchor_tx is not tenant-scoped")
        errors = 1
    # Every store function mentions tenant_id filtering (read-only, tenant-bound).
    for fn_name in ["outcome_element_ids_tx", "benefit_links_for_benefit_tx",
                    "capabilities_by_code_tx", "model_elements_for_refs_tx",
                    "campaign_ids_realising_tx"]:
        body = fn_body(store_src, fn_name) or ""
        if "tenant_id = $1" not in norm(body) and "tenant = $1" not in body:
            if "tenant_id" not in body or "$1" not in body:
                error(f"CU5.3 {fn_name} is not tenant-scoped")
                errors = 1
    if "@verify=CU5.3" not in test_src:
        error("CU5.3 benefits_trace.rs carries no @verify=CU5.3 tag")
        errors = 1
    if not re.search(r"async\s+fn\s+cu5_foreign_benefit_refused\s*\(", test_src):
        error("CU5.3 benefits_trace.rs has no cu5_foreign_benefit_refused test")
        errors = 1
    body = fn_body(test_src, "cu5_foreign_benefit_refused") or ""
    for needle in ["404", "dev-b", "other_benefit"]:
        if needle not in body:
            error(f"CU5.3 cu5_foreign_benefit_refused lacks {needle}")
            errors = 1
    return errors


# ── CU5.4 ────────────────────────────────────────────────────────────────────────────────
def cu54_errors(action_src, store_src, test_src):
    errors = 0
    # Store resolution queries.
    caps = norm(fn_body(store_src, "capabilities_by_code_tx") or "")
    for needle in ["FROM capability", "lower(btrim(code)) = lower(btrim($2))"]:
        if needle not in caps:
            error(f"CU5.4 capabilities_by_code_tx lacks {needle}")
            errors = 1
    elems = norm(fn_body(store_src, "model_elements_for_refs_tx") or "")
    for needle in ["FROM model_element", "tenant_id = $1", "model_id = ANY($2)"]:
        if needle not in elems:
            error(f"CU5.4 model_elements_for_refs_tx lacks {needle}")
            errors = 1
    match_fn = fn_body(action_src, "element_matches") or ""
    for needle in ['get("key")', 'get("id")', "row.name"]:
        if needle not in match_fn:
            error(f"CU5.4 element_matches does not compare {needle}")
            errors = 1
    resolver = fn_body(action_src, "resolve_element_reference") or ""
    for needle in ["scoped.len() == 1", "scoped.len() > 1", "matching.len() != 1"]:
        if needle not in resolver:
            error(f"CU5.4 resolve_element_reference lacks {needle}")
            errors = 1
    cap_resolver = fn_body(action_src, "resolve_capability_reference") or ""
    if "rows.len() != 1" not in cap_resolver:
        error("CU5.4 resolve_capability_reference does not require exactly one match")
        errors = 1
    handler = fn_after_action(action_src, "benefits.trace") or ""
    for needle in ['"capability_ref"', '"strategic_objective"', '"operational_outcome"',
                   "resolve_capability_reference", "resolve_element_reference",
                   "unlinked.push", "resolved.push"]:
        if needle not in handler:
            error(f"CU5.4 benefits.trace handler lacks {needle}")
            errors = 1
    # The read never writes: no INSERT/UPDATE/DELETE in the store module's SQL or the action.
    store_sql = norm(store_src)
    for forbidden in ["INSERT INTO", "UPDATE ", "DELETE FROM"]:
        if forbidden in store_sql:
            error(f"CU5.4 store benefit_trace.rs contains a write ({forbidden.strip()})")
            errors = 1
    if 'effect = "read"' not in (action_attr(action_src, "benefits.trace")[0] or ""):
        error("CU5.4 benefits.trace is not an effect-read action")
        errors = 1
    if "@verify=CU5.4" not in test_src:
        error("CU5.4 benefits_trace.rs carries no @verify=CU5.4 tag")
        errors = 1
    if not re.search(r"async\s+fn\s+cu5_resolves_text_refs\s*\(", test_src):
        error("CU5.4 benefits_trace.rs has no cu5_resolves_text_refs test")
        errors = 1
    body = fn_body(test_src, "cu5_resolves_text_refs") or ""
    for needle in ['"capability_ref"', '"strategic_objective"', '"operational_outcome"',
                   '"C-99"', '"OUT-99"', '"unlinked"', "leaves benefit_link untouched"]:
        if needle not in body:
            error(f"CU5.4 cu5_resolves_text_refs lacks {needle}")
            errors = 1
    return errors


# ── CU5.5 ────────────────────────────────────────────────────────────────────────────────
def cu55_errors(action_src, store_benefit_trace, campaign_store, test_src):
    errors = 0
    counts = field_list(struct_body(action_src, "BenefitTraceLeadCountsOut"))
    for required in ["captured", "qualified", "handed_over"]:
        if required not in counts:
            error(f"CU5.5 BenefitTraceLeadCountsOut lacks {required}")
            errors = 1
    handler = fn_after_action(action_src, "benefits.trace") or ""
    for needle in ["captured_leads", "qualified_leads", "handed_over_leads",
                   "get_campaign_join_tx"]:
        if needle not in handler:
            error(f"CU5.5 benefits.trace handler lacks {needle}")
            errors = 1
    join = norm(campaign_store)
    for needle in [
        "SELECT count(*) FROM lead l",
        "FROM lead_qualification lq",
        "ORDER BY lq.created_at DESC, lq.id DESC",
        "latest.band = 'qualified'",
        "JOIN lead_handover h",
        "AS captured_leads",
        "AS qualified_leads",
        "AS handed_over_leads",
    ]:
        if needle not in join:
            error(f"CU5.5 campaign join lacks {needle}")
            errors = 1
    # Nothing stored on the read: the benefits.trace store module has no write.
    if re.search(r"\b(INSERT|UPDATE|DELETE)\b", store_benefit_trace):
        error("CU5.5 benefits.trace store module writes")
        errors = 1
    if "@verify=CU5.5" not in test_src:
        error("CU5.5 benefits_trace.rs carries no @verify=CU5.5 tag")
        errors = 1
    if not re.search(r"async\s+fn\s+cu5_derived_lead_counts\s*\(", test_src):
        error("CU5.5 benefits_trace.rs has no cu5_derived_lead_counts test")
        errors = 1
    body = fn_body(test_src, "cu5_derived_lead_counts") or ""
    for needle in ['counts["captured"]', 'counts["qualified"]', 'counts["handed_over"]',
                   "leads_before,", "qualifications_before,", "handovers_before,",
                   "campaigns_before", "benefits.trace stores nothing", "output(&again)",
                   "benefits.trace is deterministic"]:
        if needle not in body:
            error(f"CU5.5 cu5_derived_lead_counts lacks {needle}")
            errors = 1
    return errors


action_src = read(ACTION_REL)
store_src = read(STORE_REL)
actions_lib = read(ACTIONS_LIB_REL)
store_lib = read(STORE_LIB_REL)
campaign_store = read(CAMPAIGN_STORE_REL)
test_src = read(TEST_REL)
actions_json = read(ACTIONS_JSON_REL)
registry_src = read(REGISTRY_RS_REL)
parity_src = read(PARITY_RS_REL)
api_src = read(API_LIB_REL)

if tag == "CU5.1":
    args = (action_src, store_src, actions_lib, store_lib, actions_json, registry_src,
            parity_src, api_src, test_src)
    count, produced = check_case(cu51_errors, *args)
    ERRORS.extend(produced)
    if not count:
        for label, mutated in [
            ("a renamed action",
             (action_src.replace('name = "benefits.trace"', 'name = "benefits.traces"'),)
             + args[1:]),
            ("a renamed input field",
             (action_src.replace("pub benefit_profile_id: Uuid,", "pub benefit: Uuid,"),)
             + args[1:]),
        ]:
            neg, _ = check_case(cu51_errors, *mutated)
            if not neg:
                ERRORS.append(f"{tag} CU5.1 negative fixture: {label} was accepted")
    if not ERRORS:
        print(
            "ok: CU5.1 benefits.trace is a tenant read (internal, portfolio:read, effect read, "
            "idempotent) in the benefit_trace module; BenefitTraceIn carries benefit_profile_id; "
            "BenefitTraceOut/PathOut/NodeOut return the outcome, goals, drivers, principles, "
            "capabilities, value streams, campaigns and strategy sets with ids and kinds; the "
            "model walk uses realization/influence/serving and the campaign -> model_element "
            "realises trace edge; the registry mirrors list benefits.trace and "
            "check-registry-invariants.py --check is 0; benefits_trace.rs covers cu5_full_path; "
            "negative fixtures refused (Rust runtime pending preflight)"
        )
elif tag == "CU5.2":
    count, produced = check_case(cu52_errors, action_src, store_src, test_src)
    ERRORS.extend(produced)
    if not count:
        for label, mutated in [
            ("a missing unlinked status",
             (action_src.replace('"unlinked"', '"orphan"'), store_src, test_src)),
            ("a missing null-outcome assertion",
             (action_src, store_src,
              test_src.replace("assert!(out[\"outcome\"].is_null(),", "assert!(true,"))),
        ]:
            neg, _ = check_case(cu52_errors, *mutated)
            if not neg:
                ERRORS.append(f"{tag} CU5.2 negative fixture: {label} was accepted")
    if not ERRORS:
        print(
            "ok: CU5.2 a benefit profile with no linked outcome returns status unlinked, "
            "outcome null and an empty paths array without inventing a path; the outcome read "
            "only follows an existing model_element(outcome) -> benefit_profile realises trace "
            "edge; benefits_trace.rs covers cu5_unlinked_empty; negative fixtures refused "
            "(Rust runtime pending preflight)"
        )
elif tag == "CU5.3":
    count, produced = check_case(cu53_errors, action_src, store_src, test_src)
    ERRORS.extend(produced)
    if not count:
        for label, mutated in [
            ("a missing tenant anchor",
             (action_src.replace("benefit_anchor_tx", "benefit_lookup_tx"), store_src,
              test_src)),
            ("an unscoped anchor query",
             (action_src,
              store_src.replace("WHERE tenant_id = $1 AND id = $2", "WHERE id = $2"),
              test_src)),
        ]:
            neg, _ = check_case(cu53_errors, *mutated)
            if not neg:
                ERRORS.append(f"{tag} CU5.3 negative fixture: {label} was accepted")
    if not ERRORS:
        print(
            "ok: CU5.3 a foreign-tenant or missing benefit_profile_id is refused 404 not_found "
            "with no path; benefit_anchor_tx and every benefits.trace store query bind the "
            "caller's tenant_id; benefits_trace.rs covers cu5_foreign_benefit_refused; negative "
            "fixtures refused (Rust runtime pending preflight)"
        )
elif tag == "CU5.4":
    count, produced = check_case(cu54_errors, action_src, store_src, test_src)
    ERRORS.extend(produced)
    if not count:
        write_sql = store_src + '\npub const WRITE_SQL: &str = "UPDATE benefit_link SET capability_ref = \'X\' WHERE true";\n'
        for label, mutated in [
            ("a write statement in the store module",
             (action_src, write_sql, test_src)),
            ("a guessed ambiguous reference",
             (action_src.replace("matching.len() != 1", "matching.is_empty()"),
              store_src, test_src)),
            ("a missing unresolved-reference assertion",
             (action_src, store_src, test_src.replace('"OUT-99"', '"OUT-01"'))),
        ]:
            neg, _ = check_case(cu54_errors, *mutated)
            if not neg:
                ERRORS.append(f"{tag} CU5.4 negative fixture: {label} was accepted")
    if not ERRORS:
        print(
            "ok: CU5.4 benefit_link text references resolve at read time (capability_ref -> "
            "capability.code; strategic_objective / operational_outcome -> model element "
            "meta.key / meta.id / name); zero or several matches go to unlinked[] and are never "
            "guessed; the action is effect read and its store module has no write (no row is "
            "rewritten or backfilled); benefits_trace.rs covers cu5_resolves_text_refs; "
            "negative fixtures refused (Rust runtime pending preflight)"
        )
else:
    count, produced = check_case(cu55_errors, action_src, store_src, campaign_store, test_src)
    ERRORS.extend(produced)
    if not count:
        for label, mutated in [
            ("a missing derived count mapping",
             (action_src.replace("handed_over_leads", "handovers"), store_src, campaign_store,
              test_src)),
            ("an authoritative latest-qualification rule",
             (action_src, store_src,
              campaign_store.replace("latest.band = 'qualified'", "1 = 1"), test_src)),
            ("a missing no-storage assertion",
             (action_src, store_src, campaign_store,
              test_src.replace("leads_before,", "leads_before_changed,", 1))),
            ("a determinism assertion comparing only the request envelope",
             (action_src, store_src, campaign_store,
              test_src.replace("output(&body),\n        output(&again),",
                               "body,\n        again,"))),
        ]:
            neg, _ = check_case(cu55_errors, *mutated)
            if not neg:
                ERRORS.append(f"{tag} CU5.5 negative fixture: {label} was accepted")
    if not ERRORS:
        print(
            "ok: CU5.5 campaign lead counts (captured, qualified from the latest "
            "lead_qualification band per card, handed_over from lead_handover) are derived by "
            "query through the campaign.get join and nothing is stored; the read writes no row "
            "and a second call returns the same document; benefits_trace.rs covers "
            "cu5_derived_lead_counts; negative fixtures refused (Rust runtime pending preflight)"
        )

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}", file=sys.stderr)
    sys.exit(1)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  CU5.1 | CU5.2 | CU5.3 | CU5.4 | CU5.5) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_benefits_trace.sh CU5.1|CU5.2|CU5.3|CU5.4|CU5.5" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_benefits_trace: FAIL" >&2
  exit 1
fi
