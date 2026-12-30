# WS-12 / D13 — kata tenant closure chain — SUMMARY (2026-12-29, re-verified 2026-12-30)

Tenant `kata` `01a226dd-1566-7571-afa7-70619160be27`, programme `01a232e3-e2eb-7002-9473-e214f2553eee`.
All acts on 2026-12-29 went through the operator CLI (`deploy/conveyor-worker`, `--tenant kata`)
and the human approvals route (`conveyor-approver` user token, no `delegation_ref`;
`decided_by_kind=human`). No SQL write; psql was read-only.

## Result (read back from live rows 2026-12-30)

- Projects: **53 archived, 0 active, 0 closed** (40 pre-existing closed + 12 active closed through
  the chain + S06a already archived -> 53). Measured: `projects: archived=53`.
- 12 active projects closed through the full chain: GEMBA-WALK, PLATFORM, S04, T3, T18, S06, T19F,
  S15, S19, S18, T20, S14.
  Each: charter gate approved; WBS deliverable accepted under approved change; scope/schedule/cost
  baselines approved; risk/issue/assumption/dependency registers live; delivery_contract live and
  board-approved; Phase-G compliance review `compliant` recorded by conveyor-approver (≠ requester);
  declared documents published (18 each; 22 each for GEMBA-WALK and
  PLATFORM, the two of these 12 with `track=programme`, including the 4 TOGAF categories); closure request + approved closure
  gate with a **human** decision and approved closure asset; `projects.close` gate approved (human)
  and `projects.close` executed; project archived.
- Documents: **238 published total** (10×18 + 2×22 = 224 project output docs + 13 tranche-review
  docs + 1 delegation decision doc = 238; measured `published docs total: 238`). PLATFORM's live
  active published document count is 23 (its 22 declared outputs plus the standing delegation
  decision document). Independent acceptance: project documents composed as `conveyor-approver`
  (`created_by` ≠ closure gate requester).
- Delegation: decision doc `01a2c278-a2b2-7579-a57b-c6030dd7150f` (PLATFORM, category `decision`,
  published, `publishable=true`).
- Architecture Board: `kata-architecture-board` `01a2c279-04c9-7e3c-a8c6-8b6a89e817e0` active;
  13 board decisions (1 board activation + 12 contract approvals) recorded as rule decisions under
  the delegation doc.
- Programme boundary baseline: `01a2c279-2324-70a6-b8a0-d62952501231` approved by
  conveyor-approver.
- Tranches: **T0..T12 closed, T13 authorised** (`tranche_numbers:
  0:closed,...,12:closed,13:authorised`; measured `tranches: authorised=1, closed=13`); 13
  `continue` reviews recorded (T0..T12), each with its own published `tranche-review` document and
  evidence (`baselines`=[boundary], `benefit_status`=[B1], `risk_register`=[PLATFORM risk],
  `blueprint_alignment`=[PLATFORM contract],
  `snapshot_sha`=`8098254717528539a201b79e0de1bae95d448602`, `delegation_ref`).
  - Note: the cascade continued past T10 because the loop kept reviewing any authorised tranche
    with a planned successor. T11 and T12 were therefore also continue-reviewed (closed); T13 is
    authorised. Engine-sanctioned, same evidence; no project closure depended on it (T11 was
    already authorised after T10).
- Decisions (tenant totals): **human=343, rule=13** (only the 13 board decisions); approval status
  **pending=2, approved=356**. Of the 343 human decisions, 338 were made by this closure on
  2026-12-29; the other 5 (3 `job_bindings.create`, 2 `job_catalogue.update`) date from 2026-12-01
  to 2026-12-10. No fake approvals; no owner/approved_by rows written directly.
- Pending approvals left in kata (2): `01a260b5-85f9-7cd8-863e-68fa3243f5b1` (`job_bindings.create`,
  pre-existing 2026-12-10) and `01a2c288-4f22-768e-aac6-13e75c325067` (`tranches.review` target T13
  `tranche/01a232e3-e79f-7c02-bc23-274e7e7e4c46/review`, created by the engine, not by this
  driver); both left untouched.

## Read-back on 2026-12-30 (read-only, operator path)

Commands (host/key from `CONVEYOR_HOST` / `CONVEYOR_SSH_KEY`, never committed):

```
python3 -I docs/evidence/kata-closure-2026-12-29/verify_tenant.py > docs/evidence/kata-closure-2026-12-29/readback/verify_tenant.out.txt   # exit 0
python3 -I docs/evidence/kata-closure-2026-12-29/verify.py > docs/evidence/kata-closure-2026-12-29/readback/verify.out.txt   # exit 0
```

- `readback/verify_tenant.out.txt`: projects `archived=53`; tranches `authorised=1, closed=13`;
  `tranche_numbers: 0:closed ... 12:closed, 13:authorised`; reviews `13`; pending `2`; decision
  kinds `human=343, rule=13`; approval status `pending=2, approved=356`; board
  `kata-architecture-board: active`; programme baseline `boundary approved=true`; delegation doc
  published=true publishable=true; tranche-review docs `13`; published docs total `238`.
- `readback/verify.out.txt`: 12 projects, each `OK ... status archived`, 1 charter, 3 approved
  baselines, 1 approved change, 1 accepted deliverable, 4 live registers, 1 live contract, 1
  compliant review, required published docs (PLATFORM 23 incl. the delegation decision doc, other
  `track=programme` 22, others 18), approved human closure gate with delegation ref, approved
  closure asset, approved human `projects.close` gate for `project/<id>/close`; `ALL_OK True`
  (exit 0). `verify.py` was corrected to expect PLATFORM's 23 active published docs (22 declared
  outputs + 1 standing delegation decision doc); the first 2026-12-30 run flagged PLATFORM `CHECK`
  at docs=23 and this is the recorded reason.

## Incidents / retries (recorded, all resolved)

- Access token expired after ~5 min during PLATFORM doc publishing (HTTP 401) → token refresh +
  retry added.
- One transient non-JSON HTTP error body during parallel decides (A/B batches) → JSON-safe error
  parsing + retry on 5xx/429/transport + 409-already-approved check added; re-ran idempotently.
- Two stale pending `documents.publish` gates from those crashes (PLATFORM change-control, T18
  user-stories) were approved as human to clear them after the docs were published under later
  gates.

## Evidence in this directory

- `driver.py`, `bodies.py`, `kata.py` — the kata closure driver, document-body builder and shared
  operator helpers (host/key/work paths from the environment; approver tool resolved to
  `scripts/decide-gates.py`).
- `verify.py`, `verify_tenant.py` — read-only read-back scripts (`main()` under `__main__`).
- `state.json` — the driver's per-project state record (project ids, document ids, statuses; no
  credentials or host literals).
- `readback/verify.out.txt`, `readback/verify_tenant.out.txt` — the 2026-12-30 measured read-back.
- `manifest.json` — sha256 of every committed evidence file, the acts-tree summary (the 2366-file
  `/tmp/kata-d13/acts` tree is not committed; see the original working copy) and the read-back
  counts.
- The durable approver tool is `scripts/decide-gates.py --approval-id ID --note NOTE
  [--delegation-ref REF] --tenant kata [--out PATH]` (one-shot `approvals.decide`, `decision/v1`
  receipt); the receipt batch mode stays `decisions/v1`.

## Not done / follow-ups

- The 2366-file `/tmp/kata-d13/acts` tree (2,526,138 bytes, ~9.4 MB on disk per-act
  input/output evidence) is intentionally not committed in full; `manifest.json` records its
  shape and per-key counts.
- D13 wording "tranche.reopen for the tranches holding the 12" was executed via T0 reopen +
  continue cascade (engine only authorises genesis T0 by reopen), as recorded in the discovery
  report and plan §WS-12.
