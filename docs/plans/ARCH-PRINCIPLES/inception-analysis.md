---
document: ARCH-PRINCIPLES/inception-analysis
version: 1
status: draft
project: ARCH-PRINCIPLES
category: inception-analysis
phase: Preliminary
plateau: definition
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Inception analysis

## Business outcome

The architecture function gets **one** principle vocabulary and one governed catalogue: PF-1 v5,
33 entries `AP-01…AP-33` — 20 core principles (`AP-01…AP-10` system invariants, `AP-11…AP-20`
architecture principles) and 13 data principles (`AP-21…AP-33`). Every legacy citation resolves
through the recorded crosswalk, every principle is derived from a benefit/goal and realized at
HEAD, the phase gate refuses a catalogue that does not match the snapshot, and a gate cannot be
decided by the principal that requested it.

## Current state (measured 2026-12-29)

| Part | State | Evidence |
|---|---|---|
| Live project row | closed, version 6, tranche 0, ADM phase preliminary, `measured_status` built | `projects.get` `01a29282-42d1-725f-b781-b520b50b6b6b` |
| Principles catalogue | **PF-1 v5 approved** `01a29265-dc42-7a32-9421-fda93f18518e`, 33 entries, artifact_version 1, row version 2, reviewed 2026-12-20 | `docs/architecture/principles/catalogue.v5.json`; `docs/SPEC_V2.md` §3 |
| Superseded catalogue | v4 `01a26a20-e88e-71d6-87b4-8aaacace8015` superseded by v5, immutable | reissue receipt `docs/evidence/architecture-links/principles-v5-reissue.md` |
| Snapshot and projection | sha256 `fa01db2eb8efc0519da27ffe33fe43989f9bb67c1b88aadeaf1b202885bde238`; SPEC §3 checked by `check-principles.py` | `catalogue.v5.json`; `scripts/ci/tests/arch_pf1_v5.sh` |
| Approved architecture artefacts | 2 approved diagrams: principle realization `01a2ab50-8e67-7ca7-8439-1eedcecf84ec`, principle derivation `01a2ab50-41e3-7fe5-a97d-e6d6b4cdfa86` (reviewed 2026-12-25) | `architecture.artifacts_list` |
| Contract | delivery contract `01a2bdcf-21a3-783b-9ab5-6234bb79332d`, approved by board decision `01a2bdcf-30ed-7617-aebc-db19fd78ed1f`; draft contract request `01a2b65a-cf52-71c9-8c50-31e84489f43a` remains a draft row | `architecture.contracts_list` |
| Reviews / baselines / gates | review `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` (consistent); scope baseline `01a2bbb7-fc26-7930-a601-bf5c3e547851`; closure gate `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` approved | `architecture.reviews_list`, `baselines.list`, `pm.get` |
| WBS | 14 nodes (9 phase, 2 milestone, 3 work_package); 3 work packages accepted | `wbs.list` |
| Acceptance proof | 4 scenarios `ARCHPRINCIPLES.1–4` pass at snapshot `5271e6eaa0…`, receipt recorded 2026-12-29 | `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json` |

## Gap analysis

The catalogue defect the project exists to fix is closed at the catalogue level: v5 is approved,
the snapshot and `docs/SPEC_V2.md` §3 agree, the crosswalk is recorded in §15.1 (D100), and the
two approved principle diagrams exist. The delivery record is closed on 2026-12-29: scope
baseline `01a2bbb7-fc26-7930-a601-bf5c3e547851`, delivery contract
`01a2bdcf-21a3-783b-9ab5-6234bb79332d`, Phase-G compliance review
`01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` (consistent), 3 work packages accepted and closure gate
`01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` approved. The work-package anchors #3873 (WP0 architecture
contract and scope baseline), #3874 (WP1 Requirements Catalog types and trace links, RQ-04) and
#3875 (WP2 dual control on gates, RQ-06) were discharged. The programme-wide standards-audit
packages (product, artefact-standard 6, rework 6, gate, closed-on-red) remain open audit
packages.

## Design decisions observed in the committed record

1. **One catalogue, fresh sequence.** `AP-01…AP-33` replaces the retired `AP-01…AP-20`, SPEC
   the retired SPEC ids, the retired PF-1 v4 ids and the retired data-principle ids; old ids resolve through the crosswalk.
2. **Snapshot is hash-bound.** `catalogue.v5.json` carries `snapshot_sha256` and per-entry
   `body_sha256`; `docs/SPEC_V2.md` §3 is a checked projection.
3. **Derivation and realization per entry.** Every entry carries `derivation` (B1–B6) and
   `realization` evidence paths that must exist at HEAD (`arch_principles_derivation.sh` PU3.1).
4. **Dual control on gates.** `architecture.artifacts_approve` refuses the author
   (`409 requester_is_approver`); the distinct approver test is
   `crates/actions/tests/architecture_artifact_approval.rs::a_distinct_approver_approves_the_artefact`.
5. **Trace links are governed.** A model element traces to the operational record it governs
   (`arch_trace_ends.sh` CU2.1; `crates/actions/tests/trace_link_ends.rs`).
6. **Evidence truth on the phase gate.** `architecture.phases_advance` refuses a Preliminary
   advance whose catalogue keys, count or snapshot hash mismatch the v5 snapshot, or whose
   derivation/realization is missing (PU3.3).

## Open questions

| # | Question | State |
|---|---|---|
| 1 | Is the scope baseline approved? | Yes — `01a2bbb7-fc26-7930-a601-bf5c3e547851`, snapshot frozen |
| 2 | Is a delivery contract approved? | Yes — `01a2bdcf-21a3-783b-9ab5-6234bb79332d` (board decision `01a2bdcf-30ed-7617-aebc-db19fd78ed1f`) |
| 3 | Is the Phase-G compliance review recorded? | Yes — `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` (consistent) |
| 4 | Is the WBS accepted? | Yes — 3 work packages accepted 2026-12-29 |
| 5 | Are the 31 prior `ARCH-CU*` scenario ids in force? | No — dropped from the manifest per the recorded decision (same as T0 meta ids, conveyor#4299) |

## Recommendation

**Closed (2026-12-29).** The project is viable and its behavioural gate is proved by the four
scenarios and the receipt. The delivery record closed through the closure gate
`01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` and `projects.close` approval
`01a2c0b2-96f3-749a-af9c-d8909a53a505`; the project closed at version 6 with
`measured_status: built` and anchors #3873, #3874 and #3875 were discharged. The programme-wide
standards-audit packages remain open audit packages.

## Links

- Live project: `01a29282-42d1-725f-b781-b520b50b6b6b`
- Catalogue snapshot: `docs/architecture/principles/catalogue.v5.json`
- Reissue receipt: `docs/evidence/architecture-links/principles-v5-reissue.md`
- Acceptance manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- Plan: `docs/plans/architecture/a3-remediation-plan.json` (key `ARCH-PRINCIPLES`)
