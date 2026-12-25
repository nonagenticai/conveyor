# C2 — Data governance and management (project brief)

- **Status:** draft
- **Version:** 1
- **Author / date:** conveyor programme session / 2026-12-15
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** C2 — Data governance and management (the data maturity roadmap) · plan `docs/plans/maturity/C2-data-governance-and-management.md` · tranche 15
- **Rationale:** state the inception basis for C2 — the owner approved the standing data-management project on 2026-12-15 (D87, answer to the `docs/plans/architecture/data-maturity-roadmap.md` §8 open question) after the measured review `docs/plans/architecture/data-architecture-review.md` found the data-management gap `DA-R01`–`DA-R10`.
- **Published document:** pending — this file is the draft body; publication is a separate act.
- **Contract:** pending
- **ADM phase / plateau:** Preliminary / HLD
- **Entries:** outcome, boundary, reuse sources, inception units, dependencies, acceptance, capabilities, plan.
- **Derivation / realization / reuse / dependency:** derived from SPEC_V2 §0.2, §10.1, §12 C2 and D87; realized by the C2 units at build (#2781–#2784 and #2796, none already built); reuse sources below; depends on T9 and T11.
- **Links:** `docs/SPEC_V2.md` §0.2, §10.1, §12 C2; `docs/plans/maturity/C2-data-governance-and-management.md`; `docs/plans/architecture/data-architecture-review.md`; `docs/plans/architecture/data-maturity-roadmap.md`; `01-inception-analysis.md`; `02-architecture-design.md`.

## Outcome

The conveyor's data is catalogued, governed, traceable, identity-resolved and measured: every
table and column has a recorded definition, lifecycle class, owner, classification and retention
class; the record's ledgers and pinned references answer provenance end to end; master entities
and their cross-system identities are registered; and data maturity is computed from rows
(`docs/plans/architecture/data-maturity-roadmap.md` §1–§2).

## Boundary

**In:** the record DB (239 tables in 13 contexts), the four external service stores under `apps/*`,
`strata`, MinIO, the served record and design pack, the execution references; the ten maturity
dimensions of the roadmap; four ordered data units — metadata management (#2781), data governance
(#2782), data lineage (#2783) and master data management (#2784) — the application-surface unit
(#2796), and the proposed measured loop (H3, owner decision).

**Out:** a second metrics store, decision store or shadow history (D37, `data-architecture.md` §8);
a new model vendor, runtime or executor; video and render production (D7, SPEC_V2 §0.6); a CMMI or
DAMA-DMBOK appraisal or certification; any copy of an external system's rows (SPEC_V2 §10.1).

C2 adds no private path. Its units consume the action registry or add the proposed rows and actions
of the roadmap §4–§5 through the normal contract; a unit that proves composition can express a row
adds no migration.

## Reuse sources

- `docs/design/architecture/data-architecture.md` + `data-entities.json` + `scripts/check-data-architecture.py` — the 239-table catalogue, the data principles AP-21…AP-26 and the drift gate.
- `docs/plans/architecture/data-architecture-review.md` — the measured full-scope landscape and findings `DA-R01`–`DA-R10`.
- `docs/plans/architecture/data-maturity-roadmap.md` — the ten dimensions, as-is levels and horizons H0–H3 mapped to #2781–#2784 and #2796.
- `crates/store/src/trace_link.rs`, `docs/design/architecture/data-architecture.md` §8 — the existing evidence ledgers and the bounded `trace_links.view`.
- `migrations/0054_architecture.sql` (`governance_body`, `architecture_maturity`), `migrations/0059_metrics.sql` (`metric_threshold`), `crates/actions/src/metrics/mod.rs` — the governance, maturity and read-time metric instruments.
- `docs/plans/maturity/C1-measurement-and-improvement.md` — the CMMI-5 improvement loop a systemic data-quality breach can open.

## Inception units

1. `inception-analysis` — `01-inception-analysis.md` (this set; draft).
2. `architecture-design` — `02-architecture-design.md` (this set; draft).

Both are drafts. The inception gate is met only when they are published; this set authorises no
tranche and claims no completion.

## Dependencies

- **T9** — the architecture capability, governance bodies, approvals, revisions and trace links.
- **T11** — the read-time metric discipline (D37) and versioned thresholds.
- **C1** — the CMMI-5 loop; C2's H3 improvement path reuses it.

## Acceptance

The project gate, recorded in `docs/SPEC_V2.md` §12 C2 and D87:

> every catalogued table resolves to an owner, classification and retention class; every column
> has a definition; a lineage query returns the provenance path or names the missing edge; every
> roadmap unit is accepted through its own Gherkin scenarios

## Capabilities

C2 realizes the data-management side of the existing capabilities: governance and modelling
(C-07 in `docs/plans/architecture/capability-model.md`), measurement and improvement, and the
knowledge and tools estate; it adds no new business capability row and no benefit profile.

## Plan

`docs/plans/maturity/C2-data-governance-and-management.md` is the project plan; the standing
implementation roadmap is `docs/plans/architecture/data-maturity-roadmap.md`, and the measured
baseline is `docs/plans/architecture/data-architecture-review.md`. The units are #2781,
#2782, #2783, #2784 and #2796.
