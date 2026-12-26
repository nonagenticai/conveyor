# Session 30 live acts — 2026-12-25

Executed after PR #3449 merged (`b9b96f98498a9100e40c5ad7c14a1a578d8c70e9`, 02:57:09Z) and deployed (image `sha256:554abea0beb74c5bcb2cc744ce914001ffbe0a34db9104282cf3858a2e8b12bf`, `CONVEYOR_GIT_SHA=b9b96f98...`, 284 migrations applied, profile standard 64 rows). Live service was later advanced by main commits `eed4db4e81`, `5c60e87679`, `e1da7b1dc8`; all reads below were re-confirmed on the live service.

Machine result files in this directory: `s30-artifacts-state.json`, `s30-contracts-result.json`, `s30-fast-model-*.json`, `s30-live-readback.json`, `s30-model-board-decisions.json`, `s30-p-series-results.json`, `s30-benefit-results.json`.

## Executed and read back

### Architecture contracts (ARCH-PRELIM)
- **ADM-A-GAP-01** Statement of Architecture Work `01a2ab51-01d4-7076-9b2f-655f40470ccb` — requested, Architecture Board decision `01a2ab51-1bfd-7066-8479-e257f7747be4` under delegation `01a2757e-5905-778d-bf46-25155d50a106`, approved by distinct human approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`; read back **live v2**.
- **ADM-H-GAP-02** Request for Architecture Work `01a2ab51-3d24-73b6-9fc9-53b2367a08f4` — same path, approval `01a2ab51-54af-74a8-b352-8452e144104f`; read back **live v2**.
- Remaining H-02 Design Board open/convene was not executed: its commissioning authority and members are owner-supplied placeholders (not invented).

### Models
- **PROGRAMME motivation/strategy** `01a2ab51-cb22-77fb-acf9-c52f017375ac` — 156 elements, 230 relationships, 4 views synced; validated and **published** `content_hash=2bceed08d382…`; Board decision `01a2ac6c-cf2e-7e42-acd8-1e58d63f0100`.
- **CONVEYOR-TECHNOLOGY** `01a2ab51-d8f7-7e13-b522-4c76cce01a3c` — 37 elements, 17 relationships, 3 views; **published** `content_hash=f2eb045224e4…`; Board decision `01a2ac6c-d702-75db-8211-7fa848242a57`.
- **CONVEYOR-STRATEGY** `01a2ab48-538a-7352-9853-81191838d917` (ARCH-BIZ) — 164 elements, 318 relationships, 5 views synced and validation run ok, but `models.publish` refuses **422**: the graph serialises to 329,083 bytes, over `revision.content` cap 262,144; therefore the Board decision refuses 409 (a model decision needs a published revision). Left validated/draft; not truncated. See `s30-fast-model-strategy.json`.

### Architecture artefacts (31 approved, 0 local failures)
Prepared payloads executed through `architecture.artifacts_create` with a composed document, mandatory `change_initiative`, distinct human `architecture.artifacts_approve` (HTTP approver, 200) and Architecture Board decision under delegation `01a2757e-…` (first candidate `01a1fb9f-…` refused: not a publishable decision output). All read back `approved`: see `s30-artifacts-state.json` and `s30-live-readback.json`.
- ADM-A-GAP-06: stakeholder_map, requirements_catalog, driver_goal_objective, solution_concept (4).
- ADM-B-GAP-04: business_capability_map, business_footprint, functional_decomposition, value_stream_stages (4; created from prepared payloads without model binding because the business model cannot be published under the cap).
- ADM-C-GAP-05: conceptual_data, logical_data, data_dissemination; ADM-C-GAP-07: data_entity_catalog (4).
- ADM-D-GAP-04: technology_standards, technology_portfolio, application_technology_matrix, system_technology_matrix, platform_decomposition, processing, environments_locations (7).
- ADM-E-GAP-09: gap_analysis, candidate_solutions, project_context_diagram, benefits_diagram (4).
- ADM-F-GAP-04: implementation_migration_plan (1; delivery contract itself not authored in the pack).
- ADM-G-GAP-06: compliance_review catalogue (1).
- ADM-H-GAP-04: architecture_change_request, architecture_requirement (2).
- ADM-P-GAP-04: terminology_register; ADM-P-GAP-05: project_plan; ADM-P-GAP-07: principle_derivation, principle_realization (4).
- Artifact documents are composed drafts (`documents.compose`); `documents.publish` refused 409 `approval_required` (no approved `documents.publish` gate was opened), so the documents are not public outputs. Every artefact carries its document id.

### P-series compliance-review citation refactors (#3299–#3316)
- 12 refactors executed through `documents.update` v1→v2 (pre-image revision retained, 2 revisions each): #3299 S06, #3300 S06b, #3302 S06d, #3303 S08, #3304 S10, #3305 S11, #3306 S13, #3307 S15, #3309 S17, #3310 S19, #3314 T17, #3316 T19F. In each document `SPEC_V2 \u00a73 P1\u2013P11` → `PF-1 v5 AP-01\u2013AP-11` (5 occurrences → 5, 0 stale remaining); `documents.revision_list` n=2; `architecture.reviews_get` unchanged level; `check-principles.py --root .` rc 0.
- Issue-integrity reopened the closed GitHub issues because no merged PR links them; their evidence comments remain and they stay open (live-complete, closure pending a linked PR). Pending with live-pending comments: #3301 S06c, #3308 S16, #3311 SPEC-V2, #3312 T0, #3313 T12, #3315 T19 (no snapshot document id / target lives in a live contract body requiring the contract supersede path; no fabricated docs).

### #3186 benefit baselines — refused / live-pending
- BL-04 baseline `benefits.baseline` on B10 profile `01a27f47-4899-7328-aeee-80f416ff1699` (draft v5) was **refused 409 `benefit_change_required`**: B10 carries an approved `benefit_profile` gate and a complete placeholder baseline (0.0); `benefits.baseline` has no change_id input, and a measurement change on an approved profile requires an approved change request. BL-01/BL-03/BL-05: live B8 reference is the Gemba Walk profile; the M3/M4 B8 has no live row and reference is unique; BL-02 unavailable. No value/target/profile/approval invented. Refusal payload in `s30-benefit-results.json`; issue commented, open.

## Not executed (exact reason)
- `ADM-F-GAP-03` plateau skeleton: entries/title/purpose/scope placeholders unresolved (blocked on Board Q5/Q8).
- `ADM-H-GAP-01` changes.request: `baseline_id` required (no live baseline identified in the pack), `code` field invalid.
- `ADM-F-GAP-04` delivery contract and `ADM-G-GAP-05` statement_of_intent: contract body not authored in the pack (placeholders); phases_advance gate approvals absent; profile_tailor targets an adopted immutable profile; waiver-cycle templates require owner/reviewer acts.
- Procedures PR-ARCH-01…14: required five structured procedure documents not authored from the prose draft; not invented.
- Business model publish: 256 KiB revision cap (above).
- Documents publication: no approved `documents.publish` gate per document.
- Design-pack live publish: `design-pack-publish` failed DBT.2 under `fetch-depth: 2`; hotfix PR #3651 (issue #3650) sets `fetch-depth: 0`.
