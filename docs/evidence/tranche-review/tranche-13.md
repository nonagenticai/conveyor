# Tranche 13 — the exit and the terminating review (#1138)

Recorded live on 2026-12-02. Lane `issue/1138-tranche-13-review`; the review acts ran through the
deployed pod (`CONVEYOR_GIT_SHA 1dac617568b666ad31da085f03c4b841bf7a57bf`).

## The record, after the run

| Tranche | State | Evidence |
|---|---|---|
| 13 | **stopped** | `review_at 2026-12-02T05:17:23.283254Z`, version 4; review `01a2352f-b32a-717a-994c-8778789ef5ca` (`stop`) |

The review gate: approval `01a2352e-fe05-7041-b0a4-ee747e8b9776` (`tranches.review`, approve,
requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` ≠ approver
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`, decided as a **rule** under the standing delegation
`01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; approval version 2). The published review document is
`01a23530-d88d-76d3-b66b-0899f91938ab` (`tranche-review`, project P0
`01a1dcb8-d24b-76de-b901-56fd56e001bc`, unit `tranche-13`), published
`2026-12-02T05:18:43.242278Z`, version 1, with the four headings (Evidence, Benefit status, Risk
and issue register, Decision). The Decision line cites the review id, not the tranche row.

## The tranche-13 exit this review consumed

Snapshot `2540de504ae5d7ed729b22fb720cb0d6f105f5f7` — the tr13 factory's post-write head
(`docs/evidence/rework/tranche-13/tranche-exit.json`, `ready: true`, no blocking member):

| Member | Receipt | Checks |
|---|---|---|
| T12 | green | 16 |

The factory ran `check-tranche-exit.py --tranche 13` at that snapshot; its committed output is
`docs/evidence/rework/tranche-13/tranche-exit.json` (`tranche-exit/v1`, `ready: true`). The
retained snapshot itself is no longer on this box, so the committed `tranche-exit.json` and
`T12.json` are the record; the review pins the factory's post-write head rather than today's head.
The zero-open measure at the same snapshot: no T12 package of any severity (the `T12-product`,
`T12-artefact-standard` and `T12-rework` checks all pass).

## Read-backs

- `tranches.list` → tranche 13 `stopped`, `review_at 2026-12-02T05:17:23.283254Z`, version 4.
- `tranches.review_list` → review `01a2352f-b32a-717a-994c-8778789ef5ca`, decision `stop`,
  `reviewed_by 01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `snapshot_sha 2540de5…`.
- `documents.get 01a23530-d88d-76d3-b66b-0899f91938ab` → `published_at
  2026-12-02T05:18:43.242278Z`, version 1, the four headings present.

## Notes

- The approval was requested by the tenant's service actor and decided by the designated approver
  `conveyor-approver` with its user token. The decide route requires `X-Active-Tenant:
  nonagentic` because the principal holds two memberships (the first attempt answered
  `active_tenant_required`).
- 0 of 8 benefits are realised: four are transitioned with no post-transition measurement (B1,
  B2, B5, B7) and four are baselined and not transitioned (B3, B4, B6, B8). Realisation stays with
  the BCM and is tracked in #853.
- The programme's delivery obligations do not end with this tranche: the 13 active projects close
  through the #302 gate, the 26 rework packages and the 127 optional-due artefacts (#1173) remain
  owned and dated, and the realization plan naming post-closure measurement (SPEC_V2 D62) is the
  condition on the programme's closure.
