---
document_id: "01a2660e-cd9e-709f-9bb8-3cdae615c87e"
version: 1
title: "Compliance review - PLATFORM (programme capability, 2026-11-22)"
project: "PLATFORM"
unit: "PLATFORM"
category: "compliance-review"
published_at: "2026-12-11T17:55:06.150509+00:00"
---

## Relationship

PLATFORM is the programme's standing capability row. Its governing Statement of Architecture
Work is 01a20203-883b-7231-b0d3-dee948cf90e4; it sits under the adopted artefact standard (`seed/output-standard.json`) and
the programme definition set (P0, #511), and it owns the programme record reworked under #526.
The board decision that approved the SoAW is 01a20204-34e9-7eea-87d1-5b8265816c62.

## Findings

- The architecture record holds 136 artefacts; none carries a published document, only 2 link
  edges exist and 56 artefacts have no entries. The mandatory Links, Document and Entries
  sections of the artifact-instance artefact are therefore absent.
- The regenerated register at the 2026-11-22 full-fidelity snapshot carries open P0 packages for
  PLATFORM: this compliance-review artefact (evidenced here), the change-control artefact
  (evidenced by the live change row U5-CHG-PLATFORM) and two `AAA-UI-PROOF` e2e test rows, which
  are excluded from the programme record as test data; the root cause is filed as a code finding.
- Tranches 3, 4, 5, 6, 7, 8 and 10 are planned and not yet authorised; the authorisation
  sequence proceeds after the tranche-2 resume gate.

## Waivers

None - no deviation is accepted. The open findings are executed, not waived.

## Decision

The Phase-G review level is **non_conformant**: the artefact set is incomplete (the
document/link/entry gaps above) and open P0 packages remain. This is the TOGAF reading of the
written standards policy (non_conformant for an open P0 or a missing mandatory artefact). A
superseding review at `compliant` is recorded when those P0s clear and the artefact set is
complete.
