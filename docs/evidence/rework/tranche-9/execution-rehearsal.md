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
