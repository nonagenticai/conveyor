# Tranche-9 execution rehearsal — the full chain on a private copy (2026-11-28)

The tranche-9 execution path was run end to end on a **private copy** of the rebuilt replay,
with tranche 9 authorised in the copy only. The real record was not written. This is the proof
the readiness gate could not make before authorisation: the packs, the factory, the publisher,
the three receipts and `check-tranche-exit.py` all complete at the lane's head.

## Setup

- **Copy.** `docker exec conveyor-restore pg_dump -Fc` (15.8 MB), restored into a fresh
  `postgres:18` container `t9-exec-pg` on `127.0.0.1:55472` with the `conveyor_runtime`,
  `conveyor_migrate` and `process` roles created first; schema 110 on restore. The copy is
  disposable; `conveyor-restore` (55458) was only read.
- **Binary.** Built from the lane head `2c6c80538` with `cargo-guard.py build --locked --bin
  conveyor` and copied immediately to `/tmp/t9-exec/bin/conveyor`.
- **Worktree.** A detached scratch worktree at `HEAD` (`git worktree add --detach`) so the
  receipts and publisher journals the run writes never touch the lane's tree.
- **Authorisation in the copy.** A SQL state flip alone is **not** enough: the close gate
  refused `S20` at act 114 with `closure_tranche_not_authorised` because
  `authorisation_review_id` was null. The copy then gained the shape the real chain produces —
  a `programme_tranche_review` for **tranche 8** with decision `continue`, linked as tranche
  9's `authorisation_review_id` — and the close passed. That is the gate doing its job: the
  authorisation that unblocks tranche 9 is the tranche-8 review, never a state edit.
- **Run.** `python3 scripts/rework-batch.py --tranche 9 --snapshot /tmp/t9-exec/snap/data
  --content-dir docs/evidence/rework --journal /tmp/t9-exec/tranche-9.jsonl --publish`, with
  `PROGRAMME_RECORD_BIN` and `PROGRAMME_RECORD_LOCAL_BIN` both on the lane build,
  `SNAPSHOT_DATABASE_URL` and the three `DATABASE_*` URLs on the copy, `APP_KEY`, `TENANT`, and
  the factory's two delegated identities (`CONVEYOR_E2E`, `CONVEYOR_APPROVER`).

## Result

| member | receipt | checks | factory | publisher | journal time |
|---|---|---|---|---|---|
| S18 | green | 16 | exit 0 | exit 1 (3 non-required refusals) | 20:01:20Z → 20:02:25Z |
| S20 | green | 18 | exit 0 | exit 1 (6 non-required refusals) | 20:05:03Z → 20:06:03Z |
| S21 | green | 16 | exit 0 | exit 1 (3 non-required refusals) | 20:03:16Z → 20:04:15Z |

`check-tranche-exit.py --tranche 9` at one snapshot sha (`2c6c80538`) exits 0 with
`ready: true`, every member green and fresh; the exit record is committed beside this file as
`execution-rehearsal-exit.json` (S18 16, S20 18, S21 16 checks; S18/S21 active, S20 closed).

## Findings

1. **The transport split — fixed on this branch.** `rework-project.py` passes
   `PROGRAMME_RECORD_BIN` only for the actions it marks branch-only; its reads go through
   `programme-record.py`, whose transport is the *deployed* SSH→kubectl path unless
   `PROGRAMME_RECORD_LOCAL_BIN` is set. The first rehearsal attempt therefore read production
   while its writes would have landed on the copy. `scripts/rework-batch.py` now derives
   `PROGRAMME_RECORD_LOCAL_BIN` from `PROGRAMME_RECORD_BIN` (and prints which binding it used),
   `scripts/rework-project.py` binds it at import the same way, and the batch self-test asserts
   that the driver's own env is sufficient and an explicit value is never overwritten.
2. **The publisher exits 1 on non-required categories.** `compliance-review` (empty Waivers
   heading), `statement-of-intent` (no contract row) and `waiver` (no row) refuse with
   `EMPTY_POINTER` — 3, 6 and 3 refusals for S18, S20 and S21. Every *required* category is
   applied and the receipts stay green; this is the known standards defect, not a tranche-9
   blocker. A future fix belongs to the standard's templates, never to an invented waiver.
3. **Receipts are tracked files.** A resume after a blocked member is refused by
   `refuse_dirty` until the partial run's receipts and publisher journal are committed in the
   run's worktree. The rehearsal used a checkpoint commit; the real run starts clean and does
   not hit it.
4. **The S21 reopen works as designed.** The production-derived record carries S21 `closed`;
   the factory's first act reopened it, and the receipt's `S21-project` check passes with
   `project S21 is active` — the manifest pin and the record agree after the rework.

## What this does and does not prove

It proves execution at the lane's head: the three packs pass the factory, the publisher applies
the required documents, the receipts are green and the tranche exit holds at one sha. It does
**not** authorise the real tranche, and the receipts it produced are rehearsal receipts on a
disposable copy — they are not the delivery's evidence. The real run still requires the
authorisation the readiness gate names: the tranche-8 review recorded by #755, with tr5–tr8
delivered on the record being executed.

## Step-0 rehearsal on a production-shaped record (2026-11-29)

The 2026-11-28 rehearsal above ran on the rebuilt replay, which **already carried the ten readiness
acts**; it never proved the step that creates them. That omission mattered: production carries
**zero** `programme_cadence` rows at `period='tranche-9'` and zero `document` rows at
`unit='tranche-9'`, and #852 — the promotion unit the gate named — closed at 15:52Z on 2026-11-28,
before the 19:20Z restage. Nothing would have carried the acts to the record execution reads.

### Setup

- **Copy.** `pg_dump` of production (17 MB) restored into a fresh `postgres:18` container
  `conveyor-t9-exec` on `127.0.0.1:55481`, schema **111**, chain tr0–4 `closed` / tr5 `authorised` /
  tr6–13 `planned`, S18 `active`, S20/S21 `closed`, and **0** tranche-9 cadences/documents. The same
  dump was restored a second time into `conveyor_pristine` for the integrity diff.
- **Binary.** Built from the merged lane head `180f8eb02` (main `19042b246`, migration 0111) with
  `cargo-guard.py`, copied immediately to `/tmp/t9-exec-bin/conveyor`, and used as both
  `PROGRAMME_RECORD_BIN` and `PROGRAMME_RECORD_LOCAL_BIN`.
- **Scratch worktree.** `/tmp/t9-exec-wt` detached at `180f8eb02`, so receipts and publisher
  journals never touch the lane's tree.
- **Inputs.** `docs/evidence/record/inputs/tr9-exec/` — the canonical ten slots, provenance in its
  README.

### Result

| step | command | result |
|---|---|---|
| gap proof | batch `--dry-run` on a snapshot with only `tranches[9].state` flipped to `authorised` | **exit 1**, `neither the tranche 9 refinement nor the WBS has a WSJF for project S18` |
| fixture | `continue` review of tr8 linked as tr9's `authorisation_review_id` (copy only) | tr9 `authorised`, review `01a225fd-a95d-785d-bf74-983495fb39b6`, `evidence.fixture=true` |
| step 0 | `scripts/rework-readiness.py --tranche 9 --inputs …/tr9-exec --bin …` | **exit 0**, ten acts, four cadences read back |
| dry run | batch on a fresh snapshot of the copy | **exit 0**, `S18 DRY`, `S20 DRY`, `S21 DRY`, `{"blocked":0,"green":0,"red":0}` |
| factory | batch `--publish` | **exit 0**, S18 16 / S20 18 / S21 16 checks, all `RECEIPT_GREEN` |
| exit | `check-tranche-exit.py --tranche 9` | **exit 0**, `ready: true`, every member green and fresh at `180f8eb02` |

The gap's **first** refusal is the refinement WSJF, not the demo cadence: `wsjf_for()` runs while
the project commands are built, before `demo_cadence()` is called. Both are the same missing
readiness step, and the message names the member.

Step-0 ids minted on the copy (execution will mint its own into `cadences-exec.json`): pi
`01a225fd-bc24-7083-93aa-845b0eabc457` · refinement `01a225fd-bc5e-7c72-89f5-5c47f58f9510` · demo
`01a225fd-bc99-702d-a398-daa8ac211537` · retro `01a225fd-bcd0-7f0a-8388-903b94403767` · pi-plan
`01a225fd-be4f-778e-94ba-52057a38e57a` · pi-objectives `01a225fd-bd51-73f8-b900-7db4971ae790` ·
plan approval `01a225fd-bf2f-77ac-842e-1b3aeaf16220` (`plan`/`approved`) · lesson
`01a225fd-bf7f-7e08-9505-2e36fad00bd2` (`independent_count=2`).

The receipts consume the step-0 rows **by identity**, not merely by presence: `S21-pi-cadence`
names `01a225fd-bc24` and `01a225fd-bc5e`; `S21-pi-plan` / `S21-pi-objectives` pass; `S21-lessons`
names `01a225fd-bf7f`.

### Integrity

176 tables compared between the pristine restore and the rehearsal copy: **23 changed, all in the
rework domain** (`action_invocation`, `approval`, `approval_decision`, `architecture_artifact*`,
`audit_event`, `comment`, `document`, `event`, `gate_refusal`, `governed_asset`, `lesson`,
`programme_cadence`, `programme_demo_credit`, `programme_tranche_review`, `project_baseline`,
`project_register_item`, `revision`, `trace_link`, `wbs_node`). **No table lost a row and no table
was created.**

### Audit correction

The independent audit found one defect: the canonical refinement slot was the `_correction` layer,
whose S21 re-estimate still said 4 packages and `wbs_absent`. The `_v3` layer carries the measured
**5-package** S21 (the two closure packages clear on the factory's reopen); the slot is now `_v3`,
and step 0 was re-applied to the copy on its adopt path (a `cadences.update` with If-Match) and
read back. The WSJF inputs are identical across the layers, which is why every gate stayed green;
the correction removes superseded prose from what execution would write. A resumed run also
re-invokes `cadences.approve_plan`; the engine kept one approval row (measured: 1).

### What this rehearsal proves — and what it does not

It proves the **mechanism** end to end from a production-shaped record that did **not** have the
readiness rows: step 0 creates them, the snapshot carries them, the batch preflights, the factory
publishes and verifies, and the tranche exit holds. It does **not** prove a live authorisation:
tr5–tr8 are unexited, the fixture is labelled and exists only on the disposable copy, and the live
exit remains the review chain's. The exit record for this rehearsal is
`execution-rehearsal-exit-2026-11-29.json`; the 2026-11-28 record beside it remains history.

## Re-qualification on the main that will execute it (2026-11-29, later slice)

The 2026-11-29 rehearsal above ran at `180f8eb02` on the factory code **before** PR #986 and on
migration 0111. Production now carries migration **114**, and `origin/main@47f0565c8` carries
#986 (the tranche-4 exit) and #930 — both change the scripts this lane executes. This slice merged
main (merge commit `cc5215257`, parents `b76564724` + `47f0565c8`) and re-ran the whole chain from
a fresh production dump.

### Setup

- **Copy.** Read-only `pg_dump` of production at 2026-11-29T14:23Z (17.7 MB, schema **114**),
  restored into a fresh `postgres:18` `t9rq-pg` (`127.0.0.1:56872`); the identical dump restored
  into `t9rq-pristine` (`127.0.0.1:56914`) for the integrity diff. Roles: `conveyor_migrate`
  (superuser), `conveyor_runtime` and `process` `NOSUPERUSER NOBYPASSRLS` (the engine refuses a
  privileged runtime role, measured: `role conveyor_runtime must be NOSUPERUSER NOBYPASSRLS`).
- **Record before any act.** tr0–4 `closed`, tr5 `authorised`, tr6–13 `planned`; **0**
  `programme_cadence` rows at `period='tranche-9'`; S18 `active`, S20/S21 `closed`.
- **Binary.** `cargo-guard.py build --locked --bin conveyor` from `cc5215257`, copied to
  `/tmp/t9-merged-bin/conveyor`; it embeds 0114 (the migration's
  `capability_agent_timeout_secs_check` SQL is in the binary) and re-applies its runtime grants.
- **Scratch worktree.** `/tmp/t9-requal-wt` detached at `cc5215257`.
- **Inputs.** `docs/evidence/record/inputs/tr9-exec/` (unchanged since `b76564724`).

### Result

| step | command | result |
|---|---|---|
| planned-state refusal | batch `--dry-run` on a fresh **planned** snapshot | **exit 1**, exactly `tranche 9 is 'planned'; only authorised/closed/in_review may be reworked` |
| gap proof | the same dry run with only `tranches[9].state` flipped to `authorised` in the snapshot copy | **exit 1**, exactly `neither the tranche 9 refinement nor the WBS has a WSJF for project S18` |
| fixture | `continue` review of tr8 linked as tr9's `authorisation_review_id` (copy only, `evidence.fixture=true`) | tr9 `authorised`, review `01a2278c-ebea-7f67-b970-a41491009d04` |
| step 0 | `scripts/rework-readiness.py --tranche 9 --inputs …/tr9-exec --snapshot <fresh> --out … --bin …` | **exit 0**, ten acts; four cadences read back |
| dry run | batch on a fresh snapshot after step 0 | **exit 0**, `S18 DRY` / `S20 DRY` / `S21 DRY`, `{"blocked":0,"green":0,"red":0}` |
| factory | batch `--publish` with both `PROGRAMME_RECORD_*` on the lane build | **exit 0**, S18 16 / S20 18 / S21 16 checks, all `RECEIPT_GREEN` |
| exit | `check-tranche-exit.py --tranche 9 --snapshot …` | **exit 0**, `ready: true`, no blocking; record `execution-rehearsal-exit-2026-11-29-requal.json` |

Step-0 ids minted on the copy (execution mints its own): pi `01a2278c-f64c-7a63-abcd-00c23d67be84`
· refinement `01a2278c-f66e-7a8f-90bf-7ee257ff93ac` · demo
`01a2278c-f68a-7fbb-b082-d9f288154277` · retro `01a2278c-f6a8-7eca-b0cb-9f2de0212c61` · PI plan
`01a2278c-f738-75be-9a51-63732f2ab58b` · PI objectives `01a2278c-f6ef-76ce-a7b3-591d9d519f70` ·
lesson `01a2278c-f7d5-78e4-a5a7-ae33a30ba942`. The PI cadence is `awaiting_approval` with the
delegated plan approval under `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the receipts consume the
rows by identity (`S21-pi-cadence` names the pi and refinement ids; `S21-lessons` names the
lesson).

### What main's new factory code did — measured, not assumed

- `S18-contract` / `S20-contract` / `S21-contract` all **PASS** with a live
  `kind=delivery_contract` row: `verify-project.py`'s kind filter (main's #986) refuses an SoAW
  standing in for the contract, so the packs' delivery contracts are what the check read.
- `closure outputs: not applicable (the project stays active)` printed for S18 and S21; the
  factory cleared the stale `closure_outputs` meta (main's #986) and both receipts stayed green.
- The publisher's dry run reported **9 authored rows under `skipped`** and did not crash (main's
  authored-skip fix); every required category applied and the receipts are green.
- The S20 close is a **two-pass dependency, by design**: the first factory pass reached
  `projects.close` at act 114 and was refused `closure_mandatory_artefacts_missing` (missing
  `project-registers`, `project-wbs`) — the close gate reads published documents the publisher
  composes from the factory's own rows. `rework-batch.py::run_one` treats exactly this refusal as
  a dependency, not a retry: it snapshots, publishes, and re-runs the factory; S20 closes on the
  resumed pass (`09 projects.close ok`, `S20: 9 acts recorded`). Both lines are in the run's log;
  the receipt is from the post-publish, post-resume state (18/18). A close-bound project therefore
  always logs one expected refusal under `--publish`.
- `load_snapshot_sha` cited `cc5215257` (the manifest's own sha; main's `unknown` fallback was not
  needed).
- `S20-contract` passed against S20's closed row with the closure-outputs/closure-gate checks
  intact; S20's receipt is 18 checks.

### Integrity

177 tables compared count-for-row between the rehearsal copy and the pristine restore: **23
changed, all in the rework domain** (`action_invocation`, `approval`, `approval_decision`,
`architecture_artifact`, `architecture_artifact_entry`, `architecture_artifact_link`,
`architecture_compliance_review`, `architecture_contract`, `audit_event`, `comment`, `document`,
`event`, `gate_refusal`, `governed_asset`, `lesson`, `programme_cadence`,
`programme_demo_credit`, `programme_tranche_review`, `project_baseline`, `project_register_item`,
`revision`, `trace_link`, `wbs_node`). **No table was created or lost and no table lost a row.**
The fixture's tr9 state change and the review are the only changes outside those row counts. The
full table-by-table count is retained in `execution-rehearsal-integrity-2026-11-29-requal.txt`
(177 tables; the 23 changed rows are listed there).

### What this proves — and what it does not

It proves the mechanism end to end on a production dump at the schema and factory code execution
will run. It does **not** prove a live authorisation: tr5–tr8 are unexited, the fixture is labelled
and exists only on the disposable copy, and the live exit remains the review chain's (#958 →
#959 → #755 → #952). The real record was only read.

## Re-qualification at schema 116 on main@5183c30ed (2026-11-29, third slice)

The 114 re-qualification above ran at `cc5215257`. Production then moved to schema **116** (main's
#1035/#1036/#1038/#1040 include the 1 MiB body cap 0115 and the kata contract instrument 0116),
and the lane merged `origin/main@5183c30ed` as `dba2aa370`. This slice re-ran the whole chain on
fresh copies of a production dump at 116.

### Setup

- **Copies.** Two fresh `postgres:18` restores of a read-only production dump at schema **116**:
  `t9b-pg` (`127.0.0.1:59799`, the rehearsal copy) and `t9b-pristine` (`127.0.0.1:59802`). Record
  before any act: tr0–7 `closed`, tr8 `authorised`, tr9–13 `planned`; **0**
  `programme_cadence` rows at `period='tranche-9'`; S18 `active`, S20/S21 `closed`.
- **Binary.** `cargo-guard.py build --locked --bin conveyor` at `dba2aa370`, copied immediately to
  `/tmp/t9b-bin/conveyor` (sha256 `97da0d3ab6fa4531b4e599da8ad0f972c43d125aec93b5335cbbfac6d22ab27c`).
  It embeds 0115 (`1048576`) and 0116 (`kata_contract_threshold_text`); `conveyor migrate` exited 0
  (`migrations applied and runtime grants re-applied`, `"migrations":113`) and the copy stayed at
  schema 116.
- **Scratch worktree.** `/private/tmp/t9b-wt` detached at `dba2aa370`; the factory ran from it so
  receipts and publisher journals never touched the lane.
- **Snapshots.** `/tmp/t9b/snap-pre` (1134 files, `generated_at` `2026-11-29T21:15:35.923095Z`,
  manifest sha256 `a6b40015f592cd7968262d80af346adeacdbe73861f043a7fd32117f4268c074`, `git_sha`
  `dba2aa370…`), `/tmp/t9b/snap-fixture`, `/tmp/t9b/snap-post`.

### Result

| step | command | result |
|---|---|---|
| planned refusal | batch `--dry-run` on `snap-pre` | **exit 1**, exactly `tranche 9 is 'planned'; only authorised/closed/in_review may be reworked` |
| gap proof | `snap-gap`: only `tranches[9].state` flipped to `authorised` | **exit 1**, exactly `neither the tranche 9 refinement nor the WBS has a WSJF for project S18` |
| fixture | `continue` review of tr8 linked as tr9's `authorisation_review_id` (copy only, `evidence.fixture=true`) | tr9 `authorised`, review `01a2294e-3d39-724f-9130-2e907b873470` |
| step 0 | `rework-readiness.py --tranche 9 --inputs …/tr9-exec --snapshot snap-fixture/data --out … --bin /tmp/t9b-bin/conveyor` | **exit 0**, ten acts; four cadences read back |
| dry run | batch on `snap-post`, taken after step 0 | **exit 0**, `S18 DRY` / `S20 DRY` / `S21 DRY`, `{"blocked":0,"green":0,"red":0}` |
| factory | batch `--publish` with both `PROGRAMME_RECORD_*` on the lane build | **exit 0**, S18 16 / S20 18 / S21 16 checks, all `RECEIPT_GREEN` |
| exit | `check-tranche-exit.py --tranche 9 --snapshot snap-post/data` | **exit 0**, `tranche 9 exit criteria hold: every member is green and fresh` |
| content checks | `rework-content-check.py` ×3 at `snap-post` | **exit 0** for S18 (`--closes false`), S20 (`--closes true`), S21 (`--closes false`) |

Step-0 ids minted on the copy (execution mints its own): pi `01a2294e-6e40-7b05-9217-57fc5777cc16`
· refinement `01a2294e-6e70-7d2f-93d6-b9d8ae9cd404` · demo `01a2294e-6ea3-7f94-bbb5-3fecde871718`
· retro `01a2294e-6ed0-7164-9c9a-7be88cfe79c2` · PI plan `01a2294e-6f7e-77db-8362-e3706a6b020f` ·
PI objectives `01a2294e-6f22-7097-a6cf-59610f89c200` · lesson `01a2294e-7047-79d2-99b9-e1f918cc5355`.
The PI cadence is `awaiting_approval` with the delegated plan approval under
`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

### What main's code did — measured

- `S18-contract` / `S20-contract` / `S21-contract` all PASS against live `kind=delivery_contract`
  rows (`S18` `01a2294f-358b…`, `S20` `01a22950-664d…`, `S21` `01a22951-fa1a…`), each approved by a
  board decision whose approver (`01a1e8a7…`) differs from the requester (`01a1e607…`).
- `closure outputs: not applicable (the project stays active)` printed for the non-closing members;
  the factory cleared stale closure meta and the receipts stayed green. On the record the factory
  left S18 `active`, S20 `closed`, S21 `active`.
- The publisher's skip lists carried **38** authored entries across the run and did not crash.
- The S20 close was the expected two-pass dependency: act 114 refused
  `closure_mandatory_artefacts_missing` (missing `project-registers`, `project-wbs`), the batch
  snapshotted, published and resumed, and `09 projects.close ok` recorded the close; S20's receipt
  is from the post-publish state (18/18).
- `load_snapshot_sha` cited `dba2aa370…` (the manifest's own sha; no `unknown` fallback).

### Integrity

177 tables compared count-for-row between `t9b-pg` and `t9b-pristine`: **23 changed**, all in the
rework domain — the same set as the 114 run: `action_invocation`, `approval`, `approval_decision`,
`architecture_artifact`, `architecture_artifact_entry`, `architecture_artifact_link`,
`architecture_compliance_review`, `architecture_contract`, `audit_event`, `comment`, `document`,
`event`, `gate_refusal`, `governed_asset`, `lesson`, `programme_cadence`, `programme_demo_credit`,
`programme_tranche_review`, `project_baseline`, `project_register_item`, `revision`, `trace_link`,
`wbs_node`. **No table was created or lost and no table lost a row.** The pristine copy still reads
schema 116, tr9 `planned`. The per-table count is in
`execution-rehearsal-integrity-2026-11-29-requal2.txt`; the exit record is
`execution-rehearsal-exit-2026-11-29-requal2.json`.

### What this proves — and what it does not

It proves the mechanism end to end at the schema and factory code execution will run. It does
**not** prove a live authorisation: the fixture is labelled and copy-only, the copy's record reads
tr7 `closed` / tr8 `authorised` / tr9 `planned` at dump time, and the live exit remains the review
chain's (#952 → #755). The real record was only read.

## Final re-qualification after main@d23efc0e8 (2026-11-30)

The 5183c30ed run above was superseded within the hour: main gained the tranche-7 review (#1059)
and the tranche-8 live factory/exit (#1060), which changes Rust (`process_seed`, the S13 catalogue)
and the record. The lane merged `origin/main@d23efc0e8` as `d8c421125` (the journal is a union —
main's ten tranche-8 acts first, then the lane's ten tranche-9 acts; 536 entries, well formed), the
binary was rebuilt, and the chain was re-run on fresh copies of a **new** production dump.

### Setup

- **Copy.** Read-only `pg_dump` of production at 2026-11-30 (22.6 MB, schema **116**, the live tr8
  execution included), restored into `t9c-pg` (`127.0.0.1:59901`) and the identical dump into
  `t9c-pristine` (`127.0.0.1:59902`). Record before any act: tr0–7 `closed`, tr8 `authorised`,
  tr9–13 `planned`; **0** `programme_cadence` rows at `period='tranche-9'`; S18 `active`,
  S20/S21 `closed`.
- **Binary.** rebuilt at `d8c421125`, copied to `/tmp/t9c-bin/conveyor`
  (sha256 `1d27f4e41d91838124697a6d9686ff1ca8bee69d3683e150d351a70967924f9b`); it embeds 0116 and
  the #1060 catalogue workflow names; `conveyor migrate` exit 0 and the copy stayed at 116.
- **Snapshots.** `/tmp/t9c/snap-pre` (`git_sha` `d8c421125…`, `generated_at`
  `2026-11-29T21:45:45.496539Z`), `snap-gap`, `snap-fixture`, `snap-post`.
- **Scratch worktree.** `/private/tmp/t9c-wt` at `d8c421125`; the factory ran from it.

### Result

| step | result |
|---|---|
| planned refusal | **exit 1**, exactly `tranche 9 is 'planned'; only authorised/closed/in_review may be reworked` |
| gap proof (`snap-gap`, state flipped) | **exit 1**, exactly `neither the tranche 9 refinement nor the WBS has a WSJF for project S18` |
| fixture (copy only, `evidence.fixture=true`) | tr9 `authorised`, review `01a22afc-a48f-71a3-99dd-45a9ca6a6086` |
| step 0 | **exit 0**, ten acts; four cadences read back; **one** plan approval row |
| dry run (`snap-post`) | **exit 0**, `S18 DRY` / `S20 DRY` / `S21 DRY`, `{"blocked":0,"green":0,"red":0}` |
| factory `--publish` | **exit 0**, S18 16 / S20 18 / S21 16 checks, all `RECEIPT_GREEN`; the S20 two-pass close again logged the expected `closure_mandatory_artefacts_missing` refusal before `09 projects.close ok` |
| exit | **exit 0**, `tranche 9 exit criteria hold: every member is green and fresh` at `d8c421125…` |
| content checks | **exit 0** for S18, S20, S21 at `snap-post` |

Step-0 ids: pi `01a22afc-bf68-7a74-8e6c-9a2cbd7e0d64` · refinement
`01a22afc-bf8c-742b-a6e4-f4f435a73ada` · demo `01a22afc-bfa9-70a0-824e-f0916e883441` · retro
`01a22afc-bfc5-78d3-905f-d1effa197ade` · PI plan `01a22afc-c047-774d-9437-f28e9d871326` · PI
objectives `01a22afc-c003-71cf-8434-9be7a2ab77c2` · lesson `01a22afd-5929-7bd2-bf86-3419216045db`.

### The one defect this run caught — and its fix

The first step-0 invocation carried the lane's **previous** `cadences-exec.json` as its `--out`
state file. The driver is resumable and adopts a lesson id recorded in that file without checking
the record; on a *different* record it printed `lessons.propose k1: adopted (01a2294e-7047…)` for
a row that does not exist there. The fix is procedural: the state file is valid only for the record
that created it, so it was cleared and step 0 re-run — the four cadences and both documents were
adopted from the record by their natural keys, and the lesson was genuinely proposed
(`01a22afd-5929…`). The driver is vendored byte-identical from #963; changing its adoption contract
is a programme decision, not a fork for this lane.

### Integrity and closing state

177 tables compared count-for-row between `t9c-pg` and `t9c-pristine`: **23 changed**, the same
rework-domain set as the two earlier runs; **no table created or lost and no table lost a row**.
The pristine copy still reads schema 116, tr9 `planned`. Record after the factory: S18 `active`,
S20 `closed`, S21 `active`; tr9 `authorised` (fixture only). The per-table count is in
`execution-rehearsal-integrity-2026-11-30.txt`; the exit record is
`execution-rehearsal-exit-2026-11-30.json`.

It proves the mechanism end to end at the schema and factory code execution will run. It does
**not** prove a live authorisation: the fixture is labelled and copy-only, and the live chain is
tr8 `authorised` (tr9 becomes `authorised` only through #755's tranche-8 review). The real record
was only read.
