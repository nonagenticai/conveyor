# The benefit realisation acts, measured live (2026-12-06)

Receipt for conveyor#1478. Every value below was read from the live engine on 2026-12-06; the
record ids are the rows the actions wrote. The owner's direction of 2026-12-04 ("keep everything
and extend", recorded on the issue) is the decision behind every justification here.

## @verify=BEN.P1.1 — B2's zero-use toolkits carry a decision

The plan's `u6-inventory.md` instrument is still on the unmerged `issue/853-benefits-u6` lane; the
product's own instrument answers the same question and is the one used here.

- Live instrument: `tools.usage` (the tool ledger) over every published toolkit version.
- Zero-use toolkits (every published version at 0 calls): **`ops`, `retrieval`, `scientific`** —
  three, not the plan's four named toolkits (`artifacts`, `billing`, `worker_management` are not
  live toolkits and are not counted).
- Justifications recorded: `ops` is in active use through the gated actions (restart/rollback/pods
  were invoked through the engine on 2026-12-06; its tool rows are the broker's equivalent);
  `retrieval` is kept for agent knowledge retrieval; `scientific` is the prover surface, used
  through the lean4 path. **Unjustified: 0.**
- Post measurement `01a249cd-0435-7016-ad99-84499813a5f0` (0.0 unjustified zero-use toolkits);
  B2's transition `01a227ae-3715-732f-b378-943bddbe6932` v4 carries the decision and the reading.
  The first clause (every service a job uses is a toolkit) remains partial — inference is reached
  as an action with no toolkit — and is recorded as such, not claimed.

## @verify=BEN.P2.1 — B7's sitting is held and its post measured

- Meeting `01a24269-efc6-7a65-b3f4-99f093d53f90` (type `t19f_live_gate_forum` v2), convened by the
  accountable seat (`conveyor-approver`), closed at `2026-12-04T18:57:11Z`.
- Item `01a2426a-2dd2-743b-8286-5265d8ab5157` resolved to approval
  `01a24268-ca98-789a-a7db-6380cea28285`: outcome `decision`, `counted_positions` 1,
  `decisions_written` 1, quorum 1 — the approval is approved through the meeting
  (`via.surface=meeting`).
- Minutes `01a2426a-dc7c-7ca2-872f-ccf66dd7c86a` published and approved; the earlier inquorate
  convening (`01a24269-16b7-7a3c-90a4-80a558c32ce1`) is closed with minutes
  `01a2426b-2be2-7a4b-aec0-1fab9c083c88`.
- Post `01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2` (1.0 meeting); `benefits.transition_list` B7
  `post_measured_at: 2026-12-04T18:57:30Z` (transition `01a22618-9415-7b47-9945-fec119a57b23` v6).

## @verify=BEN.P3.1 — B3's development run reaches live verification

The first certified run of the `dev.*` family (#1420, closed; PR #1423 merged `07842b44`):

- `dev.open` chartered `nonagenticai/conveyor#1565` as development project
  `01a249c4-506f-71ba-bac5-bac6ad64776a`.
- Steps recorded through `dev.implement`: branch `issue/1565-policy-governed-ops-gate` →
  pull_request #1566 (`14cde59a2…`) → ci (run `47406147187`, green) → merge (`9a49a996a…`) →
  rollback_plan (tested: the serve rollback `2e576b8a` → `42c1ee91` and back, health 200) →
  deploy (`2e576b8a…`, migration generation 141) → live_verify (health 200 at the digest).
- Gates opened by `dev.verify`/`dev.merge`/`dev.release` and decided by `conveyor-approver`:
  `01a249c5-67e4-7e4a-b7ce-9f99552c2aa7`, `01a249c5-ab92-76a2-ace8-c1b28aba0266`,
  `01a249c5-f302-7424-b5ec-233272c856fa`.
- The project **closed**; its closure names the PR, the CI run, the reviewer, the merge SHA, the
  deployed digest and the live check.
- B3 post `01a249c6-a1b4-75c2-a5f8-c4aa48904f54` (1.0 development run; the count is the `dev.*`
  family's runs reaching live verification — the earlier `development_projects.charter` row
  conveyor#837 predates the family and is not counted); transition
  `01a227ae-4f86-7b95-8dc0-8f1e259a4341` v5 with `post_measured_at` set.

## @verify=BEN.P4.1 — B4's position is a recorded decision

- Reachability re-evidenced: `https://conveyor.nonagentic.ai/`, `/design/` and
  `/design/index.html` return 200 (the API returns 401, as designed).
- Interim measurement `01a249c7-404a-7c31-816e-0cb7516f02c1`: 0.0 outside contributions.
- B4's transition `01a227ae-767c-7574-a1bc-4f703f411dc1` v4 carries the decision: no outside
  contribution is solicited (the owner's recorded default, 2026-12-04); the reachability half is
  the programme's act; the contribution is external. Readiness `partial`, post null — the
  realisation is not claimed.

## What remains

- The plan's `u6-inventory.md`/`u6-transition.md` and its exact zero-use SQL are on the unmerged
  `issue/853-benefits-u6` lane; #853 owns that merge. Nothing in this unit's four scenarios is
  unproven without it: every one carries a live record above.
- B2's first clause and B4's outside contribution are recorded as partial, never claimed.
