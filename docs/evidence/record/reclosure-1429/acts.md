# #1429 re-closure campaign — 2026-12-07

The ten record-only projects were reopened and re-closed so that each closure gate cites the
merged closure review (`docs/evidence/standards-authoring/closure-review/<KEY>.md`, merged by
PR #1782, merge commit `af1468728b65b4f2cb915b8b1ef349dc0d6e1db9`, CI run `47806612094` on head
`f17a4d248`) and carries a **human** approve (`conveyor-approver`) — the #1460
`closure_human_decision_required` guard.

Every act is one `scripts/programme-record.py` call with its read-back; the input JSON is under
`inputs/<KEY>/`; `transcript.jsonl` carries each action, input, output, flags and read-back.

## Result

| Key | Live after | Closure asset | Closure gate |
|---|---|---|---|
| S05 | closed (v15) — recovered 2026-12-08 through #1830 | `01a2540e-4454-7d8d-b67a-33d59b737ffd` | `01a2540e-4469-718d-afb9-25b4d9b004d7` (human) |
| S06 | closed (v16) | `01a2521f-0a46-7aa4-a43b-d8a746f99ff8` | `01a2521f-0b6a-7571-b2e8-2b89ba7984f4` (human) |
| S14 | closed (v17) | `01a2521f-ff92-7b57-b46b-4e29e57a72d0` | `01a25220-00c2-7ae3-9b8e-d8fc8552c58f` (human) |
| S15 | closed (v15) | `01a25220-dad7-7fbb-a42f-bf740290cbcd` | `01a25220-dbfa-79bb-bf63-869d2cc23f8f` (human) |
| S17 | closed (v17) | `01a25221-ad59-7943-bae0-21defc5875f2` | `01a25221-afcb-73ad-a6bd-d663153d5276` (human) |
| S19 | closed (v15) | `01a25225-2ec5-73f6-a69f-f5b80cf4465c` | `01a25225-2fcf-7815-8bc8-214a9cd216aa` (human) |
| S21 | closed (v20) | `01a25225-f091-7b61-b1e7-7b89a7765461` | `01a25225-f1a2-7296-a366-a09d3a233694` (human) |
| T17 | closed (v20) | `01a25224-6a33-7507-89f0-1a7fe4ee8967` | `01a25224-6e09-7e9a-820b-eec87e7e2e62` (human) |
| T18 | closed (v11) | `01a25226-bb00-72a0-bacc-38b64c46ea07` | `01a25226-bc0d-7cb8-aca6-be21cfce8272` (human) |
| T19F | closed (v11) | `01a25227-8b0a-761e-bafa-f40b8a900f01` | `01a25227-8c15-7abc-a87c-2faf81060394` (human) |

Each closure gate was decided through the HTTP route by the designated human approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the requester
(`fr-test`, `01a1cf1e-09dd-7580-99cc-de395f3e86cc`), with no delegation ref, so the decision is
recorded `decided_by_kind = human`. The destructive `projects.close` gate is a rule decision (the
guard reads the closure gate).

T18 and T19F had no `meta.viability = rework`; `projects.programme_meta` set it under each row's
If-Match before their reopen.

## S05 — the closure-gate deadlock (engine limitation, not recorded away)

The first pass reopened S05 and decided its closure gate by a **rule** decision (a
`delegation_ref` was passed). `projects.close` then refused:

```
409 closure_human_decision_required — the closure gate carries no human approval decision;
the process records the owner or SRO decision, not a rule, agent or self-approved waiver
```

A human decision cannot repair it: `approvals.decide` on the now-approved gate answers
`409 approval is approved; only a pending gate can change`. There is no action that resets,
voids or supersedes an approved approval; `projects.close_request` refuses while a closure gate
exists since `reopened_at`; `projects.reopen` requires `closed`; `projects.update` refuses status
changes and the programme-owned meta keys. S05 therefore remains **active** with an approved
closure gate (`01a2521c-04f9-7a18-b57a-c13d60304d3e`) and an approved destructive close gate
(`01a2521c-4c6d-7e8c-9104-ca2532283a0d`), both rule-decided.

The recovery is an engine change (a superseding closure gate after a rule-only approval, or a
human decision recordable on an approved closure gate) — issued as #1830 and merged as PR #1857
(merge commit `4153025e9990`).

**Recovered 2026-12-08 through #1830.** The fix deployed by 04:47Z. A superseding
`projects.close_request` created asset `01a2540e-4454-7d8d-b67a-33d59b737ffd` and gate
`01a2540e-4469-718d-afb9-25b4d9b004d7`; the designated human approver decided it (human), the
destructive gate `01a2540e-59af-777b-a738-ef84020b6376` was decided, and `projects.close` read
back `closed` at v15. All ten are closed; no decision was fabricated and no SQL was written.

## Register rows added (the #1460 register guard)

The close gate requires live `risk`, `issue`, `assumption` and `dependency` registers. S17 and T17
had only a closed `issue` row, so each gained one live `issue` row grounded in its merged
closure review's open items:

- `S17-I1` — the live sandbox proof is absent (no `sandbox_live` test, no grading node); #11 and
  #611 are the open units.
- `T17-I1` — the plan target is a gate sentence with no single executable plan command; the
  dependency order is refused at draft, not publish.

All other eight projects carried all four live registers.
