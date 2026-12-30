# WS-12 / D13 — kata tenant closure chain evidence (2026-12-29)

Durable record of the kata tenant full closure chain (owner decision D13, 2026-12-29), committed
2026-12-30 under issue #4581. The live closure ran on 2026-12-29 through the operator path
(`conveyor admin action invoke --tenant kata` via `deploy/conveyor-worker`) and the human
approvals route (`conveyor-approver` user token); the read-back was re-run read-only on
2026-12-30.

- Tenant `kata` `01a226dd-1566-7571-afa7-70619160be27`; programme
  `01a232e3-e2eb-7002-9473-e214f2553eee` "conveyor buildout".
- Result (2026-12-30 read-back): **53 projects archived (0 active, 0 closed)**; **T0..T12 closed,
  T13 authorised**; **13** `continue` reviews; **238** published documents; **2** pending
  approvals (pre-existing `job_bindings.create` and engine-created T13 `tranches.review`, both
  untouched); decisions `human=343, rule=13`. Full narrative: `SUMMARY.md`; measured outputs:
  `readback/verify_tenant.out.txt` and `readback/verify.out.txt`.

## Files

| File | What it is |
|---|---|
| `SUMMARY.md` | The closure summary, re-verified counts and incidents |
| `driver.py` | The idempotent, resumable kata closure driver (stages `delegation`, `board_baseline`, `project <KEY>`, `project_build <KEY>`, `tranche_reopen`, `tranche_review <N>`, `cascade`, `archive`, `status`, `all`). A stage is required: with none it prints its usage, contacts nothing and exits 2; every stage except `status` writes to the live tenant |
| `bodies.py` | Honest document bodies derived from the live project row and required headings |
| `kata.py` | Shared operator helper: `act`/`read`/`psql`, evidence writing, human `decide_human` |
| `verify.py` | Per-project read-only read-back (12 projects, `ALL_OK True`) |
| `verify_tenant.py` | Tenant-wide read-only read-back (counts, tranches, approvals, documents) |
| `state.json` | The driver's state record (ids and statuses; no credentials or host literals) |
| `readback/verify.out.txt` | 2026-12-30 per-project verification output |
| `readback/verify_tenant.out.txt` | 2026-12-30 tenant-wide verification output |
| `manifest.json` | sha256 of each committed evidence file, the acts-tree summary and read-back counts |

The per-act evidence tree produced live (`/tmp/kata-d13/acts/`, 2366 files, 2,526,138 bytes,
~9.4 MB on disk: one `.input.json` / `.out.txt` / `.decide.json` set per act) is **not**
committed in full;
`manifest.json` records its per-key file counts and bytes.

## Environment (never committed)

The host and SSH key are supplied by the environment, matching
`docs/evidence/architecture-buildout/arch-closure-2026-12-29/act_close_driver.py`:

- `CONVEYOR_HOST` — SSH target for the operator path (required for live acts and psql read-back)
- `CONVEYOR_SSH_KEY` — SSH key path (required for live acts and psql read-back)
- `KATA_WORK_DIR` — work directory (default `/tmp/kata-d13`)
- `KATA_EVID` — acts evidence directory (default `$KATA_WORK_DIR/acts`)
- `KATA_STATE` — state file (default `$KATA_WORK_DIR/STATE.json`)
- `CONVEYOR_APPROVER_TOOL` — approver tool path (default `scripts/decide-gates.py` in this
  repository)

No host, IP, personal key path or credential literal is committed in any file here. The
approver token is minted at run time from the cluster `conveyor-secrets` fields through
`scripts/decide-gates.py` and never written to evidence.

## Durable approver tool

`scripts/decide-gates.py` is the repo's designated-approver tool (#2414). For kata it is driven
in one-shot mode with an explicit tenant and optional delegation reference:

```
python3 -I scripts/decide-gates.py --self-test
python3 -I scripts/decide-gates.py --approval-id <ID> --note "<note>" \
    [--delegation-ref <REF>] --tenant kata --out /tmp/kata-d13/decision.json
```

`--tenant` sets `X-Active-Tenant` (default `nonagentic`); the one-shot mode posts a single
`approvals.decide` and writes a `decision/v1` receipt; it refuses the batch-only `--dry-run`,
`--resume` and `--limit`. The existing `--receipt` / `--only-file`
batch mode is unchanged (`decisions/v1`). `kata.py::decide_human` mints a user token with the same
tool (`decide-gates.py::mint_token` / `decide_with_token`), refreshes it on HTTP 401, retries
transient 5xx/429/transport errors, and tolerates a repeated 409 for an already-approved gate.
