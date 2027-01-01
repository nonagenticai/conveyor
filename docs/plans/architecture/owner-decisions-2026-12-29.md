---
document: architecture/owner-decisions-2026-12-29
version: 1
status: current
owner: programme-owner (decided 2026-12-29)
prepared_by: delivery session issue #4515
review_date: 2027-01-15
category: programme-governance
programme: conveyor buildout
related_project: T0, REMED
rationale: the owner's decisions of 2026-12-29 recorded in-tree — the four session answers (C1 authorship, C6 task model, the A4 acceptance and tranche-0 authorisation, the scratch-repository unarchive), the tranches-0-2 full-delivery rulings D1-D12 and the v3 rulings D13-D16, with the governed application recorded and the D14 conflict recorded as found and not executed.
---

# Owner decisions — 2026-12-29

On 2026-12-29 the owner answered the 2026-12-29 session questions and, in two further rounds on
the tranches-0–2 full-delivery plan, decided D1–D12 (v2) and D13–D16 (v3). This document records
each decision and the governed application already recorded in the live programme record. It
complements `docs/plans/architecture/owner-decisions-2026-12-27.md` (the 27 decisions of
2026-12-27, unchanged). No `owner`, `approved_by` or `SRO` row is written by this record.

## 1. Session decisions — 2026-12-29

| Decision | Owner answer (2026-12-29) |
|---|---|
| `C1 authorship` | Prepared lane only — the delivery executor checks, reviews and merges a change the operator (human or agent) prepared and pushed on the lane; no coding-service authorship in C1. |
| `C6 task model` | Two scopes — in the conveyor buildout programme's own delivery a task is a checklist item only (GitHub issue/commit; no run); in the conveyor application a task is a card. |
| `A4 acceptance` | The owner accepts the 2026-12-26 re-baseline (change control CR-A4-01) and authorises the governed recording — published decision document `01a2b624-a0d3-70da-9ec6-4f81a72ea9bc` (2026-12-27, active). |
| `Tranche 0` | The owner authorises tranche 0 (the planned genesis tranche) on 2026-12-29 — governed `tranches.reopen` to_state=authorised under an approved `tranche.reopen` gate with a distinct approver; recorded live 2026-12-29T06:45:07Z under approval `01a2be9d-0570-7037-8742-6b108f65d81e`. |
| `Drill repository` | Unarchive the scratch repository for the #4385 drill; it is archived again after the drill. |

## 2. Tranches 0–2 full-delivery decisions — D1–D12 (2026-12-29)

| Decision | Topic | Owner answer (2026-12-29) |
|---|---|---|
| `D1` | G9 semantics | Explicit, measurable, documented for every project; no N/A pass. One bound benefit profile per project; every manifest declares `benefit_measurement`; a new `B-<KEY>` profile per unmapped project approved via the `benefit_profile` gate. |
| `D2` | A4 / WBS | Full fidelity: record the A3 plan WBS live — cards/card_id, charters, nodes, all 3,155 edges via `wbs.dependencies_set`, baselines, approved change requests where baselines are replaced, reconcile divergent WBS, rewrite `programme-rebaseline-record.py` (`--preflight` green). |
| `D3` | M* pauses | Lift all M* pauses; M2 proceeds in tranche 1; M5V last in tranche 1; M3 last in tranche 2 after its DEC-M3-DEFERRAL design/requirements session; M6 (tranche 3) out of scope. |
| `D4` | ADR 0044 | Project = one PR: `main` ← `tranche/<n>-<slug>` ← `project/<KEY>` ← wp work merged locally (no PR); tranche roll-up PR `tranche/<n>-<slug>` → `main` with `Rolls-up: tranche <n>`; no queue below main; rulesets by ops step; owner signs. ADR 0044 Accepted, ADR 0043 superseded. |
| `D5` | B4 (DESIGN-PUBLISH) | Approve the KPI change to an internally measurable indicator, then post and realise the benefit. |
| `D6` | B8 / B1 | Create B8 with the PT-1 baseline and targets, link M3/M4; map B1 `project_id` → T2; create B-M4 (one profile per project). |
| `D7` | Approver route | `conveyor-approver` human route for all remaining closure gates; the three tranche reviews via `conveyor-approver` under a fresh delegation distinct from the requester. |
| `D8` | Pending approvals | "Do/proof/approve everything": triage and prove each pending approval, then approve; publish OD-49; create the REMED row. |
| `D9` | B5 reading | Fresh BCM reading first; only if still equal to the baseline, amend the checker with a documented maintained-benefit rule. |
| `D10` | Kata 53 rows | Close the 12 active via the closure chain, then archive all 53 (reaffirmed by D13). |
| `D11` | OPENPLANNER / PROBE | Originally "leave them"; **superseded by D14** — the five non-A3 tranche-0 members are in scope for tranche 0 FULLY DONE. |
| `D12` | Doc drift | A4 dossier addendum (80/294/534 → 86/321/579); add OD-49 to `owner_decisions` and update the 27-id test pin; correct the T0 tranche `exit_criteria` text to `C-04, C-24`. |

## 3. Tranches 0–2 plan v3 decisions — D13–D16 (2026-12-29)

| Decision | Topic | Owner answer (2026-12-29) |
|---|---|---|
| `D13` | Kata tenant (amends D10) | Full closure chain: build the kata programme record (delegation decision doc owned by P0/PLATFORM → authorise the tranches holding the 12 active → per-project closure evidence chain → close the 12 → archive all 53). No shortcut. |
| `D14` | Non-A3 extras | Include in scope: bring the five non-A3 tranche-0 members (`OPENPLANNER-V2-DEMO-PACKAGE-ASSE`, `OPENPLANNER-V2-DEMO-PACKAGE-ASSE-2`, `PROCESS-FLOW-PROBE-2026-12-24`, `2013-THE-RESEARCHER-TOOL-SCHEMAS` (candidate RESEARCH), `PROMPT-PARTS`) into tranche 0 and deliver them to FULLY DONE like the 20 A3 tranche-0 projects — tranche 0 = 25 members after placement; total 40 projects (25/7/8). **Recorded conflict — see §5.** |
| `D15` | Non-plan WBS reconciliation | Review properly, cleanup/cancel as needed, add/enhance as needed: per-project live↔plan node review; cancel non-plan or un-evidenced accepted nodes via an approved change request (`wbs.update status:"cancelled", change_id`); add/enhance plan nodes; every decision recorded with its evidence. |
| `D16` | Standards conformance debt | Accept the baseline and execute the rework to actually clear P0/P1/P2/P3 for real: accept the 459-entry baseline as a transient work list, execute every rework entry and standards finding at every severity to closure, prune shrink-only, baseline empty at a tranche exit. |

## 4. Governed application recorded (not decided here)

| Act | Live record (read 2026-12-29) |
|---|---|
| A4 acceptance (CR-A4-01) | published decision document `01a2b624-a0d3-70da-9ec6-4f81a72ea9bc` — "Programme re-baseline decision — 2026-12-26 re-baseline accepted (CR-A4-01)", active, published 2026-12-27T06:18:36Z |
| Tranche 0 authorisation | tranche `01a1e9e0-ced2-7769-b12f-f6fba0997914` state `authorised`, version 7, `authorised_at` 2026-12-29T06:45:07Z, `authorisation_approval_id` `01a2be9d-0570-7037-8742-6b108f65d81e` (`tranches.list`) |
| OD-49 | decision document `01a2b7c8-8ec5-748a-a8a5-4d0b3e1b2adf` "Owner decision 2026-12-27 — OD-49 REMED — Programme remediation project admitted", published 2026-12-29T11:45:22Z |
| Scratch repository | unarchived for the #4385 drill; archived again after the drill |
| Owner decisions recorded on | #4385, #4282 and #4266 (comments, 2026-12-29) |

## 5. Recorded conflicts and open points

- **D14 conflict (recorded 13:45Z, not executed).** D14 places the five non-A3 extras in tranche 0,
  while the in-tree 2026-12-27 records place them elsewhere: `OD-34` RESEARCH → tranche 7,
  `OD-38` PROMPT-PARTS → tranche 9, `DEC-PROBES` OPENPLANNER-V2-DEMO-PACKAGE-ASSE → tranche 4 and
  PROCESS-FLOW-PROBE-2026-12-24 → tranche 8; `OPENPLANNER-V2-DEMO-PACKAGE-ASSE-2` is not in the A3
  plan. The extras are **not** placed in tranche 0 until the owner resolves the conflict.
- **D14 decided for one extra (`OD-50`, 2026-12-31).** The owner decided that `2013-THE-RESEARCHER-TOOL-SCHEMAS` is
  registered as its own project in tranche 0, in the official project list and the accepted plan.
  The conflict above is closed for this project only; the other four extras named in D14 stay as
  they are and wait for the owner.

  | Decision | Owner answer (2026-12-31) |
  |---|---|
  | `OD-50` | As its own project |

  The owner did not decide the capability and the requirement. C-23 (Research) and RQ-15 (Research
  capability) were proposed by the maker of the change and judged fitting by the approver of change
  `01a2cd45-e6cf-7106-b940-080b944d8b04` (approval `01a2cd45-e7d0-778b-ab6f-e5e156e8e828`,
  2026-12-31). D14 names RESEARCH only as a candidate: RESEARCH in tranche 7 stays the one owner of
  C-23, and this project contributes to it. The decision accepts, closes and places nothing else.
- The 2026-12-27 owner decisions stay as recorded in `owner-decisions-2026-12-27.md`; nothing here
  rewrites them (D11 is superseded by D14 only as stated in §2).
- The acceptance form in `docs/plans/architecture/a4-owner-decision-request-2026-12-26.md` §4 is the
  dated 2026-12-26 request; the acceptance itself is the decision document `01a2b624-a0d3-70da-9ec6-4f81a72ea9bc`
  named in §4.
- No `owner`, `approved_by` or `SRO` row is written by this record.
