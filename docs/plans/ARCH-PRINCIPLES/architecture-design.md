---
document: ARCH-PRINCIPLES/architecture-design
version: 1
status: draft
project: ARCH-PRINCIPLES
category: architecture-design
artifact_kind: diagram
phase: A–F
plateau: PSA + HLD
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Architecture design (PSA and HLD)

## Context and boundary

ARCH-PRINCIPLES is the capability-level delivery of **C-19 Architecture governance and compliance**
(ADM phase preliminary, plateau psa) for RQ-04 and RQ-06. The contract request
`01a2b65a-cf52-71c9-8c50-31e84489f43a` states the boundary: "capability-level delivery of C-19
(Architecture governance and compliance); owns no application-service, component, interface or
data subject". The design is the governance design of the principles catalogue and its evidence
chain, not a new application service.

## Architecture artefacts

| ID | Artefact | Type | Phase / plateau | Status | Live reference |
|---|---|---|---|---|---|
| AP-A1 | Principles catalogue PF-1 v5 (AP-01…AP-33) | catalog | preliminary / psa | approved | `architecture_artifact` `01a29265-dc42-7a32-9421-fda93f18518e`; snapshot `docs/architecture/principles/catalogue.v5.json` |
| AP-A2 | Principle derivation diagram | diagram | preliminary / psa | approved | `architecture_artifact` `01a2ab50-41e3-7fe5-a97d-e6d6b4cdfa86`; document `01a2ab50-2a98-7636-a8f9-bd530949c1f2` |
| AP-A3 | Principle realization diagram | diagram | preliminary / psa | approved | `architecture_artifact` `01a2ab50-8e67-7ca7-8439-1eedcecf84ec`; document `01a2ab50-7b27-72cc-a981-ebaa054d61b4` |
| AP-A4 | Derivation link v5 → requirement catalog | link | preliminary / psa | recorded | `architecture_artifact_link` `01a29266-239f-7392-a020-3f4e66ee4d76`, kind `derivation`, to `01a227ab-d5d0-7615-8aa4-7cd30e0a57f6` |
| AP-A5 | Model manifest | manifest | preliminary / psa | committed | `docs/architecture/arch-principles/manifest.json` (`model-artefacts/v1`) |

## Logical design

### 1. One catalogue, hash-bound

The governed artefact is the `principles_catalog` `01a29265-dc42-7a32-9421-fda93f18518e`
(artifact_version 1, row version 2, catalogue_version 5), owned by project `PLATFORM`
`01a1d039-0d39-79ce-84b6-1173b94bc67f`. The committed snapshot
`docs/architecture/principles/catalogue.v5.json` carries `snapshot_sha256`
`fa01db2eb8efc0519da27ffe33fe43989f9bb67c1b88aadeaf1b202885bde238` and a `body_sha256` per entry.
`docs/SPEC_V2.md` §3 is a checked projection; `scripts/ci/check-principles.py` refuses divergence.
The retired ids resolve through the `crosswalk` in the snapshot and `docs/SPEC_V2.md` §15.1
(D100): the retired SPEC ids, the retired PF-1 v4 ids and the retired data-principle ids map into AP-01…AP-33 (the crosswalk is the D100 table in `docs/SPEC_V2.md`).

### 2. Per-entry derivation and realization

Each of the 33 entries carries `derivation` (to benefits/goals B1–B6) and `realization` evidence
paths that must exist at HEAD. `docs/architecture/arch-principles/artefacts/principle_derivation.json`
and `principle_realization.json` bind the two authored views (`view-principle-derivation`,
`view-principle-realization`) in `docs/architecture/arch-principles/models/preliminary_psa.archimate.json`.
`scripts/ci/tests/arch_principles_derivation.sh PU3.1` proves the derivation edge and an existing
realization path for every entry.

### 3. Dual control on gates (RQ-06)

`architecture.artifacts_approve` refuses the acting principal that authored the artefact with
`409 requester_is_approver`; a legacy row with no recorded author is allowed through; a refusal
leaves status, version and reviewer unchanged
(`crates/actions/tests/architecture_artifact_approval.rs`). The distinct-approver path is
`a_distinct_approver_approves_the_artefact`; the live catalogue's `author_id` and `reviewer_id` are
both `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, and the two approved diagrams record author
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` and reviewer `01a1e8a7-8b23-76a9-9114-aafb95f7a545`
(`architecture.artifacts_list`).

### 4. Trace links (RQ-04)

A model element traces to the operational record it governs (`arch_trace_ends.sh` CU2.1;
`crates/actions/tests/trace_link_ends.rs`: model_element → benefit_profile `realises` and one
outgoing edge). The derivation link `01a29266-239f-7392-a020-3f4e66ee4d76` is the recorded
v5 → requirement-catalog edge.

### 5. Phase-gate refusal and evidence truth

`architecture.phases_advance` refuses a Preliminary advance whose principles catalogue keys, count
or snapshot hash mismatch the PF-1 v5 snapshot, or whose derivation/realization is missing, with
`422` naming the defect and no phase advance (`arch_principles_derivation.sh` PU3.3). Evidence
truth: active evidence names only real generators (`crates/store/src/seed_programme.rs`,
`scripts/build-coverage.py --check`, `scripts/audit-programme-conformance.py`); the retired
programme-seed generator is absent.

### 6. Compliance-review citation refactor (R-03)

Live compliance reviews citing retired `P#` ids are refactored from written reports into GitHub
issues #3299–#3316 under #3120, with no waiver (PU3.6). Compliance-review citations of `AP-##`
resolve to one catalogue entry each, failing named on unknown ids.

## Invariants

- One principles vocabulary; no second catalogue and no legacy `P#` citation in a live artefact.
- An approved artefact is immutable: supersede, never edit in place.
- A gate cannot be decided by the requester: `requester_is_approver` is refused.
- Every principle has a derivation edge and a realization path existing at HEAD.
- The snapshot, SPEC §3 and the live artefact agree (PU1.1).

## Traceability to the work packages

| Work package (A3 plan node) | GitHub anchor | Covers |
|---|---|---|
| `71698e8a-99bd-5a04-bd9b-f84d7def3e99` architecture contract and scope baseline | #3873 | contract, scope baseline, the 18 declared outputs |
| `3c1bb130-52d0-52fc-949e-c2232956ec78` Requirements Catalog types and trace links (RQ-04) | #3874 | RQ-04 trace links (ARCHPRINCIPLES.2, .4) |
| `1676f572-7613-55ae-8a13-6ee9cf522c5a` Dual control on gates (RQ-06) | #3875 | RQ-06 dual control (ARCHPRINCIPLES.3) |

## Links

- Snapshot: `docs/architecture/principles/catalogue.v5.json`
- Manifest: `docs/architecture/arch-principles/manifest.json`
- Reissue receipt: `docs/evidence/architecture-links/principles-v5-reissue.md`
- Acceptance manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- Harnesses: `scripts/ci/tests/arch_pf1_v5.sh`, `arch_principles_derivation.sh`, `arch_trace_ends.sh`, `arch_projects_acceptance_proof.sh`
