---
document_id: "01a27598-63ea-7187-940d-39fa581f05aa"
version: 1
title: "User stories — S14 Cutover (retrospective, 2026-11-28)"
project: "S14"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:42:36.348177+00:00"
---

# User stories — S14 Cutover (retrospective, 2026-11-28)

## Personas

The sponsoring group, who decide the cutover and the archived-repo rename; the SRO, accountable for the live service and its rollback; the release manager, who proves a deployed digest with a live probe; and the platform engineer, who runs the migrate, seed and rollback rehearsals.

## Stories

- As the sponsoring group, I want the legacy surface replaced by one native service, so that the programme stops paying for two live systems.
- As the SRO, I want a rehearsed rollback with a timed runbook, so that a failed cutover is a bounded event, not an outage.
- As the release manager, I want the native harness and parity map to decide acceptance, so that a cutover claim is a probe result, not a narrative.
- As the platform engineer, I want the decommission to be proved by object absence, so that no hidden path can still reach the old system.

## Scenarios

- Given the service is live, when the native harness runs against it, then every context and probe passes and the parity map resolves every used id.
- Given a failing cutover, when the rollback is invoked, then the last digest is restored in the runbook's bounded time and both digests are recorded.
- Given the decommission is claimed, when the cluster is read, then the fr, requirements and kanban namespaces, services and hosts are absent.

## Verify

- `python3 scripts/acceptance.py --sha <sha> --base-url <base>` — the native harness.
- `python3 scripts/check-parity.py --require-native` — the parity gate.
- The decommission checks in `docs/plans/slices/S14-cutover.md` §7 — object absence, not belief.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #8 — S14 — independent deployment, native acceptance, and one release-SHA receipt
  - #29 — S14: rewrite the cutover plan for independent deployment and coexistence
  - #963 — programme: tranche 11 — S14, T6, T8 packs, readiness and the two closures
- This document's published page: `docs/design/docs/output-01a22b9a-de8b-722d-950e-6b61d9d680dc.html`.

## Notes

- Scope: the stories of S14 — Cutover — deploy, seed, rehearse, decommission fr / RM / Planka; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
