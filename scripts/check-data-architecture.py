#!/usr/bin/env python3
"""check-data-architecture.py — conveyor's data model is catalogued and cannot drift.

WHY THIS FILE EXISTS
--------------------
`docs/design/architecture/data-entities.json` is the canonical catalogue of every table the
conveyor record DB persists. It is derived from `migrations/*.sql`, not hand-typed: a replay of
the migrations in filename order applies CREATE TABLE, ALTER TABLE ... RENAME TO, DROP TABLE,
the RLS statements and the foreign keys. The catalogue authors only what the SQL cannot say —
the bounded context, the lifecycle note, the core flag — and the generated Markdown catalogue and
the canonical ERD are written from it by `--write`.

    --check      fail, naming the defect, when the catalogue and the migrations disagree or the
                 generated output is stale. Never renders (mmdc is a local step).
    --write      derive the live table set, merge it into the catalogue (authored fields are
                 preserved), then regenerate the Markdown section and the ERD.
    --self-test  fixtures for the replay and every refusal; no repository files are read.
    --wiring     prove the required `delivery-governance` block and the `checks` dependency.
    --dump       print the derived table set (diagnostics).

The drift gate runs in `scripts/ci/design-pack.sh` (the one local/CI command list) and in the
required `delivery-governance` job of `.github/workflows/ci-public.yml`.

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

SCHEMA = "data-entities/v1"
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
     r"^quality_evaluation$|^governance_body$|^governed_asset$|^revision$|^trace_link$|^view_",
     "architecture"),
    (r"^benefit_", "benefits"),
    (r"^kata", "kata"),
    (r"^benchmark_", "benchmark"),
    (r"^eval", "eval"),
    (r"^app_licence$|^commercial_price$", "licensing"),
    (r"^tool|^toolkit$|^prompt|^laya_inference_config$|^inference_call$|^runner_|"
     r"^tenant_inference_endpoint$|^capability|^work_package_memory$", "inference"),
    (r"^card|^board|^list$|^label$|^comment$|^custom_field|^run$|^run_step$|^run_annotation$|"
     r"^run_nudge$|^process|^workflow$|^task|^conversation|^interaction_dispatch$", "work"),
    (r"^portfolio$|^programme|^project$|^project_|^development_|^wbs_node$|^work_package_spec$|"
     r"^stakeholder_profile$|^lesson$|^proof$|^proof_policy$|^repository$|^record_|"
     r"^value_stream$|^team$|^tranche_team$|^business_capability$|^epic$|^feature$|"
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
    # #2377 U3/U2: the book campaign's campaign records (editions, tokens, requests, coaching),
    # the lead-capture ledger and the site publish ledger are work records; the M365 sender,
    # suppression list and send ledger are delivery facts alongside `message`/`delivery`.
    (r"^book_", "work"),
    (r"^lead_capture$", "work"),
    (r"^site_publish$", "knowledge"),
    (r"^email_", "spine"),
    (r"^document$|^authoring_|^knowledge_retrieval$|^procedure$|^source$|^source_", "knowledge"),
    (r"^tenant$|^tenant_|^app_user$|^platform_admin$|^invite$|^membership$|^secret$|"
     r"^host_registry$|^audit_event$|^event$|^message$|^delivery$|^idempotency_key$|"
     r"^webhook_subscription$|^action_|^async_invocation$|^approval|^decision|^gate_refusal$|"
     r"^gate_kind$|^channel_|^catalogue_entry$|^schedule$", "spine"),
]

# A name whose owning context the prefix rules cannot see (the rule list stays declarative).
CONTEXT_OVERRIDES = {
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


_CREATE_RE = re.compile(
    r"^CREATE\s+TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?([a-z_][a-z0-9_]*)\s*\(", re.I
)
_RENAME_RE = re.compile(
    r"^ALTER\s+TABLE\s+(?:IF\s+EXISTS\s+)?([a-z_][a-z0-9_]*)\s+RENAME\s+TO\s+([a-z_][a-z0-9_]*)",
    re.I,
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


def _rls_state(mode: str) -> str:
    mode = re.sub(r"\s+", " ", mode.lower())
    return {"force": "force", "no force": "enabled", "enable": "enabled"}.get(mode, "none")


def _link(entities: dict[int, dict], name_to_id: dict[str, int], source: int, target: str) -> None:
    """Resolve a foreign key to the target's identity AT THIS STATEMENT.

    A reference written before a rename follows the table to its new name; a reference written
    after a freed name was re-created targets the new table. Resolving through a final rename
    map (this file's first version) turned every later `REFERENCES procedure` into `process` —
    the SOP edge `kata` and `process_step` actually carry.
    """
    target_id = name_to_id.get(target)
    if target_id is None:
        entities[source]["pending"].append(target)
    else:
        entities[source]["fks"].append(target_id)


def replay_migrations(files: list[Path]) -> dict[str, dict]:
    """The current table set: table -> {created_in, renamed_in, rls, fks, flags}.

    Statements are applied in file order and then in text order, and tables are tracked by
    identity: a RENAME moves the identity, and a later CREATE of the freed name starts a new
    one. 0035 does exactly that with `procedure` (renamed to `process`, then re-created as the
    SOP), and 0067/0035 reference the SOP afterwards.
    """
    entities: dict[int, dict] = {}
    name_to_id: dict[str, int] = {}
    next_id = 0
    for path in files:
        for statement in _statements(_strip_comments(path.read_text(encoding="utf-8"))):
            match = _CREATE_RE.match(statement)
            if match:
                name = match.group(1).lower()
                body = statement[match.end() :]
                ident = next_id
                next_id += 1
                entities[ident] = {
                    "name": name,
                    "created_in": path.name,
                    "renamed_in": None,
                    "rls": None,
                    "fks": [],
                    "pending": [],
                    "soft_delete": bool(re.search(r"\bdeleted_at\b", body)),
                    "updated": bool(re.search(r"\bupdated_at\b", body)),
                    "created": bool(re.search(r"\bcreated_at\b", body)),
                }
                name_to_id[name] = ident
                for target in _REFERENCE_RE.findall(body):
                    _link(entities, name_to_id, ident, target.lower())
                continue
            match = _RENAME_RE.match(statement)
            if match:
                old, new = match.group(1).lower(), match.group(2).lower()
                ident = name_to_id.pop(old, None)
                if ident is not None:
                    entities[ident]["name"] = new
                    entities[ident]["renamed_in"] = path.name
                    name_to_id[new] = ident
                continue
            match = _DROP_RE.match(statement)
            if match:
                ident = name_to_id.pop(match.group(1).lower(), None)
                if ident is not None:
                    entities.pop(ident, None)
                continue
            match = _RLS_RE.match(statement)
            if match:
                ident = name_to_id.get(match.group(1).lower())
                if ident is not None:
                    entities[ident]["rls"] = _rls_state(match.group(2))
                continue
            match = _ALTER_TABLE_RE.match(statement)
            if match:
                ident = name_to_id.get(match.group(1).lower())
                if ident is not None:
                    # Every REFERENCES in the statement belongs to this table: a column-level
                    # `ADD COLUMN … REFERENCES` has no FOREIGN KEY keyword, and one ALTER can
                    # carry several constraints.
                    for target in _REFERENCE_RE.findall(statement):
                        _link(entities, name_to_id, ident, target.lower())
    state: dict[str, dict] = {}
    for entry in entities.values():
        targets = {
            entities[target_id]["name"]
            for target_id in entry["fks"]
            if target_id in entities
        }
        for name in entry["pending"]:
            target_id = name_to_id.get(name)
            if target_id is not None and target_id in entities:
                targets.add(entities[target_id]["name"])
        state[entry["name"]] = {
            "created_in": entry["created_in"],
            "renamed_in": entry["renamed_in"],
            "rls": entry["rls"],
            "fks": sorted(targets),
            "soft_delete": entry["soft_delete"],
            "updated": entry["updated"],
            "created": entry["created"],
        }
    return state


# ── the catalogue as data ─────────────────────────────────────────────────────────────────────


def context_for(table: str) -> str:
    if table in CONTEXT_OVERRIDES:
        return CONTEXT_OVERRIDES[table]
    for pattern, context in CONTEXT_RULES:
        if re.search(pattern, table):
            return context
    raise KeyError(f"no bounded-context rule matches table {table!r}")


def lifecycle_for(meta: dict) -> str:
    if meta.get("soft_delete"):
        return "soft-delete (deleted_at)"
    if meta.get("updated"):
        return "mutable (updated in place)"
    if meta.get("created"):
        return "append-only (created, never updated)"
    return "mutable"


def _relationships(meta: dict) -> list[dict]:
    return [{"to": target, "kind": "foreign_key"} for target in meta["fks"]]


def build_catalogue(
    current: dict[str, dict], existing: dict | None = None, context_fn=context_for
) -> dict:
    """Merge the derived facts into the catalogue, preserving every authored field."""
    previous = {entry["table"]: entry for entry in (existing or {}).get("entities", [])}
    previous_allow = (existing or {}).get("tenancy_allowlist", {})
    entities = []
    for table in sorted(current):
        meta = current[table]
        old = previous.get(table, {})
        entry = {
            "table": table,
            "context": old.get("context") or context_fn(table),
            "created_in": meta["created_in"],
            "tenancy": meta["rls"] or "none",
            "lifecycle": old.get("lifecycle") or lifecycle_for(meta),
            "core": bool(old.get("core", False)),
            "notes": old.get("notes", ""),
            "relationships": _relationships(meta),
        }
        if meta.get("renamed_in"):
            entry["renamed_in"] = meta["renamed_in"]
        entities.append(entry)
    allowlist = {}
    for table in sorted(current):
        if (current[table]["rls"] or "none") == "none":
            allowlist[table] = previous_allow.get(table) or TENANCY_REASONS.get(table, "")
    return {
        "schema_version": SCHEMA,
        "contexts": dict(CONTEXTS),
        "tenancy_allowlist": allowlist,
        "entities": entities,
    }


def catalogue_gaps(catalogue: dict, current: dict[str, dict]) -> list[str]:
    """Every disagreement between the catalogue and the migrations, named one by one."""
    gaps: list[str] = []
    if catalogue.get("schema_version") != SCHEMA:
        gaps.append(f"`schema_version` is not {SCHEMA!r}")
    contexts = catalogue.get("contexts") or {}
    for name in CONTEXTS:
        if name not in contexts:
            gaps.append(f"the contexts enum omits `{name}`")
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
        gaps.append(f"undocumented table `{table}`: it exists in migrations/*.sql but not in the catalogue")
    for table in sorted(set(by_table) - set(current)):
        gaps.append(f"stale catalogue entry `{table}`: no migration defines it any more")
    for table in sorted(set(current) & set(by_table)):
        entry = by_table[table]
        meta = current[table]
        if entry.get("context") not in contexts:
            gaps.append(f"`{table}` has context {entry.get('context')!r}, not one of the catalogue's contexts")
        if not str(entry.get("lifecycle", "")).strip():
            gaps.append(f"`{table}` has no lifecycle note")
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
    lines = [
        BEGIN,
        "",
        f"{len(entries)} tables in {len(by_context)} bounded contexts; {core} core entities.",
        "",
        "| Table | Context | Tenancy | Lifecycle | Created in |",
        "|---|---|---|---|---|",
    ]
    for entry in sorted(entries, key=lambda item: (item["context"], item["table"])):
        lines.append(
            f"| `{entry['table']}` | {entry['context']} | {entry['tenancy']} | "
            f"{entry['lifecycle']} | `{entry['created_in']}` |"
        )
    lines += ["", END]
    return "\n".join(lines)


def render_erd(catalogue: dict) -> str:
    entities = catalogue.get("entities") or []
    by_table = {entry["table"]: entry for entry in entities}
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
    gaps = catalogue_gaps(catalogue, current)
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
    print(
        f"data architecture: {len(current)} tables, {core} core, "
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


def _clean_catalogue(state: dict[str, dict]) -> dict:
    catalogue = build_catalogue(state, context_fn=lambda table: "spine")
    for table in catalogue["tenancy_allowlist"]:
        catalogue["tenancy_allowlist"][table] = "fixture: global by design"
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
    expect(lifecycle_for(state["alpha"]) == "soft-delete (deleted_at)", "lifecycle: deleted_at is soft-delete")
    expect(lifecycle_for(state["gamma"]) == "mutable", "lifecycle: no timestamps is mutable")
    expect(lifecycle_for(state["delta"]) == "mutable (updated in place)", "lifecycle: the rename keeps flags")

    catalogue = _clean_catalogue(state)
    expect(catalogue["tenancy_allowlist"].get("omega", "").startswith("fixture"), "catalogue: omega is allowlisted")
    expect(catalogue_gaps(catalogue, state) == [], "catalogue: a complete catalogue has no gaps")

    missing = json.loads(json.dumps(catalogue))
    missing["entities"] = [e for e in missing["entities"] if e["table"] != "gamma"]
    gaps = catalogue_gaps(missing, state)
    expect(any("undocumented table `gamma`" in gap for gap in gaps), "refuse: an undocumented table is named")

    stale = json.loads(json.dumps(catalogue))
    stale["entities"].append(
        {"table": "retired_probe", "context": "spine", "created_in": "0001_alpha.sql",
         "tenancy": "force", "lifecycle": "mutable", "core": False, "notes": "",
         "relationships": []}
    )
    gaps = catalogue_gaps(stale, state)
    expect(any("stale catalogue entry `retired_probe`" in gap for gap in gaps), "refuse: a stale entry is named")

    blank = json.loads(json.dumps(catalogue))
    for entry in blank["entities"]:
        if entry["table"] == "alpha":
            entry["context"] = "not-a-context"
            entry["lifecycle"] = ""
    gaps = catalogue_gaps(blank, state)
    expect(any("`alpha` has context" in gap for gap in gaps), "refuse: an unknown context")
    expect(any("`alpha` has no lifecycle note" in gap for gap in gaps), "refuse: a blank lifecycle")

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
    args = parser.parse_args(argv)
    root = ROOT

    if args.dump:
        state = replay_migrations(sorted((root / "migrations").glob("*.sql")))
        for name in sorted(state):
            entry = state[name]
            print(
                f"{name}\t{entry['created_in']}\t{entry['rls'] or 'none'}\t"
                f"{','.join(entry['fks']) or '-'}"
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
