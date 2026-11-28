# T14 — the v4 artefact set, rehearsed (slice of #854)

## Unit

T14 "Estate toolkits" (project `01a1d039-0d37-7896-adfb-fa7bd2279dfd`), tranche 4
(`01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce`), authorised in the live record by the tranche-3
review `01a22231-474d-7ce9-bc57-8bb7c99c2dbb` (2026-11-28T12:46Z). This slice prepares the
whole mandatory v4 MSP/PMP, TOGAF, SAFe and BDD artefact set on the `issue/854-tranche-4`
lane; the live acts are the next step on the same lane and are **not** performed here.
Production is untouched.

## Measured at the deployed head

The live read is the pod snapshot at 2026-11-28T17:05:00Z (data `/tmp/t14-live/data`,
manifest sha256 `5c825738c81f5aa6f6fd00ce552956de3d02a4665d3e497d78b4386b76e5e57e`):

- T14's row is `closed` at version 13; the only published T14 document was the closure
  review `01a21ca3-bfd4-739f-828d-4972d2b801ea` (2026-11-27).
- 17 mandatory categories were missing (project-brief, evidence, inception-analysis,
  architecture-analysis, architecture-design, architecture-artifact, SoAW, delivery-contract,
  compliance-review, project-wbs, project-baseline, project-registers, change-control, the four
  delivery documents), and the live audit derived **14 open packages**: P0
  `std-pmp-change-control-t14`, `std-pmp-project-baseline-t14`; P1 the four `std-delivery-*`,
  `unpublished_declared_output`, `std-pmp-project-wbs-t14`, `contract_missing`,
  `mandatory_artefacts`; P2 `std-pmp-project-registers-t14`,
  `std-togaf-architecture-artifact-t14`, `std-togaf-compliance-review-t14`,
  `std-togaf-phase-g-t14-g`.
- The live closure review records the outcome: four published toolkits (`coding`, `speech`,
  `transcription`, `image_gen`), five published tools, 28 `tool_call` rows; the
  `scientific_processor` clause is **open item 1**, recorded and not waived. The 2026-11-26
  receipts' six-toolkit catalogue is the executed run, not the live catalogue; every document
  in the pack cites the live closure where it states an outcome.

## Artefact set delivered (all in `rework-content-T14.json`, bodies also under `inputs/`)

| Category | Document id (rehearsal record) |
|---|---|
| user-stories | `01a22323-0738-7793-9635-268251feb2e4` |
| acceptance-criteria | `01a22323-08ec-71fb-8d25-c549af46fe00` |
| definition-of-ready | `01a22323-0ace-715b-b0d7-3f3d9710a884` |
| definition-of-done | `01a22323-0dc3-7282-aacb-ffd70de16007` |
| inception-analysis | `01a1ee39-76f7-7594-9bb1-7eae815558ad` (a 2026-11-18 draft, updated and published) |
| architecture-analysis | `01a22323-12aa-70a1-bf82-9c4ebeb12785` |
| architecture-design | `01a1ee39-807e-71ba-949d-51617afd49e6` (a 2026-11-18 draft, updated and published) |
| statement-of-architecture-work | `01a22323-165c-73cd-a85b-a0016b09f078` |
| architecture-artifact + 7 instances | `01a22323-058a-7147-babe-64bde21453f1` |
| project-brief, evidence | `01a22323-35a9-7044-a47e-b51acd87efaf`, `01a22323-36fb-7096-9d93-2ecd31b145cf` |
| project-registers, project-wbs, project-baseline, change-control, delivery-contract | `01a22323-fea1…`, `01a22324-006a…`, `01a22323-fcc6…`, `01a22323-f8e3…`, `01a22323-fabd…` |
| closure-review (new retrospective) | `01a22323-33cb-72e7-8dac-07039613b4ba`; the 2026-11-27 review `01a21ca3…` remains published |

Record rows the rehearsal created: delivery contract `01a22322-e85b-705b-b10d-21d99843f3f8`
with Board approval `01a22322-e903-744e-9091-3e7c4bcb4b69` (approver distinct from the
requester), Phase-G review `01a22323-45b5-768a-ad1b-5b54a72f6c23` at level `consistent`
(citing the delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` and the closure's open item),
scope baseline `01a22323-304e-75dc-8cf3-9da95fcb427b`, and the six-section register.

The acceptance manifest `acceptance/programme/T14.toml` pins `T14-project` `closed`, matching
the live row and the rehearsal's re-close.

## Rehearsal (restored copy only)

- The copy is `conveyor-restore` (`127.0.0.1:55458`), recreated from the production
  `pg_dump` taken 2026-11-28T18:04Z (15 MB), migration 110, 85 projects. T14's row, documents
  and cadences matched the live snapshot before any write.
- The binary is a copy of the shared arm64 build (v4 stamp, `grep -ac user-stories` = 87);
  it reports 107 embedded migrations and ran against the 110-schema copy. The **live**
  execution must use the deployed pod binary (build 2026-11-28T16:25Z, migration 110).
- Factory run 1: 139 acts, every act landed; the close refused `409 … mandatory artefacts
  (missing: project-registers, project-wbs)` — the two publisher-composed documents.
- Publisher: 5 applied (change-control, delivery-contract, project-baseline, project-registers,
  project-wbs); 3 refused `EMPTY_POINTER` — `compliance-review` on the empty `Waivers` heading,
  `statement-of-intent` with no contract, `waiver` with no waiver row. None is a T14 standard
  finding (`generate-standards` reports 0 T14 findings), and **no waiver was invented**: the
  closure records the scientific clause as open, not waived.
- Factory run 2: 11 acts; T14 closed. Receipt: **green, 16/16 checks, 0 failures** at
  snapshot `8b7672242e31a0202724920c2d427306aa38ac70` (generated 2026-11-28T17:11:31Z).
- Final audit with the regenerated findings: 613 packages programme-wide, **0 for T14**
  (from 14). The 14 packages are cleared; no T14 row remains at any severity.
- The acts are `docs/evidence/rework/T14/acts.md` and `transcript.jsonl` (431 acts);
  the composed bodies are under `docs/evidence/rework/batch/tranche-4/T14-bodies/T14/`.
  The checkers: `rework-content-check.py --project T14 --snapshot /tmp/snap-t14-final/data
  --wsjf 10,9,10,8 --closes true` exits 0.

## Live execution (next step on this lane)

Run the same sequence against production with the pod binary shim (the #852 pattern), never
with the restore env: factory → publisher → factory (the resumable close order), then the
live snapshot, the receipt at the deployed head, and the journal entries for the promotion.
The restore has proved the sequence; the live run is a separate act and its result is
measured, never assumed.

## Findings and limits

- `compliance-review` cannot compose while the project has no waiver row because the v4
  template's `Waivers` section requires a row; the project has no waiver by decision. The
  standards generator still reports no T14 finding (the artefact is row-evidenced), but the
  document absence is recorded here rather than worked around with a false waiver.
- `statement-of-intent` and `waiver` are not class-bound for `v2-built`; they are absent by
  design, not by omission.
- The rehearsal's record ids are restore-side, not production; the live run will mint its own
  and the receipt must cite them.
- The replay/live divergence (six-toolkit receipts versus four published live) is carried in
  the evidence and closure documents, not hidden.
- **Audit runs must pass `--out`.** `audit-programme-conformance.py --report` without `--out`
  rewrites `docs/evidence/conformance-gap-register.json`/`.md` in the working tree from the
  snapshot it audited; measured 2026-11-28, that made `build-docs --check` red on an otherwise
  clean committed HEAD (the index was generated from the committed register). Use
  `--out /tmp/...` for every rehearsal audit so the committed register is never replaced by a
  restore-side measurement.
