#!/usr/bin/env python3
"""check-data-architecture.py — conveyor's data model is catalogued and cannot drift.

WHY THIS FILE EXISTS
--------------------
`docs/design/architecture/data-entities.json` is the canonical catalogue of every table and
column the conveyor record DB persists. It is derived from `migrations/*.sql`, not hand-typed: a
replay of the migrations in filename order applies CREATE TABLE, ALTER TABLE ... RENAME TO,
DROP TABLE, ALTER TABLE ADD/DROP/RENAME COLUMN, ALTER COLUMN, the constraints, the RLS statements
and the foreign keys. The catalogue authors only what the SQL cannot say — the bounded context,
the declared lifecycle class, the business definition and glossary term, the owner, classification
and retention class, the core flag — and the generated Markdown catalogue and the canonical ERD
are written from it by `--write`. The top-level `glossary` and `external_stores` inventories are
authored too (conveyor#2781).

    --check      fail, naming the defect, when the catalogue and the migrations disagree, an
                 authored metadata field is missing, a glossary term is duplicated, an external
                 store is uncatalogued or missing a field, a lifecycle class contradicts the
                 columns, or the generated output is stale. Never renders (mmdc is a local step).
    --write      derive the live table/column set, merge it into the catalogue (authored fields
                 are preserved), then regenerate the Markdown section and the ERD.
    --self-test  fixtures for the replay and every refusal; no repository files are read.
    --wiring     prove the required `policy` block and the `checks` dependency.
    --dump       print the derived table set (diagnostics).
    --root PATH  run against another checkout/fixture root (the tests use it).

The drift gate runs in `scripts/ci/design-pack.sh` (the one local/CI command list) and in the
required `policy` job of `.github/workflows/ci-public.yml`.

Exit codes: 0 clean, 1 a named gap, 2 usage.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CATALOGUE = ROOT / "docs/design/architecture/data-entities.json"
DOCUMENT = ROOT / "docs/design/architecture/data-architecture.md"
DIAGRAMS = ROOT / "docs/design/architecture/diagrams"
ERD = DIAGRAMS / "er-canonical.mmd"
ARCH_PAGE = ROOT / "docs/design/architecture.js"
WORKFLOW = ROOT / ".github/workflows/ci-public.yml"

SCHEMA = "data-entities/v2"
LIFECYCLE_CLASSES = ("append-only", "mutable", "soft-delete", "configuration")
CLASSIFICATIONS = ("public", "internal", "confidential", "restricted")
RETENTION_CLASSES = (
    "permanent",
    "tenant-lifetime",
    "operational",
    "snapshot-window",
    "external-policy",
)
# The persistent stores outside the record DB that the inventory must name (conveyor#2781 P3,
# review DA-R05): the four apps/* service stores, strata, MinIO and the served record.
REQUIRED_EXTERNAL_STORES = (
    "apps/research",
    "apps/licenses",
    "apps/inference-router",
    "apps/scientific",
    "strata",
    "minio",
    "served-record",
)
EXTERNAL_STORE_FIELDS = ("owner", "boundary", "retention_class", "access_path")
BEGIN = "<!-- BEGIN GENERATED: physical-catalogue (scripts/check-data-architecture.py --write) -->"
END = "<!-- END GENERATED: physical-catalogue -->"
ERD_BEGIN = "%% BEGIN GENERATED: er-canonical (scripts/check-data-architecture.py --write)"
ERD_END = "%% END GENERATED: er-canonical"
JS_BEGIN = "    // BEGIN GENERATED: er-canonical (scripts/check-data-architecture.py --write)"
JS_END = "    // END GENERATED: er-canonical"

# The bounded contexts are the store's own domains. A table belongs to exactly one.
CONTEXTS = {
    "spine": "Tenancy, identity, the control plane, messaging and the approval ladder",
    "architecture": "ADM artefacts, models, governance, requirements and their revisions",
    "delivery": "Programme, tranche, project and unit delivery records",
    "organisation": "Jobs, departments, positions, authority and decision forums",
    "work": "Boards, cards, runs, processes and conversations",
    "knowledge": "Documents, authoring, procedures (SOPs) and knowledge retrieval",
    "inference": "Model providers, prompts, tools, runners and agent capabilities",
    "benefits": "Benefit profiles, links, measurements and transitions",
    "kata": "Continuous-improvement cycles and their measurements",
    "operations": "Andon, coaching, feedback and operational metrics",
    "benchmark": "Benchmark suites, cases and runs",
    "eval": "Evaluation cases, runs, grades and traces",
    "licensing": "App licences and commercial pricing",
}

# Ordered; the first match wins. Every current table must match one rule or the writer refuses.
CONTEXT_RULES: list[tuple[str, str]] = [
    (r"^architecture_|^artifact_type$|^adm_profile$|^model$|^model_|^principle_conflict$|"
     r"^quality_evaluation$|^governance_body$|^governed_asset$|^revision$|^trace_link$|^view_|"
     r"^compliance_",
     "architecture"),
    # T6 (conveyor#3177): the GitHub channel's issue, branch, pull request, check-run, merge and
    # history fact rows describe one registered delivery repository — the same bounded context
    # as `repository` and `development_`.
    (r"^github_", "delivery"),
    (r"^benefit_", "benefits"),
    (r"^kata", "kata"),
    (r"^benchmark_", "benchmark"),
    (r"^eval", "eval"),
    (r"^app_licence$|^commercial_price$", "licensing"),
    (r"^tool|^toolkit$|^prompt|^laya_inference_config$|^inference_call$|^runner_|"
     r"^tenant_inference_endpoint$|^capability|^work_package_memory$", "inference"),
    (r"^card|^board|^list$|^label$|^comment$|^custom_field|^run$|^run_step$|^run_annotation$|"
     r"^run_nudge$|^process|^workflow$|^task|^conversation|^interaction_dispatch$", "work"),
    (r"^portfolio$|^programme|^project$|^project_|^dev_gate_set$|^development_|^wbs_node$|^wbs_dependency$|"
     r"^work_package_spec$|"
     r"^stakeholder_profile$|^lesson$|^proof$|^proof_policy$|^repository$|^record_|"
     r"^value_stream$|^team$|^tranche_team$|^epic$|^feature$|"
     r"^pi_objective$|^pi_risk$|^pi_confidence_vote$|^strategic_theme$|^value_stream_budget$|"
     r"^nonfunctional_requirement$",
     "delivery"),
    (r"^job$|^job_|^department$|^industry$|^organisation_|^position$|^position_|^meeting|"
     r"^raci_|^collaboration_|^message_thread$", "organisation"),
    (r"^andon_|^coach_|^feedback$|^metric_", "operations"),
    # The storyboard board, its scenes/panels and voice-over lines are authored content, the
    # same bounded context the document family belongs to (conveyor#1804).
    (r"^storyboard", "knowledge"),
    # The tenant's attested music library and the run's attached bed are authored content too:
    # a track is a stored audio document plus its recorded rights claim (conveyor#1820).
    (r"^music_", "knowledge"),
    # The blog programme's dossier, evidence and review ledger is authored content, the same
    # bounded context as the document family it exports to (conveyor#1979, R09).
    (r"^blog_", "knowledge"),
    # The narration phrase set, its placement evidence, the acting direction/cast pins and the
    # pronunciation proposal queue are authored content for a produced script, the same bounded
    # context as the document, storyboard and music families (conveyor#2416).
    (r"^narration_", "knowledge"),
    # R1/R2 of the research capability (conveyor#3423): the research profile, protocol, corpus
    # and bibliographic source records are the research kernel's knowledge records, the same
    # bounded context as the document family and the blog evidence ledger.
    (r"^research_", "knowledge"),
    # #2377 U3/U2: the book campaign's campaign records (editions, tokens, requests, coaching),
    # the lead-capture ledger and the site publish ledger are work records; the M365 sender,
    # suppression list and send ledger are delivery facts alongside `message`/`delivery`.
    (r"^book_", "work"),
    (r"^lead_(capture|qualification|handover)$", "work"),
    (r"^site_publish$", "knowledge"),
    (r"^email_", "spine"),
    # The M8 strategy + brand capability's sets, claims, brand facts and brand identity are
    # authored content, the same bounded context as the governed documents they write
    # (conveyor#2779 P3).
    (r"^strategy_", "knowledge"),
    # Wave E (owner-lifted ruling 26, 2026-12-22 local build-out): the sales pipeline
    # (pipeline/company/contact/opportunity/deal/step), conversational SDR and GTM engine rows
    # are work records beside campaign/lead/sales_transition; no prefix rule named them.
    (r"^sales_pipeline$|^sales_step$|^opportunity$|^deal$|^company$|^contact$|^contact_company_link$|"
     r"^sdr_|^gtm_", "work"),
    (r"^document$|^authoring_|^knowledge_retrieval$|^procedure$|^source$|^source_", "knowledge"),
    (r"^tenant$|^tenant_|^app_user$|^platform_admin$|^invite$|^membership$|^secret$|"
     r"^host_registry$|^audit_event$|^event$|^message$|^delivery$|^idempotency_key$|"
     r"^webhook_subscription$|^action_|^async_invocation$|^approval|^decision|^gate_refusal$|"
     r"^gate_kind$|^channel_|^catalogue_entry$|^schedule$", "spine"),
]

# A name whose owning context the prefix rules cannot see (the rule list stays declarative).
CONTEXT_OVERRIDES = {
    # C-U0: the legacy `business_capability` rollback table (0145/0187) keeps its prior
    # delivery context until DU4 (#3165) drops it after one release with no reader. The merged
    # `capability` aggregate is classified by the inference `^capability` rule above and keeps
    # its inference context/owner (decision 03 §8 D-2; data-entities.json).
    "business_capability": "delivery",
    # #3355: the governance ERP register (parties, contracts, commitments, invoices, payments,
    # deliveries) holds programme/project procurement records — the delivery bounded context.
    "erp_party": "delivery",
    "erp_contract": "delivery",
    "erp_commitment": "delivery",
    "erp_invoice": "delivery",
    "erp_payment": "delivery",
    "erp_delivery": "delivery",
    # #3354: read-only recommendations over programmes, projects and catalogue assets — a
    # delivery-portfolio record, not a `portfolio_*` child the prefix rules see.
    "portfolio_recommendation": "delivery",
    # #2359 P4: the per-step gate verdict is a run's work record; the work prefix rule names
    # `run`, `run_step` and `run_annotation` exactly, so this sibling needs the override.
    "run_step_gate": "work",
    "interaction_dispatch": "spine",  # the channel send record, not a work item
    # A plan schedules benefit profiles: the edge belongs to the benefits context, not to the
    # architecture context its `governed_asset_` prefix would match.
    "governed_asset_benefit_binding": "benefits",
    # #1444: the estate dependency registry is a platform fact like host_registry, not work data.
    "dependency_registry": "spine",
    # #1821: the needs-review queue a run enters belongs to the work context; it is not a `run_`
    # child table, so no prefix rule sees it.
    "review_item": "work",
    # #1992 (W2V gap U6): a capture is stored media content — a screenshot or recording document —
    # the same bounded context as the document, storyboard and music families; the review over it
    # is a review run/result, the same context as the needs-review queue. Neither name is a
    # `document_`/`run_` child, so no prefix rule sees them.
    "app_capture": "knowledge",
    "app_review": "work",
    # #2443: the tenant's metered consumption is a commercial record — it feeds the billing
    # rollup and the licence cap — not a `tool_`/`conversation_` child; no prefix rule sees it.
    "usage_event": "licensing",
    # #2607: the worker's liveness heartbeat is a platform/process fact (like host_registry),
    # not a work item; no prefix rule names it.
    "worker_heartbeat": "spine",
    # #3138 (T17): the design's two aggregate owners released by `authoring.publish` are
    # authored content like the authoring tables beside them (`tool_request` starts with `tool`
    # so the inference prefix rule would otherwise claim it).
    "asset_template": "knowledge",
    "tool_request": "knowledge",
    # #2987 (from #2441 P3): signup intake/approval rows are platform-scoped like `invite`
    # and `approval`, outside tenant RLS; no prefix rule names the table.
    "signup_approvals": "spine",
    # conveyor#2671: the run's compiled context manifest and its per-call entries are run-scoped
    # work records; the work prefix rule names only the older run_ tables exactly.
    "run_context_manifest": "work",
    "run_context_call": "work",
    # conveyor#2671: the recall exclusion is a sibling of work_package_memory (the inference
    # context rule names that table explicitly).
    "memory_record_exclusion": "inference",
    # conveyor#2784: the master-data register, matrix and crosswalk are control-plane metadata.
    "master_entity": "spine",
    "source_of_truth_matrix": "spine",
    "identity_crosswalk": "spine",
    # conveyor#2782 (C2 H1-D2): data quality rules, their versioned thresholds and data
    # incidents are operational governance records beside metric_threshold; no prefix rule
    # names the `data_*` family yet.
    "data_quality_rule": "operations",
    "data_quality_threshold": "operations",
    "data_incident": "operations",
    # conveyor#2782 (C2 H1-D1): the data governance rows and their closed vocabularies live in
    # the architecture context beside the catalogue, governance bodies and ADM artefacts.
    "data_asset_ownership": "architecture",
    "data_classification": "architecture",
    "data_classification_class": "architecture",
    "data_retention_class": "architecture",
    "data_retention_policy": "architecture",
    # conveyor#3209 P2: the provider-slot sync outbox and last-pushed state are inference-plane
    # records keyed by tenant; no prefix rule names the `slot_sync_` family.
    # C1-D1 #3342 (0250): the process-performance baseline sits beside metric_threshold in the
    # operations context; no prefix rule names `improvement_baseline`.
    "improvement_baseline": "operations",
    "slot_sync_outbox": "inference",
    "slot_sync_state": "inference",
    # conveyor#3772: the append-only attempt/replay history of a slot_sync_outbox row shares
    # the outbox's inference context; no prefix rule names the `slot_sync_` family.
    "slot_sync_outbox_history": "inference",
    # conveyor#3766: the surface action replay nonce store belongs to the work context (the
    # conversation surface action family).
    "surface_action_nonce": "work",
    # Session 21 (2026-12-22 local build-out): campaign-scoped diagnostics, demand-generation
    # sequences, typed CRM lead links and the sales proposals/pricing/contracts tables are work
    # records of the sales/marketing family; the locale catalogue is authored website content
    # and the persisted knowledge leaf ids are the knowledge retrieval ledger's children.
    "campaign_diagnostic": "work",
    "lead_link": "work",
    "pricing_basis": "work",
    "sales_proposal": "work",
    "sales_proposal_claim": "work",
    "sales_proposal_line": "work",
    "sales_contract": "work",
    "demand_sequence": "work",
    "demand_sequence_step": "work",
    "demand_sequence_enrollment": "work",
    "demand_sequence_step_execution": "work",
    "i18n_locale": "knowledge",
    "i18n_catalogue": "knowledge",
    "i18n_catalogue_entry": "knowledge",
    "knowledge_retrieval_leaf": "knowledge",
    # Session 23 (2026-12-22 local build-out): campaign-programme budget and crossing approval,
    # campaign management lifecycle/targets/members and ICP profiles/personas/segments are work
    # records of the sales/marketing family (strategy_artefact* already matches `^strategy_`).
    "campaign_budget": "work",
    "campaign_budget_approval": "work",
    "campaign_transition": "work",
    "campaign_target": "work",
    "campaign_member": "work",
    "icp_profile": "work",
    "icp_persona": "work",
    "icp_segment": "work",
    "icp_claim_link": "work",
    # Session 23 second batch (2026-12-22 local build-out): pricing quotes/templates/acceptance,
    # campaign performance reports and discovery records are work records of the sales/marketing
    # family (coverage.* adds no table).
    "sales_quote": "work",
    "sales_quote_line": "work",
    "sales_document_template": "work",
    "sales_proposal_acceptance": "work",
    "sales_contract_acceptance": "work",
    "campaign_performance_report": "work",
    "discovery_record": "work",
    # Session 28 (GTM G3): direct produce.qc invocation results are a work record of the
    # sales/marketing family, read beside the campaign project's QC steps.
    "produce_qc_result": "work",
}

# A table whose SQL carries no RLS statement at all. The reason is authored, and `--check`
# refuses an un-explained table as well as an allowlisted table that does carry RLS.
TENANCY_REASONS = {
    "app_user": "global identity row; the tenant scope is carried by membership",
    "tenant": "the tenant root itself: its id is the scoping key, not a scoped row",
    "platform_admin": "platform operator grant; deliberately not tenant-scoped",
    "host_registry": "estate host registry; operator documentation, never tenant data",
    "dependency_registry": "estate dependency registry; a platform fact, never tenant data",
    "commercial_price": "global commercial price list; shared by every tenant",
    "gate_kind": "global approval-gate vocabulary; shared by every tenant, like commercial_price",
    "worker_heartbeat": "global worker liveness heartbeat; a process fact, never tenant data",
    "master_entity": "global master entity register; platform master-data metadata, never tenant data",
    "source_of_truth_matrix": "global source-of-truth matrix; platform ownership metadata, never tenant data",
    "data_classification_class": "global closed classification vocabulary; shared by every tenant, like gate_kind",
    "data_retention_class": "global closed retention-class vocabulary; shared by every tenant, like gate_kind",
}


# ── SQL reading ────────────────────────────────────────────────────────────────────────────────


_DOLLAR_RE = re.compile(r"\$([A-Za-z_][A-Za-z0-9_]*)?\$")


def _strip_comments(text: str) -> str:
    """Remove `--` and `/* … */` comments outside string and dollar-quoted literals."""
    out: list[str] = []
    index = 0
    quote = ""
    while index < len(text):
        char = text[index]
        if quote:
            out.append(char)
            if char == quote:
                if index + 1 < len(text) and text[index + 1] == quote:
                    out.append(text[index + 1])
                    index += 2
                    continue
                quote = ""
            index += 1
            continue
        if char == "$":
            dollar = _DOLLAR_RE.match(text, index)
            if dollar:
                tag = dollar.group(0)
                end = text.find(tag, dollar.end())
                if end < 0:
                    out.append(text[index:])
                    break
                out.append(text[index : end + len(tag)])
                index = end + len(tag)
                continue
        if char in ("'", '"'):
            quote = char
            out.append(char)
            index += 1
            continue
        if char == "-" and text.startswith("--", index):
            newline = text.find("\n", index)
            index = len(text) if newline < 0 else newline
            continue
        if char == "/" and text.startswith("/*", index):
            # PostgreSQL block comments nest; a non-nesting scan would leave the tail of an
            # inner comment to be parsed as SQL.
            depth = 1
            index += 2
            while index < len(text) and depth:
                if text.startswith("/*", index):
                    depth += 1
                    index += 2
                elif text.startswith("*/", index):
                    depth -= 1
                    index += 2
                else:
                    index += 1
            continue
        out.append(char)
        index += 1
    return "".join(out)


def _statements(text: str) -> list[str]:
    """Split comment-free SQL into `;`-terminated statements, respecting quotes and parentheses."""
    statements: list[str] = []
    current: list[str] = []
    depth = 0
    quote = ""
    index = 0
    while index < len(text):
        char = text[index]
        if quote:
            current.append(char)
            if char == quote:
                if index + 1 < len(text) and text[index + 1] == quote:
                    current.append(text[index + 1])
                    index += 2
                    continue
                quote = ""
            index += 1
            continue
        if char == "$":
            dollar = _DOLLAR_RE.match(text, index)
            if dollar:
                tag = dollar.group(0)
                end = text.find(tag, dollar.end())
                if end < 0:
                    current.append(text[index:])
                    index = len(text)
                    continue
                current.append(text[index : end + len(tag)])
                index = end + len(tag)
                continue
        if char in ("'", '"'):
            quote = char
            current.append(char)
        elif char == "(":
            depth += 1
            current.append(char)
        elif char == ")":
            depth -= 1
            current.append(char)
        elif char == ";" and depth == 0:
            statement = "".join(current).strip()
            if statement:
                statements.append(statement)
            current = []
        else:
            current.append(char)
        index += 1
    tail = "".join(current).strip()
    if tail:
        statements.append(tail)
    return statements


def _split_top_level(text: str) -> list[str]:
    """Split on commas outside quotes, dollar literals and (), [], {} nesting."""
    out: list[str] = []
    current: list[str] = []
    stack: list[str] = []
    quote = ""
    index = 0
    while index < len(text):
        char = text[index]
        if quote:
            current.append(char)
            if char == quote:
                if index + 1 < len(text) and text[index + 1] == quote:
                    current.append(text[index + 1])
                    index += 2
                    continue
                quote = ""
            index += 1
            continue
        if char == "$":
            dollar = _DOLLAR_RE.match(text, index)
            if dollar:
                tag = dollar.group(0)
                end = text.find(tag, dollar.end())
                if end < 0:
                    current.append(text[index:])
                    break
                current.append(text[index : end + len(tag)])
                index = end + len(tag)
                continue
        if char in ("'", '"'):
            quote = char
            current.append(char)
        elif char in "([{":
            stack.append(char)
            current.append(char)
        elif char in ")]}":
            if stack:
                stack.pop()
            current.append(char)
        elif char == "," and not stack:
            out.append("".join(current).strip())
            current = []
        else:
            current.append(char)
        index += 1
    tail = "".join(current).strip()
    if tail:
        out.append(tail)
    return out


_CREATE_RE = re.compile(
    r"^CREATE\s+TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?([a-z_][a-z0-9_]*)\s*\(", re.I
)
_DROP_RE = re.compile(r"^DROP\s+TABLE\s+(?:IF\s+EXISTS\s+)?([a-z_][a-z0-9_]*)", re.I)
_RLS_RE = re.compile(
    r"^ALTER\s+TABLE\s+(?:IF\s+EXISTS\s+)?([a-z_][a-z0-9_]*)\s+"
    r"(NO\s+FORCE|FORCE|ENABLE|DISABLE)\s+ROW\s+LEVEL\s+SECURITY",
    re.I,
)
_ALTER_TABLE_RE = re.compile(
    r"^ALTER\s+TABLE\s+(?:IF\s+EXISTS\s+)?([a-z_][a-z0-9_]*)\b", re.I
)
_REFERENCE_RE = re.compile(r"\bREFERENCES\s+([a-z_][a-z0-9_]*)", re.I)
_CONSTRAINT_KW_RE = re.compile(
    r"\b(PRIMARY\s+KEY|NOT\s+NULL|NULL|DEFAULT|CHECK|UNIQUE|REFERENCES|GENERATED|COLLATE|CONSTRAINT)\b",
    re.I,
)
_TABLE_CONSTRAINT_RE = re.compile(
    r"^(?:CONSTRAINT|PRIMARY\s+KEY|UNIQUE|CHECK|FOREIGN\s+KEY|EXCLUDE)\b", re.I
)
_PHYSICAL_COLUMN_KEYS = ("name", "type", "nullable", "default", "constraints", "renamed_in")
_AUTHORED_COLUMN_KEYS = (
    "definition",
    "glossary_term",
    "owner",
    "classification",
    "retention_class",
)


def _rls_state(mode: str) -> str:
    mode = re.sub(r"\s+", " ", mode.lower())
    return {"force": "force", "no force": "enabled", "enable": "enabled"}.get(mode, "none")


def _parse_ident(text: str) -> tuple[str | None, str]:
    text = text.lstrip()
    if text.startswith('"'):
        match = re.match(r'"([^"]+)"', text)
        if match:
            return match.group(1).lower(), text[match.end() :]
    match = re.match(r"([a-zA-Z_][a-zA-Z0-9_]*)(.*)$", text, re.S)
    if match:
        return match.group(1).lower(), match.group(2)
    return None, text


def _normalise_expr(expr: str) -> str:
    return re.sub(r"\s+", " ", expr.strip())


def _normalise_type(text: str) -> str:
    return re.sub(r"\s+", " ", text.strip()).lower()


def _keyword_positions(text: str) -> list[tuple[int, str]]:
    """Top-level constraint keyword starts in a column definition (outside quotes/nesting)."""
    positions: list[tuple[int, str]] = []
    index = 0
    depth = 0
    quote = ""
    while index < len(text):
        char = text[index]
        if quote:
            if char == quote:
                if index + 1 < len(text) and text[index + 1] == quote:
                    index += 2
                    continue
                quote = ""
            index += 1
            continue
        if char == "$":
            dollar = _DOLLAR_RE.match(text, index)
            if dollar:
                tag = dollar.group(0)
                end = text.find(tag, dollar.end())
                if end < 0:
                    break
                index = end + len(tag)
                continue
        if char in ("'", '"'):
            quote = char
            index += 1
            continue
        if char in "([{":
            depth += 1
            index += 1
            continue
        if char in ")]}":
            depth -= 1
            index += 1
            continue
        if depth == 0:
            match = _CONSTRAINT_KW_RE.match(text, index)
            if match and (index == 0 or not (text[index - 1].isalnum() or text[index - 1] == "_")):
                end = match.end()
                if end == len(text) or not (text[end].isalnum() or text[end] == "_"):
                    positions.append((index, re.sub(r"\s+", " ", match.group(1)).upper()))
                    index = end
                    continue
        index += 1
    return positions


def _parse_coldef(item: str) -> dict | None:
    """Parse one column definition item -> name/type/nullable/default/inline constraints."""
    name, rest = _parse_ident(item)
    if not name:
        return None
    rest = rest.lstrip()
    positions = _keyword_positions(rest)
    first = positions[0][0] if positions else len(rest)
    col = {
        "name": name,
        "type": _normalise_type(rest[:first]),
        "nullable": True,
        "default": None,
        "inline": [],
    }
    pending_name = None
    for index, (start, _keyword) in enumerate(positions):
        end = positions[index + 1][0] if index + 1 < len(positions) else len(rest)
        segment = rest[start:end].strip()
        match = re.match(
            r"^(PRIMARY\s+KEY|NOT\s+NULL|NULL|DEFAULT|CHECK|UNIQUE|REFERENCES|GENERATED|COLLATE|CONSTRAINT)\b(.*)$",
            segment,
            re.I | re.S,
        )
        if not match:
            continue
        keyword = re.sub(r"\s+", " ", match.group(1)).upper()
        body = match.group(2).strip()
        if keyword == "CONSTRAINT":
            pending_name, _tail = _parse_ident(body)
            continue
        cname = pending_name
        pending_name = None
        if keyword == "PRIMARY KEY":
            col["nullable"] = False
            col["inline"].append({"kind": "primary_key", "columns": [name], "name": cname})
        elif keyword == "NOT NULL":
            col["nullable"] = False
        elif keyword == "NULL":
            col["nullable"] = True
        elif keyword == "DEFAULT":
            col["default"] = _normalise_expr(body) or None
        elif keyword == "CHECK":
            col["inline"].append(
                {
                    "kind": "check",
                    "columns": [name],
                    "expr": _normalise_expr(body),
                    "name": cname,
                }
            )
        elif keyword == "UNIQUE":
            col["inline"].append({"kind": "unique", "columns": [name], "name": cname})
        elif keyword == "REFERENCES":
            target, tail = _parse_ident(body)
            refcols: list[str] = []
            tail = tail.strip()
            if tail.startswith("("):
                close = tail.find(")")
                if close > 0:
                    refcols = [
                        part.strip().strip('"').lower()
                        for part in tail[1:close].split(",")
                        if part.strip()
                    ]
            col["inline"].append(
                {
                    "kind": "foreign_key",
                    "columns": [name],
                    "ref_target": target,
                    "ref_columns": refcols,
                    "name": cname,
                }
            )
    return col


def _parse_table_constraint(item: str) -> dict:
    """Parse a table-level constraint item."""
    text = item.strip()
    name = None
    prefix = re.match(r"^CONSTRAINT\s+", text, re.I)
    if prefix:
        name, tail = _parse_ident(text[prefix.end() :])
        text = tail.strip()
    if re.match(r"^PRIMARY\s+KEY\b", text, re.I):
        match = re.match(r"^PRIMARY\s+KEY\s*\(([^)]*)\)", text, re.I)
        columns = (
            [part.strip().strip('"').lower() for part in match.group(1).split(",")]
            if match
            else []
        )
        return {"kind": "primary_key", "columns": columns, "name": name}
    if re.match(r"^UNIQUE\b", text, re.I):
        match = re.match(r"^UNIQUE\s*\(([^)]*)\)", text, re.I)
        columns = (
            [part.strip().strip('"').lower() for part in match.group(1).split(",")]
            if match
            else []
        )
        return {"kind": "unique", "columns": columns, "name": name}
    if re.match(r"^FOREIGN\s+KEY\b", text, re.I):
        match = re.match(
            r'^FOREIGN\s+KEY\s*\(([^)]*)\)\s*REFERENCES\s+(?:"([^"]+)"|([a-z_][a-z0-9_]*))',
            text,
            re.I,
        )
        if not match:
            return {"kind": "unparsed", "raw": text, "name": name}
        columns = [part.strip().strip('"').lower() for part in match.group(1).split(",")]
        target = (match.group(2) or match.group(3)).lower()
        tail = text[match.end() :].strip()
        refcols: list[str] = []
        if tail.startswith("("):
            close = tail.find(")")
            if close > 0:
                refcols = [
                    part.strip().strip('"').lower()
                    for part in tail[1:close].split(",")
                    if part.strip()
                ]
        return {
            "kind": "foreign_key",
            "columns": columns,
            "ref_target": target,
            "ref_columns": refcols,
            "name": name,
        }
    if re.match(r"^CHECK\b", text, re.I):
        match = re.match(r"^CHECK\s*(.*)$", text, re.I | re.S)
        return {
            "kind": "check",
            "columns": [],
            "expr": _normalise_expr(match.group(1)) if match else "",
            "name": name,
        }
    return {"kind": "unparsed", "raw": text, "name": name}


def _inner_create_body(body: str) -> str:
    """The text between the CREATE TABLE's opening and matching closing parentheses."""
    depth = 1
    quote = ""
    index = 0
    while index < len(body):
        char = body[index]
        if quote:
            if char == quote:
                if index + 1 < len(body) and body[index + 1] == quote:
                    index += 2
                    continue
                quote = ""
            index += 1
            continue
        if char in ("'", '"'):
            quote = char
            index += 1
            continue
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
            if depth == 0:
                return body[:index]
        index += 1
    return body


def _add_constraint(ent: dict, constraint: dict, name_to_id: dict) -> None:
    constraint = dict(constraint)
    name = constraint.get("name")
    if not name:
        name = f"__synthetic_{ent['synthetic']}"
        ent["synthetic"] += 1
        constraint.pop("name", None)
        constraint["synthetic_name"] = name
        # PostgreSQL auto-names an unnamed single-column CHECK `<table>_<column>_check`; record
        # it so a later `ALTER TABLE ... DROP CONSTRAINT <that name>` (an expand-only CHECK
        # widener such as 0260) removes the exact constraint the database would drop.
        columns = constraint.get("columns") or []
        if constraint.get("kind") == "check" and len(columns) == 1:
            constraint["auto_name"] = f"{ent['name']}_{columns[0]}_check"
    if constraint.get("kind") == "foreign_key":
        target = constraint.pop("ref_target", None)
        if target is not None:
            if target in name_to_id:
                constraint["target_id"] = name_to_id[target]
            else:
                constraint["pending_target"] = target
    ent["constraints"][name] = constraint


def _add_column(ent: dict, column: dict, name_to_id: dict) -> None:
    inline = column.pop("inline", [])
    name = column["name"]
    if name not in ent["columns"]:
        ent["col_order"].append(name)
    ent["columns"][name] = column
    for constraint in inline:
        _add_constraint(ent, constraint, name_to_id)


def replay_migrations(files: list[Path]) -> dict[str, dict]:
    """The current table set: table -> {created_in, renamed_in, rls, fks, columns, flags}.

    Statements are applied in file order and then in text order, and tables are tracked by
    identity: a RENAME moves the identity, and a later CREATE of the freed name starts a new
    one. 0035 does exactly that with `procedure` (renamed to `process`, then re-created as the
    SOP), and 0067/0035 reference the SOP afterwards. Columns follow their table's identity;
    ALTER TABLE ADD/DROP/RENAME COLUMN and ALTER COLUMN are replayed too.
    """
    entities: dict[int, dict] = {}
    name_to_id: dict[str, int] = {}
    next_id = 0

    def add_entity(name: str, pathname: str) -> tuple[int, dict]:
        nonlocal next_id
        ident = next_id
        next_id += 1
        ent = {
            "id": ident,
            "name": name,
            "created_in": pathname,
            "renamed_in": None,
            "rls": None,
            "columns": {},
            "col_order": [],
            "constraints": {},
            "synthetic": 0,
        }
        entities[ident] = ent
        name_to_id[name] = ident
        return ident, ent

    for path in files:
        pathname = path.name
        for statement in _statements(_strip_comments(path.read_text(encoding="utf-8"))):
            create = _CREATE_RE.match(statement)
            if create:
                name = create.group(1).lower()
                body = _inner_create_body(statement[create.end() :])
                ident, ent = add_entity(name, pathname)
                # Register the new table before parsing its body so a self-reference resolves.
                for item in _split_top_level(body):
                    item = item.strip()
                    if not item:
                        continue
                    if _TABLE_CONSTRAINT_RE.match(item):
                        constraint = _parse_table_constraint(item)
                        if constraint["kind"] == "unparsed":
                            raise ValueError(
                                f"unparsed table constraint in {pathname} on {name}: {item[:160]}"
                            )
                        _add_constraint(ent, constraint, name_to_id)
                        continue
                    column = _parse_coldef(item)
                    if not column:
                        raise ValueError(
                            f"unparsed column definition in {pathname} on {name}: {item[:160]}"
                        )
                    _add_column(ent, column, name_to_id)
                continue
            drop = re.match(r"^DROP\s+TABLE\s+(?:IF\s+EXISTS\s+)?(.*)$", statement, re.I | re.S)
            if drop:
                for raw in _split_top_level(drop.group(1)):
                    name = raw.split()[0].strip().strip('"').lower() if raw else ""
                    if name:
                        ident = name_to_id.pop(name, None)
                        if ident is not None:
                            entities.pop(ident, None)
                continue
            alter = _ALTER_TABLE_RE.match(statement)
            if alter:
                table = alter.group(1).lower()
                rest = statement[alter.end() :].strip()
                ident = name_to_id.get(table)
                for action in _split_top_level(rest):
                    action = action.strip()
                    if not action:
                        continue
                    rls = re.match(
                        r"^(NO\s+FORCE|FORCE|ENABLE|DISABLE)\s+ROW\s+LEVEL\s+SECURITY\b",
                        action,
                        re.I,
                    )
                    if rls:
                        if ident is not None:
                            entities[ident]["rls"] = _rls_state(rls.group(1))
                        continue
                    rename_table = re.match(r"^RENAME\s+TO\s+([a-z_][a-z0-9_]*)", action, re.I)
                    if rename_table:
                        if ident is not None:
                            old = entities[ident]["name"]
                            new = rename_table.group(1).lower()
                            entities[ident]["name"] = new
                            entities[ident]["renamed_in"] = pathname
                            name_to_id.pop(old, None)
                            name_to_id[new] = ident
                        continue
                    if ident is None:
                        continue
                    ent = entities[ident]
                    add_column = re.match(
                        r"^ADD\s+COLUMN\s+(?:IF\s+NOT\s+EXISTS\s+)?(.*)$", action, re.I | re.S
                    )
                    if add_column:
                        column = _parse_coldef(add_column.group(1))
                        if not column:
                            raise ValueError(
                                f"unparsed ADD COLUMN in {pathname} on {table}: {action[:160]}"
                            )
                        _add_column(ent, column, name_to_id)
                        continue
                    drop_column = re.match(
                        r"^DROP\s+COLUMN\s+(?:IF\s+EXISTS\s+)?([a-z_][a-z0-9_]*)", action, re.I
                    )
                    if drop_column:
                        column = drop_column.group(1).lower()
                        ent["columns"].pop(column, None)
                        if column in ent["col_order"]:
                            ent["col_order"].remove(column)
                        continue
                    rename_column = re.match(
                        r"^RENAME\s+COLUMN\s+([a-z_][a-z0-9_]*)\s+TO\s+([a-z_][a-z0-9_]*)",
                        action,
                        re.I,
                    )
                    if rename_column:
                        old, new = rename_column.group(1).lower(), rename_column.group(2).lower()
                        column = ent["columns"].pop(old, None)
                        if column is None:
                            raise ValueError(
                                f"RENAME COLUMN {old} on {table} in {pathname} names no column"
                            )
                        column["name"] = new
                        column.setdefault("_prior_names", []).append(old)
                        column["renamed_in"] = pathname
                        ent["columns"][new] = column
                        if old in ent["col_order"]:
                            ent["col_order"][ent["col_order"].index(old)] = new
                        else:
                            ent["col_order"].append(new)
                        for constraint in ent["constraints"].values():
                            constraint["columns"] = [
                                new if name == old else name
                                for name in constraint.get("columns", [])
                            ]
                        continue
                    alter_column = re.match(
                        r"^ALTER\s+COLUMN\s+([a-z_][a-z0-9_]*)\s+(.*)$", action, re.I | re.S
                    )
                    if alter_column:
                        column_name = alter_column.group(1).lower()
                        body = alter_column.group(2).strip()
                        column = ent["columns"].get(column_name)
                        if column is None:
                            raise ValueError(
                                f"ALTER COLUMN {column_name} on {table} in {pathname} names no column"
                            )
                        if re.match(r"^SET\s+NOT\s+NULL\b", body, re.I):
                            column["nullable"] = False
                        elif re.match(r"^DROP\s+NOT\s+NULL\b", body, re.I):
                            column["nullable"] = True
                        elif re.match(r"^SET\s+DEFAULT\b", body, re.I):
                            column["default"] = _normalise_expr(
                                re.sub(r"^SET\s+DEFAULT\s*", "", body, flags=re.I)
                            )
                        elif re.match(r"^DROP\s+DEFAULT\b", body, re.I):
                            column["default"] = None
                        elif re.match(r"^(SET\s+DATA\s+)?TYPE\b", body, re.I):
                            rest_type = re.sub(r"^(SET\s+DATA\s+)?TYPE\s+", "", body, flags=re.I)
                            positions = _keyword_positions(rest_type)
                            end = positions[0][0] if positions else len(rest_type)
                            column["type"] = _normalise_type(rest_type[:end])
                        continue
                    if re.match(r"^ADD\s+PRIMARY\s+KEY\b", action, re.I) or re.match(
                        r"^ADD\s+(?:CONSTRAINT|UNIQUE|FOREIGN\s+KEY|CHECK)\b", action, re.I
                    ):
                        constraint = _parse_table_constraint(re.sub(r"^ADD\s+", "", action, flags=re.I))
                        if constraint["kind"] == "unparsed":
                            raise ValueError(
                                f"unparsed ADD constraint in {pathname} on {table}: {action[:160]}"
                            )
                        _add_constraint(ent, constraint, name_to_id)
                        continue
                    drop_constraint = re.match(
                        r"^DROP\s+CONSTRAINT\s+(?:IF\s+EXISTS\s+)?([a-z_][a-z0-9_]*)", action, re.I
                    )
                    if drop_constraint:
                        dropped = drop_constraint.group(1).lower()
                        ent["constraints"].pop(dropped, None)
                        for key, constraint in list(ent["constraints"].items()):
                            if constraint.get("auto_name") == dropped:
                                del ent["constraints"][key]
                                break
                        continue
                    rename_constraint = re.match(
                        r"^RENAME\s+CONSTRAINT\s+([a-z_][a-z0-9_]*)\s+TO\s+([a-z_][a-z0-9_]*)",
                        action,
                        re.I,
                    )
                    if rename_constraint:
                        old, new = (
                            rename_constraint.group(1).lower(),
                            rename_constraint.group(2).lower(),
                        )
                        constraint = ent["constraints"].pop(old, None)
                        if constraint is not None:
                            constraint["name"] = new
                            ent["constraints"][new] = constraint
                        continue
                    if re.match(
                        r"^(VALIDATE\s+CONSTRAINT|SET\s+|RESET\s+|OWNER\s+TO|REPLICA\s+IDENTITY|"
                        r"CLUSTER|INHERIT|NO\s+INHERIT)\b",
                        action,
                        re.I,
                    ):
                        continue
                    raise ValueError(
                        f"unparsed ALTER TABLE action in {pathname} on {table}: {action[:160]}"
                    )
                continue

    result: dict[str, dict] = {}
    for ent in entities.values():
        targets: set[str] = set()
        for constraint in ent["constraints"].values():
            if constraint.get("kind") != "foreign_key":
                continue
            target_id = constraint.get("target_id")
            if target_id is None and constraint.get("pending_target") in name_to_id:
                target_id = name_to_id.get(constraint["pending_target"])
            if target_id in entities:
                targets.add(entities[target_id]["name"])
        colconstraints: dict[str, set[str]] = {name: set() for name in ent["col_order"]}
        nullable_override: dict[str, bool] = {}
        for constraint in ent["constraints"].values():
            kind = constraint.get("kind")
            columns = constraint.get("columns") or []
            if kind == "primary_key":
                for column in columns:
                    if column in colconstraints:
                        colconstraints[column].add("primary key")
                        nullable_override[column] = False
            elif kind == "unique":
                label = "unique" if len(columns) == 1 else f"unique ({', '.join(columns)})"
                for column in columns:
                    if column in colconstraints:
                        colconstraints[column].add(label)
            elif kind == "foreign_key":
                target_id = constraint.get("target_id")
                if target_id is None and constraint.get("pending_target") in name_to_id:
                    target_id = name_to_id.get(constraint["pending_target"])
                if target_id not in entities:
                    continue
                target = entities[target_id]["name"]
                refcols = constraint.get("ref_columns") or []
                suffix = f"({', '.join(refcols)})" if refcols else ""
                for column in columns:
                    if column in colconstraints:
                        colconstraints[column].add(f"references {target}{suffix}")
            elif kind == "check":
                expr = constraint.get("expr") or ""
                affected = [c for c in columns if c in colconstraints]
                if not affected:
                    for candidate in ent["col_order"]:
                        if re.search(rf"\b{re.escape(candidate)}\b", expr):
                            affected.append(candidate)
                for column in affected:
                    colconstraints[column].add(f"check: {expr}")
        columns = []
        for column_name in ent["col_order"]:
            column = ent["columns"][column_name]
            entry = {
                "name": column_name,
                "type": column.get("type", ""),
                "nullable": nullable_override.get(column_name, column.get("nullable", True)),
                "default": column.get("default"),
                "constraints": sorted(colconstraints.get(column_name, set())),
            }
            if column.get("renamed_in"):
                entry["renamed_in"] = column["renamed_in"]
            if column.get("_prior_names"):
                entry["_prior_names"] = list(column["_prior_names"])
            columns.append(entry)
        names = {column["name"] for column in columns}
        result[ent["name"]] = {
            "created_in": ent["created_in"],
            "renamed_in": ent["renamed_in"],
            "rls": ent["rls"],
            "fks": sorted(targets),
            "columns": columns,
            "soft_delete": "deleted_at" in names,
            "updated": "updated_at" in names,
            "created": "created_at" in names,
        }
    return result


# ── the catalogue as data ─────────────────────────────────────────────────────────────────────


def context_for(table: str) -> str:
    if table in CONTEXT_OVERRIDES:
        return CONTEXT_OVERRIDES[table]
    for pattern, context in CONTEXT_RULES:
        if re.search(pattern, table):
            return context
    raise KeyError(f"no bounded-context rule matches table {table!r}")


def lifecycle_class_for(meta: dict) -> str:
    """The class the columns suggest when the catalogue has not declared one yet."""
    columns = {column["name"] for column in meta.get("columns", [])}
    if "deleted_at" in columns:
        return "soft-delete"
    if "updated_at" in columns:
        return "mutable"
    if "created_at" in columns:
        return "append-only"
    return "configuration"


def _legacy_lifecycle(value: str | None) -> str | None:
    text = str(value or "").strip().lower()
    if not text:
        return None
    if text.startswith("soft-delete"):
        return "soft-delete"
    if text.startswith("append-only"):
        return "append-only"
    if text.startswith("mutable"):
        return "mutable"
    return None


def _relationships(meta: dict) -> list[dict]:
    return [{"to": target, "kind": "foreign_key"} for target in meta["fks"]]


def _physical_column(column: dict) -> dict:
    entry = {
        "name": column["name"],
        "type": column["type"],
        "nullable": bool(column["nullable"]),
        "default": column.get("default"),
        "constraints": list(column.get("constraints", [])),
    }
    if column.get("renamed_in"):
        entry["renamed_in"] = column["renamed_in"]
    return entry


def build_catalogue(
    current: dict[str, dict], existing: dict | None = None, context_fn=context_for
) -> dict:
    """Merge the derived facts into the catalogue, preserving every authored field."""
    existing = existing or {}
    is_v2 = existing.get("schema_version") == SCHEMA
    previous = {entry["table"]: entry for entry in existing.get("entities", [])}
    previous_allow = existing.get("tenancy_allowlist", {})
    entities = []
    for table in sorted(current):
        meta = current[table]
        old = previous.get(table, {})
        old_columns = {
            column["name"]: column
            for column in old.get("columns", [])
            if isinstance(column, dict) and column.get("name")
        }
        lifecycle_class = (
            old.get("lifecycle_class")
            if is_v2 and old.get("lifecycle_class")
            else lifecycle_class_for(meta)
        )
        entry = {
            "table": table,
            "context": old.get("context") or context_fn(table),
            "created_in": meta["created_in"],
        }
        if meta.get("renamed_in"):
            entry["renamed_in"] = meta["renamed_in"]
        elif old.get("renamed_in"):
            entry["renamed_in"] = old["renamed_in"]
        entry.update(
            {
                "tenancy": meta["rls"] or "none",
                "lifecycle_class": lifecycle_class,
                "definition": old.get("definition", ""),
                "glossary_term": old.get("glossary_term", ""),
                "owner": old.get("owner", ""),
                "classification": old.get("classification", ""),
                "retention_class": old.get("retention_class", ""),
                "core": bool(old.get("core", False)),
                "notes": old.get("notes", ""),
                "relationships": _relationships(meta),
            }
        )
        if old.get("lifecycle_exceptions"):
            entry["lifecycle_exceptions"] = json.loads(json.dumps(old["lifecycle_exceptions"]))
        columns = []
        for derived in meta["columns"]:
            previous_column = old_columns.get(derived["name"])
            if previous_column is None:
                for prior in derived.get("_prior_names", []):
                    if prior in old_columns:
                        previous_column = old_columns[prior]
                        break
            previous_column = previous_column or {}
            column = _physical_column(derived)
            for key in _AUTHORED_COLUMN_KEYS:
                column[key] = previous_column.get(key, "")
            for key, value in previous_column.items():
                if key not in _PHYSICAL_COLUMN_KEYS and key not in _AUTHORED_COLUMN_KEYS:
                    column[key] = value
            columns.append(column)
        entry["columns"] = columns
        entities.append(entry)
    allowlist = {}
    for table in sorted(current):
        if (current[table]["rls"] or "none") == "none":
            allowlist[table] = previous_allow.get(table) or TENANCY_REASONS.get(table, "")
    return {
        "schema_version": SCHEMA,
        "contexts": dict(CONTEXTS),
        "lifecycle_classes": list(LIFECYCLE_CLASSES),
        "classifications": list(CLASSIFICATIONS),
        "retention_classes": list(RETENTION_CLASSES),
        "tenancy_allowlist": allowlist,
        "glossary": json.loads(json.dumps(existing.get("glossary", [])))
        if isinstance(existing.get("glossary", []), list)
        else [],
        "external_stores": json.loads(json.dumps(existing.get("external_stores", [])))
        if isinstance(existing.get("external_stores", []), list)
        else [],
        "entities": entities,
    }


def _lifecycle_gaps(table: str, entry: dict, meta: dict) -> list[str]:
    gaps: list[str] = []
    declared = entry.get("lifecycle_class")
    if not isinstance(declared, str) or not declared.strip():
        return [f"`{table}` has no lifecycle class"]
    if declared not in LIFECYCLE_CLASSES:
        return [
            f"`{table}` has lifecycle class {declared!r}, not one of "
            f"{', '.join(LIFECYCLE_CLASSES)}"
        ]
    column_names = {column["name"] for column in meta.get("columns", [])}
    allowed: dict[str, str] = {}
    exceptions = entry.get("lifecycle_exceptions", [])
    if exceptions:
        if not isinstance(exceptions, list):
            gaps.append(f"`{table}` lifecycle_exceptions must be a list")
        else:
            for item in exceptions:
                if not isinstance(item, dict):
                    gaps.append(f"`{table}` lifecycle_exceptions entry is not an object")
                    continue
                column = item.get("column")
                reason = str(item.get("reason", "")).strip()
                if not column:
                    gaps.append(f"`{table}` has a lifecycle exception without a column")
                    continue
                if column not in column_names:
                    gaps.append(
                        f"`{table}` lifecycle exception names unknown column `{column}`"
                    )
                if not reason:
                    gaps.append(
                        f"`{table}` lifecycle exception for `{column}` has no reason"
                    )
                    continue
                allowed[column] = reason
    if declared == "append-only":
        contradictions = [
            column
            for column in ("updated_at", "deleted_at")
            if column in column_names and column not in allowed
        ]
        if contradictions:
            gaps.append(
                f"`{table}` is declared append-only but contradicts its columns: "
                f"{', '.join(contradictions)}"
            )
    elif declared == "soft-delete":
        if "deleted_at" not in column_names:
            gaps.append(
                f"`{table}` is declared soft-delete but contradicts its columns: "
                f"deleted_at is missing"
            )
    else:  # mutable / configuration
        if "deleted_at" in column_names and "deleted_at" not in allowed:
            gaps.append(
                f"`{table}` is declared {declared} but contradicts its columns: deleted_at"
            )
    return gaps


def _glossary_gaps(catalogue: dict) -> tuple[list[str], dict[str, dict]]:
    gaps: list[str] = []
    raw = catalogue.get("glossary")
    terms: dict[str, dict] = {}
    if not isinstance(raw, list):
        return ["the catalogue has no `glossary` list"], terms
    for entry in raw:
        if not isinstance(entry, dict):
            gaps.append("the glossary has a non-object entry")
            continue
        term = str(entry.get("term", "")).strip()
        if not term:
            gaps.append("the glossary has an entry with no term")
            continue
        if term in terms:
            gaps.append(f"duplicate glossary term `{term}`")
        for field in ("definition", "owner", "steward"):
            if not str(entry.get(field, "")).strip():
                gaps.append(f"glossary term `{term}` has no {field}")
        terms[term] = entry
    return gaps, terms


def discover_external_stores(root: Path) -> list[str]:
    """The apps/* directories that carry their own SQL migrations (external service stores)."""
    found: list[str] = []
    apps = root / "apps"
    if not apps.is_dir():
        return found
    for app in sorted(apps.iterdir()):
        if not app.is_dir():
            continue
        for child in app.iterdir():
            if (
                child.is_dir()
                and "migrations" in child.name
                and any(child.rglob("*.sql"))
            ):
                found.append(f"apps/{app.name}")
                break
    return found


def _external_store_gaps(
    catalogue: dict, discovered_stores: list[str] | None = None
) -> list[str]:
    gaps: list[str] = []
    raw = catalogue.get("external_stores")
    stores: dict[str, dict] = {}
    if not isinstance(raw, list):
        gaps.append("the catalogue has no `external_stores` inventory")
        raw = []
    for entry in raw:
        if not isinstance(entry, dict):
            gaps.append("external-store inventory has a non-object entry")
            continue
        store = str(entry.get("store", "")).strip()
        if not store:
            gaps.append("external-store inventory has an entry with no store name")
            continue
        if store in stores:
            gaps.append(f"duplicate external store `{store}`")
        stores[store] = entry
        for field in EXTERNAL_STORE_FIELDS:
            if not str(entry.get(field, "")).strip():
                gaps.append(f"external store `{store}` has no {field}")
        retention = str(entry.get("retention_class", "")).strip()
        if retention and retention not in RETENTION_CLASSES:
            gaps.append(
                f"external store `{store}` retention_class {retention!r} is not one of "
                f"{', '.join(RETENTION_CLASSES)}"
            )
    for store in REQUIRED_EXTERNAL_STORES:
        if store not in stores:
            gaps.append(f"external-store inventory omits required store `{store}`")
    for store in discovered_stores or []:
        if store not in stores:
            gaps.append(f"uncatalogued external store `{store}`: it carries migrations but no inventory entry")
    return gaps


def catalogue_gaps(
    catalogue: dict,
    current: dict[str, dict],
    discovered_stores: list[str] | None = None,
) -> list[str]:
    """Every disagreement between the catalogue and the migrations, named one by one."""
    gaps: list[str] = []
    if catalogue.get("schema_version") != SCHEMA:
        gaps.append(f"`schema_version` is not {SCHEMA!r}")
    contexts = catalogue.get("contexts") or {}
    for name in CONTEXTS:
        if name not in contexts:
            gaps.append(f"the contexts enum omits `{name}`")
    for key, expected in (
        ("lifecycle_classes", LIFECYCLE_CLASSES),
        ("classifications", CLASSIFICATIONS),
        ("retention_classes", RETENTION_CLASSES),
    ):
        actual = catalogue.get(key)
        if not isinstance(actual, list) or list(actual) != list(expected):
            gaps.append(f"the catalogue `{key}` vocabulary does not match the closed set")
    glossary_gaps, glossary_terms = _glossary_gaps(catalogue)
    gaps.extend(glossary_gaps)
    gaps.extend(_external_store_gaps(catalogue, discovered_stores))
    entities = catalogue.get("entities") or []
    if not entities:
        return gaps + ["the catalogue has no entities"]
    by_table: dict[str, dict] = {}
    for entry in entities:
        table = entry.get("table", "")
        if table in by_table:
            gaps.append(f"duplicate catalogue entry for `{table}`")
        by_table[table] = entry
    allowlist = catalogue.get("tenancy_allowlist") or {}
    for table in sorted(set(current) - set(by_table)):
        gaps.append(
            f"undocumented table `{table}`: it exists in migrations/*.sql but not in the catalogue"
        )
    for table in sorted(set(by_table) - set(current)):
        gaps.append(f"stale catalogue entry `{table}`: no migration defines it any more")
    for table in sorted(set(current) & set(by_table)):
        entry = by_table[table]
        meta = current[table]
        if entry.get("context") not in contexts:
            gaps.append(
                f"`{table}` has context {entry.get('context')!r}, not one of the catalogue's contexts"
            )
        gaps.extend(_lifecycle_gaps(table, entry, meta))
        derived_tenancy = meta["rls"] or "none"
        if entry.get("tenancy") != derived_tenancy:
            gaps.append(
                f"`{table}` tenancy is {entry.get('tenancy')!r}, the migrations say {derived_tenancy!r}"
            )
        if entry.get("created_in") != meta["created_in"]:
            gaps.append(
                f"`{table}` created_in is {entry.get('created_in')!r}, the migrations say {meta['created_in']!r}"
            )
        if entry.get("renamed_in") != meta["renamed_in"]:
            gaps.append(
                f"`{table}` renamed_in is {entry.get('renamed_in')!r}, the migrations say {meta['renamed_in']!r}"
            )
        if entry.get("relationships", []) != _relationships(meta):
            gaps.append(f"`{table}` relationships do not match the migrations' foreign keys")
        if not str(entry.get("definition", "")).strip():
            gaps.append(f"undescribed table `{table}`: definition is empty")
        if not str(entry.get("glossary_term", "")).strip():
            gaps.append(f"table `{table}` has no glossary_term")
        elif str(entry.get("glossary_term", "")).strip() not in glossary_terms:
            gaps.append(
                f"table `{table}` names unknown glossary term `{entry.get('glossary_term')}`"
            )
        if not str(entry.get("owner", "")).strip():
            gaps.append(f"table `{table}` has no owner")
        classification = str(entry.get("classification", "")).strip()
        if classification not in CLASSIFICATIONS:
            gaps.append(
                f"table `{table}` classification is {classification!r}, not one of "
                f"{', '.join(CLASSIFICATIONS)}"
            )
        retention = str(entry.get("retention_class", "")).strip()
        if retention not in RETENTION_CLASSES:
            gaps.append(
                f"table `{table}` retention_class is {retention!r}, not one of "
                f"{', '.join(RETENTION_CLASSES)}"
            )
        derived_columns = {column["name"]: column for column in meta["columns"]}
        stored_columns: dict[str, dict] = {}
        for column in entry.get("columns") or []:
            name = column.get("name", "") if isinstance(column, dict) else ""
            if not name:
                gaps.append(f"`{table}` has a catalogue column with no name")
                continue
            if name in stored_columns:
                gaps.append(f"duplicate catalogue column `{table}.{name}`")
            stored_columns[name] = column
        for name in sorted(set(derived_columns) - set(stored_columns)):
            gaps.append(
                f"undescribed column `{table}.{name}`: missing from the catalogue"
            )
        for name in sorted(set(stored_columns) - set(derived_columns)):
            gaps.append(
                f"stale column `{table}.{name}`: no migration defines it any more"
            )
        for name in sorted(set(stored_columns) & set(derived_columns)):
            column = stored_columns[name]
            derived = derived_columns[name]
            for field in ("type", "nullable", "default", "constraints", "renamed_in"):
                expected = _physical_column(derived).get(field)
                if column.get(field) != expected:
                    gaps.append(
                        f"column `{table}.{name}` {field} is {column.get(field)!r}, "
                        f"the migrations say {expected!r}"
                    )
            if not str(column.get("definition", "")).strip():
                gaps.append(
                    f"undescribed column `{table}.{name}`: definition is empty"
                )
            term = str(column.get("glossary_term", "")).strip()
            if not term:
                gaps.append(f"undescribed column `{table}.{name}`: glossary_term is empty")
            elif term not in glossary_terms:
                gaps.append(
                    f"column `{table}.{name}` names unknown glossary term `{term}`"
                )
            if not str(column.get("owner", "")).strip():
                gaps.append(f"column `{table}.{name}` has no owner")
            classification = str(column.get("classification", "")).strip()
            if classification not in CLASSIFICATIONS:
                gaps.append(
                    f"column `{table}.{name}` classification is {classification!r}, not one of "
                    f"{', '.join(CLASSIFICATIONS)}"
                )
            retention = str(column.get("retention_class", "")).strip()
            if retention not in RETENTION_CLASSES:
                gaps.append(
                    f"column `{table}.{name}` retention_class is {retention!r}, not one of "
                    f"{', '.join(RETENTION_CLASSES)}"
                )
        if derived_tenancy == "none":
            if not str(allowlist.get(table, "")).strip():
                gaps.append(f"`{table}` has no RLS statement and no tenancy_allowlist reason")
    for table in sorted(set(allowlist) - set(current)):
        gaps.append(f"tenancy_allowlist names `{table}`, which no migration defines")
    for table in sorted(set(allowlist) & set(current)):
        if (current[table]["rls"] or "none") != "none":
            gaps.append(f"tenancy_allowlist names `{table}`, but its migrations carry an RLS statement")
    return gaps


# ── generated artefacts ───────────────────────────────────────────────────────────────────────


def core_entities(catalogue: dict) -> list[str]:
    return sorted(entry["table"] for entry in catalogue.get("entities", []) if entry.get("core"))


def render_section(catalogue: dict) -> str:
    contexts = catalogue.get("contexts") or {}
    entries = catalogue.get("entities") or []
    by_context: dict[str, int] = {}
    for entry in entries:
        by_context[entry["context"]] = by_context.get(entry["context"], 0) + 1
    core = len(core_entities(catalogue))
    total_columns = sum(len(entry.get("columns", [])) for entry in entries)
    lines = [
        BEGIN,
        "",
        f"{len(entries)} tables in {len(by_context)} bounded contexts; "
        f"{total_columns} columns; {core} core entities.",
        "",
        "| Table | Context | Tenancy | Lifecycle class | Columns | Created in |",
        "|---|---|---|---|---|---|",
    ]
    for entry in sorted(entries, key=lambda item: (item["context"], item["table"])):
        lines.append(
            f"| `{entry['table']}` | {entry['context']} | {entry['tenancy']} | "
            f"{entry['lifecycle_class']} | {len(entry.get('columns', []))} | "
            f"`{entry['created_in']}` |"
        )
    lines += ["", END]
    return "\n".join(lines)


def render_erd(catalogue: dict) -> str:
    entities = catalogue.get("entities") or []
    core = set(core_entities(catalogue))
    lines = [
        ERD_BEGIN,
        "erDiagram",
    ]
    for table in sorted(core):
        lines.append(f"    {table} {{}}")
    edges = {
        (entry["table"], relationship["to"])
        for entry in entities
        if entry["table"] in core
        for relationship in entry.get("relationships", [])
        if relationship.get("kind") == "foreign_key"
        and relationship.get("to") in core
        and relationship.get("to") != entry["table"]  # a self-parent is a note, not a second box
    }
    for source, target in sorted(edges):
        lines.append(f'    {target} ||--o{{ {source} : "references"')
    lines.append(ERD_END)
    return "\n".join(lines)


def _block(text: str, begin: str, end: str) -> str | None:
    start = text.find(begin)
    if start < 0:
        return None
    finish = text.find(end, start)
    if finish < 0:
        return None
    return text[start : finish + len(end)]


def generated_gaps(catalogue: dict, document: str | None, erd: str | None) -> list[str]:
    gaps: list[str] = []
    try:
        expected_section = render_section(catalogue)
        expected_erd = render_erd(catalogue)
    except (KeyError, TypeError) as error:
        return [f"the catalogue is malformed: {error}"]
    if document is None:
        gaps.append(f"the data-architecture document is missing ({DOCUMENT.relative_to(ROOT)})")
    else:
        block = _block(document, BEGIN, END)
        if block is None:
            gaps.append("the document has no generated physical-catalogue block")
        elif block.strip() != expected_section.strip():
            gaps.append("the generated physical-catalogue section is stale (run --write)")
    if erd is None:
        gaps.append(f"the canonical ERD is missing ({ERD.relative_to(ROOT)})")
    elif erd.strip() != expected_erd.strip():
        gaps.append("er-canonical.mmd is stale or hand-edited (run --write)")
    return gaps


def render_js_source(erd_text: str) -> str:
    """The page's SOURCES entry; check-architecture.cjs compares it byte for byte to the .mmd."""
    return f'{JS_BEGIN}\n    "er-canonical": `{erd_text.strip()}`,\n{JS_END}'


def page_gaps(page: str | None, erd_text: str | None) -> list[str]:
    if page is None or erd_text is None:
        return []
    block = _block(page, JS_BEGIN, JS_END)
    if block is None:
        return ["docs/design/architecture.js has no generated er-canonical source block"]
    if block.strip() != render_js_source(erd_text).strip():
        return ["docs/design/architecture.js embeds a stale er-canonical source (run --write)"]
    return []


def diagram_gaps(diagrams: Path) -> list[str]:
    gaps: list[str] = []
    for source in sorted(diagrams.glob("*.mmd")):
        stem = source.stem
        for theme in ("light", "dark"):
            if not (diagrams / f"{stem}.{theme}.svg").exists():
                gaps.append(f"{source.name} has no {theme} SVG")
    return gaps


# ── the workflow wiring ──────────────────────────────────────────────────────────────────────

_JOB_RE = re.compile(r"^  ([a-z0-9][a-z0-9_-]*):\s*$")


def _job_block(text: str, job: str) -> str | None:
    lines = text.splitlines()
    start = None
    for index, line in enumerate(lines):
        match = _JOB_RE.match(line)
        if match and match.group(1) == job:
            start = index
            break
    if start is None:
        return None
    end = len(lines)
    for index in range(start + 1, len(lines)):
        if _JOB_RE.match(lines[index]):
            end = index
            break
    return "\n".join(lines[start:end])


# @verify=ci-policy.consolidate.2 — the policy job carries this gate and `checks` reads it
# before the docs-only short-circuit; the fixtures below replay each refusal.
def check_wiring_text(text: str) -> list[str]:
    gaps: list[str] = []
    job = _job_block(text, "policy")
    if job is None:
        return ["the workflow has no `policy` job"]
    if "scripts/check-data-architecture.py --self-test" not in job:
        gaps.append("`policy` does not run --self-test")
    if "scripts/check-data-architecture.py --check" not in job:
        gaps.append("`policy` does not run --check")
    if re.search(r"^\s+paths(?:-ignore)?:", job, re.M):
        gaps.append("`policy` has a path filter; it must run on every PR and merge group")
    checks = _job_block(text, "checks")
    if checks is None:
        return gaps + ["the workflow has no `checks` job"]
    needs = re.search(r"^\s+needs:\s*\[(.*?)\]", checks, re.M)
    if not needs or "policy" not in needs.group(1):
        gaps.append("`checks.needs` does not include `policy`")
    if not re.search(r"POLICY_RESULT:\s*\$\{\{\s*needs\.policy\.result\s*\}\}", checks):
        gaps.append("`checks` does not read needs.policy.result into POLICY_RESULT")
    policy_if = re.search(
        r'if \[\s*"\$\{POLICY_RESULT\}"\s*!=\s*"success"\s*\]', checks
    )
    docs_only_if = re.search(r'if \[\s*"\$\{DOCS_ONLY\}"\s*=\s*"true"\s*\]', checks)
    if policy_if is None:
        gaps.append("`checks` never fails on POLICY_RESULT")
    if docs_only_if is None:
        gaps.append("`checks` has no docs-only short-circuit to order against")
    if policy_if and docs_only_if and policy_if.start() > docs_only_if.start():
        gaps.append("`checks` tests POLICY_RESULT after the docs-only short-circuit")
    if policy_if:
        tail = checks[policy_if.end() : policy_if.end() + 240]
        if not re.search(r"exit\s+1", tail):
            gaps.append("the POLICY_RESULT branch does not exit 1")
    return gaps


# ── the modes ────────────────────────────────────────────────────────────────────────────────


def _read(path: Path) -> str | None:
    return path.read_text(encoding="utf-8") if path.exists() else None


def run_check(root: Path) -> int:
    catalogue_path = root / CATALOGUE.relative_to(ROOT)
    document_path = root / DOCUMENT.relative_to(ROOT)
    erd_path = root / ERD.relative_to(ROOT)
    diagrams = root / DIAGRAMS.relative_to(ROOT)
    workflow_path = root / WORKFLOW.relative_to(ROOT)
    migrations = sorted((root / "migrations").glob("*.sql"))
    if not migrations:
        print("FAIL: no migrations/*.sql found", file=sys.stderr)
        return 1
    current = replay_migrations(migrations)
    raw = _read(catalogue_path)
    if raw is None:
        print(f"FAIL: {catalogue_path.name} is missing", file=sys.stderr)
        return 1
    try:
        catalogue = json.loads(raw)
    except json.JSONDecodeError as error:
        print(f"FAIL: {catalogue_path.name} is not JSON: {error}", file=sys.stderr)
        return 1
    gaps = catalogue_gaps(
        catalogue, current, discovered_stores=discover_external_stores(root)
    )
    gaps += generated_gaps(catalogue, _read(document_path), _read(erd_path))
    gaps += page_gaps(_read(root / ARCH_PAGE.relative_to(ROOT)), _read(erd_path))
    gaps += diagram_gaps(diagrams)
    if workflow_path.exists():
        gaps += check_wiring_text(workflow_path.read_text(encoding="utf-8"))
    else:
        gaps.append("the CI workflow is missing")
    if gaps:
        for gap in gaps:
            print(f"FAIL: {gap}", file=sys.stderr)
        return 1
    core = len(core_entities(catalogue))
    columns = sum(len(entry.get("columns", [])) for entry in catalogue.get("entities", []))
    print(
        f"data architecture: {len(current)} tables, {columns} columns, {core} core, "
        f"{len(catalogue.get('contexts', {}))} contexts, clean"
    )
    return 0


def _replace_block(text: str, begin: str, end: str, body: str) -> str:
    block = _block(text, begin, end)
    if block is None:
        raise SystemExit(f"the document has no {begin!r} … {end!r} block")
    return text.replace(block, body)


def run_write(root: Path) -> int:
    catalogue_path = root / CATALOGUE.relative_to(ROOT)
    document_path = root / DOCUMENT.relative_to(ROOT)
    erd_path = root / ERD.relative_to(ROOT)
    current = replay_migrations(sorted((root / "migrations").glob("*.sql")))
    existing = None
    if catalogue_path.exists():
        existing = json.loads(catalogue_path.read_text(encoding="utf-8"))
    catalogue = build_catalogue(current, existing)
    catalogue_path.parent.mkdir(parents=True, exist_ok=True)
    catalogue_path.write_text(json.dumps(catalogue, indent=2) + "\n", encoding="utf-8")
    print(f"wrote {catalogue_path.relative_to(root)} ({len(catalogue['entities'])} entities)")
    if document_path.exists():
        document = document_path.read_text(encoding="utf-8")
        document_path.write_text(
            _replace_block(document, BEGIN, END, render_section(catalogue)), encoding="utf-8"
        )
        print(f"updated the generated section of {document_path.relative_to(root)}")
    else:
        print(f"note: {document_path.relative_to(root)} is missing; author it with the BEGIN/END markers")
    erd_path.parent.mkdir(parents=True, exist_ok=True)
    erd_text = render_erd(catalogue)
    erd_path.write_text(erd_text + "\n", encoding="utf-8")
    print(f"wrote {erd_path.relative_to(root)} ({len(core_entities(catalogue))} core entities)")
    print(
        "note: render the light/dark SVGs with "
        "docs/design/scripts/build-architecture-diagrams.sh (--check verifies existence only)"
    )
    page_path = root / ARCH_PAGE.relative_to(ROOT)
    if page_path.exists():
        page = page_path.read_text(encoding="utf-8")
        try:
            page_path.write_text(
                _replace_block(page, JS_BEGIN, JS_END, render_js_source(erd_text)),
                encoding="utf-8",
            )
            print(f"updated the embedded source in {page_path.relative_to(root)}")
        except SystemExit:
            print(f"note: {page_path.relative_to(root)} has no er-canonical block; add the JS markers")
    return 0


# ── self-test ────────────────────────────────────────────────────────────────────────────────

_FIXTURE_FILES = {
    "0001_alpha.sql": """
-- one table per shape: soft-delete, append-only, mutable
CREATE TABLE alpha (id uuid PRIMARY KEY, deleted_at timestamptz, created_at timestamptz);
ALTER TABLE alpha FORCE ROW LEVEL SECURITY;
CREATE TABLE beta (id uuid PRIMARY KEY, alpha_id uuid REFERENCES alpha (id), created_at timestamptz);
ALTER TABLE beta ENABLE ROW LEVEL SECURITY;
CREATE TABLE gamma (id uuid PRIMARY KEY, updated_at timestamptz);
ALTER TABLE gamma FORCE ROW LEVEL SECURITY;
CREATE TABLE omega (id uuid PRIMARY KEY);
-- written BEFORE the rename: this edge must follow gamma to the name it ends with
CREATE TABLE keeper (id uuid PRIMARY KEY, gamma_id uuid REFERENCES gamma (id));
/* a block comment before a statement must not hide it */
ALTER TABLE keeper ADD COLUMN from_alpha uuid REFERENCES alpha (id);
-- a dollar-quoted body is one statement: the literal ALTER inside it is not an edge.
-- The line starts with ALTER deliberately: a scanner without dollar handling splits at
-- PERFORM 1; and would mint the phantom edge keeper -> omega.
DO $body$
BEGIN
    PERFORM 1;
ALTER TABLE keeper ADD COLUMN ghost uuid REFERENCES omega (id);
END
$body$;
""",
    "0002_rename.sql": """
-- gamma is renamed, then the name is free for a new table (0035 does this with procedure)
ALTER TABLE gamma RENAME TO delta;
CREATE TABLE gamma (
    id uuid PRIMARY KEY,
    delta_id uuid NOT NULL,
    CONSTRAINT gamma_delta_fk FOREIGN KEY (delta_id) REFERENCES delta (id)
);
ALTER TABLE gamma FORCE ROW LEVEL SECURITY;
-- a column-level reference (no FOREIGN KEY keyword) and one ALTER carrying two constraints
ALTER TABLE gamma ADD COLUMN alpha_ref uuid REFERENCES alpha (id);
ALTER TABLE gamma
    ADD CONSTRAINT gamma_keeper_fk FOREIGN KEY (delta_id) REFERENCES keeper (id),
    ADD CONSTRAINT gamma_omega_fk FOREIGN KEY (alpha_ref) REFERENCES omega (id);
-- written AFTER the re-creation: this must target the new gamma, not delta
ALTER TABLE keeper ADD COLUMN new_gamma_id uuid REFERENCES gamma (id);
-- a reference added to the renamed table itself
ALTER TABLE delta ADD COLUMN alpha_ref uuid REFERENCES alpha (id);
DROP TABLE beta;
""",
}

_GOOD_WORKFLOW = """
jobs:
  policy:
    if: ${{ !github.event.repository.private }}
    runs-on: ubuntu-latest
    steps:
      - run: |
          set -euo pipefail
          python3 scripts/check-data-architecture.py --self-test
          python3 scripts/check-data-architecture.py --check
  checks:
    needs: [classify, checks-shard, policy]
    steps:
      - name: every shard passed
        env:
          POLICY_RESULT: ${{ needs.policy.result }}
          DOCS_ONLY: ${{ needs.classify.outputs.docs_only }}
        run: |
          set -euo pipefail
          if [ "${POLICY_RESULT}" != "success" ]; then
            echo "::error::policy failed"
            exit 1
          fi
          if [ "${DOCS_ONLY}" = "true" ]; then
            exit 0
          fi
"""


def _fixture_state() -> dict[str, dict]:
    import tempfile

    with tempfile.TemporaryDirectory() as directory:
        files = []
        for name, sql in _FIXTURE_FILES.items():
            path = Path(directory) / name
            path.write_text(sql, encoding="utf-8")
            files.append(path)
        return replay_migrations(files)


def _author_fixture(catalogue: dict) -> None:
    """Fill minimal valid authored metadata into a fixture catalogue."""
    terms: dict[str, dict] = {}
    for entry in catalogue["entities"]:
        entry["definition"] = f"Fixture definition for {entry['table']}."
        entry["glossary_term"] = entry["table"]
        entry["owner"] = "fixture-owner"
        entry["classification"] = "internal"
        entry["retention_class"] = "tenant-lifetime"
        terms.setdefault(
            entry["table"],
            {
                "term": entry["table"],
                "definition": entry["definition"],
                "owner": "fixture-owner",
                "steward": "fixture-steward",
            },
        )
        for column in entry["columns"]:
            term = f"{entry['table']}.{column['name']}"
            column["definition"] = f"Fixture definition for {term}."
            column["glossary_term"] = term
            column["owner"] = "fixture-owner"
            column["classification"] = "internal"
            column["retention_class"] = "tenant-lifetime"
            terms.setdefault(
                term,
                {
                    "term": term,
                    "definition": column["definition"],
                    "owner": "fixture-owner",
                    "steward": "fixture-steward",
                },
            )
    catalogue["glossary"] = list(terms.values())
    catalogue["external_stores"] = [
        {
            "store": store,
            "owner": "fixture-owner",
            "boundary": "fixture boundary",
            "retention_class": "external-policy",
            "access_path": "fixture access",
        }
        for store in REQUIRED_EXTERNAL_STORES
    ]


def _clean_catalogue(state: dict[str, dict]) -> dict:
    catalogue = build_catalogue(state, context_fn=lambda table: "spine")
    for table in catalogue["tenancy_allowlist"]:
        catalogue["tenancy_allowlist"][table] = "fixture: global by design"
    _author_fixture(catalogue)
    return catalogue


def run_self_test() -> int:
    failures: list[str] = []

    def expect(condition: bool, message: str) -> None:
        if condition:
            print(f"ok   {message}")
        else:
            failures.append(message)
            print(f"FAIL {message}")

    state = _fixture_state()
    expect(set(state) == {"alpha", "delta", "gamma", "keeper", "omega"},
           "replay: the current set is alpha, delta, gamma, keeper, omega")
    expect(state["delta"]["created_in"] == "0001_alpha.sql", "replay: the rename keeps created_in")
    expect(state["delta"]["renamed_in"] == "0002_rename.sql", "replay: the rename is recorded")
    expect(state["delta"]["fks"] == ["alpha"], "replay: an ALTER on the renamed table is recorded")
    expect(state["gamma"]["created_in"] == "0002_rename.sql", "replay: the freed name is a new table")
    expect(state["gamma"]["fks"] == ["alpha", "delta", "keeper", "omega"],
           "replay: column-level and multi-FK ALTERs are all recorded")
    expect(state["keeper"]["fks"] == ["alpha", "delta", "gamma"],
           "replay: block comments are stripped, a pre-rename edge follows the rename, a "
           "post-re-creation edge is the new table, and a dollar-quoted body adds no edge")
    dollar_body = (
        "DO $b$\nBEGIN\nPERFORM 1;\n"
        "ALTER TABLE keeper ADD COLUMN ghost uuid REFERENCES omega (id);\nEND\n$b$;"
    )
    expect(len(_statements(dollar_body)) == 1,
           "scanner: a dollar-quoted body is one statement, not a source of edges")
    expect("-- kept" in _strip_comments("$b$\n-- kept\n$b$"),
           "scanner: a dollar-quoted body is not comment-stripped")
    nested = (
        "/* outer /* inner */ ALTER TABLE ghost_table (id uuid) */ "
        "ALTER TABLE keeper ADD COLUMN x uuid;"
    )
    expect("ghost_table" not in _strip_comments(nested),
           "scanner: nested block comments are stripped")
    expect("keeper" in _strip_comments(nested),
           "scanner: text after a nested block comment survives")
    expect(state["alpha"]["rls"] == "force", "replay: FORCE RLS")
    expect("beta" not in state, "replay: a dropped table is gone")
    expect(state["omega"]["rls"] is None, "replay: no RLS statement is recorded as None")
    alpha_columns = {column["name"]: column for column in state["alpha"]["columns"]}
    expect(alpha_columns["id"]["type"] == "uuid" and alpha_columns["id"]["nullable"] is False,
           "columns: PRIMARY KEY is derived as not nullable")
    expect(alpha_columns["id"]["constraints"] == ["primary key"],
           "columns: the primary key constraint is derived")
    expect(alpha_columns["deleted_at"]["nullable"] is True,
           "columns: a nullable column is derived as nullable")
    gamma_columns = {column["name"]: column for column in state["gamma"]["columns"]}
    expect("references alpha(id)" in gamma_columns["alpha_ref"]["constraints"],
           "columns: a column-level REFERENCES is derived on the column")
    expect(lifecycle_class_for(state["alpha"]) == "soft-delete",
           "lifecycle: deleted_at derives soft-delete")
    expect(lifecycle_class_for(state["delta"]) == "mutable",
           "lifecycle: the rename keeps flags and updated_at")
    expect(lifecycle_class_for(state["gamma"]) == "configuration",
           "lifecycle: no timestamps derives configuration")
    expect(lifecycle_class_for(state["omega"]) == "configuration",
           "lifecycle: no timestamps derives configuration")

    catalogue = _clean_catalogue(state)
    expect(catalogue["tenancy_allowlist"].get("omega", "").startswith("fixture"),
           "catalogue: omega is allowlisted")
    expect(catalogue_gaps(catalogue, state) == [], "catalogue: a complete catalogue has no gaps")

    missing = json.loads(json.dumps(catalogue))
    missing["entities"] = [e for e in missing["entities"] if e["table"] != "gamma"]
    gaps = catalogue_gaps(missing, state)
    expect(any("undocumented table `gamma`" in gap for gap in gaps), "refuse: an undocumented table is named")

    stale = json.loads(json.dumps(catalogue))
    stale["entities"].append(
        {"table": "retired_probe", "context": "spine", "created_in": "0001_alpha.sql",
         "tenancy": "force", "lifecycle_class": "mutable", "definition": "fixture",
         "glossary_term": "retired_probe", "owner": "fixture-owner",
         "classification": "internal", "retention_class": "tenant-lifetime",
         "core": False, "notes": "", "relationships": [], "columns": []}
    )
    gaps = catalogue_gaps(stale, state)
    expect(any("stale catalogue entry `retired_probe`" in gap for gap in gaps), "refuse: a stale entry is named")

    blank = json.loads(json.dumps(catalogue))
    for entry in blank["entities"]:
        if entry["table"] == "alpha":
            entry["context"] = "not-a-context"
            entry["lifecycle_class"] = ""
    gaps = catalogue_gaps(blank, state)
    expect(any("`alpha` has context" in gap for gap in gaps), "refuse: an unknown context")
    expect(any("`alpha` has no lifecycle class" in gap for gap in gaps),
           "refuse: a blank lifecycle class")

    undescribed = json.loads(json.dumps(catalogue))
    for entry in undescribed["entities"]:
        if entry["table"] == "alpha":
            entry["columns"] = [c for c in entry["columns"] if c["name"] != "created_at"]
    gaps = catalogue_gaps(undescribed, state)
    expect(any("undescribed column `alpha.created_at`" in gap for gap in gaps),
           "refuse: an undescribed column is named by table and column")

    unglossary = json.loads(json.dumps(catalogue))
    for entry in unglossary["entities"]:
        if entry["table"] == "alpha":
            for column in entry["columns"]:
                if column["name"] == "id":
                    column["definition"] = ""
    gaps = catalogue_gaps(unglossary, state)
    expect(any("undescribed column `alpha.id`" in gap for gap in gaps),
           "refuse: a column with no definition is named")

    duplicate = json.loads(json.dumps(catalogue))
    duplicate["glossary"].append(dict(duplicate["glossary"][0]))
    term = duplicate["glossary"][0]["term"]
    gaps = catalogue_gaps(duplicate, state)
    expect(any(f"duplicate glossary term `{term}`" in gap for gap in gaps),
           "refuse: a duplicate glossary term is named")

    contradict = json.loads(json.dumps(catalogue))
    for entry in contradict["entities"]:
        if entry["table"] == "delta":
            entry["lifecycle_class"] = "append-only"
    gaps = catalogue_gaps(contradict, state)
    expect(
        any("`delta` is declared append-only" in gap and "updated_at" in gap for gap in gaps),
        "refuse: an append-only class contradicting updated_at is refused naming table and column",
    )
    justified = json.loads(json.dumps(contradict))
    for entry in justified["entities"]:
        if entry["table"] == "delta":
            entry["lifecycle_exceptions"] = [
                {"column": "updated_at", "reason": "fixture grant revokes UPDATE"}
            ]
    gaps = catalogue_gaps(justified, state)
    expect(not any("`delta` is declared append-only" in gap for gap in gaps),
           "lifecycle: an authored exception with a reason permits the grant-enforced ledger")

    soft = json.loads(json.dumps(catalogue))
    for entry in soft["entities"]:
        if entry["table"] == "omega":
            entry["lifecycle_class"] = "soft-delete"
    gaps = catalogue_gaps(soft, state)
    expect(any("`omega` is declared soft-delete" in gap and "deleted_at" in gap for gap in gaps),
           "refuse: soft-delete without deleted_at is refused naming the column")

    wrong = json.loads(json.dumps(catalogue))
    for entry in wrong["entities"]:
        if entry["table"] == "alpha":
            entry["tenancy"] = "enabled"
    gaps = catalogue_gaps(wrong, state)
    expect(any("`alpha` tenancy is" in gap for gap in gaps), "refuse: a tenancy disagreement")

    unexplained = json.loads(json.dumps(catalogue))
    unexplained["tenancy_allowlist"].pop("omega", None)
    gaps = catalogue_gaps(unexplained, state)
    expect(any("`omega` has no RLS statement and no tenancy_allowlist reason" in gap for gap in gaps),
           "refuse: a no-RLS table without a reason")

    allowlisted = json.loads(json.dumps(catalogue))
    allowlisted["tenancy_allowlist"]["alpha"] = "fixture: wrong"
    gaps = catalogue_gaps(allowlisted, state)
    expect(any("tenancy_allowlist names `alpha`" in gap for gap in gaps),
           "refuse: an allowlisted table that carries RLS")

    no_owner = json.loads(json.dumps(catalogue))
    for entry in no_owner["external_stores"]:
        if entry["store"] == "strata":
            entry["owner"] = ""
    gaps = catalogue_gaps(no_owner, state)
    expect(any("external store `strata` has no owner" in gap for gap in gaps),
           "refuse: an external store missing its owner is refused by name")
    no_store = json.loads(json.dumps(catalogue))
    no_store["external_stores"] = [
        entry for entry in no_store["external_stores"] if entry["store"] != "minio"
    ]
    gaps = catalogue_gaps(no_store, state)
    expect(any("`minio`" in gap for gap in gaps), "refuse: a missing required store is named")
    uncatalogued = json.loads(json.dumps(catalogue))
    gaps = catalogue_gaps(uncatalogued, state, discovered_stores=["apps/extra"])
    expect(any("uncatalogued external store `apps/extra`" in gap for gap in gaps),
           "refuse: an uncatalogued external store is named")

    document = f"# fixture\n\n{render_section(catalogue)}\n"
    erd = render_erd(catalogue)
    expect(generated_gaps(catalogue, document, erd) == [], "generated: matching output has no gaps")
    expect(
        any("stale" in gap for gap in generated_gaps(catalogue, document.replace("alpha", "alphx"), erd)),
        "generated: a hand edit to the section is refused",
    )
    expect(
        any("stale" in gap for gap in generated_gaps(catalogue, document, erd.replace("erDiagram", "erDiagramX"))),
        "generated: a hand edit to the ERD is refused",
    )
    expect(generated_gaps(catalogue, None, erd), "generated: a missing document is refused")
    page = f"const SOURCES = {{\n{render_js_source(erd)}\n}};\n"
    expect(page_gaps(page, erd) == [], "generated: the page source matches its ERD")
    expect(page_gaps(page.replace("erDiagram", "erDiagramX"), erd),
           "generated: a stale page source is refused")
    expect(page_gaps("const SOURCES = {};", erd), "generated: a page without the block is refused")

    expect(check_wiring_text(_GOOD_WORKFLOW) == [], "wiring: a correct block has no gaps")
    expect(check_wiring_text(_GOOD_WORKFLOW.replace("policy]", "]")),
           "wiring: a missing needs entry is refused")
    expect(check_wiring_text(_GOOD_WORKFLOW.replace("--self-test", "--wrong")),
           "wiring: a missing --self-test is refused")
    expect(
        check_wiring_text(
            _GOOD_WORKFLOW.replace(
                '    if: ${{ !github.event.repository.private }}',
                '    if: ${{ !github.event.repository.private }}\n    paths: ["docs/**"]',
            )
        ),
        "wiring: a path filter is refused",
    )
    swapped = _GOOD_WORKFLOW.replace(
        '          if [ "${POLICY_RESULT}" != "success" ]; then\n'
        '            echo "::error::policy failed"\n'
        '            exit 1\n'
        '          fi\n'
        '          if [ "${DOCS_ONLY}" = "true" ]; then\n'
        '            exit 0\n'
        '          fi\n',
        '          if [ "${DOCS_ONLY}" = "true" ]; then\n'
        '            exit 0\n'
        '          fi\n'
        '          if [ "${POLICY_RESULT}" != "success" ]; then\n'
        '            exit 1\n'
        '          fi\n',
    )
    expect(
        any("after the docs-only short-circuit" in gap for gap in check_wiring_text(swapped)),
        "wiring: a check after the docs-only short-circuit is refused",
    )

    if failures:
        print(f"self-test: {len(failures)} failure(s)", file=sys.stderr)
        return 1
    print("self-test: all cases pass")
    return 0


def run_wiring(root: Path) -> int:
    path = root / WORKFLOW.relative_to(ROOT)
    if not path.exists():
        print(f"FAIL: {path} is missing", file=sys.stderr)
        return 1
    gaps = check_wiring_text(path.read_text(encoding="utf-8"))
    if gaps:
        for gap in gaps:
            print(f"FAIL: {gap}", file=sys.stderr)
        return 1
    print("wiring: policy is required, path-free and read before the docs-only exit")
    return 0


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--check", action="store_true", help="fail on any drift")
    group.add_argument("--write", action="store_true", help="regenerate the derived artefacts")
    group.add_argument("--self-test", action="store_true", help="fixtures only")
    group.add_argument("--wiring", action="store_true", help="prove the CI wiring block")
    group.add_argument("--dump", action="store_true", help=argparse.SUPPRESS)
    parser.add_argument(
        "--root",
        type=Path,
        default=ROOT,
        help="checkout or fixture root to read (default: this repository)",
    )
    args = parser.parse_args(argv)
    root = args.root.resolve()

    if args.dump:
        state = replay_migrations(sorted((root / "migrations").glob("*.sql")))
        for name in sorted(state):
            entry = state[name]
            print(
                f"{name}\t{entry['created_in']}\t{entry['rls'] or 'none'}\t"
                f"{','.join(entry['fks']) or '-'}\t{len(entry['columns'])}"
            )
        print(f"# {len(state)} tables", file=sys.stderr)
        return 0
    if args.self_test:
        return run_self_test()
    if args.write:
        return run_write(root)
    if args.wiring:
        return run_wiring(root)
    return run_check(root)


if __name__ == "__main__":
    sys.exit(main())
