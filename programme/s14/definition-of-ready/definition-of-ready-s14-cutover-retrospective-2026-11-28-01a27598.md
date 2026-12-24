---
document_id: "01a27598-66fb-721d-8093-47439620f6f9"
version: 1
title: "Definition of ready — S14 Cutover (retrospective, 2026-11-28)"
project: "S14"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:42:37.450995+00:00"
---

# Definition of ready — S14 Cutover (retrospective, 2026-11-28)

## Independent

A cutover act lands without another project's files: the deployment manifests live in the GitOps repository, the service in this repository, and the parity map in its own file. The only cross-project edges are the declared dependencies on S00, S06b, S12 and S13, which are typed in the project row.

## Negotiable

The outcome is fixed — one live service, a rehearsed rollback, object absence for the legacy names. The rehearsal sequence, the probe set and the runbook's wording were settled at delivery against the deployed estate, not in the brief.

## Valuable

The unit removes a named gap: two live systems and a decommission that has not been proved creates a split-brain risk and a standing cost. The surviving instrument — the native harness — is what makes the cutover auditable after the rehearsed systems are gone.

## Estimable

The baseline, the files and the acceptance command are named: `acceptance/native.toml`, `scripts/acceptance.py`, `parity/native.tsv`, `scripts/check-parity.py`, and the plan's §7 gate. The two units are #8 (delivered, #483) and #29 (open, the plan rewrite).

## Small

One project, one tranche row, one issue for the remaining work (#29). The cutover itself was a single executed slice; the remaining work is the plan rewrite that #29 owns.

## Testable

Every scenario carries a command: the native harness, the parity gate, `/health`, the andon pair and the object-absence reads. The closure-review decision is a separate acceptance and is not claimed while #29 is open.

## Dependencies

S00, S06b, S12 and S13, each typed in the project row's `depends_on`. S12 and S13 delivered in tranches 10 and 8; S06b in tranche 6; S00 in tranche 0.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
