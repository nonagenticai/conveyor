# #1875 closure campaign — 2026-12-08

GEMBA-WALK and PLATFORM were closed through the live record chain. Each act is one
`scripts/programme-record.py` call with its read-back (or one HTTP `approvals.decide` for a
human decision); the input JSON is under `inputs/<KEY>/`; `transcript.jsonl` carries each act,
its input path and its verified output.

## Result

| Key | Live after | Version | Closure asset | Closure gate | Destructive gate |
|---|---|---|---|---|---|
| GEMBA-WALK | closed | 10 | `01a2543e-7ab4-7eee-837d-2cc888e87318` | `01a2543e-7ac1-72c8-9859-683e045096cd` (human) | `01a2543f-7e58-7400-ab1f-3c4d6458519b` (human) |
| PLATFORM | closed | 21 | `01a25440-de2f-782c-9f85-c287bb4f4447` | `01a25440-de3c-7832-9dec-b35efa43fb33` (human) | `01a25441-0e81-7d89-8c51-4f496d00cab9` (human) |

Both closure gates were approved by the designated human approver `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the requester (`fr-test`,
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`), through the HTTP route with
`X-Active-Tenant: nonagentic`, so each decision records `decided_by_kind = human`. The
destructive `projects.close` gates were approved by the same distinct approver: the admin CLI is
the requester, and a same-actor decide is refused with 409 `the requester cannot decide their
own gate`. That refusal is recorded for GEMBA-WALK in
`inputs/GEMBA-WALK/20261208T060307-approvals_decide_close.json`; the approval was then taken by
the human approver.

## Preconditions measured before the close

| Fact | GEMBA-WALK | PLATFORM |
|---|---|---|
| status / reopen | active, reopened 2026-12-01T16:58Z | active, never closed |
| baselines | scope, schedule, cost approved | scope, schedule, cost approved |
| registers | risk, issue, assumption, dependency | risk, issue, assumption, dependency |
| WBS | 1 accepted deliverable | 1 accepted deliverable |
| charter gate | approved | approved |
| Phase-G | compliant on the live delivery contract | compliant |
| closure review | GW-A9 `01a2275d-7b31-765b-abb0-76da467e57c3` (11-29) | `01a223c0-f5c4-770b-a138-9f0aa69597c1` (11-28) |
| tranche | 0, closed | 0, closed |
| P0 | none (ledger and P0 cards) | none (ledger and P0 cards) |

## Recorded facts, not repaired

- The issue's "0 open packages" is loose: the published pack generated 2026-12-07T12:37Z carries
  39 open P1/P2 packages applied to PLATFORM. The close gate refuses only on open **P0** (the
  committed findings ledger plus P0 rework cards), so they did not block.
- The seed (`seed/programme.json`) still reads `active` for both. The design-pack gate compares
  the seed against the published pack ref; flipping the seed before a live pack publish would
  raise a P1 `seed_live_drift`. The reconciliation is therefore: a live snapshot publish
  (`docs/design/scripts/publish-data.sh`), then the two seed rows to `closed`. Recorded as the
  follow-up, not claimed as done here.
