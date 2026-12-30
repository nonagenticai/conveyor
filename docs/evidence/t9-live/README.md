# T9 live receipts (issue #2089)

One canonical receipt per live claim. Earlier attempts are kept as an audit trail; this index
says which file proves what.

| Claim | Canonical receipt | State |
|---|---|---|
| ART.13 — one live ADM phase advance | `phase-advance-20261211T114712Z.json` | **PASS.** Live re-read 2026-12-11: proof project `01a261bc-c5c6-7f96-a596-26dae0a56d1c` is `archived` v3; the recorded trace carries three Preliminary artefacts approved, advanced `preliminary → a`, closed under approved gate `01a261c1-3615-…`. |
| ART.14 — PF-1 onto the published principles page | `pf1-20261211T114712Z.json` | **PASS.** Live re-read 2026-12-11: PF-1 `01a2024a-b65e-…` superseded by `01a2618d-3b2b-…` (approved); `document_id` = the active, publishable principles page `01a1e9cf-f6c3-…`; the board approval recorded under gate `01a26183-157d-…`. |
| ART.16 — the duplicate maturity group removed | `duplicate-group-20261210T194219Z.json` (measured state); live read-back `docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/3154/` | **PASS (live read-back 2026-12-29).** The removal action `architecture.assessments_remove` (store check `remove_duplicate_assessment_tx`: identical stage and nine scores required; typed refusal otherwise) removed the duplicate group `01a1f2ca-fdf6-7698-b685-e1e94dd454be` under approved gate `architecture.assessments_remove` (approval `01a2c1cc-f73b-7d38-b9e5-a58c51cb812c`), retaining the identical twin `01a1f2c2-3e8c-730f-906d-cd2baf65722a`; the read-back shows nine `architecture_maturity` rows in one group (assessment `01a1f2c2-3e8c-730f-906d-cd2baf65722a`, stage `under development (baseline 2026-11-19)`, owner_role `architect`). The dated target plan was recorded through `architecture.maturity_plan` on project ARCH-PRELIM `01a29281-ea0a-765f-8ef6-2b5f0d015b7e` against the retained baseline: four milestone `wbs_node` ids `01a2c1cd-5fb1-79f6-8e1d-254358b42f0e`, `01a2c1cd-5fcc-7ffe-926d-357548aef7ad`, `01a2c1cd-5fe7-7880-8172-631a6b7ce4d1`, `01a2c1cd-6001-7097-9c36-1768b4e61e17` (kind `milestone`, status `open`, `meta.assessment_id` set). The dated target scores remain a Board decision. Record: `docs/evidence/architecture-preliminary/maturity-target-plan-prepared.md` (executed-live 2026-12-29). |
| ART.17 — the architecture reads and the snapshot section | `architecture-reads-20261210T194140Z.json` | **PASS.** `profile_get`, `skills_list`, `maturity_list` answered; 13 architecture sections present in the live snapshot. |

## Superseded attempts (audit trail, not proofs)

- `phase-advance-20261210T200301Z.json`, `phase-advance-20261210T200907Z.json` — the first
  selection path found no live project with `kind=phase` nodes and recorded the engine's refusal;
  superseded by the create-and-prove chain above. The command now reproduces that chain
  (`OPS_CLAIM_CREATE_PROJECT=1`).
- `pf1-20261210T195138Z.json` … `pf1-20261210T200240Z.json` — intermediate runs refused at
  `approvals.get`/`gate_state` (the deployed CLI has no `approvals.get`, and the input pipe was
  missing); the fixes are in `scripts/ops-live-proof.sh`.
