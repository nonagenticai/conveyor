---
document_id: "01a275aa-2d5e-71b4-86ba-70c5fb3b32e5"
version: 1
title: "Compliance review - PLATFORM (programme capability, 2026-11-22)"
project: "PLATFORM"
unit: "PLATFORM"
category: "compliance-review"
published_at: "2026-12-14T17:50:32.746250+00:00"
---

# Compliance review - PLATFORM (programme capability, 2026-11-22)

## Relationship

PLATFORM is the programme's standing capability row. Its governing Statement of Architecture
Work is 01a20203-883b-7231-b0d3-dee948cf90e4; it sits under the adopted artefact standard (`seed/output-standard.json`) and
the programme definition set (P0, #511), and it owns the programme record reworked under #526.
The board decision that approved the SoAW is 01a20204-34e9-7eea-87d1-5b8265816c62.
This relationship places PLATFORM as the programme's standing capability row, governed by its Statement of Architecture Work 01a20203-883b-7231-b0d3-dee948cf90e4, under the adopted artefact standard (seed/output-standard.json) and the programme definition set (P0, #511), and alongside the programme record reworked under #526. The review row recorded for this artefact is `01a20204-542b-77bb-846a-183671a18675`, with recorded level `non_conformant`, against contract `01a20203-883b-7231-b0d3-dee948cf90e4`.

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
The open P0 packages named above and the missing mandatory Links, Document and Entries sections are the gaps the non_conformant level rests on; the two AAA-UI-PROOF e2e rows are test data excluded from the programme record, and the root cause is filed as a code finding. Tranches 3, 4, 5, 6, 7, 8 and 10 remain planned and not yet authorised until the tranche-2 resume gate is passed.

## Waivers

None - no deviation is accepted. The open findings are executed, not waived.
No waiver row is relied on for the non_conformant level; the open P0 packages and the missing mandatory artefact sections are to be closed by executed work under the written standards policy. A superseding compliant review becomes possible only when those findings clear and the artefact set is complete, and until then the recorded findings stand without relief.

## Decision

The Phase-G review level is **non_conformant**: the artefact set is incomplete (the
document/link/entry gaps above) and open P0 packages remain. This is the TOGAF reading of the
written standards policy (non_conformant for an open P0 or a missing mandatory artefact). A
superseding review at `compliant` is recorded when those P0s clear and the artefact set is
complete.
The non_conformant level is the TOGAF reading of the written standards policy for an open P0 or a missing mandatory artefact, and it is not cleared by this document; a superseding review at compliant is recorded only when the open P0 packages clear and the artefact set is complete.
