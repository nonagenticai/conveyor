---
document: procedures/programme-rebaseline-record
version: 1
status: current
owner: programme-architect (prepared by the A4 delivery session, issue #3814)
reviewer: programme-owner
review_date: 2027-01-15
category: programme-procedure
programme: conveyor buildout
rationale: the ordered governed procedure to record the accepted 2026-12-26 re-baseline (A4) through scripts/programme-rebaseline-record.py and scripts/programme-record.py, with the owner acceptance as its precondition and every engine gap named.
---

# Procedure — record the accepted A4 re-baseline

**Precondition: the owner acceptance is recorded first.** **No step runs before** the owner has
signed the acceptance and the programme has published the `decision` document (category
`decision`, status active) referenced as `--decision-ref`. The recorder **writes no owner, no
`approved_by`, no `SRO` and decides no gate**; without that document every mode refuses with
**no write**. The sign-off request is
`docs/plans/architecture/a4-owner-decision-request-2026-12-26.md`; the dossier is
`docs/plans/architecture/a4-acceptance-dossier.md`.

**Precondition: change control CR-A4-01 is approved** and the programme management, governance
and boundary baselines are taken (`programmes.baseline`) and approved by a separate approver
(`programmes.baseline_approve`; that Board/owner act is step 5). The recorder never calls
`programmes.baseline` or `programmes.baseline_approve` — it only reads the approved baseline id
in preflight. Record the approved change register item id for `--change-ref` and the approved
programme baseline id (read by preflight).

## Ordered steps

1. **Owner acceptance** — the owner signs the acceptance and the 27 owner decisions; a
   published `decision` document exists and its id is `--decision-ref`. No session signs it.
2. **Preflight** — `python3 -I scripts/programme-rebaseline-record.py --plan
   docs/plans/architecture/a3-remediation-plan.json --preflight --decision-ref <uuid>` must
   exit 0 with an empty `missing` list (it checks the registry, the published decision document,
   tranches 0–13 in state `planned`, and an approved management/governance/boundary programme
   baseline; it prints `pending` items such as a missing `tranche.reopen` gate).
3. **Request gates** — `python3 -I scripts/programme-rebaseline-record.py --plan
   docs/plans/architecture/a3-remediation-plan.json --request-gates --decision-ref <uuid>
   --evidence docs/evidence/architecture/a4-apply-evidence.md` opens the pending
   `tranche.reopen` gates (tranche 0 to `authorised`, any closed/authorised plan tranche to
   `planned`) with a literal `target` tranche uuid and no `action`/`input` (the gate payload
   `approvals.request` accepts — `tranches.reopen` declares no approval target) and one
   `benefits.unlink` gate per planned unlink (gate and action `benefits.unlink`, input
   `{id: <link id>}` — the engine computes the target `benefit/<link id>/unlink`; a destructive
   gate needs evidence, so the request carries an explicit `evidence_waiver_reason` naming the
   acceptance decision and the A3 finding). A **distinct approver** decides each gate. The
   recorder never decides one.
4. **Apply** — with the owner acceptance recorded and preflight green:
   `python3 -I scripts/programme-rebaseline-record.py --plan
   docs/plans/architecture/a3-remediation-plan.json --apply --decision-ref <uuid> --evidence
   <path> [--change-ref <uuid>] [--cards <file>] --quiet --json <out>`. It is resumable: every
   act reads the live row first, skips what is done, writes only through
   `scripts/programme-record.py` with its read-back, and reports blocked acts with no doomed
   write. Order inside apply: benefit profile updates; project `programme_meta`; typed `needs`
   project dependency edges; `tranches.update` 0–13; `tranches.retire` 14–17 as superseded
   history; architecture contract requests; scope baselines (`projects.baseline` kind `scope`)
   where the charter gate is approved and `--cards` names every work_package; benefit links;
   the archive-blocked untranched rows; tranche 0 authorisation. A second run invokes no write.
5. **Distinct approver acts** — the Board/owner approves the requested architecture contracts
   (`architecture.contracts_approve` with the Board decision and `delegation_ref`) and every
   baseline gate opened by `projects.baseline`; the programme baselines are approved by the
   distinct approver. The recorder never approves.
6. **Authorise tranche 0** — only on the accepted baseline and with the approved
   `tranche.reopen` gate, `--apply` calls `tranches.reopen` `to_state=authorised` for tranche 0.
   `tranches.reopen` is registered (PR #3780 landed); it is blocked today by the gap in the next
   section (a `planned` genesis tranche is not reopenable to `authorised`). Do not authorise any
   later tranche here: tranche N+1 is authorised only by tranche N's recorded review
   (`tranches.review` `continue`).

## Verification and post-checks

- `bash scripts/ci/tests/programme_rebaseline_record.sh all` (A4REC.1–7) — offline harness, green
  before the PR.
- Dry run: `python3 -I scripts/programme-rebaseline-record.py --plan
  docs/plans/architecture/a3-remediation-plan.json --dry-run --json <out>`; the committed run
  against A3 head `1d9fc83cd003` is
  `docs/evidence/architecture/a4-recording-plan-2026-12-26.json`.
- After apply: `python3 scripts/audit-programme-conformance.py` (0 P0/P1 on the accepted
  baseline), `python3 scripts/verify-project.py --project <KEY> --snapshot <fresh>`, and
  `python3 scripts/check-tranche-exit.py --tranche 0 --snapshot <fresh>` before tranche 0's
  review.

## Engine-surface and prerequisite gaps (no step may work around them)

| Gap | Effect | Required fix |
|---|---|---|
| `tranches.reopen` not registered on main (PR #3780 / issue #3728) — landed 2026-12-27, the live registry carries the action | preflight refuses when absent; tranche reopen and authorisation cannot run | land PR #3780 (done) |
| `planned` genesis tranche cannot be authorised (`reopen_tranche_tx` accepts only `closed`/`authorised`; `tranches.authorise` needs a `continue` review of tranche −1) | tranche 0 stays planned after the U2 reset | engine path authorising the planned genesis tranche under an approved `tranche.reopen` gate |
| `projects.archive` accepts only `closed` | the 3 active untranched rows stay unarchived | governed archive path for an active non-programme row (or the owner retires them) |
| no action creates WBS-to-WBS `needs` edges (3,155) | WBS skeleton records nodes and scope baselines, not its dependency edges | governed WBS dependency action |
| `project_dependencies.create` refuses a `needs` edge (from needs to) over its inverse `blocks` edge (to blocks from): the cycle check treats every kind as a directed from → to edge, and `projects.programme_meta` maintains the `blocks` edges from `meta.depends_on` that the start gate reads | the 203 plan `needs` edges are recorded as those inverse `blocks` edges (and their typed `meta.depends_on` entries); no parallel `needs` row is written | engine cycle check normalising `needs` against `blocks`, or one typed edge form |
| no action records programme-definition jobs (4) | jobs stay seed-only | governed programme-definition job surface |
| `projects.baseline` needs an approved `charter` gate and a `card_id` on every work_package | 80 scope baselines blocked until charters approved and 294 cards exist and `--cards` maps them | charter approvals + cards; then rerun apply |
| `tranches.update baseline_ref` needs an approved change register item in the programme | tranches update without `baseline_ref` unless `--change-ref` is supplied | approve the change and pass `--change-ref` |
| benefit gaps: B8 live profile, B1 project_id, B8-LIVE-GEMBA link fields | those links stay unrecorded | owner/BCM supplies the profile and fields |
| `benefits.link` requires `output_ref` to name a live `wbs_node`; the A3 skeleton nodes are recorded only through `projects.baseline` (blocked on charter gates and work_package cards) | the 4 `a3_wbs_deliverable` links (B9, B10, B11, B12) stay blocked until the skeleton exists | record the skeleton (charter approvals + 294 cards, then apply) |

## Refusal and failure handling

- A refusal from `programme-record.py` (non-zero) stops apply at that act; prior acts already
  read back are recorded in the `--json` output; rerun resumes and skips them.
- A missing gate or a refused write invokes no further write; never retry in a loop.
- Never edit an action input to force a write the engine refuses; record the gap and stop.
