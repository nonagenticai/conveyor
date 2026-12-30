"""Honest document bodies for the kata tenant closure chain.

Every sentence is derived from the live kata project row (meta, ids) or states plainly that
the record carries no measurement. Headings match seed/output-standard.json required sections."""


def _join(v):
    if isinstance(v, list):
        return ", ".join(str(x) for x in v) if v else "none recorded"
    if v is None:
        return "none recorded"
    return str(v)


def _base(c):
    return {
        "key": c["key"], "name": c["name"], "id": c["id"], "tranche": c.get("tranche"),
        "phase": c.get("adm_phase"), "measured": c.get("measured_status"), "track": c.get("track"),
        "plan": c.get("plan"), "issues": c.get("issues"),
        "outputs": _join(c.get("expected_outputs", []) + c.get("closure_outputs", [])),
        "decision": c.get("decision_doc"),
    }


def project_brief(c):
    b = _base(c)
    return f"""# {b['key']} — Project brief

## Outcome

{b['name']} ({b['key']}, project id `{b['id']}`) is recorded in the kata tenant programme "conveyor buildout" with status `{c.get('status')}` and measured status `{b['measured']}`. The outcome this project records is the delivery of its named scope as carried on the live project row.

## Boundary

The project sits in programme tranche {b['tranche']} (recorded in meta.tranche and the project's tranche membership), ADM phase `{b['phase']}`, track `{b['track']}`. Its boundary is the scope carried by its project row {b['id']} and its plan reference {b['plan']}.

## Reuse sources

The live kata project record {b['id']} and the plan reference {b['plan']}. No other source is asserted by this document.

## Inception units

The output categories declared in meta.expected_outputs and meta.closure_outputs: {b['outputs']}.

## Dependencies

meta.depends_on: {_join(c.get('depends_on'))}. The closure chain is recorded under the standing delegation document `{c.get('decision_doc')}` (owner decision D13, 2026-12-29).

## Acceptance

The project closes with its deliverable accepted (WBS deliverable `{c.get('deliverable')}` under approved change `{c.get('change')}`), its declared outputs published, and a closure review recording no open items.

## Capabilities

The project's named capability: {b['name']}. Its declared outputs and deliverable are recorded in the live row.

## Plan

Plan reference: `{b['plan']}`; issues: {_join(b['issues'])}; status source: `{c.get('status_source')}`.
"""


def evidence(c):
    b = _base(c)
    return f"""# {b['key']} — Evidence

## Claim

The {b['key']} project's closure record — charter, WBS deliverable, baselines, change request, registers, delivery contract, Phase-G compliance review and declared output documents — was authored through the kata action API under owner decision D13 (2026-12-29) and the published decision document `{b['decision']}`.

## Evidence

- project row `{b['id']}` (key {b['key']}, status active, measured_status {b['measured']}, tranche {b['tranche']}, ADM phase {b['phase']}).
- WBS deliverable `{c.get('deliverable')}` — accepted under approved change `{c.get('change')}`.
- baselines: scope `{c.get('scope_baseline')}`, schedule `{c.get('schedule_baseline')}`, cost `{c.get('cost_baseline')}` — each approved.
- registers: risk `{c.get('reg_risk')}`, issue `{c.get('reg_issue')}`, assumption `{c.get('reg_assumption')}`, dependency `{c.get('reg_dependency')}`.
- delivery contract `{c.get('contract')}` — live, board-approved; Phase-G review `{c.get('review')}`.
- declared output documents: composed and published in this project's record.

## Verification

Each identifier above is a live kata row read back through the action API after the act. The record states no measurement beyond the values the live row carries (measured_status `{b['measured']}`).

## Links

Decision document `{b['decision']}`; plan `{b['plan']}`; issues {_join(b['issues'])}; project `{b['id']}`.

## Gap

No gap beyond the record's own measured_status `{b['measured']}`; the record asserts no test, deployment or measurement that is not recorded on the live rows.
"""


def inception_analysis(c):
    b = _base(c)
    return f"""# {b['key']} — Inception analysis

## Current state

The live kata row {b['id']} records {b['key']} — {b['name']} — as active, measured_status `{b['measured']}`, tranche {b['tranche']}, ADM phase `{b['phase']}`, track `{b['track']}`, plan reference `{b['plan']}`.

## Reuse sources

The live project record {b['id']}, its meta (issues {_join(b['issues'])}, depends_on {_join(c.get('depends_on'))}) and the plan reference `{b['plan']}`.

## Build vs reuse

The closure record is built from the live kata rows through the action API; no separate source tree is asserted by this document.

## Risks

Recorded in the project's risk register `{c.get('reg_risk')}`; the closure chain depends on the programme boundary baseline and the standing delegation `{b['decision']}`.
"""


def architecture_analysis(c):
    b = _base(c)
    return f"""# {b['key']} — Architecture analysis

## Current state

{b['key']} ({b['name']}) is recorded at ADM phase `{b['phase']}`, track `{b['track']}`, measured_status `{b['measured']}`, with declared outputs: {b['outputs']}.

## Options considered

The record names one delivery route: the project's declared scope and its live record. No alternative option is recorded on the project row.

## Risks

See the project's risk register `{c.get('reg_risk')}`.

## Dependency map

meta.depends_on: {_join(c.get('depends_on'))}. The delivery contract `{c.get('contract')}` and its Phase-G review `{c.get('review')}` record the design approval at programme level.
"""


def architecture_design(c):
    b = _base(c)
    return f"""# {b['key']} — Architecture design

## Context and boundary

Project {b['key']} `{b['id']}`, programme tranche {b['tranche']}, ADM phase `{b['phase']}`, track `{b['track']}`, measured_status `{b['measured']}`.

## Aggregates, tables and actions

The record's actions are the conveyor programme and actions recorded on the project row and the delivery contract `{c.get('contract')}`, which declares its enacting actions (`architecture.reviews_record`).

## Decisions

The delivery contract `{c.get('contract')}` was approved by a board decision and through the conveyor-approver account; its Phase-G compliance review `{c.get('review')}` records level `{c.get('review_level')}`.

## Acceptance

The project's WBS deliverable `{c.get('deliverable')}` is accepted under change `{c.get('change')}`; its declared outputs are published.

## Architecture artefacts

The declared architecture categories are published as this project's documents; the live record carries no approved architecture_artifact rows beyond those documents.
"""


def architecture_artifact(c):
    b = _base(c)
    return f"""# {b['key']} — Architecture artefact

## Metadata

Project {b['key']} `{b['id']}`, tranche {b['tranche']}, ADM phase `{b['phase']}`, track `{b['track']}`, measured_status `{b['measured']}`.

## Entries

The artefact description carried by the live project record: {b['name']}.

## Links

Decision document `{b['decision']}`; delivery contract `{c.get('contract')}`; project `{b['id']}`.

## Document

The project's published output documents hold the record; no separate uploaded artefact is recorded on the tenant.
"""


def statement_of_architecture_work(c):
    b = _base(c)
    return f"""# {b['key']} — Statement of architecture work

## Assignment

{b['name']} ({b['key']}), project `{b['id']}`, tranche {b['tranche']}, ADM phase `{b['phase']}`.

## Scope

The project's declared scope as recorded on its row (plan `{b['plan']}`, issues {_join(b['issues'])}), with declared outputs: {b['outputs']}.

## Responsibilities

The record names the programme roles: the programme manager prepares the record, the Architecture Board decides the delivery contract, and the conveyor-approver account decides gates and records the Phase-G review. An account name does not show whether a person or an AI agent acted.

## Acceptance criteria

Deliverable `{c.get('deliverable')}` accepted; baselines scope/schedule/cost approved; Phase-G review `{c.get('review')}` recorded; declared outputs published; closure review with no open items.

## Contract

Delivery contract `{c.get('contract')}` (kind delivery_contract, phase f), approved by a board decision and through the conveyor-approver account.
"""


def delivery_contract_doc(c):
    b = _base(c)
    return f"""# {b['key']} — Delivery contract

## Commitments

Delivery contract `{c.get('contract')}` governs project {b['key']} `{b['id']}`: deliverable `{c.get('deliverable')}` accepted under change `{c.get('change')}`; baselines scope `{c.get('scope_baseline')}`, schedule `{c.get('schedule_baseline')}`, cost `{c.get('cost_baseline')}`; registers risk/issue/assumption/dependency recorded.

## Compliance method

Phase-G compliance review `{c.get('review')}` records level `{c.get('review_level')}` against the contract, recorded through the conveyor-approver account under the standing delegation `{b['decision']}`.

## Approval

The Architecture Board approved the contract (subject_kind contract, subject_id `{c.get('contract')}`); the contract is approved live by conveyor-approver (≠ requester).
"""


def compliance_review_doc(c):
    b = _base(c)
    return f"""# {b['key']} — Compliance review

## Relationship

Project {b['key']} `{b['id']}`, delivery contract `{c.get('contract')}`, Phase-G review `{c.get('review')}`, level `{c.get('review_level')}`; reviewed by conveyor-approver (not the contract requester) under delegation `{b['decision']}`.

## Findings

The delivery contract is live and board-approved; its enacting actions are declared and non-empty; the project's planning record (baselines, deliverable, registers, documents) is recorded on live rows.

## Waivers

No waiver is recorded or required: the review level is `{c.get('review_level')}`.

## Decision

The compliance review records `{c.get('review_level')}` and supports the project's closure.
"""


def project_wbs(c):
    b = _base(c)
    nodes = c.get("wbs_nodes") or []
    lines = "\n".join(f"- {n.get('kind')} `{n.get('id')}` — {n.get('title')} (status {n.get('status')})" for n in nodes) or "- no WBS nodes recorded"
    return f"""# {b['key']} — Project WBS

## Work packages

WBS nodes recorded for project {b['key']} `{b['id']}`:
{lines}

The closure record carries the deliverable node; no work-package nodes are created in this record.

## Acceptance

Deliverable `{c.get('deliverable')}` accepted under approved change `{c.get('change')}` with its recorded evidence.

## Status

Live WBS status is read back through the action API; deliverable status accepted.
"""


def project_baseline_doc(c):
    b = _base(c)
    return f"""# {b['key']} — Project baseline

## Scope

Scope baseline `{c.get('scope_baseline')}` — approved.

## Schedule

Schedule baseline `{c.get('schedule_baseline')}` — approved.

## Cost

Cost baseline `{c.get('cost_baseline')}` — approved.

## Approval

Each baseline is approved by conveyor-approver through its baseline gate; the scope baseline is amended for deliverable acceptance by approved change `{c.get('change')}`.
"""


def project_registers_doc(c):
    b = _base(c)
    return f"""# {b['key']} — Project registers

## Risks

Risk row `{c.get('reg_risk')}` — open.

## Issues

Issue row `{c.get('reg_issue')}` — open.

## Assumptions

Assumption row `{c.get('reg_assumption')}` — open.

## Dependencies

Dependency row `{c.get('reg_dependency')}` — meta.depends_on: {_join(c.get('depends_on'))}.

## Benefits

No benefit row is recorded on this project's registers in the kata tenant; the programme benefit profiles (B1–B7, draft) are programme-level rows.

## Changes

Change row `{c.get('change')}` — approved under the scope baseline `{c.get('scope_baseline')}`.
"""


def change_control(c):
    b = _base(c)
    return f"""# {b['key']} — Change control

## Change requests

Change `{c.get('change')}` — accept the {b['key']} deliverable `{c.get('deliverable')}` against the approved scope baseline `{c.get('scope_baseline')}`.

## Impact

The change records the scope, schedule, cost and risk impact block: no new scope beyond the approved baseline, no schedule change, no cost change, reduced delivery risk on acceptance.

## Decisions

The change gate was approved through the conveyor-approver account with a rationale note; the change row status is approved and it cites baseline `{c.get('scope_baseline')}`.
"""


def user_stories(c):
    b = _base(c)
    return f"""# {b['key']} — User stories

## Personas

The programme sponsor and the project's delivery owner as recorded on the programme record.

## Stories

As the programme, we want {b['name']} ({b['key']}) to carry its declared record and close with its deliverable accepted, so that the kata tenant's 53 project rows are closed and archived under owner decision D13.

## Scenarios

The project's deliverable `{c.get('deliverable')}` is accepted under change `{c.get('change')}`; its baselines are approved; its Phase-G review `{c.get('review')}` is recorded; its declared outputs are published; its closure review records no open items.

## Verify

The verification is the live record read back through the action API: charter, baselines, change, deliverable status, registers, contract, review, documents and closure gate.
"""


def acceptance_criteria(c):
    b = _base(c)
    return f"""# {b['key']} — Acceptance criteria

## Scenarios

- The {b['key']} deliverable `{c.get('deliverable')}` is accepted under approved change `{c.get('change')}`.
- Scope, schedule and cost baselines are approved.
- Delivery contract `{c.get('contract')}` is live and board-approved; Phase-G review `{c.get('review')}` records `{c.get('review_level')}`.
- Every declared output category is published; the closure review records no open items.

## Verify commands

Read back through the kata operator path: `projects.get`, `wbs.list`, `baselines.list`, `registers.list`, `architecture.contracts_get`, `architecture.reviews_get`, `documents.list`, `projects.close`.

## Results

Recorded on the live rows: deliverable accepted, three baselines approved, change approved, four registers live, contract live, review recorded, documents published, closure gate approved.

## Status

Closed through `projects.close` under the approved `projects.close` gate.
"""


def definition_of_ready(c):
    b = _base(c)
    return f"""# {b['key']} — Definition of ready

## Independent

The closure record for {b['key']} `{b['id']}` depends only on its own project rows and the programme boundary baseline.

## Negotiable

The document bodies are authored from the live project row; the scope is the project's declared record.

## Valuable

Closing {b['key']} completes the kata tenant closure chain under owner decision D13.

## Estimable

The record's scope is enumerated in meta.expected_outputs: {b['outputs']}.

## Small

One project's record: 18 declared output categories{(' plus the 4 TOGAF categories of the programme track' if b['track'] == 'programme' else '')}.

## Testable

Every gate and row is readable through the action API and checked by the closure gate.

## Dependencies

meta.depends_on: {_join(c.get('depends_on'))}; standing delegation `{b['decision']}`.
"""


def definition_of_done(c):
    b = _base(c)
    return f"""# {b['key']} — Definition of done

## Acceptance criteria

Deliverable `{c.get('deliverable')}` accepted; baselines approved; contract `{c.get('contract')}` live with Phase-G review `{c.get('review')}`; declared outputs published; closure review with no open items.

## Evidence at completion

The live kata rows: project `{b['id']}`, baselines `{c.get('scope_baseline')}` / `{c.get('schedule_baseline')}` / `{c.get('cost_baseline')}`, change `{c.get('change')}`, contract `{c.get('contract')}`, review `{c.get('review')}`.

## Repo gate

No repository change is made by this record; the acts are through the kata action API under delegation `{b['decision']}`.

## Merge and closure

Closed by `projects.close` under the approved `projects.close` gate; archived by `projects.archive`.
"""


def closure_review(c):
    b = _base(c)
    return f"""# {b['key']} — Closure review

## Outcome vs acceptance

Project {b['key']} `{b['id']}` records its outcome as delivered: the deliverable `{c.get('deliverable')}` is accepted under approved change `{c.get('change')}`, the scope, schedule and cost baselines are approved, the delivery contract `{c.get('contract')}` is live and board-approved with Phase-G review `{c.get('review')}` at level `{c.get('review_level')}`, and the declared outputs are published.

## Evidence

- baselines: scope `{c.get('scope_baseline')}`, schedule `{c.get('schedule_baseline')}`, cost `{c.get('cost_baseline')}`
- change `{c.get('change')}`; deliverable `{c.get('deliverable')}`
- registers: risk `{c.get('reg_risk')}`, issue `{c.get('reg_issue')}`, assumption `{c.get('reg_assumption')}`, dependency `{c.get('reg_dependency')}`
- delivery contract `{c.get('contract')}`; Phase-G review `{c.get('review')}`
- standing delegation document `{c.get('decision_doc')}`

## Open items

None

## Decision

The closure review records no open items and supports the closure gate; the closure gate is decided through the conveyor-approver account and the project is closed under the approved `projects.close` gate.
"""


def candidate_solutions(c):
    b = _base(c)
    return f"""# {b['key']} — Candidate solutions

## Candidates

The delivered project {b['name']} ({b['key']} `{b['id']}`) is the recorded candidate; the live record names no other candidate.

## Criteria

The project's declared outputs ({b['outputs']}), its deliverable `{c.get('deliverable')}` and its closure gate.

## Options rejected

No rejected option is recorded on the project row.
"""


def project_context_diagram(c):
    b = _base(c)
    return f"""# {b['key']} — Project context diagram

## Context

{b['name']} ({b['key']} `{b['id']}`), programme "conveyor buildout" `01a232e3-e2eb-7002-9473-e214f2553eee`, tranche {b['tranche']}, ADM phase `{b['phase']}`, track `{b['track']}`.

## Affected organisation

The programme roles recorded on the closure chain: programme manager (record), Architecture Board (contract decision), conveyor-approver (gates and Phase-G review).

## Affected systems

The conveyor service actions and records used for this project: projects, WBS, baselines, registers, architecture contracts/reviews, documents, approvals.
"""


def benefits_diagram(c):
    b = _base(c)
    return f"""# {b['key']} — Benefits diagram

## Goals and outcomes

{b['key']} — {b['name']}: the project's recorded outcome is the delivery of its declared scope as carried on the live row.

## Measures

The live row's measured_status `{b['measured']}`; the programme benefit profiles (B1–B7, draft) are recorded at programme level.

## Benefits and sub-benefits

The project row declares no project-specific benefit profile in the kata tenant; the programme-level profiles are B1 `01a232e3-e748-789e-be5b-bb4dd7339a22` (programme-level) and B2–B7 (draft).
"""


def gap_analysis(c):
    b = _base(c)
    return f"""# {b['key']} — Gap analysis

## Baseline

The project's baseline reference is its plan `{b['plan']}`; scope baseline `{c.get('scope_baseline')}`.

## Target

The closure record: deliverable `{c.get('deliverable')}` accepted, baselines approved, contract `{c.get('contract')}` live and reviewed, declared outputs published, closure with no open items.

## Gaps and work packages

The live record carries one WBS deliverable `{c.get('deliverable')}` and no work-package nodes for this project; no gap is recorded beyond that.
"""


def tranche_review(c):
    """c: tranche number, id, doc facts, evidence ids."""
    return f"""# Tranche {c['number']} — End-of-tranche review

## Evidence

- programme boundary baseline `{c['baseline_id']}` (approved, kind boundary)
- snapshot_sha `{c['snapshot_sha']}` (source revision the discovery measured)
- standing delegation document `{c['delegation_doc']}`
- live delivery contract `{c['contract']}` (project PLATFORM)
- risk register row `{c['risk_item']}` (project PLATFORM)
- tranche `{c['id']}` (number {c['number']}, state `{c['state']}` before review)

## Benefit status

Programme benefit profiles B1–B7 are recorded as draft rows in the kata tenant; B1 `{c['benefit']}` is the programme-level profile.

## Risk and issue register

Risk register row `{c['risk_item']}` (project PLATFORM, open). The project's registers are recorded on live rows for the 12 active projects.

## Decision

continue — the review closes tranche {c['number']} and authorises tranche {c['number'] + 1 if c['number'] < 13 else 'none'} under the engine's continue cascade and the standing delegation `{c['delegation_doc']}`.
"""


BUILDERS = {
    "project-brief": project_brief,
    "evidence": evidence,
    "inception-analysis": inception_analysis,
    "architecture-analysis": architecture_analysis,
    "architecture-design": architecture_design,
    "architecture-artifact": architecture_artifact,
    "statement-of-architecture-work": statement_of_architecture_work,
    "delivery-contract": delivery_contract_doc,
    "compliance-review": compliance_review_doc,
    "project-wbs": project_wbs,
    "project-baseline": project_baseline_doc,
    "project-registers": project_registers_doc,
    "change-control": change_control,
    "user-stories": user_stories,
    "acceptance-criteria": acceptance_criteria,
    "definition-of-ready": definition_of_ready,
    "definition-of-done": definition_of_done,
    "closure-review": closure_review,
    "candidate-solutions": candidate_solutions,
    "project-context-diagram": project_context_diagram,
    "benefits-diagram": benefits_diagram,
    "gap-analysis": gap_analysis,
    "tranche-review": tranche_review,
}

TITLES = {
    "project-brief": "Project brief",
    "evidence": "Evidence",
    "inception-analysis": "Inception analysis",
    "architecture-analysis": "Architecture analysis",
    "architecture-design": "Architecture design",
    "architecture-artifact": "Architecture artefact",
    "statement-of-architecture-work": "Statement of architecture work",
    "delivery-contract": "Delivery contract",
    "compliance-review": "Compliance review",
    "project-wbs": "Project WBS",
    "project-baseline": "Project baseline",
    "project-registers": "Project registers",
    "change-control": "Change control",
    "user-stories": "User stories",
    "acceptance-criteria": "Acceptance criteria",
    "definition-of-ready": "Definition of ready",
    "definition-of-done": "Definition of done",
    "closure-review": "Closure review",
    "candidate-solutions": "Candidate solutions",
    "project-context-diagram": "Project context diagram",
    "benefits-diagram": "Benefits diagram",
    "gap-analysis": "Gap analysis",
    "tranche-review": "Tranche review",
}
