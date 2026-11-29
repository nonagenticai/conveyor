# P3 — the twelve member packs (in progress)

## Done this slice

- The four v4 Delivery documents for S00 published; their four `std-delivery-*` findings cleared in the regenerated standards audit.
- 24 further documents published (project-registers and architecture-artefact indexes for the twelve). They add the members' published packs, but they **do not** close those two rules: the finding's evidence source is `msp.json#/register_items` and `architecture.json#/artifacts`, i.e. record rows, not documents. Stated so the next session does not repeat the attempt.
- `docs/evidence/standards-findings.json` regenerated from the live snapshot (454 → 267 findings), and the audit re-run against it.

## Measured

- Register: 593 → **393** open programme-wide.
- Scoped to the twelve: 139 → **75**.
- The drop includes both the published documents and the stale-findings correction: the checked-in findings file was 454 against a live 267, so the audit had been reading findings for documents that were already published.

## Remaining — 75 packages, and each one's source

| Family | Count | Source of the required evidence |
|---|---:|---|
| `std-pmp-project-registers-*` | 12 | `msp.json#/register_items` — create the member's register rows (risks, issues, assumptions, dependencies, benefits, changes as its finding names) |
| TOGAF benefits diagram / candidate solutions / project context / gap analysis | 16 | `architecture.json` artefacts of those types per project (DESIGN-PUBLISH, P0, PLATFORM, SPEC-V2) |
| TOGAF phase rows (B, C, D, E, F, H) | 14 | phase artefacts/evidence per phase |
| MSP benefit transitions b1–b8 and evaluations b1–b8 | 15 | `msp.json#/benefit_transitions` and the evaluation rows |
| `mandatory_artefacts` (S00, S01, S02, T0, T1, T11, T2) | 7 | the seven TOGAF artefact sets per project in `architecture.json` |
| `std-safe-inspect-adapt`, `std-safe-safe-art` | 2 | the SAFe artefacts on PLATFORM |
| MSP programme brief, business case, blueprint | 3 | the programme-level artefacts on PLATFORM |
| `std-togaf-delivery-contract-platform`, `architecture-governance-log`, `architecture-artifact-instance` | 3 | contract/artefact rows |
| `std-pmp-project-brief-spec-v2`, `std-pmp-closure-review-p0` | 2 | documents of those categories |
| `std-togaf-architecture-artifact-platform` | 1 | artefact rows |

`scoped-after-p3.json` carries the exact 75 keys.

