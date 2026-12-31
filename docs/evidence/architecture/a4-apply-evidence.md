---
document: architecture/a4-apply-evidence
version: 1
status: recorded
category: evidence
programme: conveyor buildout
review_date: 2027-01-15
---

# A4 re-baseline recording — live apply evidence (2026-12-27)

Owner direction (2026-12-27, this session): **"ensure all of the program is fully
restructured"**. The direction accepts the 2026-12-26 re-baseline (A1–A3) under change
control CR-A4-01 and directs it recorded through the governed action surface.

## Decision document

- Title: *Programme re-baseline decision — 2026-12-26 re-baseline accepted (CR-A4-01)*
- Id: `01a2b624-a0d3-70da-9ec6-4f81a72ea9bc` (category `decision`, status active, published
  2026-12-27T06:18:36Z, version 2)
- Compose: `documents.compose`; publish gate `01a2b626-69c3-713e-bca7-53b98e9dac67`
  (`documents.publish`, approved by the sanctioned approver account `conveyor-approver`);
  published by `documents.publish` with `meta.gate` = that gate.
- The decision records the owner's direction and the acceptance of the 2026-12-26
  re-baseline under CR-A4-01. It does **not** decide the 27 pending owner decisions; they
  remain `pending-owner` and only acts that do not depend on them are recorded.

## Preflight

`python3 -I scripts/programme-rebaseline-record.py --plan docs/plans/architecture/a3-remediation-plan.json --preflight --decision-ref 01a2b624-a0d3-70da-9ec6-4f81a72ea9bc`

- exit 0; `missing` = []; `decision_status` = published
- programme baseline read: `01a1fba9-d095-757c-91ed-afd21ecfa960` (boundary, approved
  2026-11-21 by the distinct approver)
- pending before the gate: `tranche-reopen-gate`, `tranche-authorise-0` (tranche 0 is
  `planned`; planned-genesis surface gap)

## Gates (requested by `--request-gates`, decided by the distinct approver)

- `tranche.reopen` for tranche 0 (`01a1e9e0-ced2-7769-b12f-f6fba0997914`), to_state
  `authorised`: `01a2b62d-de0a-72fe-b3d8-fae571cd5179`, approved by `conveyor-approver`
  (human, sanctioned path) 2026-12-27T06:26:39Z. The U2 reset's gate
  `01a2b46e-062a-7890-a59a-5fd7c64a65b3` (approved 2026-12-26 for reopen-to-planned under the
  2026-12-25 decision) is not counted: a gate counts only when opened at or after the
  acceptance decision was published.
- 17 `benefits.unlink` gates, one per planned unlink, target `benefit/<link id>/unlink`
  (computed by the engine from `input.id`), each carrying the explicit
  `evidence_waiver_reason` naming the acceptance decision and the A3 finding (destructive
  gate needs evidence). All 17 approved by `conveyor-approver` (human, sanctioned path)
  2026-12-27T09:0xZ.

## Apply

`python3 -I scripts/programme-rebaseline-record.py --plan docs/plans/architecture/a3-remediation-plan.json --apply --decision-ref 01a2b624-a0d3-70da-9ec6-4f81a72ea9bc --evidence docs/evidence/architecture/a4-apply-evidence.md --json <out>`

Resumable; the live apply took six invocations — four live engine refusals found and fixed
in the recorder (see the `fix/a4-rebaseline-gate-freshness` branch) and one transient
`pm.get` kill (exit 137, the pod was healthy on the next read). The final run exited 0 with
498 acts: 8 applied, 402 skipped (already recorded), 88 blocked.

Applied across the runs (read back by the recorder and the verification pass):

| Act | Recorded |
|---|---|
| `benefits.update` | 2 — B-LOOP `project_id` = T12; live GEMBA profile relabelled `B8-LIVE-GEMBA` |
| `projects.programme_meta` | 80 — `tranche`, `adm_phase`, typed `depends_on` (`{"kind": "needs", "to": <key>}`), `output_class` where the plan names it |
| `project_dependencies` | 203 — recorded as the `blocks` edges `projects.programme_meta` maintains from `meta.depends_on` (the form the start gate reads); the plan's `needs` edges are their inverse and a parallel `needs` row is refused as a cycle (gap `surface-needs-blocks-inverse`) |
| `tranches.update` | 14 — tranches 0–13 name, entry/exit criteria (no `baseline_ref`: `--change-ref` not supplied) |
| `tranches.retire` | 4 — tranches 14–17 retired as superseded history |
| `architecture.contracts_request` | 80 — one per project (kind by ADM phase, mandatory artefacts, compliance gate) |
| `benefits.unlink` | 17 — the legacy prose links and the mis-filed B7 link (approved gates named in `approval_id`) |
| `benefits.link` | 10 — the 8 schedule links plus B1's two WBS-node links |

Blocked (reported with no doomed write):

| Act | Blocked | On |
|---|---:|---|
| `projects.baseline` (scope) | 80 | 28 projects have no approved `charter` gate; 52 have an approved charter but no `card_id` on every work_package (294 nodes carry none) |
| `benefits.link` | 4 | B9, B10, B11, B12 name A3 WBS deliverable nodes that are not recorded: the skeleton lands only through `projects.baseline` |
| `projects.archive` | 3 | `projects.archive` accepts only `closed`; the 3 active untranched rows have no closure gate |
| `tranches.reopen` | 1 | tranche 0 is `planned`; `reopen_tranche_tx` accepts only `closed`/`authorised` (planned-genesis surface gap) |

## Recorder fixes found live (branch `fix/a4-rebaseline-gate-freshness`)

1. `tranche.reopen` gate freshness — a gate approved before the acceptance was published (the
   U2 reset's gate) was counted as this authorisation's gate.
2. Typed `meta.depends_on` and the inverse `blocks` edge — `projects.programme_meta` maintains
   the `blocks` edges; a `needs` row over the inverse `blocks` edge is refused as a cycle.
3. `tranches.retire` read-back — `tranches.list` hides retired rows by default;
   `include_retired: true` is required for the read-back.
4. `benefits.unlink` gate — the destructive action needs an approved `benefits.unlink` gate
   for `benefit/<link id>/unlink` named in `approval_id`, and a destructive gate needs
   evidence (the request carries an explicit `evidence_waiver_reason`).
5. `benefits.link` unrecorded WBS node — reported blocked instead of refusing the run.

## Live record after the apply (verification pass)

- tranches: 14 `planned` (0–13), 4 `retired` (14–17)
- 80 projects carry `tranche`, `adm_phase`, typed `depends_on`
- 203 dependency edges (kind `blocks`, source `meta.depends_on`; the inverse of the plan's
  203 `needs` edges)
- 80 architecture contracts requested (tenant total 330 → 410)
- benefit links: 19 → 12 (17 unlinked, 10 created); 4 blocked on the WBS skeleton
- 0 scope baselines recorded (80 blocked on charter gates / work_package cards)
- tranche 0: `planned` (authorisation blocked on the planned-genesis surface gap)
