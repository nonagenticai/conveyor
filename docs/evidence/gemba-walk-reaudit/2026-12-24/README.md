# GEMBA-WALK live record re-audit — 2026-12-24 (conveyor#1061)

Owner decision (2026-12-24): **re-audit as new work** — verify the charter, three baselines and
registers on the live record again and close through a fresh acceptance run or new PR, not on the
superseded 2026-11-30 comment.

## Target and reads

- Deployed engine: `ghcr.io/nonagenticai/conveyor:latest@sha256:bad2e6e88c82db6935c3fedd9d92ce3dff683be2b9880799d4dc973012f7461a`,
  pods `conveyor-769776d7d4-qxnvk` (started 2026-12-24T14:16:39Z) and `-t5dxt` (14:13:58Z).
- Read window: 2026-12-24T15:01Z–15:03Z, through `scripts/programme-record.py --check` (read-only
  `conveyor admin action invoke` in the deployed pod, tenant `nonagentic`).
- Project: `01a21af4-f064-79b3-b302-7d9d81f9d072` (**GEMBA-WALK**).
- The exported rows are the raw responses filtered to this project (or contract):
  `project.json` (`projects.get`), `baselines.json` (`baselines.list`),
  `registers.json` (`registers.list`), `contracts.json` (`architecture.contracts_list`),
  `reviews.json` (`architecture.reviews_list`), `approvals.json` (`approvals.list`).

## Measured on the live record

### Project row (`project.json`)

`projects.get` reads: **status `closed`, version 10**; `meta.viability = rework`;
`meta.expected_outputs` = 17 entries; `meta.reopen_decision_ref = 01a2328a-2a42-7458-b60b-276d2ccd5d9a`;
`meta.reopened_at = 2026-12-01T16:58:22.883956+00:00`; `meta.close_reason` = "GEMBA-WALK closes
with its published closure review GW-A9 (2026-12-08)". Since the 2026-11-30 measurement the
governed reopen (#1166) and the re-close have both happened; the row is now closed at v10.

### P1 — the charter gate (and the closure gate) are approved

- **Charter gate** `01a227ca-257b-743f-8cba-1bcffd99f9a5` (`kind=pm`, `gate=charter`, status
  `approved`, v2): decision `approve` by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`)
  at 2026-11-29T14:51:36Z, `decided_by_kind=rule`, delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`.
- **Closure gate** `01a227b7-5900-7170-bbf6-7d63d409c4f0` (`kind=pm`, `gate=closure`, status
  `approved`, v2): decision `approve` by the same approver at 2026-11-29T14:31:17Z under the same
  delegation. **Correction to the 2026-11-30 comment:** that comment called
  `01a227b7-5900-…` the charter gate; it is the closure gate. Both are approved on the record.

### P2 — the three baselines are approved; the older scope row is not

| Baseline | id | kind | approved_by | taken_at |
|---|---|---|---|---|
| scope | `01a227ca-b75c-7d35-b283-d29cc845de6d` | scope | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | 2026-11-29T14:52:06.337654Z |
| schedule | `01a227ca-d1cf-7e9b-8b07-33a6820b6d0d` | schedule | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | 2026-11-29T14:52:13.113417Z |
| cost | `01a227ca-d609-71e2-bcf4-6af8a0532fb3` | cost | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | 2026-11-29T14:52:14.183980Z |
| older scope | `01a21bf7-b7b2-7480-99ea-438e630f4a9c` | scope | **null (unapproved)** | 2026-11-27T07:45:48.357890Z |

Their approval gates `01a227ca-b764-7dd6-9fe8-55706094c2e2` (scope),
`01a227ca-d1d7-782c-a09e-6f9075d209b7` (schedule) and
`01a227ca-d618-7e5b-beab-8f67e7a2c796` (cost) are each `approved` under the same delegation.

### P3 — the register rows are on the live record

`registers.list` returns **11 rows** on the project: both changes — CR-WALK-001
(`01a21bf7-d0a1-7a30-a17b-bd0e4809b9df`, v2, `approved`) and "Accept the S4 deliverable at
closure" (`01a227cb-749b-7f45-ad9e-9bf5316d7fef`, v1, `approved`); four issues, all `open`
(GEMBA-I1/I2 plus the ops service URL gap and the primacy decision); two risks (`mitigated`,
`open`); the assumption (`held`); the dependency (`satisfied`); and benefit B8
(`01a23d2a-0a50-7de2-9e2e-aa04ff11da33`, `identified`).

### P4 — the live delivery contract and its compliant review

- Contract `01a21bfb-1241-7db1-9874-eacca12914b4` (`delivery_contract`, `live`, approved
  2026-11-27T07:49:35Z).
- Review `01a227b6-2944-7dbd-9934-8b9cbf0b34f9` on that contract: `level = compliant`,
  reviewed 2026-11-29T14:29:39Z.
- Other live contracts on the project: `01a23fac-…` statement_of_intent,
  `01a23f9c-…` request_for_architecture, `01a21bf7-f6f5-…` statement_of_architecture_work v2;
  the older `01a21af7-fb85-…` SAW is `superseded`.

### P5 — documents (out of this unit's re-audit)

`documents.list` filtered to the project returns a first page of 50 active documents with a
`next_cursor` (render segments, artifact instances, waivers, statement of intent, evidence, …).
Document authoring remains carried by the documents unit; this re-audit does not claim it.

## Re-running

```bash
export CONVEYOR_SSH_KEY=<key> CONVEYOR_HOST=<host>
python3 scripts/programme-record.py --check --action projects.get \
  --input '{"id":"01a21af4-f064-79b3-b302-7d9d81f9d072"}'
python3 scripts/programme-record.py --check --action baselines.list \
  --input '{"project_id":"01a21af4-f064-79b3-b302-7d9d81f9d072"}'
python3 scripts/programme-record.py --check --action registers.list \
  --input '{"project_id":"01a21af4-f064-79b3-b302-7d9d81f9d072"}'
python3 scripts/programme-record.py --check --action approvals.list \
  --input '{"project_id":"01a21af4-f064-79b3-b302-7d9d81f9d072"}'
```

The offline assertions over these files are `bash scripts/ci/tests/gemba_walk_record.sh`.
