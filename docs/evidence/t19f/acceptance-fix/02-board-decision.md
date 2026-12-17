# T19F revised delivery contract — Architecture Board decision (2026-12-16, issue #2900)

`architecture.board_decide` by the Conveyor Architecture Board
(`01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, key `conveyor-architecture-board`), acting as `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) under the published re-authored standing delegation
`01a2757e-5905-778d-bf46-25155d50a106`, approves the revised T19F delivery contract `01a27f99-5245-701d-ab8b-667b14cb8608` (superseding `01a23d08-1fa2-72a2-86f5-71d99474aa9a`).
Input: `02-board-decision-input.json`.

```
== write: architecture.board_decide ==
{
  "approval_id": "01a27f99-a30c-7dda-ab37-4c1b7787673f"
}
== read-back: architecture.board_get ==
{
  "charter": "The board governs the conveyor programme's architecture. It adopts the principles catalogue and the tailored ADM profile, approves architecture contracts, and accepts or rejects waivers. It cannot approve a gate it requested and cannot waive a deviation it owns. It meets at each tranche review and on a contract request. Quorum: the chair. Every decision is recorded with the evidence it was taken on.",
  "commissioning_authority": "The programme owner (the sponsor and decision-maker; P0's governance row)",
  "decision_limits": {
    "approves": [
      "principles_catalog",
      "adm_profile",
      "architecture_contract",
      "architecture_waiver"
    ],
    "cannot": [
      "approve a gate it requested",
      "waive a deviation it owns"
    ],
    "quorum": "the chair"
  },
  "id": "01a1f2c0-b22a-7e27-a6cc-1a8e48db327e",
  "key": "conveyor-architecture-board",
  "kind": "architecture_board",
  "meeting_type_key": null,
  "members": {
    "chair": "programme owner",
    "note": "positions, not persons; the programme architect position is held by the maintainer sessions under the owner's authority",
    "positions": [
      "programme architect",
      "domain architect",
      "delivery lead"
    ]
  },
  "name": "Conveyor Architecture Board",
  "status": "active",
  "version": 2
}
```
