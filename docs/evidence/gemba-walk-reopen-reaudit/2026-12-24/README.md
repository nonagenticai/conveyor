# GEMBA-WALK reopen re-audit — 2026-12-24 (conveyor#1166)

Owner decision (2026-12-24): **re-audit as new work** — re-verify the GEMBA-WALK reopen record on
the live record and close through fresh evidence, not on the superseded 2026-12-01 completion
comment that the issue-integrity gate rejected.

## Target and reads

- Deployed engine:
  `ghcr.io/nonagenticai/conveyor:latest@sha256:bad2e6e88c82db6935c3fedd9d92ce3dff683be2b9880799d4dc973012f7461a`,
  pods `conveyor-769776d7d4-qxnvk` (started 2026-12-24T14:16:39Z) and `-t5dxt` (14:13:58Z).
- Read window: 2026-12-24T15:20Z–15:24Z through `scripts/programme-record.py --check` (read-only
  `conveyor admin action invoke` in the deployed pod, tenant `nonagentic`).
- Project: `01a21af4-f064-79b3-b302-7d9d81f9d072` (**GEMBA-WALK**).
- Exported rows: `project.json` (`projects.get`), `decisions.json` (`decisions.get` for
  `01a2328a-2a42-7458-b60b-276d2ccd5d9a` and `01a2328c-6706-71c3-a9d9-bf765184c4db`).

## Measured on the live record

- **Project row:** `status: closed`, **version 10**, `meta.viability: rework`,
  `meta.expected_outputs`: **17 entries**, `meta.reopen_decision_ref:
  01a2328a-2a42-7458-b60b-276d2ccd5d9a`, `meta.reopened_at: 2026-12-01T16:58:22.883956+00:00`,
  close reason the published closure review GW-A9 (2026-12-08). The governed reopen of
  2026-12-01 happened and the project has since re-closed at v10.
- **Reopen decision** `01a2328a-2a42-7458-b60b-276d2ccd5d9a`: `kind: adr`, `status: archived`,
  version 4; revisions `created` → `status:in_review` → `status:approved` (author
  `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, the distinct `conveyor-approver`) → `status:archived`
  (author `01a1cf1e-…`). Body records the owner's 2026-12-01 direction and the governed reopen
  path.
- **Correction decision** `01a2328c-6706-71c3-a9d9-bf765184c4db`: same `kind: adr`, archived at
  version 4, with the same approved and archived revisions. Body records that the live credit
  `01a22e09-50ac-7aa1-8d8c-0361a1741861` (credited 2026-11-30T19:58:11Z) resolved the
  `demo_credit_missing` P1 and that the fresh 2026-12-01 snapshot reported 0 P0 and 0 P1.
- **Meta reconciliation:** the project's `meta.expected_outputs` list equals the seed row's
  17-item list (`seed/programme.json`).
- **Finding ledger:** the committed findings ledger (`docs/evidence/standards-findings.json`) is
  absent from the tree and carries no `demo_credit_missing` row.

## Re-running

```bash
export CONVEYOR_SSH_KEY=<key> CONVEYOR_HOST=<host>
python3 scripts/programme-record.py --check --action projects.get \
  --input '{"id":"01a21af4-f064-79b3-b302-7d9d81f9d072"}'
python3 scripts/programme-record.py --check --action decisions.get \
  --input '{"id":"01a2328a-2a42-7458-b60b-276d2ccd5d9a"}'
python3 scripts/programme-record.py --check --action decisions.get \
  --input '{"id":"01a2328c-6706-71c3-a9d9-bf765184c4db"}'
```

The offline assertions over these files are `bash scripts/ci/tests/gemba_walk_reopen_record.sh`.
