---
document_id: "01a27598-728e-7196-924f-577239c92e8a"
version: 1
title: "Definition of done — S14 Cutover (retrospective, 2026-11-28)"
project: "S14"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:42:42.039880+00:00"
---

# Definition of done — S14 Cutover (retrospective, 2026-11-28)

## Acceptance criteria

Each acceptance criterion in the criteria document is evidenced at the merge head that delivered it: AC1 and AC2 by the native harness and the parity gate, AC3 by the live health and andon probes, AC4 by the object-absence reads, and AC5 by the runbook and its rehearsal record.

## Evidence at completion

The evidence is the S14 evidence row in the programme record, `parity/native.tsv`, `acceptance/native.toml`, `scripts/acceptance.py` and the GitOps merge #5333 that decommissioned the legacy names. The R0–R7 receipt files are explicitly not evidence: they were never committed and cannot be reconstructed.

## Repo gate

The repository's preflight and CI are the compile and lint gate; `scripts/acceptance.py --self-test` is the hermetic harness gate; no local cargo build is a gate. The parity check is run offline and refuses a missing or unknown row.

## Merge and closure

The project does not close in tranche 11. Its row stays `active` because issue #29 is open, and no closure review is claimed; the completed part is the accepted cutover record, and the open part is the plan rewrite #29 owns.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #8 — S14 — independent deployment, native acceptance, and one release-SHA receipt
  - #29 — S14: rewrite the cutover plan for independent deployment and coexistence
  - #963 — programme: tranche 11 — S14, T6, T8 packs, readiness and the two closures
- This document's published page: `docs/design/docs/output-01a22b9b-3ea4-757a-885f-1ff6a0a62f6f.html`.
