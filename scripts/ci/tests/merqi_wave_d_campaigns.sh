#!/usr/bin/env bash
# conveyor#3345 — WVD.1–WVD.4: Wave D pull-demand local campaign definitions D1/D3/D5/D6.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.1
#   bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.2
#   bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.3
#   bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.4
#   bash scripts/ci/tests/merqi_wave_d_campaigns.sh        # runs all four scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: WVD.<n> ...` / `FAIL: WVD.<n> ...` line and exits non-zero on
# failure; unknown scenario exits 2. The harness checks the machine-readable definitions in
# docs/plans/merqi/wave-d/campaigns.json against docs/design/data/actions.json, the action
# source declarations, migrations/0001_platform.sql and the console audit screen, and verifies
# its validators with negative fixtures.
#
# @verify=WVD.1 the D1 definition names site.plan, site.publish and site.verify for one
#                 conveyor-owned page, adds documents.create (D1.4) storing the governed page
#                 HTML document whose DocumentOut.id feeds D5, and records the live run as
#                 pending #3164, #3337 and owner approval; negative fixtures (missing action,
#                 missing document step, missing page, live run claimed, missing blocker, wrong
#                 D2 blockers) are refused.
# @verify=WVD.2 the D3 definition names a produce.*/decks.* asset action (produce.deck over
#                 decks.render), records its locally built approval-policy gate (produce.deck and
#                 decks.render declare approval_target targets, approval_policies.get/set,
#                 built-locally-live-pending) and wires the locally built deck-output QC:
#                 D3.2 produce.qc consumes the stored DeckRenderOut.document_id through
#                 deck_documents with deck_requirements (QcDeckRequirements min_slides/max_slides)
#                 and a built-locally-live-pending quality_check; the real invoke-boundary
#                 controls (scope, seat authority, tenant halt, autonomy ceiling) are named and
#                 the live run stays live-pending; negative fixtures (missing asset/delegate,
#                 unknown action, false policy claim, wrong approval target, not_applicable,
#                 produce.qc before a deck producer, missing/miswired quality_check, stale
#                 omitted_checks, missing policy check, non-live status) are refused.
# @verify=WVD.3 the D5 definition names an analyse.* diagnostics measurement tied to the
#                 campaign closing publish -> proof (analyse.site over the D1.4 documents.create
#                 DocumentOut.id with the campaign intent), with the live run marked live-pending;
#                 negative fixtures (non-analyse measurement, unlisted/unreachable input document
#                 step, missing campaign tie, missing publish -> proof closure, non-live status)
#                 are refused.
# @verify=WVD.4 the D6 definition names every step's action_invocation row visible in the
#                 console audit (audit.list on /audit reads audit_event co-written with
#                 action_invocation), covering every D1/D3/D5 step and the shipped D4 steps,
#                 with the transaction/replay-accurate write rule, the live read-back marked
#                 live-pending and zero rows claimed; negative fixtures (missing step,
#                 missing/mismatched row, dropped/unknown audit column, wrong audit_event
#                 claim, unknown console read, non-live read-back, claimed row) are refused.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import copy
import json
import re
import sys
from pathlib import Path

ROOT = Path.cwd()
TAG = sys.argv[1] if len(sys.argv) > 1 else ""
DEF_REL = "docs/plans/merqi/wave-d/campaigns.json"
README_REL = "docs/plans/merqi/wave-d/README.md"
ACTIONS_REL = "docs/design/data/actions.json"
MIGRATION_REL = "migrations/0001_platform.sql"
AUDIT_SCREEN_REL = "apps/web/src/screens/audit.rs"
STATUS_REL = "apps/web/src/status.rs"
INVOKE_REL = "crates/actions/src/invoke.rs"
SPEC_REL = "crates/actions/src/spec.rs"
POLICIES_REL = "crates/actions/src/control/policies.rs"
DECKS_SRC_REL = "crates/actions/src/deck.rs"
DOCUMENTS_ACTIONS_REL = "crates/actions/src/documents/actions.rs"
DOCUMENTS_MOD_REL = "crates/actions/src/documents/mod.rs"
ANALYSE_ACTIONS_REL = "crates/actions/src/analysis/actions.rs"
QC_SRC_REL = "crates/actions/src/produce/qc.rs"
STORE_ACTIONS_REL = "crates/store/src/actions.rs"

EXPECTED_AUDIT_COLUMNS = [
    "id",
    "tenant_id",
    "actor_id",
    "action",
    "action_version",
    "input_hash",
    "idempotency_key",
    "outcome",
    "duration_ms",
    "trace_id",
    "created_at",
    "updated_at",
]

ACTION_DECL_FILES = [
    "crates/actions/src/deck.rs",
    "crates/actions/src/deck_animate.rs",
    "crates/actions/src/media.rs",
    "crates/actions/src/youtube.rs",
    "crates/actions/src/integrations/audio.rs",
    "crates/actions/src/integrations/media_discovery.rs",
    "crates/actions/src/integrations/imagegen.rs",
    "crates/actions/src/produce/blueprint.rs",
    "crates/actions/src/produce/brief.rs",
    "crates/actions/src/produce/deliver.rs",
    "crates/actions/src/produce/demo_film.rs",
    "crates/actions/src/produce/film_plan.rs",
    "crates/actions/src/produce/film_storyboard.rs",
    "crates/actions/src/produce/film_timeline.rs",
    "crates/actions/src/produce/package.rs",
    "crates/actions/src/produce/qc.rs",
    "crates/actions/src/produce/redesign.rs",
    "crates/actions/src/produce/run.rs",
    "crates/actions/src/produce/scene_plan.rs",
    "crates/actions/src/produce/script.rs",
    "crates/actions/src/produce/still.rs",
    "crates/actions/src/produce/storyboard.rs",
    "crates/actions/src/produce/vo_pack.rs",
    "crates/actions/src/produce/walkthrough.rs",
]


def fail_and_exit(messages):
    for message in messages:
        print(f"FAIL: {TAG} {message}")
    raise SystemExit(1)


def read_text(rel, errors):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"{rel} is unreadable: {exc}")
        return ""


TEXT_CACHE = {}


def cached_text(rel, errors):
    if rel not in TEXT_CACHE:
        TEXT_CACHE[rel] = read_text(rel, errors) if rel else ""
    return TEXT_CACHE[rel]


def load_data(errors):
    raw = read_text(DEF_REL, errors)
    if not raw:
        return None
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as exc:
        errors.append(f"{DEF_REL} is not valid JSON: {exc}")
        return None
    if not isinstance(data, dict):
        errors.append(f"{DEF_REL} must be a JSON object")
        return None
    return data


def load_actions(errors):
    raw = read_text(ACTIONS_REL, errors)
    if not raw:
        return set()
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as exc:
        errors.append(f"{ACTIONS_REL} is not valid JSON: {exc}")
        return set()
    actions = data.get("actions") if isinstance(data, dict) else None
    if not isinstance(actions, list) or not all(isinstance(a, str) for a in actions):
        errors.append(f"{ACTIONS_REL} lacks a string actions list")
        return set()
    return set(actions)



def resolve_const_str(text, ident):
    match = re.search(
        rf'\b(?:pub(?:\s*\([^)]*\))?\s+)?const\s+{re.escape(ident)}\s*:\s*&str\s*=\s*"([^"]+)"',
        text,
    )
    return match.group(1) if match else None


def balanced_struct_blocks(text, type_name):
    blocks = []
    for match in re.finditer(rf"\b{re.escape(type_name)}\s*\{{", text):
        prefix = text[: match.start()].rstrip()
        if prefix.endswith("->") or prefix.endswith(":"):
            continue
        start = match.end() - 1
        depth = 0
        index = start
        while index < len(text):
            char = text[index]
            if char == "{":
                depth += 1
            elif char == "}":
                depth -= 1
                if depth == 0:
                    blocks.append(text[start + 1 : index])
                    break
            index += 1
    return blocks


def produce_decks_gating_problems(errors, actions=None):
    """Scan produce.*/decks.* macro and hand-written ActionSpec declarations for approval_target.

    WP-M6 (owner ruling 2026-12-22) made the D3 approval-policy gate local code: produce.deck
    and decks.render declare an approval_target. Every other produce/decks action stays ungated.
    """
    problems = []
    declared = {}
    gated_expected = {"produce.deck", "decks.render"}
    for rel in ACTION_DECL_FILES:
        text = cached_text(rel, errors)
        if not text:
            continue
        # 1. #[crate::action(...)] macro declarations.
        for block in re.findall(r"#\[crate::action\((.*?)\)\]", text, re.S):
            match = re.search(r'name\s*=\s*"([^"]+)"', block)
            if not match:
                continue
            name = match.group(1)
            if name.startswith(("produce.", "decks.")):
                declared[name] = "approval_target" in block
        # 2. Hand-written ActionSpec struct literals: no produce.*/decks.* one is expected to
        # declare an approval_target (the two gated actions are macro-declared in deck.rs).
        for block in balanced_struct_blocks(text, "ActionSpec"):
            match = re.search(r"approval_target\s*:\s*([^,\n]+)", block)
            value = match.group(1).strip() if match else ""
            manual_name = None
            literal = re.search(r'name\s*:\s*Cow::Borrowed\(\s*"([^"]+)"\s*\)', block)
            if literal:
                manual_name = literal.group(1)
            else:
                ident = re.search(r"name\s*:\s*Cow::Borrowed\(\s*([A-Za-z_][A-Za-z0-9_]*)\s*\)", block)
                if ident and ident.group(1) != "name":
                    manual_name = resolve_const_str(text, ident.group(1))
                bare = re.search(r'name\s*:\s*"([^"]+)"', block)
                if manual_name is None and bare:
                    manual_name = bare.group(1)
            if manual_name and manual_name.startswith(("produce.", "decks.")):
                if value and value != "None":
                    problems.append(
                        f"{rel} hand-written ActionSpec {manual_name} has approval_target "
                        f"{value!r}; only macro-declared produce.deck/decks.render are gated"
                    )
                declared.setdefault(manual_name, False)
        # External helper specs pass the action name through a Target struct literal.
        for block in balanced_struct_blocks(text, "Target"):
            bare = re.search(r'name\s*:\s*"([^"]+)"', block)
            if bare and bare.group(1).startswith(("produce.", "decks.")):
                declared.setdefault(bare.group(1), False)
    for name in sorted(gated_expected):
        if name not in declared:
            problems.append(
                f"{name} approval_target declaration is not found in the produce/decks sources"
            )
        elif not declared[name]:
            problems.append(
                f"{name} must declare an approval_target (the locally built D3 policy gate)"
            )
    for name, gated in sorted(declared.items()):
        if gated and name not in gated_expected:
            problems.append(
                f"{name} declares an approval_target outside the D3 gate scope "
                f"{sorted(gated_expected)}"
            )
    if actions is not None:
        expected = {action for action in actions if action.startswith(("produce.", "decks."))}
        missing = sorted(expected - set(declared))
        if missing:
            problems.append(
                f"approval_target scan did not cover every produce/decks action: {missing}"
            )
    return problems, declared



def action_io_problems(data, actions):
    """Prove the deck output cannot feed produce.qc and refuse incompatible step wiring."""
    problems = []
    deck = cached_text(DECKS_SRC_REL, problems)
    deck_out = re.search(r"pub struct DeckRenderOut\s*\{(.*?)\n\}", deck, re.S)
    if not deck_out:
        problems.append(f"{DECKS_SRC_REL} lacks DeckRenderOut")
    else:
        fields = deck_out.group(1)
        for needed in (
            "pub format: String",
            "pub media_type: String",
            "pub bytes: u64",
            "pub sha256: String",
            "pub pages: u64",
            "pub base64: String",
            "pub document_id: Option<Uuid>",
        ):
            if needed not in fields:
                problems.append(f"{DECKS_SRC_REL} DeckRenderOut lacks {needed!r}")
        if re.search(r"pub\s+job_id\s*:", fields):
            problems.append(f"{DECKS_SRC_REL} DeckRenderOut unexpectedly carries a job_id")

    qc = cached_text(QC_SRC_REL, problems)
    kinds_match = re.search(
        r"const EVIDENCE_KINDS:\s*\[&str;\s*\d+\]\s*=\s*\[(.*?)\];", qc, re.S
    )
    evidence_kinds = set(re.findall(r'"([^"]+)"', kinds_match.group(1))) if kinds_match else set()
    expected_kinds = {"media.probe_video", "media.analyze_video", "media.analyze_audio"}
    if evidence_kinds != expected_kinds:
        problems.append(
            f"{QC_SRC_REL} EVIDENCE_KINDS must be {sorted(expected_kinds)}, got {sorted(evidence_kinds)}"
        )
    for needle in (
        "pub jobs: Vec<Uuid>",
        "pub deck_documents: Vec<Uuid>",
        "pub deck_requirements: QcDeckRequirements",
        "pub min_slides: Option<u32>",
        "pub max_slides: Option<u32>",
        "EVIDENCE_KINDS.contains(&job.kind.as_str())",
        '"unsupported_evidence"',
        '"slides_below_min"',
        '"slides_above_max"',
        '"not_measured"',
        'fetch_bytes(&mut *tx, ctx.tenant, *document_id, "produce.qc")',
        "insert_direct_qc_result_tx(",
        "run_step_id",
    ):
        if needle not in qc:
            problems.append(f"{QC_SRC_REL} lacks {needle!r}")
    media = cached_text("crates/actions/src/media.rs", problems)
    if "pub struct MediaJobOut" not in media or "pub job_id: Uuid" not in media:
        problems.append("crates/actions/src/media.rs lacks MediaJobOut.job_id")
    for kind in sorted(expected_kinds):
        if f'name = "{kind}"' not in media:
            problems.append(f"crates/actions/src/media.rs does not declare {kind}")

    deck_output_actions = {"produce.deck", "decks.render", "media.generate_deck"}
    rows = data.get("rows") or {}
    for row_key in ("D3",):
        steps = [s for s in (rows.get(row_key) or {}).get("steps", []) if isinstance(s, dict)]
        seen = []
        for step in steps:
            action = step.get("action")
            if action == "produce.qc" and not any(
                prev in evidence_kinds or prev in deck_output_actions for prev in seen
            ):
                problems.append(
                    f"{row_key} step {step.get('id')} produce.qc cannot consume prior action(s) "
                    f"{seen!r}: qc accepts media job evidence {sorted(evidence_kinds)} or a prior "
                    f"deck output producer {sorted(deck_output_actions)}"
                )
            seen.append(action)
    d3 = rows.get("D3") or {}
    asset_out = (d3.get("asset") or {}).get("output") or {}
    if asset_out.get("type") != "DeckRenderOut":
        problems.append("D3 asset output type must be DeckRenderOut")
    if asset_out.get("produces_job_id") is not False:
        problems.append("D3 asset output must record produces_job_id false (DeckRenderOut has no job_id)")
    if not any(
        isinstance(step, dict) and step.get("action") == "produce.qc"
        for step in d3.get("steps", [])
    ):
        problems.append("D3 steps do not name produce.qc for the deck-output QC step")
    qc_check = d3.get("quality_check")
    if not isinstance(qc_check, dict):
        problems.append("D3 quality_check is absent: no deck-output QC step is wired")
    else:
        if qc_check.get("action") != "produce.qc":
            problems.append("D3 quality_check action must be produce.qc (the deck-output QC input)")
        if qc_check.get("action") not in actions:
            problems.append(
                f"D3 quality_check action {qc_check.get('action')!r} is absent from {ACTIONS_REL}"
            )
        step_id = qc_check.get("step_id")
        matching = [
            step
            for step in d3.get("steps", [])
            if isinstance(step, dict)
            and step.get("id") == step_id
            and step.get("action") == "produce.qc"
        ]
        if not matching:
            problems.append(f"D3 quality_check step {step_id!r} is not a named D3 produce.qc step")
        elif matching[0].get("source") != QC_SRC_REL:
            problems.append(f"D3 quality_check step source must be {QC_SRC_REL}")
        if qc_check.get("source") != QC_SRC_REL:
            problems.append(f"D3 quality_check source must be {QC_SRC_REL}")
        if qc_check.get("field") != "deck_documents":
            problems.append("D3 quality_check field must be deck_documents")
        input_wiring = qc_check.get("input")
        if not isinstance(input_wiring, dict) or "document_id" not in str(
            input_wiring.get("deck_documents", "")
        ):
            problems.append(
                "D3 quality_check input must name D3.1 DeckRenderOut.document_id in deck_documents"
            )
        if qc_check.get("status") != "built-locally-live-pending":
            problems.append("D3 quality_check status must be built-locally-live-pending")
        if not str(qc_check.get("reason", "")).strip():
            problems.append("D3 quality_check reason is absent")
        if not str(qc_check.get("gap", "")).strip():
            problems.append("D3 quality_check gap note is absent")
    omitted = d3.get("omitted_checks")
    if isinstance(omitted, list):
        for entry in omitted:
            if isinstance(entry, dict) and entry.get("action") == "produce.qc":
                problems.append(
                    "D3 omitted_checks still claims produce.qc is omitted; the deck-output "
                    "produce.qc step is wired through deck_documents"
                )
    return problems
def find_step_index(steps, step_id):
    for index, step in enumerate(steps):
        if isinstance(step, dict) and step.get("step") == step_id:
            return index
    return None


def step_by_id(steps, step_id):
    for step in steps:
        if isinstance(step, dict) and step.get("step") == step_id:
            return step
    return {}


def row_step_by_id(steps, step_id):
    for step in steps:
        if isinstance(step, dict) and step.get("id") == step_id:
            return step
    return {}


def drop_item_by_key(items, key, value):
    for index, item in enumerate(items):
        if isinstance(item, dict) and item.get(key) == value:
            items.pop(index)
            return


def excluded_row(data, row_key):
    for entry in data.get("excluded", []):
        if isinstance(entry, dict) and entry.get("row") == row_key:
            return entry
    return {}


def live_pending_problems(live, label):
    problems = []
    if not isinstance(live, dict):
        return [f"{label} live clause is absent"]
    if live.get("status") != "live-pending":
        problems.append(f"{label} live status must be live-pending, got {live.get('status')!r}")
    if live.get("claimed") is not False:
        problems.append(f"{label} must not claim the live run (claimed must be false)")
    blocked = live.get("blocked_by")
    if not isinstance(blocked, list) or "#3164" not in blocked:
        problems.append(f"{label} live run must be blocked by #3164")
    if live.get("subject_issue") != "#3337":
        problems.append(f"{label} live run must name subject issue #3337")
    if live.get("owner_approval") != "pending":
        problems.append(f"{label} live run must record owner approval pending")
    pending_ids = {
        entry.get("id")
        for entry in live.get("pending_on", [])
        if isinstance(entry, dict)
    }
    for needed in ("#3164", "#3337", "owner-approval"):
        if needed not in pending_ids:
            problems.append(f"{label} pending_on lacks {needed}")
    return problems


def common_problems(data, actions):
    problems = []
    if data.get("schema") != "merqi/wave-d-campaigns/v1":
        problems.append("schema must be merqi/wave-d-campaigns/v1")
    if data.get("issue") != 3345:
        problems.append("issue must be 3345")
    subject = data.get("subject") or {}
    if subject.get("name") != "conveyor":
        problems.append("subject must be conveyor (tenant A)")
    if subject.get("tenant_role") != "A" or subject.get("tenant_slug") != "nonagentic":
        problems.append("subject must be tenant A (nonagentic)")
    package = subject.get("package")
    if not isinstance(package, str) or not (ROOT / package).is_dir():
        problems.append(f"subject package {package!r} does not exist")
    if subject.get("issue") != 3337:
        problems.append("subject issue must be #3337")

    excluded = {
        entry.get("row"): entry
        for entry in data.get("excluded", [])
        if isinstance(entry, dict)
    }
    d2 = excluded.get("D2")
    if not isinstance(d2, dict):
        problems.append("D2 is absent from excluded rows")
    else:
        lifted = d2.get("deferral_lifted") is True
        local_def = d2.get("local_definition")
        has_row = isinstance((data.get("rows") or {}).get("D2"), dict)
        if not (
            d2.get("outcome") == "out-of-scope"
            or (
                lifted
                and isinstance(local_def, str)
                and (ROOT / local_def).is_file()
                and has_row
            )
        ):
            problems.append(
                "D2 must be recorded out-of-scope, or deferral_lifted with its local "
                "definition file and rows.D2"
            )
        if not {3250, 3273} <= set(d2.get("blocked_by", [])):
            problems.append("D2 must name both #3250 and #3273 as blockers")
        if d2.get("blog_files_touched") is not False:
            problems.append("D2 must record that no blog files are touched")
    d4 = excluded.get("D4")
    if not isinstance(d4, dict):
        problems.append("D4 is absent from excluded rows")
    else:
        if d4.get("outcome") != "shipped" or d4.get("issue") != 2916:
            problems.append("D4 must be recorded shipped in #2916")

    grounding = data.get("grounding") or {}
    for key in (
        "actions",
        "audit_table",
        "console_audit",
        "invoke_audit",
        "roadmap",
        "m8_boundary",
        "subject_package",
    ):
        value = grounding.get(key)
        if not isinstance(value, str) or not value:
            problems.append(f"grounding.{key} is absent")
            continue
        rel = value.split("#", 1)[0]
        if not (ROOT / rel).exists():
            problems.append(f"grounding.{key} path {rel!r} does not exist")
    return problems


def step_action_problems(data, actions):
    problems = []
    rows = data.get("rows") or {}
    for row_key in ("D1", "D3", "D5"):
        row = rows.get(row_key)
        if not isinstance(row, dict):
            problems.append(f"row {row_key} is absent")
            continue
        steps = row.get("steps")
        if not isinstance(steps, list) or not steps:
            problems.append(f"{row_key} has no steps")
            continue
        for step in steps:
            if not isinstance(step, dict):
                problems.append(f"{row_key} has a non-object step")
                continue
            action = step.get("action")
            if action not in actions:
                problems.append(f"{row_key} step {step.get('id')} names unknown action {action!r}")
                continue
            source = step.get("source")
            if not isinstance(source, str) or not source:
                problems.append(f"{row_key} step {step.get('id')} has no source file")
                continue
            text = cached_text(source, problems)
            if text and f'name = "{action}"' not in text:
                problems.append(
                    f"{row_key} step {step.get('id')} action {action!r} is not declared in {source}"
                )
    return problems


def readme_problems(text):
    problems = []
    if not text:
        return ["README.md is absent"]
    for needle in (
        "site.plan",
        "site.publish",
        "site.verify",
        "documents.create",
        "produce.deck",
        "DeckRenderOut",
        "not_applicable",
        "approval_policies.get",
        "produce.qc",
        "D3.2",
        "deck_documents",
        "QcDeckRequirements",
        "produce_qc_result",
        "0282_produce_qc_result.sql",
        "analyse.site",
        "audit.list",
        "audit_event",
        "action_invocation",
        "record_failure",
        "fresh short transaction",
        "non-replay",
        "#3250",
        "#3273",
        "CLOSED",
        "#2916",
        "#3164",
        "#3337",
        "WVD.1",
        "WVD.4",
    ):
        if needle not in text:
            problems.append(f"README.md lacks {needle!r}")
    for stale in (
        "produce.qc is not wired",
        "produce.qc` is omitted",
        "no deck-output QC action exists",
        "produce.qc` omitted as incompatible",
    ):
        if stale in text:
            problems.append(
                f"README.md carries the stale claim {stale!r}: deck-output QC is wired "
                "through produce.qc deck_documents"
            )
    if "open #3250" in text or "open #3273" in text:
        problems.append("README.md must not call #3250 or #3273 open (measured CLOSED 2026-12-22)")
    if "every invocation writes one" in text:
        problems.append("README.md must not claim every invocation writes an action_invocation row")
    return problems

def d1_problems(data, actions):
    problems = []
    row = (data.get("rows") or {}).get("D1")
    if not isinstance(row, dict):
        return ["row D1 is absent"]
    steps = [s for s in row.get("steps", []) if isinstance(s, dict)]
    names = [s.get("action") for s in steps]
    for needed in ("site.plan", "site.publish", "site.verify", "documents.create"):
        if needed not in names:
            problems.append(f"D1 steps do not name {needed}")
        if needed not in actions:
            problems.append(f"{needed} is absent from {ACTIONS_REL}")
    page = row.get("page")
    if not isinstance(page, dict):
        problems.append("D1 page definition is absent")
    else:
        if page.get("count") != 1:
            problems.append("D1 must define exactly one page")
        if page.get("owner") != "conveyor":
            problems.append("D1 page must be conveyor-owned")
        if page.get("tenant_role") != "A" or page.get("tenant_slug") != "nonagentic":
            problems.append("D1 page must target tenant A (nonagentic)")
        content_source = page.get("content_source")
        if not isinstance(content_source, str) or not (ROOT / content_source).is_file():
            problems.append(f"D1 content_source {content_source!r} does not exist")
    governed = row.get("governed_page_document")
    if not isinstance(governed, dict):
        problems.append("D1 governed_page_document is absent")
    else:
        step_id = governed.get("step_id")
        action = governed.get("action")
        matching = [
            step
            for step in steps
            if step.get("id") == step_id and step.get("action") == action
        ]
        if not matching:
            problems.append(
                f"D1 governed_page_document step {step_id!r} ({action!r}) is not a named D1 step"
            )
        if action != "documents.create":
            problems.append("D1 governed_page_document action must be documents.create")
        if governed.get("content_type") != "text/html":
            problems.append("D1 governed_page_document content_type must be text/html")
        if governed.get("output_field") != "DocumentOut.id":
            problems.append("D1 governed_page_document output_field must be DocumentOut.id")
        requirement = str(governed.get("requirement", "")).lower()
        for needed in ("active", "object_key", "content_hash"):
            if needed not in requirement:
                problems.append(f"D1 governed_page_document requirement lacks {needed!r}")
    docs_actions = cached_text(DOCUMENTS_ACTIONS_REL, problems)
    for needle in (
        "pub struct DocumentOut",
        "pub id: String",
        "object_key: Some(key.clone())",
        "content_hash: Some(content_hash)",
        'status: "active".to_owned()',
    ):
        if needle not in docs_actions:
            problems.append(f"{DOCUMENTS_ACTIONS_REL} lacks {needle!r} (documents.create stored document)")
    docs_mod = cached_text(DOCUMENTS_MOD_REL, problems)
    if '"text/html"' not in docs_mod:
        problems.append(f"{DOCUMENTS_MOD_REL} allowlist lacks text/html")
    problems.extend(live_pending_problems(row.get("live_run"), "D1"))
    return problems

def d3_problems(data, actions):
    problems = []
    row = (data.get("rows") or {}).get("D3")
    if not isinstance(row, dict):
        return ["row D3 is absent"]
    asset = row.get("asset") or {}
    action = asset.get("action")
    if not isinstance(action, str) or not action.startswith(("produce.", "decks.")):
        problems.append(f"D3 asset action {action!r} is not a produce.* or decks.* action")
    elif action not in actions:
        problems.append(f"D3 asset action {action!r} is absent from {ACTIONS_REL}")
    delegate = asset.get("delegate")
    if delegate is not None and delegate not in actions:
        problems.append(f"D3 delegate {delegate!r} is absent from {ACTIONS_REL}")
    steps = [s for s in row.get("steps", []) if isinstance(s, dict)]
    names = [s.get("action") for s in steps]
    if not any(isinstance(n, str) and n.startswith(("produce.", "decks.")) for n in names):
        problems.append("D3 steps do not name a produce.* or decks.* asset action")
    if action not in names:
        problems.append("D3 steps do not include the chosen asset action")

    gating_problems, _declared = produce_decks_gating_problems(problems, actions)
    problems.extend(gating_problems)

    policy = row.get("policy_check")
    if not isinstance(policy, dict):
        problems.append("D3 policy_check is absent")
    else:
        subject_action = policy.get("subject_action")
        if subject_action != action:
            problems.append("D3 policy_check subject_action must be the chosen asset action")
        if subject_action not in actions:
            problems.append(
                f"D3 policy_check subject_action {subject_action!r} is absent from {ACTIONS_REL}"
            )
        # Locally built D3 approval-policy gate (owner ruling 2026-12-22, WP-M6): produce.deck
        # and decks.render declare approval_targets and the handler enforces the gate itself.
        if policy.get("approval_policy_gate") != "enforced-locally":
            problems.append(
                "D3 policy_check must record approval_policy_gate enforced-locally: produce.deck "
                "and decks.render declare approval_targets and the handler requires an approved "
                "approval or an in-force earned waiver"
            )
        if policy.get("approval_target") != "target_produce_deck":
            problems.append("D3 policy_check approval_target must be target_produce_deck")
        if policy.get("approval_policies_get") != "required":
            problems.append(
                "D3 policy_check approval_policies_get must be required: an action declaring an "
                "approval_target returns the tenant policy or the strict human-only default"
            )
        if policy.get("status") != "built-locally-live-pending":
            problems.append("D3 policy_check status must be built-locally-live-pending")
        if not str(policy.get("reason", "")).strip():
            problems.append("D3 policy_check reason is absent")
        if not str(policy.get("gap", "")).strip():
            problems.append("D3 policy_check gap note is absent")
        controls = policy.get("enforced_controls")
        if not isinstance(controls, list) or not controls:
            problems.append("D3 policy_check enforced_controls are absent")
        else:
            control_actions = set()
            joined = []
            for control in controls:
                if not isinstance(control, dict):
                    problems.append("D3 enforced_controls contains a non-object entry")
                    continue
                joined.append(
                    (str(control.get("name", "")) + " " + str(control.get("detail", ""))).lower()
                )
                control_action = control.get("action")
                if control_action is not None:
                    if control_action not in actions:
                        problems.append(
                            f"D3 enforced control action {control_action!r} is absent from {ACTIONS_REL}"
                        )
                    control_actions.add(control_action)
            joined_text = " ".join(joined)
            if "halt" not in joined_text:
                problems.append("D3 enforced_controls do not name the tenant halt control")
            if "autonomy" not in joined_text and "ceiling" not in joined_text:
                problems.append("D3 enforced_controls do not name the autonomy ceiling control")
            for needed in ("authority.halt_set", "authority.autonomy"):
                if needed not in control_actions:
                    problems.append(f"D3 enforced_controls lack the grounded action {needed}")

    spec = cached_text(SPEC_REL, problems)
    if "pub approval_target: Option<ApprovalTarget>" not in spec:
        problems.append(f"{SPEC_REL} lacks ActionSpec.approval_target")
    if "declares no target and is therefore not gated at the invoke boundary" not in spec:
        problems.append(f"{SPEC_REL} lacks the no-target = not-gated rule")
    policies = cached_text(POLICIES_REL, problems)
    if "if spec.approval_target.is_none()" not in policies:
        problems.append(f"{POLICIES_REL} lacks the no-target check")
    if "ApprovalPolicyOut::not_applicable(&input.action)" not in policies:
        problems.append(f"{POLICIES_REL} lacks the not_applicable answer")
    if "is not a destructive action or a governed gate" not in policies:
        problems.append(f"{POLICIES_REL} lacks the approval_policies.set refusal for non-governed actions")
    for needle in ("target_gated", "spec.approval_target.is_some()", "policy_governed"):
        if needle not in policies:
            problems.append(
                f"{POLICIES_REL} lacks the target-gated policy needle {needle!r} (D3 gate)"
            )
    deck_src = cached_text(DECKS_SRC_REL, problems)
    for needle in (
        'approval_target = "target_decks_render"',
        'approval_target = "target_produce_deck"',
        "enforce_deck_approval_gate",
        "require_approval_tx",
        "approval_policy::waives",
    ):
        if needle not in deck_src:
            problems.append(f"{DECKS_SRC_REL} lacks the D3 approval-policy gate needle {needle!r}")
    invoke = cached_text(INVOKE_REL, problems)
    for needle in ("enforce_seat_authority", '"tenant_halted"', "enforce_autonomy_ceiling"):
        if needle not in invoke:
            problems.append(f"{INVOKE_REL} lacks the invoke-boundary control {needle!r}")

    problems.extend(live_pending_problems(row.get("live_run"), "D3"))
    return problems

def d5_problems(data, actions):
    problems = []
    rows = data.get("rows") or {}
    row = rows.get("D5")
    if not isinstance(row, dict):
        return ["row D5 is absent"]
    measurement = row.get("measurement")
    if not isinstance(measurement, dict):
        problems.append("D5 measurement is absent")
    else:
        action = measurement.get("action")
        if not isinstance(action, str) or not action.startswith("analyse."):
            problems.append(f"D5 measurement action {action!r} is not an analyse.* action")
        elif action not in actions:
            problems.append(f"D5 measurement action {action!r} is absent from {ACTIONS_REL}")
        steps = [s for s in row.get("steps", []) if isinstance(s, dict)]
        names = [s.get("action") for s in steps]
        if action not in names:
            problems.append("D5 steps do not include the measurement action")
        if not str(measurement.get("intent", "")).strip():
            problems.append("D5 measurement lacks campaign intent wiring")
        input_doc = measurement.get("input_document_id")
        if not isinstance(input_doc, dict):
            problems.append("D5 measurement lacks input_document_id wiring")
        else:
            from_step = input_doc.get("from_step")
            from_action = input_doc.get("from_action")
            if from_action != "documents.create":
                problems.append("D5 input_document_id must come from documents.create")
            if from_action not in actions:
                problems.append(
                    f"D5 input_document_id action {from_action!r} is absent from {ACTIONS_REL}"
                )
            if input_doc.get("field") != "DocumentOut.id":
                problems.append("D5 input_document_id field must be DocumentOut.id")
            requirement = str(input_doc.get("requirement", "")).lower()
            for needed in ("active", "object_key", "content_hash"):
                if needed not in requirement:
                    problems.append(f"D5 input_document_id requirement lacks {needed!r}")
            d1 = rows.get("D1") or {}
            d1_steps = [s for s in d1.get("steps", []) if isinstance(s, dict)]
            matching = [
                step
                for step in d1_steps
                if step.get("id") == from_step and step.get("action") == from_action
            ]
            if not matching:
                problems.append(
                    f"D5 input_document_id step {from_step!r} ({from_action!r}) is not a named D1 step"
                )
            governed = d1.get("governed_page_document") or {}
            if governed.get("step_id") != from_step or governed.get("action") != from_action:
                problems.append(
                    "D5 input_document_id must match D1 governed_page_document (step_id and action)"
                )

    analysis = cached_text(ANALYSE_ACTIONS_REL, problems)
    if "pub document_id: Uuid" not in analysis:
        problems.append(f"{ANALYSE_ACTIONS_REL} lacks the document_id input")
    if "fetch_bytes(&mut *tx, ctx.tenant, input.document_id, ACTION)" not in analysis:
        problems.append(f"{ANALYSE_ACTIONS_REL} does not read document_id through fetch_bytes")
    docs_actions = cached_text(DOCUMENTS_ACTIONS_REL, problems)
    for needle in (
        "pub struct DocumentOut",
        "pub id: String",
        "object_key: Some(key.clone())",
        "content_hash: Some(content_hash)",
        'status: "active".to_owned()',
        "Some(key), Some(hash)",
        'record.status == "active"',
    ):
        if needle not in docs_actions:
            problems.append(
                f"{DOCUMENTS_ACTIONS_REL} lacks {needle!r} (stored bytes analyser prerequisite)"
            )
    docs_mod = cached_text(DOCUMENTS_MOD_REL, problems)
    if '"text/html"' not in docs_mod:
        problems.append(f"{DOCUMENTS_MOD_REL} allowlist lacks text/html")

    tie = row.get("campaign_tie")
    if not isinstance(tie, dict):
        problems.append("D5 campaign_tie is absent")
    else:
        campaign_action = tie.get("campaign_action")
        if campaign_action not in actions:
            problems.append(
                f"D5 campaign_tie campaign_action {campaign_action!r} is absent from {ACTIONS_REL}"
            )
        closes = str(tie.get("closes", "")).lower()
        if "publish" not in closes or "proof" not in closes:
            problems.append("D5 campaign_tie must close publish -> proof")
        for key in ("campaign_ref", "from", "to"):
            if not str(tie.get(key, "")).strip():
                problems.append(f"D5 campaign_tie.{key} is absent")
        combined = " ".join(str(tie.get(k, "")) for k in ("campaign_ref", "from", "to")).lower()
        if "publish" not in combined or "proof" not in combined:
            problems.append("D5 campaign_tie from/to must name publish and proof")
        if "campaign" not in combined:
            problems.append("D5 campaign_tie must name the campaign it is tied to")
    supporting = row.get("supporting_actions", [])
    if not isinstance(supporting, list):
        problems.append("D5 supporting_actions must be a list")
    else:
        for action in supporting:
            if action not in actions:
                problems.append(f"D5 supporting action {action!r} is absent from {ACTIONS_REL}")
            elif not str(action).startswith("analyse."):
                problems.append(f"D5 supporting action {action!r} is not an analyse.* action")
    problems.extend(live_pending_problems(row.get("live_run"), "D5"))
    return problems

def d6_problems(data, actions):
    problems = []
    rows = data.get("rows") or {}
    row = rows.get("D6")
    if not isinstance(row, dict):
        return ["row D6 is absent"]
    audit_table = row.get("audit_table") or {}
    if audit_table.get("name") != "action_invocation":
        problems.append("D6 audit_table must name action_invocation")
    migration_rel = audit_table.get("migration")
    if migration_rel != MIGRATION_REL:
        problems.append(f"D6 audit_table migration must be {MIGRATION_REL}")
    migration = cached_text(MIGRATION_REL, problems)
    if "CREATE TABLE action_invocation" not in migration:
        problems.append(f"{MIGRATION_REL} lacks CREATE TABLE action_invocation")
    columns = audit_table.get("columns")
    if not isinstance(columns, list) or not columns:
        problems.append("D6 audit_table columns are absent")
    else:
        expected_columns = set(EXPECTED_AUDIT_COLUMNS)
        got_columns = {c for c in columns if isinstance(c, str)}
        missing = sorted(expected_columns - got_columns)
        extra = sorted(got_columns - expected_columns)
        if missing:
            problems.append(f"D6 audit_table columns are missing {missing}")
        if extra:
            problems.append(f"D6 audit_table columns carry invented columns {extra}")
        for column in columns:
            if not isinstance(column, str) or not re.search(rf"\b{re.escape(column)}\b", migration):
                problems.append(f"action_invocation column {column!r} is absent from {MIGRATION_REL}")
    write_rule = str(audit_table.get("write_rule", "")).lower()
    for needle in ("record_bookkeeping", "record_failure", "replay", "no new row"):
        if needle not in write_rule:
            problems.append(f"D6 audit_table write_rule lacks {needle!r}")
    if "fresh" not in write_rule:
        problems.append(
            "D6 audit_table write_rule must state that refused/error/timeout rows use a fresh transaction"
        )
    written_by = audit_table.get("written_by")
    if written_by != INVOKE_REL:
        problems.append(f"D6 audit_table written_by must be {INVOKE_REL}")
    invoke = cached_text(INVOKE_REL, problems)
    for needle in (
        "record_invocation",
        "async fn record_bookkeeping",
        "async fn record_failure",
    ):
        if needle not in invoke:
            problems.append(f"{INVOKE_REL} lacks {needle!r}")

    console = row.get("console_audit") or {}
    if "non-replay" not in str(console.get("projection", "")).lower():
        problems.append("D6 console_audit projection must state non-replay action invocations")
    if "audit_event" not in str(console.get("projection", "")).lower():
        problems.append("D6 console_audit projection must state that audit.list reads audit_event")
    if "co-written" not in str(console.get("projection", "")).lower():
        problems.append("D6 console_audit projection must state audit_event is co-written with action_invocation")
    if console.get("reads_table") != "audit_event":
        problems.append("D6 console_audit reads_table must be audit_event (audit.list reads audit_event)")
    store_actions = cached_text(STORE_ACTIONS_REL, problems)
    if "pub async fn audit_list" not in store_actions or "FROM audit_event" not in store_actions:
        problems.append(f"{STORE_ACTIONS_REL} audit_list no longer reads FROM audit_event")
    read_action = console.get("read_action")
    if read_action not in actions:
        problems.append(f"D6 console read action {read_action!r} is absent from {ACTIONS_REL}")
    if read_action != "audit.list":
        problems.append("D6 console read action must be audit.list")
    screen_rel = console.get("screen")
    if screen_rel != AUDIT_SCREEN_REL:
        problems.append(f"D6 console screen must be {AUDIT_SCREEN_REL}")
    screen = cached_text(AUDIT_SCREEN_REL, problems)
    if '"audit.list"' not in screen:
        problems.append(f"{AUDIT_SCREEN_REL} does not read audit.list")
    if "action invocation" not in screen.lower():
        problems.append(f"{AUDIT_SCREEN_REL} does not present one row per action invocation")
    status = cached_text(STATUS_REL, problems)
    if console.get("route") != "/audit" or '"/audit"' not in status:
        problems.append("D6 console audit route /audit is absent from the console status rooms")

    steps = row.get("steps")
    if not isinstance(steps, list) or not steps:
        problems.append("D6 has no steps")
        steps = []
    by_step = {}
    for step in steps:
        if not isinstance(step, dict):
            problems.append("D6 has a non-object step")
            continue
        sid = step.get("step")
        action = step.get("action")
        if not isinstance(sid, str) or not sid:
            problems.append("D6 step lacks a step id")
            continue
        if sid in by_step:
            problems.append(f"D6 has a duplicate step {sid}")
        if action not in actions:
            problems.append(f"D6 step {sid} names unknown action {action!r}")
        air = step.get("action_invocation_row")
        if not isinstance(air, dict):
            problems.append(f"D6 step {sid} lacks an action_invocation_row")
        else:
            if air.get("table") != "action_invocation":
                problems.append(f"D6 step {sid} row table must be action_invocation")
            if air.get("action") != action:
                problems.append(f"D6 step {sid} row action must match {action!r}")
            if air.get("visible_in") != "audit.list":
                problems.append(f"D6 step {sid} row must be visible in audit.list")
        if step.get("console_audit") != "audit.list":
            problems.append(f"D6 step {sid} must name the console audit read audit.list")
        by_step[sid] = step

    for row_key in ("D1", "D3", "D5"):
        for step in (rows.get(row_key) or {}).get("steps", []):
            if not isinstance(step, dict):
                continue
            sid = step.get("id")
            action = step.get("action")
            covered = by_step.get(sid)
            if covered is None:
                problems.append(f"D6 does not name {row_key} step {sid} ({action})")
            elif covered.get("action") != action:
                problems.append(f"D6 step {sid} action {covered.get('action')!r} is not {action!r}")

    shipped = {
        step.get("action")
        for step in steps
        if isinstance(step, dict) and step.get("row") == "D4" and step.get("status") == "shipped"
    }
    for needed in ("lead.capture", "lead.qualify", "lead.handover"):
        if needed not in shipped:
            problems.append(f"D6 does not list the shipped D4 #2916 step {needed}")

    live = row.get("live_read_back")
    problems.extend(live_pending_problems(live, "D6 live_read_back"))
    if isinstance(live, dict) and live.get("claimed_rows") != 0:
        problems.append("D6 live_read_back must claim zero action_invocation rows")
    return problems


def check_negative_fixtures(data, actions, validator, fixtures):
    problems = []
    refused = 0
    for name, mutate in fixtures:
        bad = copy.deepcopy(data)
        mutate(bad)
        if validator(bad):
            refused += 1
        else:
            problems.append(f"negative fixture not refused: {name}")
    return problems, refused


errors = []
data = load_data(errors)
actions = load_actions(errors)
if errors or data is None:
    fail_and_exit(errors or ["definitions could not be loaded"])

if TAG == "WVD.1":
    readme = read_text(README_REL, errors)
    base = lambda d: (
        common_problems(d, actions)
        + step_action_problems(d, actions)
        + action_io_problems(d, actions)
        + d1_problems(d, actions)
    )
    errs = errors + base(data) + readme_problems(readme)
    fixtures = [
        ("site.verify step removed", lambda d: drop_item_by_key(d["rows"]["D1"]["steps"], "id", "D1.3")),
        ("documents.create step removed", lambda d: drop_item_by_key(d["rows"]["D1"]["steps"], "id", "D1.4")),
        ("D1 action renamed", lambda d: row_step_by_id(d["rows"]["D1"]["steps"], "D1.1").__setitem__("action", "site.unknown")),
        ("D1 governed page document wrong content type", lambda d: d["rows"]["D1"]["governed_page_document"].__setitem__("content_type", "text/plain")),
        ("D1 governed page document step unlisted", lambda d: d["rows"]["D1"]["governed_page_document"].__setitem__("step_id", "D1.9")),
        ("D1 page count changed", lambda d: d["rows"]["D1"]["page"].__setitem__("count", 2)),
        ("D1 page owner changed", lambda d: d["rows"]["D1"]["page"].__setitem__("owner", "other")),
        ("D1 live status done", lambda d: d["rows"]["D1"]["live_run"].__setitem__("status", "done")),
        ("D1 live claimed", lambda d: d["rows"]["D1"]["live_run"].__setitem__("claimed", True)),
        ("D1 blocker #3164 dropped", lambda d: d["rows"]["D1"]["live_run"].__setitem__("blocked_by", [])),
        ("D1 subject issue dropped", lambda d: d["rows"]["D1"]["live_run"].__setitem__("subject_issue", None)),
        ("D1 owner approval dropped", lambda d: d["rows"]["D1"]["live_run"].__setitem__("owner_approval", "granted")),
        ("D2 blog files marked touched", lambda d: excluded_row(d, "D2").__setitem__("blog_files_touched", True)),
        ("D2 wrong blockers [1111]", lambda d: excluded_row(d, "D2").__setitem__("blocked_by", [1111])),
        ("D2 partial blockers [3250]", lambda d: excluded_row(d, "D2").__setitem__("blocked_by", [3250])),
        ("D2 lift with missing local definition", lambda d: excluded_row(d, "D2").__setitem__("local_definition", "docs/plans/merqi/wave-d/absent.md")),
    ]
    fixture_errors, refused = check_negative_fixtures(data, actions, base, fixtures)
    errs += fixture_errors
    if errs:
        fail_and_exit(errs)
    print(
        f"ok: WVD.1 D1 names site.plan/site.publish/site.verify and documents.create (D1.4) "
        f"for one conveyor-owned page (tenant A subject) and records live-pending "
        f"#3164/#3337/owner approval; {refused} negative fixtures refused"
    )

elif TAG == "WVD.2":
    base = lambda d: (
        common_problems(d, actions)
        + step_action_problems(d, actions)
        + action_io_problems(d, actions)
        + d3_problems(d, actions)
    )
    errs = errors + base(data)
    fixtures = [
        ("asset action removed", lambda d: d["rows"]["D3"]["asset"].__setitem__("action", None)),
        ("asset action unknown", lambda d: d["rows"]["D3"]["asset"].__setitem__("action", "produce.unknown")),
        ("asset action not produce/decks", lambda d: d["rows"]["D3"]["asset"].__setitem__("action", "site.plan")),
        ("asset delegate unknown", lambda d: d["rows"]["D3"]["asset"].__setitem__("delegate", "decks.unknown")),
        ("policy check removed", lambda d: d["rows"]["D3"].pop("policy_check", None)),
        ("policy gate claimed absent", lambda d: d["rows"]["D3"]["policy_check"].__setitem__("approval_policy_gate", "absent")),
        ("policy gate claimed live enforced", lambda d: d["rows"]["D3"]["policy_check"].__setitem__("approval_policy_gate", "enforced")),
        ("approval_target claimed null", lambda d: d["rows"]["D3"]["policy_check"].__setitem__("approval_target", None)),
        ("approval_target wrong target", lambda d: d["rows"]["D3"]["policy_check"].__setitem__("approval_target", "target_deck")),
        ("approval_policies_get claimed not_applicable", lambda d: d["rows"]["D3"]["policy_check"].__setitem__("approval_policies_get", "not_applicable")),
        ("policy check status claimed gap-live-pending", lambda d: d["rows"]["D3"]["policy_check"].__setitem__("status", "gap-live-pending")),
        ("policy check reason dropped", lambda d: d["rows"]["D3"]["policy_check"].__setitem__("reason", "")),
        ("policy check subject mismatch", lambda d: d["rows"]["D3"]["policy_check"].__setitem__("subject_action", "produce.still")),
        ("enforced controls halt dropped", lambda d: d["rows"]["D3"]["policy_check"].__setitem__("enforced_controls", [c for c in d["rows"]["D3"]["policy_check"]["enforced_controls"] if c.get("name") != "tenant_halt"])),
        ("D3 produce.qc before deck producer", lambda d: d["rows"]["D3"]["steps"].insert(0, {"id": "D3.0", "action": "produce.qc", "role": "invalid qc before deck", "effect": "read", "idempotent": True, "source": "crates/actions/src/produce/qc.rs"})),
        ("D3 quality_check removed", lambda d: d["rows"]["D3"].pop("quality_check", None)),
        ("D3 quality_check action wrong", lambda d: d["rows"]["D3"]["quality_check"].__setitem__("action", "produce.still")),
        ("D3 quality_check step unlisted", lambda d: d["rows"]["D3"]["quality_check"].__setitem__("step_id", "D3.9")),
        ("D3 quality_check field wrong", lambda d: d["rows"]["D3"]["quality_check"].__setitem__("field", "jobs")),
        ("D3 quality_check input dropped", lambda d: d["rows"]["D3"]["quality_check"].__setitem__("input", {})),
        ("D3 quality_check status claimed live", lambda d: d["rows"]["D3"]["quality_check"].__setitem__("status", "live")),
        ("D3 quality_check reason dropped", lambda d: d["rows"]["D3"]["quality_check"].__setitem__("reason", "")),
        ("D3 produce.qc step removed", lambda d: d["rows"]["D3"]["steps"].__setitem__(slice(None), [s for s in d["rows"]["D3"]["steps"] if s.get("action") != "produce.qc"])),
        ("D3 omitted qc claim restored", lambda d: d["rows"]["D3"].__setitem__("omitted_checks", [{"action": "produce.qc", "reason": "produce.qc is omitted as incompatible"}])),
        ("D3 asset output falsely claims a job id", lambda d: d["rows"]["D3"]["asset"]["output"].__setitem__("produces_job_id", True)),
        ("D3 live status done", lambda d: d["rows"]["D3"]["live_run"].__setitem__("status", "done")),
        ("D3 live claimed", lambda d: d["rows"]["D3"]["live_run"].__setitem__("claimed", True)),
    ]
    fixture_errors, refused = check_negative_fixtures(data, actions, base, fixtures)
    errs += fixture_errors
    if errs:
        fail_and_exit(errs)
    print(
        f"ok: WVD.2 D3 names produce.deck (over decks.render), the locally built approval-policy "
        f"gate and deck-output QC (D3.2 produce.qc over DeckRenderOut.document_id through "
        f"deck_documents/deck_requirements, built-locally-live-pending), and live-pending "
        f"#3164/#3337/owner approval; {refused} negative fixtures refused"
    )

elif TAG == "WVD.3":
    base = lambda d: (
        common_problems(d, actions)
        + step_action_problems(d, actions)
        + action_io_problems(d, actions)
        + d5_problems(d, actions)
    )
    errs = errors + base(data)
    fixtures = [
        ("measurement removed", lambda d: d["rows"]["D5"].pop("measurement", None)),
        ("measurement action non-analyse", lambda d: d["rows"]["D5"]["measurement"].__setitem__("action", "site.plan")),
        ("measurement action unknown", lambda d: d["rows"]["D5"]["measurement"].__setitem__("action", "analyse.unknown")),
        ("input_document_id dropped", lambda d: d["rows"]["D5"]["measurement"].pop("input_document_id", None)),
        ("input_document_id from_action changed", lambda d: d["rows"]["D5"]["measurement"]["input_document_id"].__setitem__("from_action", "site.publish")),
        ("input_document_id from_step unlisted", lambda d: d["rows"]["D5"]["measurement"]["input_document_id"].__setitem__("from_step", "D9.9")),
        ("input_document_id field changed", lambda d: d["rows"]["D5"]["measurement"]["input_document_id"].__setitem__("field", "DocumentOut.title")),
        ("input_document_id requirement dropped", lambda d: d["rows"]["D5"]["measurement"]["input_document_id"].__setitem__("requirement", "")),
        ("measurement intent dropped", lambda d: d["rows"]["D5"]["measurement"].__setitem__("intent", "")),
        ("campaign tie removed", lambda d: d["rows"]["D5"].pop("campaign_tie", None)),
        ("campaign action unknown", lambda d: d["rows"]["D5"]["campaign_tie"].__setitem__("campaign_action", "campaign.unknown")),
        ("publish->proof closure dropped", lambda d: d["rows"]["D5"]["campaign_tie"].__setitem__("closes", "done")),
        ("campaign ref dropped", lambda d: d["rows"]["D5"]["campaign_tie"].__setitem__("campaign_ref", "")),
        ("supporting action unknown", lambda d: d["rows"]["D5"].__setitem__("supporting_actions", ["analyse.unknown"])),
        ("D5 live status done", lambda d: d["rows"]["D5"]["live_run"].__setitem__("status", "done")),
        ("D5 live claimed", lambda d: d["rows"]["D5"]["live_run"].__setitem__("claimed", True)),
    ]
    fixture_errors, refused = check_negative_fixtures(data, actions, base, fixtures)
    errs += fixture_errors
    if errs:
        fail_and_exit(errs)
    print(
        f"ok: WVD.3 D5 names analyse.site tied to the campaign closing publish -> proof over "
        f"the D1.4 documents.create DocumentOut.id (active stored bytes), live-pending "
        f"#3164/#3337/owner approval; {refused} negative fixtures refused"
    )

elif TAG == "WVD.4":
    base = lambda d: (
        common_problems(d, actions)
        + step_action_problems(d, actions)
        + action_io_problems(d, actions)
        + d6_problems(d, actions)
    )
    errs = errors + base(data)
    fixtures = [
        ("D1.2 audit step removed", lambda d: drop_item_by_key(d["rows"]["D6"]["steps"], "step", "D1.2")),
        ("D1.4 documents.create audit step removed", lambda d: drop_item_by_key(d["rows"]["D6"]["steps"], "step", "D1.4")),
        ("D3.1 row removed", lambda d: drop_item_by_key(d["rows"]["D6"]["steps"], "step", "D3.1")),
        ("D3.2 row removed", lambda d: drop_item_by_key(d["rows"]["D6"]["steps"], "step", "D3.2")),
        ("D5.1 row action mismatched", lambda d: step_by_id(d["rows"]["D6"]["steps"], "D5.1")["action_invocation_row"].__setitem__("action", "analyse.unknown")),
        ("D5.1 visible_in changed", lambda d: step_by_id(d["rows"]["D6"]["steps"], "D5.1")["action_invocation_row"].__setitem__("visible_in", "events.list")),
        ("console read action unknown", lambda d: d["rows"]["D6"]["console_audit"].__setitem__("read_action", "audit.unknown")),
        ("console read action changed", lambda d: d["rows"]["D6"]["console_audit"].__setitem__("read_action", "events.list")),
        ("console projection replay wording dropped", lambda d: d["rows"]["D6"]["console_audit"].__setitem__("projection", "one row per action invocation")),
        ("audit table wrong", lambda d: d["rows"]["D6"]["audit_table"].__setitem__("name", "audit_event")),
        ("audit column dropped", lambda d: d["rows"]["D6"]["audit_table"]["columns"].pop()),
        ("audit column invented", lambda d: d["rows"]["D6"]["audit_table"]["columns"].append("made_up_column")),
        ("write_rule replay rule removed", lambda d: d["rows"]["D6"]["audit_table"].__setitem__("write_rule", "each invocation writes one row")),
        ("write_rule failure transaction dropped", lambda d: d["rows"]["D6"]["audit_table"].__setitem__("write_rule", "a successful non-replay call writes one action_invocation row in the action's own transaction (record_bookkeeping); an idempotency replay writes no new row")),
        ("audit_list reads action_invocation claimed", lambda d: d["rows"]["D6"]["console_audit"].__setitem__("reads_table", "action_invocation")),
        ("shipped D4 handover step removed", lambda d: drop_item_by_key(d["rows"]["D6"]["steps"], "step", "D4.3")),
        ("D6 live read-back status done", lambda d: d["rows"]["D6"]["live_read_back"].__setitem__("status", "done")),
        ("D6 live rows claimed", lambda d: d["rows"]["D6"]["live_read_back"].__setitem__("claimed_rows", 1)),
        ("D6 live claimed flag true", lambda d: d["rows"]["D6"]["live_read_back"].__setitem__("claimed", True)),
        ("unknown step action", lambda d: step_by_id(d["rows"]["D6"]["steps"], "D1.1").__setitem__("action", "site.unknown")),
    ]
    fixture_errors, refused = check_negative_fixtures(data, actions, base, fixtures)
    errs += fixture_errors
    if errs:
        fail_and_exit(errs)
    print(
        f"ok: WVD.4 D6 names every D1/D3/D5 step (including D1.4 documents.create) and the "
        f"shipped D4 #2916 steps with a transaction/replay-accurate action_invocation row "
        f"visible through audit.list (which reads co-written audit_event) in the console audit "
        f"(/audit); live read-back live-pending with zero claimed rows; {refused} negative "
        f"fixtures refused"
    )
else:
    print(f"FAIL: {TAG} unknown scenario")
    raise SystemExit(2)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  WVD.1 | WVD.2 | WVD.3 | WVD.4) run_check "$scenario" ;;
  "")
    run_check WVD.1
    run_check WVD.2
    run_check WVD.3
    run_check WVD.4
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.1|WVD.2|WVD.3|WVD.4" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_wave_d_campaigns: FAIL" >&2
  exit 1
fi
