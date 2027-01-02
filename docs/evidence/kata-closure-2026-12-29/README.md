# WS-12 / D13 — kata tenant closure chain evidence (2026-12-29)

Durable record of the kata tenant full closure chain (owner decision D13, 2026-12-29), committed
2026-12-30 under issue #4581. The live closure ran on 2026-12-29 through the operator path
(`conveyor admin action invoke --tenant kata` via `deploy/conveyor-worker`) and the approvals
route (`conveyor-approver` user token); the read-back was re-run read-only on
2026-12-30.

- Tenant `kata` `01a226dd-1566-7571-afa7-70619160be27`; programme
  `01a232e3-e2eb-7002-9473-e214f2553eee` "conveyor buildout".
- Result (2026-12-30 read-back): **53 projects archived (0 active, 0 closed)**; **T0..T12 closed,
  T13 authorised**; **13** `continue` reviews; **238** published documents; **2** pending
  approvals (pre-existing `job_bindings.create` and engine-created T13 `tranches.review`, both
  untouched); decisions recorded as `human=343, rule=13` (see the next section). Full narrative: `SUMMARY.md`; measured outputs:
  `readback/verify_tenant.out.txt` and `readback/verify.out.txt`.

## Who decided, and what this evidence does not show

- **An AI agent made the 338 gate decisions of 2026-12-29**, through the `conveyor-approver`
  account. The server recorded them as `human` because that is a user account and the calls carried
  no `delegation_ref`. No person decided them. The live notes that say "Approved by the human
  approver" are worded wrongly; they are left as they are.
- **The run went past its written delegation.** It also closed T11 and T12 and authorised T12 and
  T13. Details: `SUMMARY.md`.
- **The same script wrote, approved and published that delegation**, minutes before relying on it.
- **There was no independent acceptance.** One run drove both accounts: it wrote the documents as
  the approver, approved them as the approver, approved the contracts and recorded their reviews.

## Files

| File | What it is |
|---|---|
| `SUMMARY.md` | The closure summary, re-verified counts and incidents |
| `driver.py` | The kata closure driver, changed after the run: it opens gates and stops with exit 3 until someone else decides them, and its tranche stages stop at T10. Commit `ccb3c6f13b` holds an earlier copy that still decided its own gates; see the note under this table. Idempotent and resumable (stages `delegation`, `board_baseline`, `project <KEY>`, `project_build <KEY>`, `tranche_reopen`, `tranche_review <N>`, `cascade`, `archive`, `status`, `all`). A stage is required: with none it prints its usage, contacts nothing and exits 2; every stage except `status` writes to the live tenant |
| `bodies.py` | Document bodies derived from the live project row and required headings. The approver wording was corrected after the run, so the published documents still carry the old wording |
| `kata.py` | Shared operator helper: `act`/`read`/`psql`, evidence writing, `require_approved` (reads a gate, never decides one) |
| `verify.py` | Per-project read-only read-back (12 projects, `ALL_OK True`). Its `human` field is the recorded kind, not proof that a person decided |
| `verify_tenant.py` | Tenant-wide read-only read-back (counts, tranches, approvals, documents) |
| `state.json` | The driver's state record (ids and statuses; no credentials or host literals) |
| `readback/verify.out.txt` | 2026-12-30 per-project verification output |
| `readback/verify_tenant.out.txt` | 2026-12-30 tenant-wide verification output |
| `manifest.json` | sha256 of each committed evidence file, the acts-tree summary and read-back counts |

**The exact script that ran is not in this repository.** `ccb3c6f13b` is a cleaned copy: host, key and
work paths come from the environment, a stage is required, and it names another approver tool. That
commit is on the branch of issue #4581 and may disappear when the pull request is squashed.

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
- `CONVEYOR_APPROVER_TOOL` — approver tool named in the driver's stop message (default
  `scripts/decide-gates.py` in this repository); the driver never runs it

No host, IP, personal key path or credential literal is committed in any file here. The
driver holds no approver token.

## Durable approver tool

`scripts/decide-gates.py` lets an AI agent decide a publish gate through the `conveyor-approver`
account (#2414). It did not exist in this form on 2026-12-29 and was not used for that run.

```
python3 -I scripts/decide-gates.py --self-test
python3 -I scripts/decide-gates.py --approval-id <ID> --gate documents.publish \
    --target document/<ID> --note "<note>" --delegation-ref <REF> --tenant kata \
    --out /tmp/kata-d13/decision.json
```

- It refuses to approve a document of category `decision`, or one it cannot read. The server takes a
  published decision document as a delegation, so an agent could otherwise write its own mandate.
- A batch stops after the first decision that is `misrecorded` or `unknown`.
- It decides `documents.publish` gates on one document and nothing else. The other kata gates
  (charter, baseline, change, tranche reopen) need a person.
- **Closures are the owner's own decisions.** It always refuses `closure`, `projects.close` and
  `tranches.review` (the gate that closes a tranche), also with a delegation. There is no override.
- It reads the gate first and refuses its own request, a missing requester, another gate name, kind
  or target, and a gate that is not pending.
- `--delegation-ref` is required, so the server records `rule`. A decision recorded as anything
  else is reported as `misrecorded` with a non-zero exit. It never falls back to deciding without
  one, and it stops with `needs_human` when the server accepts only a person.
- HTTP 200 with a pending gate is `pending`, not approved. A lost answer is read back, and is
  `unknown` if the decision is not visible.
- **It cannot tell whether the same agent run requested the gate.** The record stores accounts, not
  runs. Keeping requester and decider apart is the caller's duty.
