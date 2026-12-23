---
document: merqi/M1-disposition-register
version: 1
status: draft
project: M1
category: architecture-analysis
owner: business-analyst
reviewer: SRO
review_date: 2027-01-15
---

# M1 — disposition register

One disposition per inventory row in `docs/plans/merqi/M1/capability-inventory.md`. The taxonomy
is `M0/analysis-plan.md` §2.3: **keep** (real, used, serves the objective), **refactor** (real and
needed, wrong shape), **drop** (hallucinated, broken, unwanted or duplicated), **reuse** (already
in conveyor or an external dependency), **unknown** (not enough evidence).

A `drop` means *not carried into conveyor*; D4 leaves the running old systems untouched. Every
drop names a row in `docs/plans/merqi/M1/drop-register.md` whose `signature` is `pending`. No
session signs the register; the owner signs.

## 1. Register (147 rows)

| ID | Disposition | Basis |
|---|---|---|
| CI-A01 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A02 | keep | registered action; applied by 5 blueprint phase(s) |
| CI-A03 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A04 | keep | registered action; applied by 2 blueprint phase(s) |
| CI-A05 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A06 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A07 | keep | registered action; applied by 7 blueprint phase(s) |
| CI-A08 | keep | registered action; applied by 6 blueprint phase(s) |
| CI-A09 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A10 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A11 | keep | registered action; no blueprint phase binds it |
| CI-A12 | keep | registered action; no blueprint phase binds it |
| CI-A13 | keep | registered action; no blueprint phase binds it |
| CI-A14 | keep | registered action; no blueprint phase binds it |
| CI-A15 | keep | registered action; applied by 7 blueprint phase(s) |
| CI-A16 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A17 | keep | registered action; no blueprint phase binds it |
| CI-A18 | keep | registered action; applied by 2 blueprint phase(s) |
| CI-A19 | keep | registered action; no blueprint phase binds it |
| CI-A20 | keep | registered action; no blueprint phase binds it |
| CI-A21 | keep | registered action; no blueprint phase binds it |
| CI-A22 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A23 | keep | registered action; no blueprint phase binds it |
| CI-A24 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A25 | keep | registered action; applied by 4 blueprint phase(s) |
| CI-A26 | keep | registered action; applied by 2 blueprint phase(s) |
| CI-A27 | keep | registered action; no blueprint phase binds it |
| CI-A28 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A29 | keep | registered action; no blueprint phase binds it |
| CI-A30 | keep | registered action; applied by 4 blueprint phase(s) |
| CI-A31 | keep | registered action; applied by 2 blueprint phase(s) |
| CI-A32 | keep | registered action; no blueprint phase binds it |
| CI-A33 | keep | registered action; applied by 2 blueprint phase(s) |
| CI-A34 | keep | registered action; applied by 5 blueprint phase(s) |
| CI-A35 | keep | registered action; applied by 4 blueprint phase(s) |
| CI-A36 | keep | registered action; no blueprint phase binds it |
| CI-A37 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A38 | keep | registered action; no blueprint phase binds it |
| CI-A39 | keep | registered action; applied by 3 blueprint phase(s) |
| CI-A40 | keep | registered action; no blueprint phase binds it |
| CI-A41 | keep | registered action; no blueprint phase binds it |
| CI-A42 | keep | registered action; no blueprint phase binds it |
| CI-A43 | keep | registered action; no blueprint phase binds it |
| CI-A44 | keep | registered action; no blueprint phase binds it |
| CI-A45 | keep | registered action; no blueprint phase binds it |
| CI-A46 | keep | registered action; no blueprint phase binds it |
| CI-A47 | keep | registered action; no blueprint phase binds it |
| CI-A48 | keep | registered action; no blueprint phase binds it |
| CI-A49 | keep | registered action; no blueprint phase binds it |
| CI-A50 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A51 | keep | registered action; no blueprint phase binds it |
| CI-A52 | keep | registered action; no blueprint phase binds it |
| CI-A53 | keep | registered action; no blueprint phase binds it |
| CI-A54 | keep | registered action; no blueprint phase binds it |
| CI-A55 | keep | registered action; no blueprint phase binds it |
| CI-A56 | keep | registered action; no blueprint phase binds it |
| CI-A57 | keep | registered action; no blueprint phase binds it |
| CI-A58 | keep | registered action; no blueprint phase binds it |
| CI-A59 | keep | registered action; no blueprint phase binds it |
| CI-A60 | keep | registered action; applied by 3 blueprint phase(s) |
| CI-A61 | keep | registered action; no blueprint phase binds it |
| CI-A62 | keep | registered action; no blueprint phase binds it |
| CI-A63 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A64 | keep | registered action; no blueprint phase binds it |
| CI-A65 | keep | registered action; no blueprint phase binds it |
| CI-A66 | keep | registered action; no blueprint phase binds it |
| CI-A67 | keep | registered action; no blueprint phase binds it |
| CI-A68 | keep | registered action; no blueprint phase binds it |
| CI-A69 | keep | registered action; no blueprint phase binds it |
| CI-A70 | keep | registered action; no blueprint phase binds it |
| CI-A71 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A72 | keep | registered action; no blueprint phase binds it |
| CI-A73 | keep | registered action; no blueprint phase binds it |
| CI-A74 | keep | registered action; no blueprint phase binds it |
| CI-A75 | keep | registered action; no blueprint phase binds it |
| CI-A76 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A77 | keep | registered action; no blueprint phase binds it |
| CI-A78 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A79 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A80 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A81 | keep | registered action; no blueprint phase binds it |
| CI-A82 | keep | registered action; no blueprint phase binds it |
| CI-A83 | keep | registered action; no blueprint phase binds it |
| CI-A84 | keep | registered action; no blueprint phase binds it |
| CI-A85 | keep | registered action; applied by 1 blueprint phase(s) |
| CI-A86 | keep | registered action; no blueprint phase binds it |
| CI-A87 | keep | registered action; no blueprint phase binds it |
| CI-A88 | keep | registered action; no blueprint phase binds it |
| CI-A89 | keep | registered action; no blueprint phase binds it |
| CI-A90 | keep | registered action; no blueprint phase binds it |
| CI-A91 | keep | registered action; no blueprint phase binds it |
| CI-B01 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B02 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B03 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B04 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B05 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B06 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B07 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B08 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B09 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B10 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B11 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B12 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B13 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B14 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B15 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B16 | keep | committed blueprint; every phase names a registered action (unresolved ledger empty) |
| CI-B17 | keep | measured empty ledger; the manifest test pins it to the loaded set |
| CI-C01 | keep | measured conveyor licensing/metering surface; registered; the host gate resolves the tenant from the sealed `licence.token` envelope (docstring, measured #410) |
| CI-C02 | keep | measured conveyor licensing/metering surface; registered; the host rejects an anonymous call with `401 INVALID_TOKEN` (docstring, measured #410) |
| CI-C03 | keep | measured conveyor licensing/metering surface; registered; the image host mounts no licence gate and is reachable only inside the cluster (`auth: None`) |
| CI-C04 | keep | measured conveyor licensing/metering surface; registered; declared `captures_usage: true` |
| CI-C05 | keep | measured conveyor licensing/metering surface; measured: every `captures_usage` action adds the run budget gate before dispatch |
| CI-C06 | keep | measured conveyor licensing/metering surface; measured: a capturing action is refused without a declared budget (D45) |
| CI-C07 | keep | measured conveyor licensing/metering surface; registered; the M5T mint chain is `POST /licenses/...` with the conveyor app key (`docs/plans/merqi/M5T/tool-estate-spec.md` §7) |
| CI-C08 | keep | measured conveyor licensing/metering surface; registered; precedence tenant row → environment → `unconfigured`; credential run alias → tenant `<service>.token` → action secret → none (`tool-estate-spec.md` §2, §5) |
| CI-C09 | keep | measured conveyor licensing/metering surface; registered (all four actions in the dump) |
| CI-C10 | keep | measured conveyor licensing/metering surface; designed: `/image-gen/` bound to the conveyor app; `/tts/` and `/asr/` tuples widen; the live exposure is not re-measured in this unit |
| CI-D01 | reuse | already in conveyor: the sixteen blueprint documents express the project-type vocabulary (`crates/produce/blueprints/`) |
| CI-D02 | refactor | the ordered StageSpec list converts to blueprint phase data; the deliverable probe has no conveyor field (documents + manifests carry delivery) |
| CI-D03 | refactor | 46 stage files are 9 operations; the operations map to registered actions and the ordering to procedures (tool-estate-spec §1) |
| CI-D04 | refactor | style presets convert to knowledge rows; no conveyor preset exists today |
| CI-D05 | refactor | prompt templates convert to knowledge rows; a template in a repository file is out of contract (D2) |
| CI-D06 | reuse | conveyor `runs.*` (7 actions) and the stage I/O ledger carry the lifecycle |
| CI-D07 | reuse | conveyor captures usage on `captures_usage` actions and reports through `inference_usage.report`/`billing.*` |
| CI-D08 | reuse | conveyor `storyboards.*` (11 actions) and `produce.storyboard` carry the surface |
| CI-D09 | reuse | conveyor `annotations.*` (5 actions) carry the lifecycle |
| CI-D10 | reuse | conveyor `review.*` (6 actions) carry the queue |
| CI-D11 | reuse | conveyor `music.*` (3 actions) carry the library and ducking seam |
| CI-D12 | reuse | conveyor `media.captions` carries the pipeline |
| CI-D13 | reuse | conveyor `youtube.*` (15 actions) carry publish, privacy and retract |
| CI-D14 | reuse | conveyor `documents.*` and `produce.deliver` carry the deliverable record |
| CI-D15 | reuse | conveyor tenants.*, `licences.get` and `service_endpoint.*` carry tenancy and licensing |
| CI-D16 | reuse | absorbed as `analyse.*` (18 actions registered); the service repository is not an input to this unit |
| CI-D17 | reuse | absorbed as `media.*` (29 actions registered) and `apps/media` |
| CI-D18 | reuse | absorbed as `decks.render` and `media.generate_deck` |
| CI-D19 | reuse | absorbed as `produce.script` and `crates/produce/src/script.rs` |
| CI-D20 | drop | the Studio SPA is not a target (D2, 05 §2); no conveyor surface is proposed in its place |
| CI-D21 | drop | owner ruling 2026-11-15: deferred outright; U6 composes `analyse.*`/`produce.*` and must not resurrect it (08 §3 U6) |
| CI-D22 | drop | model-server boundary: the hosts stay external HTTP; conveyor carries `media.generate_image`/`media.generate_video` clients |
| CI-D23 | drop | no measured consumer (05 §2); conveyor `youtube.*` carries publish |
| CI-D24 | drop | the service is subsumed; conveyor `produce.redesign` carries the capability |
| CI-D25 | drop | archived before this programme; subsumed by the site-analysis and content services (05 §2) |
| CI-D26 | drop | dissolved into existing crates; no destination of its own (05 §2) |
| CI-D27 | drop | D2 and 04 §6: the orchestrator is not a target; its procedures convert and its scheduler is not carried |
| CI-D28 | drop | model-server boundary: the hosts stay external HTTP; conveyor `produce.speech` carries synthesis |
| CI-D29 | reuse | absorbed as `media.analyze_video`/`media.analyze_audio`/`media.ocr` and `analyse.video`/`analyse.extract_frames` |
| CI-D30 | reuse | absorbed as `media.produce_video` |

## 2. Summary (measured from the table above)

| Disposition | Rows |
|---|---|
| keep | 117 |
| refactor | 4 |
| drop | 9 |
| reuse | 17 |
| unknown | 0 |
| **total** | **147** |

The 117 `keep` rows are the 90 registered actions, the 16 committed blueprints plus their
unresolved ledger, and the 10 licensing/metering surfaces. The four `refactor` rows are w2v capabilities that convert to procedures or
knowledge rows. The 9 `drop` rows are w2v services and libraries with no conveyor
destination; their drop-register rows wait for the owner's signature.
