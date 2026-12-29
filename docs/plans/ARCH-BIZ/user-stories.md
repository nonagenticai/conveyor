---
document: ARCH-BIZ/user-stories
version: 1
status: draft
project: ARCH-BIZ
category: user-stories
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
phase: b
plateau: hld
---

# ARCH-BIZ — User stories

The delivery-item set of `docs/SPEC_V2.md` §5.8 for the ARCH-BIZ work packages. The live GitHub
issue bodies are the authoritative carriers; these stories are the seed they are cut from. The
acceptance scenarios bound by the manifest are ARCHBIZ.1–ARCHBIZ.4
(`acceptance/programme/ARCH-BIZ.toml`).

## US-ARCH-BIZ-1 — Phase B business layer adopted in the programme model

**Work packages:** P5.M1.1 (#3111, BA1.1–BA1.3), P5.M1.2 (#3115, PLAT.1–2), P5.M1.3 (#3116,
TABC.1–4), P5.M1.4 (#3119, OUTG.1–3), P5.M1.5 (#3121, KPI.1–3), P5.M2.2 (#3067, CLOWN.T9.1–4).

As the programme architect, I want the owner-decided Phase B business layer and the adopted
strategy artefacts authored and bound to the Phase B model, so that the capability catalogue is
served from the database and the architecture practice runs on the programme's own record.

**Acceptance:** ARCHBIZ.1, ARCHBIZ.3; the work-package scenarios named above.

## US-ARCH-BIZ-2 — Typed ADM artefacts and phase gates (D63)

**Work packages:** P5.M1.1 (#3111), P5.M2.1 (#3137, ADMP1.1–ADMP3.2).

As the Architecture Board, I want typed ADM artefacts (catalog, matrix, diagram) with phase,
plateau, entries and links, and a phase gate that refuses a phase advance without the mandatory
approved artefacts, so that no phase cell or approval is reported as evidenced while the gate
refuses it.

**Acceptance:** ARCHBIZ.2, ARCHBIZ.4; ADMP1.1–ADMP3.2.

## US-ARCH-BIZ-3 — Capability catalogue and domain vocabulary from the database

**Work packages:** P5.M1.1 (#3111).

As a delivery session, I want the capability catalogue and the domain vocabulary served from the
database, so that capabilities, domains and their links are read from one governed source.

**Acceptance:** ARCHBIZ.3 (`arch_capability_catalogue.sh CU1.1`).

## US-ARCH-BIZ-4 — ADM phase coverage to Phase D

**Work packages:** P5.M1.2 (#3115), P5.M2.1 (#3137).

As the programme architect, I want the ADM phase coverage to carry the Phase D technology
baseline, target and `technology_standards` catalogue, so that the phase coverage is complete
across the tailored ADM.

**Acceptance:** ARCHBIZ.4 (`adm_phase_coverage.sh ADMC.1`).

## Anchors

- #3861 — WP0 architecture contract and scope baseline (`wp:b9e20b7d-9223-5649-b4a8-8c8900d7ae4c`).
- #3862 — WP1 Typed ADM artefacts and phase gates (D63) (`wp:e2e77d57-d61a-5f8a-be49-a5b4089644d4`).
