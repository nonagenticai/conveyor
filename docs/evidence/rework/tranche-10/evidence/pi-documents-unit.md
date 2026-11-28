# Evidence — tranche-10 PI outputs carry the period in `unit`

Measured 2026-11-28 on the replay record, snapshot `/tmp/snap-10`, after the two
`documents.compose` + `documents.publish` acts and the `outputs.js` re-read.

| output | id | project | category | unit | published_at |
|---|---|---|---|---|---|
| PI plan | `01a222e3-9670-70fc-8280-50493a8dfbab` | P0 `01a1dcb8-d24b-76de-b901-56fd56e001bc` | `pi-plan` | `tranche-10` | `2026-11-28T16:01:10.244025+00:00` |
| PI objectives | `01a222e3-c641-7359-95fc-2faea4f9198d` | P0 `01a1dcb8-d24b-76de-b901-56fd56e001bc` | `pi-objectives` | `tranche-10` | `2026-11-28T16:01:22.476896+00:00` |

`DocumentComposeIn` carries `unit` (`crates/actions/src/documents/actions.rs`), and
`verify-project.py::_published_for_period` reads the literal token `tranche-10` from the title or
the unit, so composing the period into `unit` at creation is what makes every member's `pi_plan`
and `pi_objectives` check see these rows. The snapshot's `outputs.js` returns both entries under
`unit: "tranche-10"` and `project_id: 01a1dcb8…`, and the T5 preview passes `T5-pi-plan`,
`T5-pi-objectives`, `T5-pi-cadence` and `T5-lessons` against the same snapshot.

The plan gate is separate from the row state: `cadences.approve_plan` wrote the approval
`01a222e4-408d-7d71-9931-913ecdfc054c` with gate `cadences.approve_plan`, status `approved`, a
`rule` decision under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, and the
`cadences.json` readback carries that object. The snapshot's `msp.json` carries the `pi` row's
`meta.pi_plan` and `meta.documents` and its state stays `awaiting_approval`, as tranche 9's does.
The snapshot's `work.json` does **not** project programme-level `cadences.approve_plan` approvals
(its approvals are project- and card-scoped, plus one `tranches.review`), so the approval's readback
is `cadences.json` and the live `approvals.get`, not `msp.json`.

**Record transport.** The replay copy on `127.0.0.1:55458` no longer carries the four tranche-10
cadence rows; measured 2026-11-28, its periods are `2026-PI-T19F`, `0`–`5` and `13`, and the
database directory was recreated at `17:04:57` (superuser `pg_stat_file`; the cluster has been up
since 2026-11-26). The snapshot above is the pinned evidence. The durable record is
`docs/evidence/record/journal.jsonl` plus the `inputs/tr10/` files; the execution re-promotes the
journal and re-reads this table before the factory dry run.

**Correction (2026-11-28).** The PI objectives compose input's O1, O2 and Business-value text was
corrected before the execution re-promotion: the pack authors (does not publish) the outputs, the
T5 red is the CODE packages and the preview's other rows, and the integer business values are
named. The 16:09 snapshot's published body still carries the earlier text; the corrected input is
the durable one and the re-promotion composes it. The readiness gate's review-round section
records the old → new text.
