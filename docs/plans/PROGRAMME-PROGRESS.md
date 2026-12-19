---
document: programme-progress
title: Programme progress — the live record at 2026-12-18
version: 1
status: current
category: programme-progress
programme: conveyor buildout
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
---

# Programme progress — the live record at 2026-12-18

**Dated 2026-12-18.** This dossier states the conveyor programme record measured from the
installed design-pack-data snapshot generated **2026-12-18T17:11:17.022881+00:00** (snapshot `git_sha` `e8e55be70dd111e8a83532858960434af875ed60`, tenant
`nonagentic`, `payload_sha256` `061a0bbb43c32bf9244ef2d1e63695742c194463a62dd176ffb5942c7cecdee8`). Sources:
`docs/design/data/programme.json`, `msp.json`, `artefacts.json`, `work.json`,
`architecture.json`, `docs/design/docs/outputs.js`, `docs/evidence/claims.json` and
`docs/evidence/closure-open-items.json`; the standards counts come from the standards record
generated read-only from the installed snapshot with `scripts/generate-standards.py --snapshot
docs/design/data --outputs-dir docs/design/docs` (the packaged `standards.json` is a build
output). Every figure below is derived from those files; nothing is invented or carried over
from an older baseline.

## 1. Programme at a glance

| Measure | Live value | Source |
|---|---|---|
| Live snapshot stamp | `2026-12-18T17:11:17.022881+00:00` · `git_sha` `e8e55be70dd111e8a83532858960434af875ed60` · tenant `nonagentic` · `payload_sha256` `061a0bbb43c32bf9244ef2d1e63695742c194463a62dd176ffb5942c7cecdee8` | `programme.json`, `snapshot.js` |
| Projects | **76 published snapshot projects of 75 seed rows** (75 seed rows + 1 snapshot-only key(s) BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING; 0 seed/coverage-only key(s)) | `programme.json`, `seed/programme.json` |
| Tranches | **17** (0–16): 1 `authorised` · 15 `closed` · 1 `planned` | `msp.json` |
| Published outputs | **2,203** (`outputs.js`; 2,203 rendered `output-<id>.html` pages in the pack) | `outputs.js` |
| Standards artefacts | **2,694**: 2,234 evidenced · 224 partial · 236 absent (standard version 7, scope through tranche 8, 65 findings) | generated standards record |
| Benefits | **13 registered benefit profiles** — `B1`, `B2`, `B3`, `B4`, `B5`, `B6`, `B7`, `B8`, `B9`, `B10`, `B11`, `B12`, `B-LOOP` (4 active · 6 draft · 3 realized) · **31 measurements** (19 baseline · 3 interim · 9 post) · **13 transitions** · **13 realisation rows** (5 baselined · 4 realised · 4 transitioned) | `msp.json`, `programme_health` |
| Typed dependencies | **203** project dependency rows · **175 typed dependencies** (`needs` edges) · **28** untyped edges · 0 cycles | `msp.json` |
| Closure debt | **133 closure reviews / 155 open items** (149 carried by issue, 6 historical, 0 by decision) | `docs/evidence/closure-open-items.json` |
| Claims ledger | **3,565 rows**: 3,120 PROVEN · 427 UNPROVEN · 17 HONEST-EMPTY · 1 MISSING · 0 FALSE | `docs/evidence/claims.json` |
| Project status (snapshot) | active 60 · closed 11 · paused 2 · draft 2 · archived 1 | `programme.json` |
| Work record | 441 runs · 1,133 approvals · 1,018 approval decisions · 577 cards · 720 comments | `work.json` |
| Governed assets | 310 (118 ADR-kind rows) | `artefacts.json` |
| Provenance | **2,203 of 2,203 outputs** carry `provenance.commit` (`programme_health.provenance`: 2,203 unrecorded, with_source_commit 0) | `outputs.js`, `programme_health.provenance` |

The seed `seed/programme.json` carries 75 project rows; the 2026-12-18 live snapshot publishes all 75 shared rows plus 1 snapshot-only row(s) (76 rows in all), and the live work record records 713 register items, 141 project baselines, 138 WBS nodes, 60 cadences and 35 lessons.

**In short:** 76 live snapshot projects (75 seed rows plus 1 snapshot-only), 17 tranches, 2,203 published outputs, 2,694 standards artefacts (2,234 evidenced / 224 partial / 236 absent), 13 benefit profiles with 31 measurements and 13 transitions, 203 dependency rows (175 typed `needs` edges), 133 closure reviews / 155 open items, and a 3,565-row claims ledger.

## 2. Definition set map (P0)

The P0 class in `seed/output-standard.json` names **36 expected output categories** (plus closure `evidence`, `closure-review`). In the 2026-12-18 snapshot **36 of 36 categories have at least one published P0 output**: 75 P0 definition outputs across those 36 categories, within 203 P0 outputs in all. Every definition artefact below carries its published output id, its title and its rendered page `docs/output-<id>.html`.

| Category | Output id | Title | Rendered page |
|---|---|---|---|
| `acceptance-criteria` | `01a275ab-6ba4-7011-9737-ce3cca4829d7` | Acceptance criteria — Programme definition (P0) | [docs/output-01a275ab-6ba4-7011-9737-ce3cca4829d7.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ab-6ba4-7011-9737-ce3cca4829d7.html) |
| `adm-profile` | `01a2757c-93d2-70e8-9be8-69d92a21a6b0` | Tailored ADM profile | [docs/output-01a2757c-93d2-70e8-9be8-69d92a21a6b0.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-93d2-70e8-9be8-69d92a21a6b0.html) |
| `adr-register` | `01a27588-36d7-71ee-80ae-2ab42fad87ab` | Architecture Decision Register — conveyor buildout (retrospective, 2026-11-22) | [docs/output-01a27588-36d7-71ee-80ae-2ab42fad87ab.html](https://conveyor.nonagentic.ai/design/docs/output-01a27588-36d7-71ee-80ae-2ab42fad87ab.html) |
| `architecture-analysis` | `01a2757b-eba1-7562-a293-bad70c9974cf` | Architecture and analysis pack — current state, options, risks | [docs/output-01a2757b-eba1-7562-a293-bad70c9974cf.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757b-eba1-7562-a293-bad70c9974cf.html) |
| `architecture-artifact` | `01a2758b-e744-7076-a111-850acf5f2a71` | Architecture Artefact Index — P0 (retrospective, 2026-11-26) | [docs/output-01a2758b-e744-7076-a111-850acf5f2a71.html](https://conveyor.nonagentic.ai/design/docs/output-01a2758b-e744-7076-a111-850acf5f2a71.html) |
| `architecture-artifact` | `01a2758c-347f-764d-aebd-980d2c1c3079` | Architecture artefact index — P0 | [docs/output-01a2758c-347f-764d-aebd-980d2c1c3079.html](https://conveyor.nonagentic.ai/design/docs/output-01a2758c-347f-764d-aebd-980d2c1c3079.html) |
| `architecture-artifact-instance` | `01a27593-d295-73c2-8130-984626591bde` | Stakeholder Map — P0 (retrospective, 2026-11-26) | [docs/output-01a27593-d295-73c2-8130-984626591bde.html](https://conveyor.nonagentic.ai/design/docs/output-01a27593-d295-73c2-8130-984626591bde.html) |
| `architecture-artifact-instance` | `01a27593-d2d5-7631-b206-2dcd07947876` | Driver / Goal / Objective Catalog — P0 (retrospective, 2026-11-26) | [docs/output-01a27593-d2d5-7631-b206-2dcd07947876.html](https://conveyor.nonagentic.ai/design/docs/output-01a27593-d2d5-7631-b206-2dcd07947876.html) |
| `architecture-artifact-instance` | `01a27593-d410-72f9-8940-c119954a8d60` | Solution Concept Diagram — P0 (retrospective, 2026-11-26) | [docs/output-01a27593-d410-72f9-8940-c119954a8d60.html](https://conveyor.nonagentic.ai/design/docs/output-01a27593-d410-72f9-8940-c119954a8d60.html) |
| `architecture-artifact-instance` | `01a27593-d74b-71e6-a6bd-a161db0fadd7` | Requirements Catalog — P0 (retrospective, 2026-11-26) | [docs/output-01a27593-d74b-71e6-a6bd-a161db0fadd7.html](https://conveyor.nonagentic.ai/design/docs/output-01a27593-d74b-71e6-a6bd-a161db0fadd7.html) |
| `architecture-artifact-instance` | `01a27593-d7cf-720b-be57-a24fcf569394` | Business Capability Map — P0 (retrospective, 2026-11-26) | [docs/output-01a27593-d7cf-720b-be57-a24fcf569394.html](https://conveyor.nonagentic.ai/design/docs/output-01a27593-d7cf-720b-be57-a24fcf569394.html) |
| `architecture-artifact-instance` | `01a27593-df81-720c-9769-f35712184bff` | Data Entity / Data Component Catalog — P0 (retrospective, 2026-11-26) | [docs/output-01a27593-df81-720c-9769-f35712184bff.html](https://conveyor.nonagentic.ai/design/docs/output-01a27593-df81-720c-9769-f35712184bff.html) |
| `architecture-artifact-instance` | `01a27593-e35e-756e-8a22-0b54f0c338d3` | Technology Standards Catalog — P0 (retrospective, 2026-11-26) | [docs/output-01a27593-e35e-756e-8a22-0b54f0c338d3.html](https://conveyor.nonagentic.ai/design/docs/output-01a27593-e35e-756e-8a22-0b54f0c338d3.html) |
| `architecture-artifact-instance` | `01a27593-fada-7232-aeff-9c365c7bab09` | Gap Analysis Matrix — P0 (retrospective, 2026-11-26) | [docs/output-01a27593-fada-7232-aeff-9c365c7bab09.html](https://conveyor.nonagentic.ai/design/docs/output-01a27593-fada-7232-aeff-9c365c7bab09.html) |
| `architecture-artifact-instance` | `01a27593-fe3e-72a8-bd7f-358d4580074a` | Candidate Solutions Catalog — P0 (retrospective, 2026-11-26) | [docs/output-01a27593-fe3e-72a8-bd7f-358d4580074a.html](https://conveyor.nonagentic.ai/design/docs/output-01a27593-fe3e-72a8-bd7f-358d4580074a.html) |
| `architecture-artifact-instance` | `01a27593-fe3e-72bf-9fe9-d47f0bb72d26` | Project Context Diagram — P0 (retrospective, 2026-11-26) | [docs/output-01a27593-fe3e-72bf-9fe9-d47f0bb72d26.html](https://conveyor.nonagentic.ai/design/docs/output-01a27593-fe3e-72bf-9fe9-d47f0bb72d26.html) |
| `architecture-artifact-instance` | `01a27594-00b4-742e-bd8b-67d3dce5ffc9` | Benefits Diagram — P0 (retrospective, 2026-11-26) | [docs/output-01a27594-00b4-742e-bd8b-67d3dce5ffc9.html](https://conveyor.nonagentic.ai/design/docs/output-01a27594-00b4-742e-bd8b-67d3dce5ffc9.html) |
| `architecture-artifact-instance` | `01a27594-01af-73ad-84ab-22a22d415950` | Implementation and Migration Plan Catalog — P0 (retrospective, 2026-11-26) | [docs/output-01a27594-01af-73ad-84ab-22a22d415950.html](https://conveyor.nonagentic.ai/design/docs/output-01a27594-01af-73ad-84ab-22a22d415950.html) |
| `architecture-artifact-instance` | `01a27594-0240-77e7-b966-042c654cdb05` | Compliance Review Catalog — P0 (retrospective, 2026-11-26) | [docs/output-01a27594-0240-77e7-b966-042c654cdb05.html](https://conveyor.nonagentic.ai/design/docs/output-01a27594-0240-77e7-b966-042c654cdb05.html) |
| `architecture-artifact-instance` | `01a27594-0685-742e-99a8-65b127e69860` | Architecture Requirement Catalog — P0 (retrospective, 2026-11-26) | [docs/output-01a27594-0685-742e-99a8-65b127e69860.html](https://conveyor.nonagentic.ai/design/docs/output-01a27594-0685-742e-99a8-65b127e69860.html) |
| `architecture-artifact-instance` | `01a27594-0b6e-7635-9741-81ca409d06dc` | Architecture Change Request Catalog — P0 (retrospective, 2026-11-26) | [docs/output-01a27594-0b6e-7635-9741-81ca409d06dc.html](https://conveyor.nonagentic.ai/design/docs/output-01a27594-0b6e-7635-9741-81ca409d06dc.html) |
| `architecture-artifact-instance` | `01a275ba-c16a-75ad-abc7-ef7cac67f190` | P0 — Programme definition solution concept — rendered svg | [docs/output-01a275ba-c16a-75ad-abc7-ef7cac67f190.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ba-c16a-75ad-abc7-ef7cac67f190.html) |
| `architecture-artifact-instance` | `01a275ba-ca8b-7265-8fdf-a8dcf4b09be8` | P0 — Programme definition capability map — rendered svg | [docs/output-01a275ba-ca8b-7265-8fdf-a8dcf4b09be8.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ba-ca8b-7265-8fdf-a8dcf4b09be8.html) |
| `architecture-artifact-instance` | `01a275ba-cc76-751f-a390-a035eb9d83b5` | P0 — Programme definition benefits — rendered svg | [docs/output-01a275ba-cc76-751f-a390-a035eb9d83b5.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ba-cc76-751f-a390-a035eb9d83b5.html) |
| `architecture-artifact-instance` | `01a275ba-ef0d-74af-a4dd-6ba683ec8392` | P0 — Programme definition project context — rendered svg | [docs/output-01a275ba-ef0d-74af-a4dd-6ba683ec8392.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ba-ef0d-74af-a4dd-6ba683ec8392.html) |
| `architecture-artifact-instance` | `01a275bc-7239-74b8-b046-ca4214801343` | P0 — Programme definition solution concept — rendered svg | [docs/output-01a275bc-7239-74b8-b046-ca4214801343.html](https://conveyor.nonagentic.ai/design/docs/output-01a275bc-7239-74b8-b046-ca4214801343.html) |
| `architecture-artifact-instance` | `01a275bc-7634-71e7-a8be-2cb8a6e0f17d` | P0 — Programme definition benefits — rendered svg | [docs/output-01a275bc-7634-71e7-a8be-2cb8a6e0f17d.html](https://conveyor.nonagentic.ai/design/docs/output-01a275bc-7634-71e7-a8be-2cb8a6e0f17d.html) |
| `architecture-artifact-instance` | `01a275bc-7634-7290-8218-75d1cbd12e9c` | P0 — Programme definition project context — rendered svg | [docs/output-01a275bc-7634-7290-8218-75d1cbd12e9c.html](https://conveyor.nonagentic.ai/design/docs/output-01a275bc-7634-7290-8218-75d1cbd12e9c.html) |
| `architecture-artifact-instance` | `01a275bc-7a36-718f-8965-13c9dd2a1fa3` | P0 — Principle realization — rendered svg | [docs/output-01a275bc-7a36-718f-8965-13c9dd2a1fa3.html](https://conveyor.nonagentic.ai/design/docs/output-01a275bc-7a36-718f-8965-13c9dd2a1fa3.html) |
| `architecture-artifact-instance` | `01a275bc-7ba8-752c-983b-7abecbfb93fa` | P0 — Principle derivation — rendered svg | [docs/output-01a275bc-7ba8-752c-983b-7abecbfb93fa.html](https://conveyor.nonagentic.ai/design/docs/output-01a275bc-7ba8-752c-983b-7abecbfb93fa.html) |
| `architecture-design` | `01a2758b-f15f-7600-90c6-882ef8e3554c` | Architecture design — P0 programme definition | [docs/output-01a2758b-f15f-7600-90c6-882ef8e3554c.html](https://conveyor.nonagentic.ai/design/docs/output-01a2758b-f15f-7600-90c6-882ef8e3554c.html) |
| `architecture-principles` | `01a2757c-9199-7578-9358-31365340f499` | Architecture principles | [docs/output-01a2757c-9199-7578-9358-31365340f499.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-9199-7578-9358-31365340f499.html) |
| `artifact-standard` | `01a2757c-96d7-707a-b9b0-1d27141bbb39` | Artefact standard | [docs/output-01a2757c-96d7-707a-b9b0-1d27141bbb39.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-96d7-707a-b9b0-1d27141bbb39.html) |
| `benefit-profile` | `01a2757c-c301-7265-baa0-9107c0f70fc9` | Benefit profile — B1 Auditable decisions | [docs/output-01a2757c-c301-7265-baa0-9107c0f70fc9.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-c301-7265-baa0-9107c0f70fc9.html) |
| `benefit-profile` | `01a275a9-ad9a-7434-9097-e645fd71cc0e` | Benefit profile — B3 Self-development | [docs/output-01a275a9-ad9a-7434-9097-e645fd71cc0e.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ad9a-7434-9097-e645fd71cc0e.html) |
| `benefit-profile` | `01a275a9-ae40-759c-8c40-f2f6e692eacf` | Benefit profile — B2 Less bespoke tooling | [docs/output-01a275a9-ae40-759c-8c40-f2f6e692eacf.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ae40-759c-8c40-f2f6e692eacf.html) |
| `benefit-profile` | `01a275a9-ae40-76a4-9ae9-1e69c94838bd` | Benefit profile — B5 One model | [docs/output-01a275a9-ae40-76a4-9ae9-1e69c94838bd.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ae40-76a4-9ae9-1e69c94838bd.html) |
| `benefit-profile` | `01a275a9-ae9b-773c-b475-3c1dbac4e5a2` | Benefit profile — B6 Predictable delivery | [docs/output-01a275a9-ae9b-773c-b475-3c1dbac4e5a2.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ae9b-773c-b475-3c1dbac4e5a2.html) |
| `benefit-profile` | `01a275a9-afb1-77b9-861a-7980d5b0e25d` | Benefit profile — B4 Public collaboration | [docs/output-01a275a9-afb1-77b9-861a-7980d5b0e25d.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-afb1-77b9-861a-7980d5b0e25d.html) |
| `benefits-diagram` | `01a27594-1f55-72cc-b1ca-3ccab2cc42c6` | Benefits Diagram — P0 (retrospective, 2026-11-26) | [docs/output-01a27594-1f55-72cc-b1ca-3ccab2cc42c6.html](https://conveyor.nonagentic.ai/design/docs/output-01a27594-1f55-72cc-b1ca-3ccab2cc42c6.html) |
| `benefits-map` | `01a2757c-c6ec-733b-82c7-eae996c052b8` | Benefits map — output → capability → outcome → benefit → objective | [docs/output-01a2757c-c6ec-733b-82c7-eae996c052b8.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-c6ec-733b-82c7-eae996c052b8.html) |
| `benefits-registry` | `01a27588-35e7-7200-ad8b-bf7c786a6df5` | Benefits Registry — conveyor buildout (retrospective, 2026-11-22) | [docs/output-01a27588-35e7-7200-ad8b-bf7c786a6df5.html](https://conveyor.nonagentic.ai/design/docs/output-01a27588-35e7-7200-ad8b-bf7c786a6df5.html) |
| `benefits-strategy` | `01a2757c-c883-76a8-a0f3-c310986dd3c1` | Benefits management strategy — measurement, review and realization | [docs/output-01a2757c-c883-76a8-a0f3-c310986dd3c1.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-c883-76a8-a0f3-c310986dd3c1.html) |
| `blueprint` | `01a2757b-ee70-7069-af90-357a87022bb0` | Blueprint — the target architecture and operating model | [docs/output-01a2757b-ee70-7069-af90-357a87022bb0.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757b-ee70-7069-af90-357a87022bb0.html) |
| `blueprint` | `01a2757f-5688-74cb-aecf-af6718ec95cb` | Programme Blueprint — conveyor buildout (retrospective, 2026-11-22) | [docs/output-01a2757f-5688-74cb-aecf-af6718ec95cb.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757f-5688-74cb-aecf-af6718ec95cb.html) |
| `brief-template` | `01a2757b-e8ed-7680-9282-e7ee41c5309d` | Project brief template | [docs/output-01a2757b-e8ed-7680-9282-e7ee41c5309d.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757b-e8ed-7680-9282-e7ee41c5309d.html) |
| `business-case` | `01a2757b-ea7e-70e9-90f9-47ad49590893` | Business case | [docs/output-01a2757b-ea7e-70e9-90f9-47ad49590893.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757b-ea7e-70e9-90f9-47ad49590893.html) |
| `business-case` | `01a275aa-e5f1-71e3-9df0-c4b686db6c1e` | Programme Business Case — conveyor buildout (retrospective, 2026-11-22) | [docs/output-01a275aa-e5f1-71e3-9df0-c4b686db6c1e.html](https://conveyor.nonagentic.ai/design/docs/output-01a275aa-e5f1-71e3-9df0-c4b686db6c1e.html) |
| `candidate-solutions` | `01a27594-0bce-77c5-bf79-2501305b9b4e` | Candidate Solutions — P0 (retrospective, 2026-11-26) | [docs/output-01a27594-0bce-77c5-bf79-2501305b9b4e.html](https://conveyor.nonagentic.ai/design/docs/output-01a27594-0bce-77c5-bf79-2501305b9b4e.html) |
| `change-control` | `01a2758b-e5f7-7417-b090-cf093e7218e5` | Change control — P0 programme definition | [docs/output-01a2758b-e5f7-7417-b090-cf093e7218e5.html](https://conveyor.nonagentic.ai/design/docs/output-01a2758b-e5f7-7417-b090-cf093e7218e5.html) |
| `closure-review` | `01a26617-afd1-76be-9ccb-b576363da7ea` | Closure review — P0 (retrospective, U5a) | [docs/output-01a26617-afd1-76be-9ccb-b576363da7ea.html](https://conveyor.nonagentic.ai/design/docs/output-01a26617-afd1-76be-9ccb-b576363da7ea.html) |
| `closure-review` | `01a2661c-74fb-72cf-b2e8-8b0637f94ca8` | Closure review — P0 (retrospective, 2026-11-29) | [docs/output-01a2661c-74fb-72cf-b2e8-8b0637f94ca8.html](https://conveyor.nonagentic.ai/design/docs/output-01a2661c-74fb-72cf-b2e8-8b0637f94ca8.html) |
| `closure-review` | `01a27594-2af1-7585-8fdd-8aefb703a120` | Closure review — P0 (retrospective, 2026-11-29) | [docs/output-01a27594-2af1-7585-8fdd-8aefb703a120.html](https://conveyor.nonagentic.ai/design/docs/output-01a27594-2af1-7585-8fdd-8aefb703a120.html) |
| `communications-plan` | `01a275b3-97aa-72ef-bfc6-dbcf57060eb3` | Communications plan — programme definition | [docs/output-01a275b3-97aa-72ef-bfc6-dbcf57060eb3.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-97aa-72ef-bfc6-dbcf57060eb3.html) |
| `compliance-review` | `01a26617-8368-713f-bbaf-bb0f79e256f0` | Compliance review — P0 (Phase G, retrospective) | [docs/output-01a26617-8368-713f-bbaf-bb0f79e256f0.html](https://conveyor.nonagentic.ai/design/docs/output-01a26617-8368-713f-bbaf-bb0f79e256f0.html) |
| `compliance-review` | `01a2661b-9697-7426-bd87-80f3190c163b` | Compliance review — P0 (Phase G) | [docs/output-01a2661b-9697-7426-bd87-80f3190c163b.html](https://conveyor.nonagentic.ai/design/docs/output-01a2661b-9697-7426-bd87-80f3190c163b.html) |
| `compliance-review` | `01a275ad-5390-718b-96e7-983e6ec13324` | Compliance review — P0 (Phase G) | [docs/output-01a275ad-5390-718b-96e7-983e6ec13324.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ad-5390-718b-96e7-983e6ec13324.html) |
| `decision` | `01a2660d-8425-7690-b8a6-9d5dc9971493` | Conformance baseline v5 — acceptance (2026-11-21) | [docs/output-01a2660d-8425-7690-b8a6-9d5dc9971493.html](https://conveyor.nonagentic.ai/design/docs/output-01a2660d-8425-7690-b8a6-9d5dc9971493.html) |
| `decision` | `01a26617-2901-7136-8d0b-f16b34dddbe2` | Conformance ledger v3 — accepted (U5a) | [docs/output-01a26617-2901-7136-8d0b-f16b34dddbe2.html](https://conveyor.nonagentic.ai/design/docs/output-01a26617-2901-7136-8d0b-f16b34dddbe2.html) |
| `decision` | `01a26647-6810-75dc-963c-7da7ff1be6d0` | Standing delegation — retrospective MSP/TOGAF rework | [docs/output-01a26647-6810-75dc-963c-7da7ff1be6d0.html](https://conveyor.nonagentic.ai/design/docs/output-01a26647-6810-75dc-963c-7da7ff1be6d0.html) |
| `decision` | `01a26647-948d-7208-9753-e530ebfef54c` | Rework mandate — every viable project is reworked by the book | [docs/output-01a26647-948d-7208-9753-e530ebfef54c.html](https://conveyor.nonagentic.ai/design/docs/output-01a26647-948d-7208-9753-e530ebfef54c.html) |
| `decision` | `01a26647-bf6c-732a-8962-0f0264ef5433` | Viability triage — 48 verdicts with evidence | [docs/output-01a26647-bf6c-732a-8962-0f0264ef5433.html](https://conveyor.nonagentic.ai/design/docs/output-01a26647-bf6c-732a-8962-0f0264ef5433.html) |
| `decision` | `01a26647-ed52-7442-8dc3-9ba0b1b6610a` | Out-of-sequence closures — 19 retrospective exceptions | [docs/output-01a26647-ed52-7442-8dc3-9ba0b1b6610a.html](https://conveyor.nonagentic.ai/design/docs/output-01a26647-ed52-7442-8dc3-9ba0b1b6610a.html) |
| `decision` | `01a26648-1e40-75eb-a659-1cb9a1492fa0` | Conformance baseline v2 — accepted | [docs/output-01a26648-1e40-75eb-a659-1cb9a1492fa0.html](https://conveyor.nonagentic.ai/design/docs/output-01a26648-1e40-75eb-a659-1cb9a1492fa0.html) |
| `decision` | `01a26648-4900-7584-b3c2-47297479493d` | Standing delegation extension — the U5 programme rework (2026-11-21) | [docs/output-01a26648-4900-7584-b3c2-47297479493d.html](https://conveyor.nonagentic.ai/design/docs/output-01a26648-4900-7584-b3c2-47297479493d.html) |
| `decision` | `01a26649-a1a5-736f-98b0-54aff7d80ac0` | Conformance baseline v4 — acceptance (re-issued, 2026-11-21) | [docs/output-01a26649-a1a5-736f-98b0-54aff7d80ac0.html](https://conveyor.nonagentic.ai/design/docs/output-01a26649-a1a5-736f-98b0-54aff7d80ac0.html) |
| `decision` | `01a274a8-3aff-74a7-b50f-fcd4135f070d` | Correction — conformance baseline v4's snapshot hash (2026-11-21) | [docs/output-01a274a8-3aff-74a7-b50f-fcd4135f070d.html](https://conveyor.nonagentic.ai/design/docs/output-01a274a8-3aff-74a7-b50f-fcd4135f070d.html) |
| `decision` | `01a274a8-6cb5-7199-939f-88383aaf4b9a` | Correction — conformance baseline v4's snapshot hash (2026-11-21) | [docs/output-01a274a8-6cb5-7199-939f-88383aaf4b9a.html](https://conveyor.nonagentic.ai/design/docs/output-01a274a8-6cb5-7199-939f-88383aaf4b9a.html) |
| `decision` | `01a2757d-b30b-7256-990c-b6bed029befa` | Standing delegation — retrospective MSP/TOGAF rework | [docs/output-01a2757d-b30b-7256-990c-b6bed029befa.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757d-b30b-7256-990c-b6bed029befa.html) |
| `decision` | `01a2757d-b37a-7366-ab08-f0a686d58bd8` | Rework mandate — every viable project is reworked by the book | [docs/output-01a2757d-b37a-7366-ab08-f0a686d58bd8.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757d-b37a-7366-ab08-f0a686d58bd8.html) |
| `decision` | `01a2757d-b6a0-717b-9bfe-06e9e8c26a5b` | Viability triage — 48 verdicts with evidence | [docs/output-01a2757d-b6a0-717b-9bfe-06e9e8c26a5b.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757d-b6a0-717b-9bfe-06e9e8c26a5b.html) |
| `decision` | `01a2757d-bef2-71e3-907f-c096f16d538f` | Out-of-sequence closures — 19 retrospective exceptions | [docs/output-01a2757d-bef2-71e3-907f-c096f16d538f.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757d-bef2-71e3-907f-c096f16d538f.html) |
| `decision` | `01a2757d-c183-7524-8a8b-131e52ce593d` | Conformance baseline v2 — accepted | [docs/output-01a2757d-c183-7524-8a8b-131e52ce593d.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757d-c183-7524-8a8b-131e52ce593d.html) |
| `decision` | `01a2757d-d272-74c5-ba5e-0c063c799f5b` | Standing delegation extension — the U5 programme rework (2026-11-21) | [docs/output-01a2757d-d272-74c5-ba5e-0c063c799f5b.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757d-d272-74c5-ba5e-0c063c799f5b.html) |
| `decision` | `01a2757d-f844-770f-83b6-4291d14f127b` | Conformance baseline v4 — acceptance (re-issued, 2026-11-21) | [docs/output-01a2757d-f844-770f-83b6-4291d14f127b.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757d-f844-770f-83b6-4291d14f127b.html) |
| `decision` | `01a2757e-2596-76e8-80aa-b0e2f4833717` | Conformance baseline v5 — acceptance (2026-11-21) | [docs/output-01a2757e-2596-76e8-80aa-b0e2f4833717.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757e-2596-76e8-80aa-b0e2f4833717.html) |
| `definition-of-done` | `01a27589-75f0-7159-88f8-ca4e2ab95a08` | Definition of done — Programme definition (P0) | [docs/output-01a27589-75f0-7159-88f8-ca4e2ab95a08.html](https://conveyor.nonagentic.ai/design/docs/output-01a27589-75f0-7159-88f8-ca4e2ab95a08.html) |
| `definition-of-ready` | `01a275ab-6db7-75fe-919f-a3466d796f4c` | Definition of ready — Programme definition (P0) | [docs/output-01a275ab-6db7-75fe-919f-a3466d796f4c.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ab-6db7-75fe-919f-a3466d796f4c.html) |
| `delivery-contract` | `01a2758b-ec4c-7604-8673-5a35f569a965` | Delivery contract — P0 | [docs/output-01a2758b-ec4c-7604-8673-5a35f569a965.html](https://conveyor.nonagentic.ai/design/docs/output-01a2758b-ec4c-7604-8673-5a35f569a965.html) |
| `epic` | `01a280f6-2936-74f9-ab9c-86e625cb4c07` | Epic — P0 Programme definition — vision, blueprint, plan and project briefs | [docs/output-01a280f6-2936-74f9-ab9c-86e625cb4c07.html](https://conveyor.nonagentic.ai/design/docs/output-01a280f6-2936-74f9-ab9c-86e625cb4c07.html) |
| `evidence` | `01a26617-dc82-7721-bd33-7bea2383c9a6` | Closure evidence — P0 (retrospective, U5a) | [docs/output-01a26617-dc82-7721-bd33-7bea2383c9a6.html](https://conveyor.nonagentic.ai/design/docs/output-01a26617-dc82-7721-bd33-7bea2383c9a6.html) |
| `evidence` | `01a26631-4b2e-7248-8d59-ff374d940fd6` | Choice analysis — the programme's choices, the gate metrics and the shortcut register (issue #1485) | [docs/output-01a26631-4b2e-7248-8d59-ff374d940fd6.html](https://conveyor.nonagentic.ai/design/docs/output-01a26631-4b2e-7248-8d59-ff374d940fd6.html) |
| `evidence` | `01a266e9-0910-752d-b170-e9a28d0f45ea` | The programme site is live | [docs/output-01a266e9-0910-752d-b170-e9a28d0f45ea.html](https://conveyor.nonagentic.ai/design/docs/output-01a266e9-0910-752d-b170-e9a28d0f45ea.html) |
| `evidence` | `01a2759b-270e-732b-a561-95e9e75f8868` | Choice analysis — the programme's choices, the gate metrics and the shortcut register (issue #1485) | [docs/output-01a2759b-270e-732b-a561-95e9e75f8868.html](https://conveyor.nonagentic.ai/design/docs/output-01a2759b-270e-732b-a561-95e9e75f8868.html) |
| `evidence` | `01a275a9-ae73-7786-82ff-b68251c1d13e` | The programme site is live | [docs/output-01a275a9-ae73-7786-82ff-b68251c1d13e.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ae73-7786-82ff-b68251c1d13e.html) |
| `gap-analysis` | `01a27594-0be3-767a-905a-d47add661407` | Gap Analysis — P0 (retrospective, 2026-11-26) | [docs/output-01a27594-0be3-767a-905a-d47add661407.html](https://conveyor.nonagentic.ai/design/docs/output-01a27594-0be3-767a-905a-d47add661407.html) |
| `governance` | `01a2757b-eede-7710-95db-ee1e810be8a1` | Governance and organisation | [docs/output-01a2757b-eede-7710-95db-ee1e810be8a1.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757b-eede-7710-95db-ee1e810be8a1.html) |
| `inception-analysis` | `01a2758c-28b4-7572-b92f-a49c33755616` | Inception analysis — P0 programme definition | [docs/output-01a2758c-28b4-7572-b92f-a49c33755616.html](https://conveyor.nonagentic.ai/design/docs/output-01a2758c-28b4-7572-b92f-a49c33755616.html) |
| `information-plan` | `01a275b3-9791-7320-8d46-284ea98825b5` | Information plan — programme definition | [docs/output-01a275b3-9791-7320-8d46-284ea98825b5.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-9791-7320-8d46-284ea98825b5.html) |
| `inspect-adapt` | `01a27585-971f-71f3-9368-7457c409d0d1` | Inspect and Adapt — conveyor buildout, tranche 3 | [docs/output-01a27585-971f-71f3-9368-7457c409d0d1.html](https://conveyor.nonagentic.ai/design/docs/output-01a27585-971f-71f3-9368-7457c409d0d1.html) |
| `inspect-adapt` | `01a275a9-f2f4-71a4-954e-94970345cd4f` | Inspect and adapt — tranche 0 (retrospective, 2026-11-21) | [docs/output-01a275a9-f2f4-71a4-954e-94970345cd4f.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-f2f4-71a4-954e-94970345cd4f.html) |
| `inspect-adapt` | `01a275aa-2c8e-7631-a5d1-7ccff6793060` | Inspect Adapt — tranche 1 (retrospective, 2026-11-21) | [docs/output-01a275aa-2c8e-7631-a5d1-7ccff6793060.html](https://conveyor.nonagentic.ai/design/docs/output-01a275aa-2c8e-7631-a5d1-7ccff6793060.html) |
| `mandate` | `01a27588-0587-72ab-9da2-0540104620f2` | Programme Mandate — conveyor buildout (retrospective, 2026-11-22) | [docs/output-01a27588-0587-72ab-9da2-0540104620f2.html](https://conveyor.nonagentic.ai/design/docs/output-01a27588-0587-72ab-9da2-0540104620f2.html) |
| `maturity-assessment` | `01a2757c-a134-712b-ab49-db6754a5a51e` | Architecture maturity assessment | [docs/output-01a2757c-a134-712b-ab49-db6754a5a51e.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-a134-712b-ab49-db6754a5a51e.html) |
| `pi-objectives` | `01a2757d-d261-73fd-b1c0-57466fe3ba57` | PI objectives — tranche 0 (retrospective) | [docs/output-01a2757d-d261-73fd-b1c0-57466fe3ba57.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757d-d261-73fd-b1c0-57466fe3ba57.html) |
| `pi-objectives` | `01a2757d-ff1b-76f2-a5fa-55e234556e0b` | PI objectives — tranche 1 (retrospective) | [docs/output-01a2757d-ff1b-76f2-a5fa-55e234556e0b.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757d-ff1b-76f2-a5fa-55e234556e0b.html) |
| `pi-objectives` | `01a2757e-30aa-76da-ba9e-f21d795cc242` | PI objectives — tranche 2 (retrospective, 2026-11-21) | [docs/output-01a2757e-30aa-76da-ba9e-f21d795cc242.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757e-30aa-76da-ba9e-f21d795cc242.html) |
| `pi-objectives` | `01a27585-97ed-72e2-8ff8-bfbd2d9388f4` | PI Objectives — conveyor buildout, tranche 3 | [docs/output-01a27585-97ed-72e2-8ff8-bfbd2d9388f4.html](https://conveyor.nonagentic.ai/design/docs/output-01a27585-97ed-72e2-8ff8-bfbd2d9388f4.html) |
| `pi-objectives` | `01a27588-0364-7368-a1e5-b38a79d10423` | PI Objectives — conveyor buildout, tranche 4 | [docs/output-01a27588-0364-7368-a1e5-b38a79d10423.html](https://conveyor.nonagentic.ai/design/docs/output-01a27588-0364-7368-a1e5-b38a79d10423.html) |
| `pi-objectives` | `01a27588-db4a-7412-a59e-91a5c3f09ace` | PI objectives — tranche 8 (retrospective, 2026-11-28) | [docs/output-01a27588-db4a-7412-a59e-91a5c3f09ace.html](https://conveyor.nonagentic.ai/design/docs/output-01a27588-db4a-7412-a59e-91a5c3f09ace.html) |
| `pi-objectives` | `01a27593-d410-7735-b802-75083849f5ac` | PI objectives — tranche 7 (retrospective, 2026-11-28) | [docs/output-01a27593-d410-7735-b802-75083849f5ac.html](https://conveyor.nonagentic.ai/design/docs/output-01a27593-d410-7735-b802-75083849f5ac.html) |
| `pi-objectives` | `01a27596-73a2-72cc-823c-34a616019e40` | PI objectives — tranche 9 (retrospective, 2026-11-28) | [docs/output-01a27596-73a2-72cc-823c-34a616019e40.html](https://conveyor.nonagentic.ai/design/docs/output-01a27596-73a2-72cc-823c-34a616019e40.html) |
| `pi-objectives` | `01a27597-a473-753e-ba79-f1fbd1f4af42` | PI objectives — tranche 10 (retrospective, 2026-11-28) | [docs/output-01a27597-a473-753e-ba79-f1fbd1f4af42.html](https://conveyor.nonagentic.ai/design/docs/output-01a27597-a473-753e-ba79-f1fbd1f4af42.html) |
| `pi-objectives` | `01a27598-36a0-76cf-abdd-c7c70f78967a` | PI objectives — tranche 11 (retrospective, 2026-11-28) | [docs/output-01a27598-36a0-76cf-abdd-c7c70f78967a.html](https://conveyor.nonagentic.ai/design/docs/output-01a27598-36a0-76cf-abdd-c7c70f78967a.html) |
| `pi-objectives` | `01a27599-1e22-72b2-b7c7-8e865dd383bb` | PI objectives — tranche 12 (retrospective, 2026-11-28) | [docs/output-01a27599-1e22-72b2-b7c7-8e865dd383bb.html](https://conveyor.nonagentic.ai/design/docs/output-01a27599-1e22-72b2-b7c7-8e865dd383bb.html) |
| `pi-objectives` | `01a27599-6786-773e-a507-02cfcbdb734d` | PI objectives — tranche 13 (retrospective, 2026-11-28) | [docs/output-01a27599-6786-773e-a507-02cfcbdb734d.html](https://conveyor.nonagentic.ai/design/docs/output-01a27599-6786-773e-a507-02cfcbdb734d.html) |
| `pi-objectives` | `01a275ab-2ace-71c9-98a9-f78e9b61ac4e` | PI objectives — tranche 5 (retrospective, 2026-11-24) | [docs/output-01a275ab-2ace-71c9-98a9-f78e9b61ac4e.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ab-2ace-71c9-98a9-f78e9b61ac4e.html) |
| `pi-objectives` | `01a275ae-1e2a-7492-adec-612b28e856dc` | PI objectives — tranche 6 (retrospective, 2026-11-27) | [docs/output-01a275ae-1e2a-7492-adec-612b28e856dc.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ae-1e2a-7492-adec-612b28e856dc.html) |
| `pi-objectives` | `01a27af6-cb61-72ca-8652-f055097f9fdd` | PI objectives — conveyor buildout, tranche 14 | [docs/output-01a27af6-cb61-72ca-8652-f055097f9fdd.html](https://conveyor.nonagentic.ai/design/docs/output-01a27af6-cb61-72ca-8652-f055097f9fdd.html) |
| `pi-plan` | `01a27585-94c7-738d-80d6-e24d0b480ef1` | PI Plan — conveyor buildout, tranche 3 | [docs/output-01a27585-94c7-738d-80d6-e24d0b480ef1.html](https://conveyor.nonagentic.ai/design/docs/output-01a27585-94c7-738d-80d6-e24d0b480ef1.html) |
| `pi-plan` | `01a27588-05e8-7673-9257-68e9c6ab63dc` | PI Plan — conveyor buildout, tranche 4 | [docs/output-01a27588-05e8-7673-9257-68e9c6ab63dc.html](https://conveyor.nonagentic.ai/design/docs/output-01a27588-05e8-7673-9257-68e9c6ab63dc.html) |
| `pi-plan` | `01a27588-d9e6-7703-9b81-409921d9ea3b` | PI plan — tranche 8 (retrospective, 2026-11-28) | [docs/output-01a27588-d9e6-7703-9b81-409921d9ea3b.html](https://conveyor.nonagentic.ai/design/docs/output-01a27588-d9e6-7703-9b81-409921d9ea3b.html) |
| `pi-plan` | `01a27593-d17a-7224-89c5-f4d05fe4dbb7` | PI plan — tranche 7 (retrospective, 2026-11-28) | [docs/output-01a27593-d17a-7224-89c5-f4d05fe4dbb7.html](https://conveyor.nonagentic.ai/design/docs/output-01a27593-d17a-7224-89c5-f4d05fe4dbb7.html) |
| `pi-plan` | `01a27596-72f4-75b1-aff3-90b3b7902038` | PI plan — tranche 9 (retrospective, 2026-11-28) | [docs/output-01a27596-72f4-75b1-aff3-90b3b7902038.html](https://conveyor.nonagentic.ai/design/docs/output-01a27596-72f4-75b1-aff3-90b3b7902038.html) |
| `pi-plan` | `01a27597-a23b-7729-96d5-cfc475f07e68` | PI plan — tranche 10 (retrospective, 2026-11-28) | [docs/output-01a27597-a23b-7729-96d5-cfc475f07e68.html](https://conveyor.nonagentic.ai/design/docs/output-01a27597-a23b-7729-96d5-cfc475f07e68.html) |
| `pi-plan` | `01a27598-3c74-745a-93f2-7dbb4b6e8b97` | PI plan — tranche 11 (retrospective, 2026-11-28) | [docs/output-01a27598-3c74-745a-93f2-7dbb4b6e8b97.html](https://conveyor.nonagentic.ai/design/docs/output-01a27598-3c74-745a-93f2-7dbb4b6e8b97.html) |
| `pi-plan` | `01a27599-1a4c-73e0-911b-3cfd6994662f` | PI plan — tranche 12 (retrospective, 2026-11-28) | [docs/output-01a27599-1a4c-73e0-911b-3cfd6994662f.html](https://conveyor.nonagentic.ai/design/docs/output-01a27599-1a4c-73e0-911b-3cfd6994662f.html) |
| `pi-plan` | `01a27599-6945-7638-a2f9-454b4dab9f1e` | PI plan — tranche 13 (retrospective, 2026-11-28) | [docs/output-01a27599-6945-7638-a2f9-454b4dab9f1e.html](https://conveyor.nonagentic.ai/design/docs/output-01a27599-6945-7638-a2f9-454b4dab9f1e.html) |
| `pi-plan` | `01a275a9-ae9b-7277-affe-c96f76f4a955` | PI plan — tranche 0 (retrospective) | [docs/output-01a275a9-ae9b-7277-affe-c96f76f4a955.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ae9b-7277-affe-c96f76f4a955.html) |
| `pi-plan` | `01a275a9-f383-77f8-9fd0-31784dc6e89e` | PI plan — tranche 1 (retrospective) | [docs/output-01a275a9-f383-77f8-9fd0-31784dc6e89e.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-f383-77f8-9fd0-31784dc6e89e.html) |
| `pi-plan` | `01a275aa-2c8e-73db-9a10-cecfb24a089a` | PI plan — tranche 2 (retrospective, 2026-11-21) | [docs/output-01a275aa-2c8e-73db-9a10-cecfb24a089a.html](https://conveyor.nonagentic.ai/design/docs/output-01a275aa-2c8e-73db-9a10-cecfb24a089a.html) |
| `pi-plan` | `01a275ab-2b2a-713a-8dad-a3d710bb02ae` | PI plan — tranche 5 (retrospective, 2026-11-24) | [docs/output-01a275ab-2b2a-713a-8dad-a3d710bb02ae.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ab-2b2a-713a-8dad-a3d710bb02ae.html) |
| `pi-plan` | `01a275ae-0559-76ff-ae82-616e72708e5e` | PI plan — tranche 6 (retrospective, 2026-11-27) | [docs/output-01a275ae-0559-76ff-ae82-616e72708e5e.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ae-0559-76ff-ae82-616e72708e5e.html) |
| `pi-plan` | `01a27af6-caef-705f-b649-3880a9773e9c` | PI Plan — conveyor buildout, tranche 14 | [docs/output-01a27af6-caef-705f-b649-3880a9773e9c.html](https://conveyor.nonagentic.ai/design/docs/output-01a27af6-caef-705f-b649-3880a9773e9c.html) |
| `pi-plan` | `01a28060-7448-71fe-b38f-a960c797eea9` | PI Plan — tranche-15 | [docs/output-01a28060-7448-71fe-b38f-a960c797eea9.html](https://conveyor.nonagentic.ai/design/docs/output-01a28060-7448-71fe-b38f-a960c797eea9.html) |
| `programme-baselines` | `01a2757f-5593-730b-85f9-aba44b735659` | Programme Baselines — management, governance and boundary (retrospective, 2026-11-22) | [docs/output-01a2757f-5593-730b-85f9-aba44b735659.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757f-5593-730b-85f9-aba44b735659.html) |
| `programme-brief` | `01a2757f-4ba1-7327-8fb8-698ef909b3ba` | Programme Brief — conveyor buildout (retrospective, 2026-11-22) | [docs/output-01a2757f-4ba1-7327-8fb8-698ef909b3ba.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757f-4ba1-7327-8fb8-698ef909b3ba.html) |
| `programme-plan` | `01a2757b-ebc8-75d4-92db-6ad301db06e9` | Programme plan — tranches, projects and sequencing | [docs/output-01a2757b-ebc8-75d4-92db-6ad301db06e9.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757b-ebc8-75d4-92db-6ad301db06e9.html) |
| `programme-risk-register` | `01a27588-3594-7239-9c19-f13f423a4c1c` | Programme Risk Register — conveyor buildout (retrospective, 2026-11-22) | [docs/output-01a27588-3594-7239-9c19-f13f423a4c1c.html](https://conveyor.nonagentic.ai/design/docs/output-01a27588-3594-7239-9c19-f13f423a4c1c.html) |
| `programme-strategies` | `01a2757f-5371-7636-b281-c5e0b64d5590` | Programme Strategies — conveyor buildout (retrospective, 2026-11-22) | [docs/output-01a2757f-5371-7636-b281-c5e0b64d5590.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757f-5371-7636-b281-c5e0b64d5590.html) |
| `project-baseline` | `01a2758c-343b-761c-b339-2dcf565abbaf` | Project baseline — P0 programme definition | [docs/output-01a2758c-343b-761c-b339-2dcf565abbaf.html](https://conveyor.nonagentic.ai/design/docs/output-01a2758c-343b-761c-b339-2dcf565abbaf.html) |
| `project-brief` | `01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc` | Project Brief — P0 programme definition (retrospective, 2026-11-26) | [docs/output-01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc.html](https://conveyor.nonagentic.ai/design/docs/output-01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc.html) |
| `project-context-diagram` | `01a27594-11e9-7014-9bb0-0ac8e047f3d0` | Project Context Diagram — P0 (retrospective, 2026-11-26) | [docs/output-01a27594-11e9-7014-9bb0-0ac8e047f3d0.html](https://conveyor.nonagentic.ai/design/docs/output-01a27594-11e9-7014-9bb0-0ac8e047f3d0.html) |
| `project-dossier` | `01a2759b-7d3b-7135-b2d3-c0edfc00f49d` | Project dossier — P0 (Programme definition — vision, blueprint, plan and project briefs) (retrospective, issue #1485) | [docs/output-01a2759b-7d3b-7135-b2d3-c0edfc00f49d.html](https://conveyor.nonagentic.ai/design/docs/output-01a2759b-7d3b-7135-b2d3-c0edfc00f49d.html) |
| `project-registers` | `01a275ad-5453-716e-a116-bbc72417549f` | Project registers — P0 programme definition | [docs/output-01a275ad-5453-716e-a116-bbc72417549f.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ad-5453-716e-a116-bbc72417549f.html) |
| `project-registers` | `01a275ad-5c10-70df-a46d-ce1eeb3114f5` | Project registers — P0 | [docs/output-01a275ad-5c10-70df-a46d-ce1eeb3114f5.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ad-5c10-70df-a46d-ce1eeb3114f5.html) |
| `project-wbs` | `01a275ad-547d-764f-86f8-a910dd9b0aee` | Project WBS — P0 programme definition | [docs/output-01a275ad-547d-764f-86f8-a910dd9b0aee.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ad-547d-764f-86f8-a910dd9b0aee.html) |
| `projects-dossier` | `01a2757c-c3ce-7685-88ac-0bae5e2fae97` | Projects dossier — the 48 projects, their tranches and dependencies *(historical baseline title, not current)* | [docs/output-01a2757c-c3ce-7685-88ac-0bae5e2fae97.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-c3ce-7685-88ac-0bae5e2fae97.html) |
| `quality-plan` | `01a275b3-9834-7455-afe8-366614192585` | Quality plan — programme definition | [docs/output-01a275b3-9834-7455-afe8-366614192585.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-9834-7455-afe8-366614192585.html) |
| `realization-plan` | `01a2757c-ccd6-774e-b24d-511aa12b9441` | Benefits realization plan — transition, embedding and post-closure measurement | [docs/output-01a2757c-ccd6-774e-b24d-511aa12b9441.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-ccd6-774e-b24d-511aa12b9441.html) |
| `refined-vision` | `01a275aa-e553-75fb-8f87-ae773ee4aa00` | Refined Vision — conveyor buildout (retrospective, 2026-11-22) | [docs/output-01a275aa-e553-75fb-8f87-ae773ee4aa00.html](https://conveyor.nonagentic.ai/design/docs/output-01a275aa-e553-75fb-8f87-ae773ee4aa00.html) |
| `requirements-catalog` | `01a2757f-5a1e-76cc-9968-3d079062bbcd` | Requirements Catalog — conveyor buildout (retrospective, 2026-11-22) | [docs/output-01a2757f-5a1e-76cc-9968-3d079062bbcd.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757f-5a1e-76cc-9968-3d079062bbcd.html) |
| `resource-plan` | `01a275b3-989b-76dd-8198-bb4cfea3caeb` | Resource plan — programme definition | [docs/output-01a275b3-989b-76dd-8198-bb4cfea3caeb.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-989b-76dd-8198-bb4cfea3caeb.html) |
| `reuse-map` | `01a2757b-ead9-7374-9dfb-82e27ccb37f8` | Reuse map | [docs/output-01a2757b-ead9-7374-9dfb-82e27ccb37f8.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757b-ead9-7374-9dfb-82e27ccb37f8.html) |
| `safe-cadence` | `01a2757f-68b5-72e9-a3ba-735621416187` | SAFe Cadence — PI planning, demo, retro and refinement (retrospective, 2026-11-22) | [docs/output-01a2757f-68b5-72e9-a3ba-735621416187.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757f-68b5-72e9-a3ba-735621416187.html) |
| `safe-portfolio` | `01a2757f-6561-71a4-a002-7244bd6a29ba` | SAFe Portfolio — conveyor buildout (retrospective, 2026-11-22) | [docs/output-01a2757f-6561-71a4-a002-7244bd6a29ba.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757f-6561-71a4-a002-7244bd6a29ba.html) |
| `skills-assessment` | `01a2757c-c03a-712c-be19-718c10b1e581` | Architecture skills assessment | [docs/output-01a2757c-c03a-712c-be19-718c10b1e581.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-c03a-712c-be19-718c10b1e581.html) |
| `stakeholder-profiles` | `01a2757c-c973-7366-8ba2-1c4272df92fc` | Stakeholder profiles — the six groups and their engagement | [docs/output-01a2757c-c973-7366-8ba2-1c4272df92fc.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-c973-7366-8ba2-1c4272df92fc.html) |
| `statement-of-architecture-work` | `01a26617-54ba-718a-8e3d-5d27b75bebd9` | Statement of Architecture Work — P0 (retrospective, U5a) | [docs/output-01a26617-54ba-718a-8e3d-5d27b75bebd9.html](https://conveyor.nonagentic.ai/design/docs/output-01a26617-54ba-718a-8e3d-5d27b75bebd9.html) |
| `statement-of-architecture-work` | `01a2661b-c328-74b2-9754-958c7096eef0` | Statement of Architecture Work — P0 | [docs/output-01a2661b-c328-74b2-9754-958c7096eef0.html](https://conveyor.nonagentic.ai/design/docs/output-01a2661b-c328-74b2-9754-958c7096eef0.html) |
| `statement-of-architecture-work` | `01a2758c-3394-777c-b82a-65666d16a75d` | Statement of Architecture Work — P0 | [docs/output-01a2758c-3394-777c-b82a-65666d16a75d.html](https://conveyor.nonagentic.ai/design/docs/output-01a2758c-3394-777c-b82a-65666d16a75d.html) |
| `statement-of-intent` | `01a275b3-d5fd-7439-8df6-a229afede58f` | Statement Of Intent — Programme definition — vision, blueprint, plan and project briefs | [docs/output-01a275b3-d5fd-7439-8df6-a229afede58f.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-d5fd-7439-8df6-a229afede58f.html) |
| `system-demo` | `01a2757d-eab8-7555-ac5e-06c2ae9b8532` | System demo — tranche 0 (retrospective, 2026-11-21) | [docs/output-01a2757d-eab8-7555-ac5e-06c2ae9b8532.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757d-eab8-7555-ac5e-06c2ae9b8532.html) |
| `system-demo` | `01a2757e-248f-7796-9b73-61b0e28d8ae0` | System Demo — tranche 1 (retrospective, 2026-11-21) | [docs/output-01a2757e-248f-7796-9b73-61b0e28d8ae0.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757e-248f-7796-9b73-61b0e28d8ae0.html) |
| `system-demo` | `01a27585-973b-7528-b3b2-d5912c4023d2` | System Demo — conveyor buildout, tranche 3 | [docs/output-01a27585-973b-7528-b3b2-d5912c4023d2.html](https://conveyor.nonagentic.ai/design/docs/output-01a27585-973b-7528-b3b2-d5912c4023d2.html) |
| `tranche-plan` | `01a2757c-c9a9-71e9-98c2-499288963244` | Tranche plan — the 14 tranches, their criteria and sequencing *(historical baseline title, not current)* | [docs/output-01a2757c-c9a9-71e9-98c2-499288963244.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-c9a9-71e9-98c2-499288963244.html) |
| `tranche-review` | `01a2660e-6a2a-740e-b6e3-3ff0a4b115ed` | Tranche review — tranche 2 (2026-11-21) | [docs/output-01a2660e-6a2a-740e-b6e3-3ff0a4b115ed.html](https://conveyor.nonagentic.ai/design/docs/output-01a2660e-6a2a-740e-b6e3-3ff0a4b115ed.html) |
| `tranche-review` | `01a26617-214f-75c5-985a-aea1cbd4f7bb` | Tranche review — tranche 3 (2026-11-28) | [docs/output-01a26617-214f-75c5-985a-aea1cbd4f7bb.html](https://conveyor.nonagentic.ai/design/docs/output-01a26617-214f-75c5-985a-aea1cbd4f7bb.html) |
| `tranche-review` | `01a2661b-6a9c-73ad-8ad6-1ce7f157e760` | Tranche review — tranche 4 (2026-11-28) | [docs/output-01a2661b-6a9c-73ad-8ad6-1ce7f157e760.html](https://conveyor.nonagentic.ai/design/docs/output-01a2661b-6a9c-73ad-8ad6-1ce7f157e760.html) |
| `tranche-review` | `01a2661e-edec-720e-b20a-ffedbd90d16c` | Tranche review — tranche 5 (2026-11-29) | [docs/output-01a2661e-edec-720e-b20a-ffedbd90d16c.html](https://conveyor.nonagentic.ai/design/docs/output-01a2661e-edec-720e-b20a-ffedbd90d16c.html) |
| `tranche-review` | `01a26621-77af-77bd-b185-2506fdc699e5` | Tranche review — tranche 6 (2026-11-29) | [docs/output-01a26621-77af-77bd-b185-2506fdc699e5.html](https://conveyor.nonagentic.ai/design/docs/output-01a26621-77af-77bd-b185-2506fdc699e5.html) |
| `tranche-review` | `01a26623-5322-722c-8e77-867c14b0d738` | Tranche review — tranche 7 (2026-11-29) | [docs/output-01a26623-5322-722c-8e77-867c14b0d738.html](https://conveyor.nonagentic.ai/design/docs/output-01a26623-5322-722c-8e77-867c14b0d738.html) |
| `tranche-review` | `01a26624-feb9-77d2-854b-01f9064d1a48` | Tranche 8 review — continue, and tranche 9 authorised | [docs/output-01a26624-feb9-77d2-854b-01f9064d1a48.html](https://conveyor.nonagentic.ai/design/docs/output-01a26624-feb9-77d2-854b-01f9064d1a48.html) |
| `tranche-review` | `01a26626-9054-7564-87c5-0e17c6226c3a` | Tranche review — tranche 9 (2026-11-30) | [docs/output-01a26626-9054-7564-87c5-0e17c6226c3a.html](https://conveyor.nonagentic.ai/design/docs/output-01a26626-9054-7564-87c5-0e17c6226c3a.html) |
| `tranche-review` | `01a26628-1b61-7497-b6c4-8b3912c4170c` | Tranche review — tranche 10 (2026-11-30) | [docs/output-01a26628-1b61-7497-b6c4-8b3912c4170c.html](https://conveyor.nonagentic.ai/design/docs/output-01a26628-1b61-7497-b6c4-8b3912c4170c.html) |
| `tranche-review` | `01a26629-d83d-7445-bb43-5b3a21c1e610` | Tranche 11 review — continue, and tranche 12 authorised | [docs/output-01a26629-d83d-7445-bb43-5b3a21c1e610.html](https://conveyor.nonagentic.ai/design/docs/output-01a26629-d83d-7445-bb43-5b3a21c1e610.html) |
| `tranche-review` | `01a2662a-875f-7482-ba5e-4d54d7c8e6b4` | Tranche 12 review — continue, and tranche 13 authorised | [docs/output-01a2662a-875f-7482-ba5e-4d54d7c8e6b4.html](https://conveyor.nonagentic.ai/design/docs/output-01a2662a-875f-7482-ba5e-4d54d7c8e6b4.html) |
| `tranche-review` | `01a2662b-3565-72a9-95f3-3e83e9e3a70f` | Tranche 13 — the exit and the terminating review | [docs/output-01a2662b-3565-72a9-95f3-3e83e9e3a70f.html](https://conveyor.nonagentic.ai/design/docs/output-01a2662b-3565-72a9-95f3-3e83e9e3a70f.html) |
| `tranche-review` | `01a26645-198a-70dc-b332-6c4c6594997d` | Tranche 0 review — continue and authorise tranche 1 | [docs/output-01a26645-198a-70dc-b332-6c4c6594997d.html](https://conveyor.nonagentic.ai/design/docs/output-01a26645-198a-70dc-b332-6c4c6594997d.html) |
| `tranche-review` | `01a2757c-cda1-766a-8e56-330f5467eab1` | Tranche 0 review — continue and authorise tranche 1 | [docs/output-01a2757c-cda1-766a-8e56-330f5467eab1.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-cda1-766a-8e56-330f5467eab1.html) |
| `tranche-review` | `01a2757e-5468-751c-94b7-4eb956c70b4f` | Tranche review — tranche 2 (2026-11-21) | [docs/output-01a2757e-5468-751c-94b7-4eb956c70b4f.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757e-5468-751c-94b7-4eb956c70b4f.html) |
| `tranche-review` | `01a27596-72b7-709a-886b-b40cac1b22ab` | Tranche 8 review — continue, and tranche 9 authorised | [docs/output-01a27596-72b7-709a-886b-b40cac1b22ab.html](https://conveyor.nonagentic.ai/design/docs/output-01a27596-72b7-709a-886b-b40cac1b22ab.html) |
| `tranche-review` | `01a27599-10a0-76c0-8ad3-d3420e38ab0e` | Tranche 11 review — continue, and tranche 12 authorised | [docs/output-01a27599-10a0-76c0-8ad3-d3420e38ab0e.html](https://conveyor.nonagentic.ai/design/docs/output-01a27599-10a0-76c0-8ad3-d3420e38ab0e.html) |
| `tranche-review` | `01a27599-668c-7740-838f-4043f38574ef` | Tranche 12 review — continue, and tranche 13 authorised | [docs/output-01a27599-668c-7740-838f-4043f38574ef.html](https://conveyor.nonagentic.ai/design/docs/output-01a27599-668c-7740-838f-4043f38574ef.html) |
| `tranche-review` | `01a27599-aab3-738c-9a52-0bc21cff9dad` | Tranche 13 — the exit and the terminating review | [docs/output-01a27599-aab3-738c-9a52-0bc21cff9dad.html](https://conveyor.nonagentic.ai/design/docs/output-01a27599-aab3-738c-9a52-0bc21cff9dad.html) |
| `tranche-review` | `01a275ab-2ea5-7028-9009-14627611bc5c` | Tranche review — tranche 3 (2026-11-28) | [docs/output-01a275ab-2ea5-7028-9009-14627611bc5c.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ab-2ea5-7028-9009-14627611bc5c.html) |
| `tranche-review` | `01a275ad-5163-735c-9ddb-adb3d38c0abf` | Tranche review — tranche 4 (2026-11-28) | [docs/output-01a275ad-5163-735c-9ddb-adb3d38c0abf.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ad-5163-735c-9ddb-adb3d38c0abf.html) |
| `tranche-review` | `01a275ae-043e-7494-8156-1103c02f54c6` | Tranche review — tranche 5 (2026-11-29) | [docs/output-01a275ae-043e-7494-8156-1103c02f54c6.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ae-043e-7494-8156-1103c02f54c6.html) |
| `tranche-review` | `01a275ae-c561-7046-80fd-d2eff4ebe8a9` | Tranche review — tranche 6 (2026-11-29) | [docs/output-01a275ae-c561-7046-80fd-d2eff4ebe8a9.html](https://conveyor.nonagentic.ai/design/docs/output-01a275ae-c561-7046-80fd-d2eff4ebe8a9.html) |
| `tranche-review` | `01a275af-1f83-7413-8084-5e75bc1d8859` | Tranche review — tranche 7 (2026-11-29) | [docs/output-01a275af-1f83-7413-8084-5e75bc1d8859.html](https://conveyor.nonagentic.ai/design/docs/output-01a275af-1f83-7413-8084-5e75bc1d8859.html) |
| `tranche-review` | `01a275af-9628-7075-9ff4-766196ebe889` | Tranche review — tranche 9 (2026-11-30) | [docs/output-01a275af-9628-7075-9ff4-766196ebe889.html](https://conveyor.nonagentic.ai/design/docs/output-01a275af-9628-7075-9ff4-766196ebe889.html) |
| `tranche-review` | `01a275b0-2610-775b-a8b8-403254fd28e1` | Tranche review — tranche 10 (2026-11-30) | [docs/output-01a275b0-2610-775b-a8b8-403254fd28e1.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b0-2610-775b-a8b8-403254fd28e1.html) |
| `tranche-review` | `01a27af6-cab5-745c-bb7d-a94bac975291` | Tranche 14 review — continue (merqi consolidation increment authorised) | [docs/output-01a27af6-cab5-745c-bb7d-a94bac975291.html](https://conveyor.nonagentic.ai/design/docs/output-01a27af6-cab5-745c-bb7d-a94bac975291.html) |
| `tranche-summary` | `01a2759c-570b-7530-8d79-aa8c0878855d` | Tranche summary — tranche-2 (retrospective, issue #1485) | [docs/output-01a2759c-570b-7530-8d79-aa8c0878855d.html](https://conveyor.nonagentic.ai/design/docs/output-01a2759c-570b-7530-8d79-aa8c0878855d.html) |
| `tranche-summary` | `01a2759c-59f0-74af-9ad4-80e52b5d0bd9` | Tranche summary — tranche-0 (retrospective, issue #1485) | [docs/output-01a2759c-59f0-74af-9ad4-80e52b5d0bd9.html](https://conveyor.nonagentic.ai/design/docs/output-01a2759c-59f0-74af-9ad4-80e52b5d0bd9.html) |
| `tranche-summary` | `01a2759c-6669-7153-a21b-de8320573f51` | Tranche summary — tranche-4 (retrospective, issue #1485) | [docs/output-01a2759c-6669-7153-a21b-de8320573f51.html](https://conveyor.nonagentic.ai/design/docs/output-01a2759c-6669-7153-a21b-de8320573f51.html) |
| `tranche-summary` | `01a2759c-6782-73fa-bedf-ed77da0d4bb7` | Tranche summary — tranche-13 (retrospective, issue #1485) | [docs/output-01a2759c-6782-73fa-bedf-ed77da0d4bb7.html](https://conveyor.nonagentic.ai/design/docs/output-01a2759c-6782-73fa-bedf-ed77da0d4bb7.html) |
| `tranche-summary` | `01a275b3-686f-77fd-b6d1-0d2acef887f5` | Tranche summary — tranche-5 (retrospective, issue #1485) | [docs/output-01a275b3-686f-77fd-b6d1-0d2acef887f5.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-686f-77fd-b6d1-0d2acef887f5.html) |
| `tranche-summary` | `01a275b3-689d-7439-b582-d0d434bfe8e5` | Tranche summary — tranche-3 (retrospective, issue #1485) | [docs/output-01a275b3-689d-7439-b582-d0d434bfe8e5.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-689d-7439-b582-d0d434bfe8e5.html) |
| `tranche-summary` | `01a275b3-68fd-73ab-8181-5e4f2345a9b9` | Tranche summary — tranche-7 (retrospective, issue #1485) | [docs/output-01a275b3-68fd-73ab-8181-5e4f2345a9b9.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-68fd-73ab-8181-5e4f2345a9b9.html) |
| `tranche-summary` | `01a275b3-6916-74b5-86f9-c914ecb01c5d` | Tranche summary — tranche-9 (retrospective, issue #1485) | [docs/output-01a275b3-6916-74b5-86f9-c914ecb01c5d.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-6916-74b5-86f9-c914ecb01c5d.html) |
| `tranche-summary` | `01a275b3-6917-7034-aabe-491f098d7c01` | Tranche summary — tranche-6 (retrospective, issue #1485) | [docs/output-01a275b3-6917-7034-aabe-491f098d7c01.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-6917-7034-aabe-491f098d7c01.html) |
| `tranche-summary` | `01a275b3-6948-74ef-a517-9e387627d363` | Tranche summary — tranche-11 (retrospective, issue #1485) | [docs/output-01a275b3-6948-74ef-a517-9e387627d363.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-6948-74ef-a517-9e387627d363.html) |
| `tranche-summary` | `01a275b3-6967-770d-ac18-e4dd79b8a134` | Tranche summary — tranche-8 (retrospective, issue #1485) | [docs/output-01a275b3-6967-770d-ac18-e4dd79b8a134.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-6967-770d-ac18-e4dd79b8a134.html) |
| `tranche-summary` | `01a275b3-6a64-7368-b238-047711901556` | Tranche summary — tranche-10 (retrospective, issue #1485) | [docs/output-01a275b3-6a64-7368-b238-047711901556.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-6a64-7368-b238-047711901556.html) |
| `tranche-summary` | `01a275b3-6ad1-7619-bb89-6b0246f660dd` | Tranche summary — tranche-1 (retrospective, issue #1485) | [docs/output-01a275b3-6ad1-7619-bb89-6b0246f660dd.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-6ad1-7619-bb89-6b0246f660dd.html) |
| `tranche-summary` | `01a275b3-6af4-75e3-b10f-d9c37dac337a` | Tranche summary — tranche-12 (retrospective, issue #1485) | [docs/output-01a275b3-6af4-75e3-b10f-d9c37dac337a.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-6af4-75e3-b10f-d9c37dac337a.html) |
| `tranche-summary` | `01a275b3-949a-76f4-a5bf-4fe76675004c` | Tranche summary — tranche-14 (retrospective, issue #1485) | [docs/output-01a275b3-949a-76f4-a5bf-4fe76675004c.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-949a-76f4-a5bf-4fe76675004c.html) |
| `tranche-summary` | `01a275b3-95e8-742e-94c7-0eca872d809d` | Tranche summary — tranche-15 (retrospective, issue #1485) | [docs/output-01a275b3-95e8-742e-94c7-0eca872d809d.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-95e8-742e-94c7-0eca872d809d.html) |
| `tranche-summary` | `01a275b3-96d0-75ea-8f91-c18a9019c520` | Tranche summary — tranche-16 (retrospective, issue #1485) | [docs/output-01a275b3-96d0-75ea-8f91-c18a9019c520.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b3-96d0-75ea-8f91-c18a9019c520.html) |
| `user-stories` | `01a27589-5405-72e6-ac24-5a06b5754c33` | User stories — Programme definition (P0) | [docs/output-01a27589-5405-72e6-ac24-5a06b5754c33.html](https://conveyor.nonagentic.ai/design/docs/output-01a27589-5405-72e6-ac24-5a06b5754c33.html) |
| `vision` | `01a2757b-ea53-74ae-8b7e-855fa6a39844` | Vision and mandate | [docs/output-01a2757b-ea53-74ae-8b7e-855fa6a39844.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757b-ea53-74ae-8b7e-855fa6a39844.html) |
| `waiver` | `01a275b0-ee14-764e-be12-5ad5a9809d84` | Waiver Position — P0 | [docs/output-01a275b0-ee14-764e-be12-5ad5a9809d84.html](https://conveyor.nonagentic.ai/design/docs/output-01a275b0-ee14-764e-be12-5ad5a9809d84.html) |

**Historical counts in the published outputs (stale baseline, not current).** Several published outputs carry titles or bodies dated to earlier snapshots. They are generated artefacts and are never hand-edited; this dossier and the live snapshot are the current record, and the historical baseline counts (48 projects, 14 tranches) are labelled history only.

## 3. Tranches

All 17 tranches (0–16) from `msp.json`: state, `authorised_at`, `review_at`, the reconciliation project counts and flags, the snapshot projects assigned by `meta.tranche`, and the recorded review decision(s).

| Tranche | State | authorised_at | review_at | Projects (reconciliation) | Snapshot projects | Review decision(s) | Flags |
|---|---|---|---|---|---|---|---|
| 0 | `closed` | — | 2026-11-17T00:00:00+00:00 | closed 3, active 5, draft 0, paused 0, archived 0, total 8 | DESIGN-PUBLISH, GEMBA-WALK, P0, PLATFORM, S00, S01, SPEC-V2, T0 | continue (2026-11-18) | none |
| 1 | `closed` | 2026-11-21T01:11:46.972175+00:00 | 2026-11-21T19:51:16.779077+00:00 | closed 0, active 3, draft 0, paused 0, archived 0, total 3 | S02, T1, T11 | continue (2026-11-21) | none |
| 2 | `closed` | 2026-11-21T19:51:16.779077+00:00 | 2026-11-22T07:28:08.375579+00:00 | closed 1, active 1, draft 0, paused 0, archived 0, total 2 | S03, T2 | pause (2026-11-21); continue (2026-11-22) | none |
| 3 | `closed` | 2026-11-22T07:28:08.375579+00:00 | 2026-11-28T12:46:24.43074+00:00 | closed 0, active 3, draft 0, paused 0, archived 0, total 3 | S04, T13, T3 | continue (2026-11-28) | none |
| 4 | `closed` | 2026-11-28T12:46:24.43074+00:00 | 2026-11-28T21:46:39.416824+00:00 | closed 1, active 9, draft 0, paused 0, archived 0, total 10 | S05, S07, S09, T10, T14, T16, T18, T19, T4, T9 | continue (2026-11-28) | none |
| 5 | `closed` | 2026-11-28T21:46:39.416824+00:00 | 2026-11-29T17:29:37.771008+00:00 | closed 0, active 5, draft 0, paused 0, archived 0, total 5 | S06, S08, S17, T17, T7 | continue (2026-11-29) | none |
| 6 | `closed` | 2026-11-29T17:29:37.771008+00:00 | 2026-11-29T18:44:06.526209+00:00 | closed 1, active 3, draft 0, paused 0, archived 1, total 5 | S06a, S06b, S10, S11, T19F | continue (2026-11-29) | none |
| 7 | `closed` | 2026-11-29T18:44:06.526209+00:00 | 2026-11-29T21:15:14.909798+00:00 | closed 0, active 3, draft 0, paused 0, archived 0, total 3 | S06c, S15, S16 | continue (2026-11-29) | none |
| 8 | `closed` | 2026-11-29T21:15:14.909798+00:00 | 2026-11-30T06:12:12.932912+00:00 | closed 0, active 3, draft 0, paused 0, archived 0, total 3 | S06d, S13, S19 | continue (2026-11-30) | none |
| 9 | `closed` | 2026-11-30T06:12:12.932912+00:00 | 2026-11-30T07:09:58.513344+00:00 | closed 0, active 3, draft 0, paused 0, archived 0, total 3 | S18, S20, S21 | continue (2026-11-30) | none |
| 10 | `closed` | 2026-11-30T07:09:58.513344+00:00 | 2026-11-30T08:10:51.635984+00:00 | closed 0, active 3, draft 0, paused 0, archived 0, total 3 | S12, T20, T5 | continue (2026-11-30) | none |
| 11 | `closed` | 2026-11-30T08:10:51.635984+00:00 | 2026-11-30T12:21:03.758752+00:00 | closed 2, active 1, draft 0, paused 0, archived 0, total 3 | S14, T6, T8 | continue (2026-11-30) | none |
| 12 | `closed` | 2026-11-30T12:21:03.758752+00:00 | 2026-11-30T12:49:24.212083+00:00 | closed 0, active 1, draft 0, paused 0, archived 0, total 1 | T15 | continue (2026-11-30) | none |
| 13 | `closed` | 2026-11-30T12:49:24.212083+00:00 | 2026-12-03T12:57:25.159186+00:00 | closed 2, active 0, draft 0, paused 0, archived 0, total 2 | A1, T12 | stop (2026-12-02); close (2026-12-03) | none |
| 14 | `closed` | — | 2026-12-15T10:53:46.08644+00:00 | closed 1, active 5, draft 0, paused 1, archived 0, total 6 | CODING-DRILL, M0, M1, M2, W1, WEBSITE-PROSPECTS | continue (2026-12-15) | none |
| 15 | `authorised` | 2026-12-15T10:53:46.08644+00:00 | — | closed 0, active 14, draft 1, paused 1, archived 0, total 14 | ASSET, BLOG-PROGRAMME, C1, C2, CONTENT, M3, M4, M5A, M5B, M5C, M5T, M5V, M6, M8 | — | review_missing |
| 16 | `planned` | — | 2027-01-15T00:00:00+00:00 | closed 0, active 1, draft 1, paused 0, archived 0, total 1 | M7 | — | review_missing |

- **Tranche 0 is `closed`** (authorised_at —; decision `continue` on 2026-11-18; flags: none); snapshot assigns 8 project(s) (DESIGN-PUBLISH, GEMBA-WALK, P0, PLATFORM, S00, S01, SPEC-V2, T0).
- **Tranche 1 is `closed`** (authorised_at 2026-11-21T01:11:46.972175+00:00; decision `continue` on 2026-11-21; flags: none); snapshot assigns 3 project(s) (S02, T1, T11).
- **Tranche 2 is `closed`** (authorised_at 2026-11-21T19:51:16.779077+00:00; decision `continue` on 2026-11-22; flags: none); snapshot assigns 2 project(s) (S03, T2).
- **Tranche 3 is `closed`** (authorised_at 2026-11-22T07:28:08.375579+00:00; decision `continue` on 2026-11-28; flags: none); snapshot assigns 3 project(s) (S04, T13, T3).
- **Tranche 4 is `closed`** (authorised_at 2026-11-28T12:46:24.43074+00:00; decision `continue` on 2026-11-28; flags: none); snapshot assigns 10 project(s) (S05, S07, S09, T10, T14, T16, T18, T19, T4, T9).
- **Tranche 5 is `closed`** (authorised_at 2026-11-28T21:46:39.416824+00:00; decision `continue` on 2026-11-29; flags: none); snapshot assigns 5 project(s) (S06, S08, S17, T17, T7).
- **Tranche 6 is `closed`** (authorised_at 2026-11-29T17:29:37.771008+00:00; decision `continue` on 2026-11-29; flags: none); snapshot assigns 5 project(s) (S06a, S06b, S10, S11, T19F).
- **Tranche 7 is `closed`** (authorised_at 2026-11-29T18:44:06.526209+00:00; decision `continue` on 2026-11-29; flags: none); snapshot assigns 3 project(s) (S06c, S15, S16).
- **Tranche 8 is `closed`** (authorised_at 2026-11-29T21:15:14.909798+00:00; decision `continue` on 2026-11-30; flags: none); snapshot assigns 3 project(s) (S06d, S13, S19).
- **Tranche 9 is `closed`** (authorised_at 2026-11-30T06:12:12.932912+00:00; decision `continue` on 2026-11-30; flags: none); snapshot assigns 3 project(s) (S18, S20, S21).
- **Tranche 10 is `closed`** (authorised_at 2026-11-30T07:09:58.513344+00:00; decision `continue` on 2026-11-30; flags: none); snapshot assigns 3 project(s) (S12, T20, T5).
- **Tranche 11 is `closed`** (authorised_at 2026-11-30T08:10:51.635984+00:00; decision `continue` on 2026-11-30; flags: none); snapshot assigns 3 project(s) (S14, T6, T8).
- **Tranche 12 is `closed`** (authorised_at 2026-11-30T12:21:03.758752+00:00; decision `continue` on 2026-11-30; flags: none); snapshot assigns 1 project(s) (T15).
- **Tranche 13 is `closed`** (authorised_at 2026-11-30T12:49:24.212083+00:00; decision `close` on 2026-12-03; flags: none); snapshot assigns 2 project(s) (A1, T12).
- **Tranche 14 is `closed`** (authorised_at —; decision `continue` on 2026-12-15; flags: none); snapshot assigns 6 project(s) (CODING-DRILL, M0, M1, M2, W1, WEBSITE-PROSPECTS).
- **Tranche 15 is `authorised`** (authorised_at 2026-12-15T10:53:46.08644+00:00; no review recorded; flags: review_missing); snapshot assigns 14 project(s) (ASSET, BLOG-PROGRAMME, C1, C2, CONTENT, M3, M4, M5A, M5B, M5C, M5T, M5V, M6, M8).
- **Tranche 16 is `planned`** (authorised_at —; no review recorded; flags: review_missing); snapshot assigns 1 project(s) (M7).
- The 17 `tranche_reviews` rows carry 1 `close`, 14 `continue`, 1 `pause`, 1 `stop`.
- Reconciliation notes (reported verbatim): tranche 14 reconciliation status counts sum to 7 but its total is 6; tranche 15 reconciliation status counts sum to 16 but its total is 14; tranche 16 reconciliation status counts sum to 2 but its total is 1.

## 4. Projects

All **76 live snapshot projects** from `programme.json`, with status, phase/tranche, published output count (`outputs.js`), dependency degree (out / in, from `msp.dependencies.edges`) and project-brief presence (a published `project-brief` output on the project).

| Key | Name | Status | Tranche | Stage | Phase | Docs | Deps (out / in) | Brief |
|---|---|---|---|---|---|---|---|---|
| `A1` | Agent layer capability record | `closed` | 13 | capability | G | 0 | 1 / 0 | **missing** |
| `ASSET` | Asset-authoring register | `active` | 15 | delivery | G | 0 | 1 / 0 | **missing** |
| `BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING` | Blog article — visual-management-visible-without-asking | `active` | — | — | — | 0 | 0 / 0 | **missing** |
| `BLOG-PROGRAMME` | Blog programme | `draft` | 15 | delivery | — | 53 | 0 / 0 | yes |
| `C1` | Measurement and improvement (the CMMI-5 loop) | `active` | 15 | capability | G | 0 | 1 / 0 | **missing** |
| `C2` | Data governance and management (the data maturity roadmap) | `active` | 15 | capability | G | 0 | 2 / 0 | **missing** |
| `CODING-DRILL` | coding-drill — the live ladder proof | `active` | 14 | delivery | — | 1 | 0 / 0 | **missing** |
| `CONTENT` | Content production | `active` | 15 | delivery | A | 0 | 0 / 0 | **missing** |
| `DESIGN-PUBLISH` | Publish the SPEC_V2 studio design pack, live | `active` | 0 | definition | Preliminary | 49 | 0 / 0 | yes |
| `GEMBA-WALK` | The Gemba Walk — a separate game-style client | `closed` | 0 | definition | Preliminary | 38 | 0 / 0 | yes |
| `M0` | Programme registration — merqi consolidation increment | `active` | 14 | definition | Preliminary | 16 | 0 / 4 | yes |
| `M1` | As-is audit of the merqi applications | `closed` | 14 | definition | A | 0 | 1 / 3 | **missing** |
| `M2` | Full capability design — content workspace and fabric orchestration | `paused` | 14 | definition | A | 19 | 1 / 7 | yes |
| `M3` | Sales capability | `active` | 15 | delivery | A | 0 | 1 / 2 | **missing** |
| `M4` | Marketing capability | `active` | 15 | delivery | A | 1 | 1 / 3 | **missing** |
| `M5A` | Content creation | `active` | 15 | delivery | A | 0 | 2 / 1 | **missing** |
| `M5B` | Content analysis | `active` | 15 | delivery | A | 0 | 2 / 1 | **missing** |
| `M5C` | Website review and redesign | `active` | 15 | delivery | A | 0 | 2 / 1 | **missing** |
| `M5T` | Content tool estate — content analysis and creation | `active` | 15 | delivery | G | 0 | 1 / 0 | **missing** |
| `M5V` | Video editing studio — the multi-track NLE | `active` | 15 | delivery | G | 0 | 1 / 0 | **missing** |
| `M6` | Growth and Twenty | `paused` | 15 | delivery | A | 0 | 2 / 0 | **missing** |
| `M7` | w2v cutover and decommission | `draft` | 16 | delivery | G | 0 | 5 / 0 | **missing** |
| `M8` | Strategy capability — the strategy and brand set | `active` | 15 | delivery | A | 0 | 2 / 0 | **missing** |
| `P0` | Programme definition — vision, blueprint, plan and project briefs | `active` | 0 | definition | Preliminary | 203 | 0 / 21 | yes |
| `PLATFORM` | CI, runners and platform | `active` | 0 | definition | Preliminary | 68 | 0 / 0 | yes |
| `S00` | Usage inventory → parity/parity.yaml | `closed` | 0 | delivery | G | 38 | 0 / 2 | yes |
| `S01` | UI spike — Leptos CSR vs Leptos SSR | `closed` | 0 | delivery | G | 34 | 0 / 1 | yes |
| `S02` | Skeleton — workspace, tenancy, auth, jobs, SSE | `active` | 1 | delivery | G | 35 | 1 / 8 | yes |
| `S03` | Domain and schema — aggregates, state machines, baseline domain migration | `active` | 2 | delivery | G | 33 | 1 / 13 | yes |
| `S04` | Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest | `active` | 3 | delivery | G | 41 | 2 / 17 | yes |
| `S05` | Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE | `active` | 4 | delivery | G | 35 | 2 / 6 | yes |
| `S06` | Control plane — claims, runs, approvals, andon, comms and notifications | `active` | 5 | delivery | G | 35 | 3 / 9 | yes |
| `S06a` | mcp_server signed channel — both directions | `archived` | 6 | delivery | G | 4 | 3 / 0 | yes |
| `S06b` | Agent direct interface — the conveyor's own MCP surface | `active` | 6 | delivery | G | 35 | 3 / 3 | yes |
| `S06c` | MCP tasks — a long-running project asks for input | `active` | 7 | delivery | G | 35 | 4 / 1 | yes |
| `S06d` | Interaction connector standard — web, Telegram, MCP first | `active` | 8 | delivery | G | 35 | 6 / 0 | yes |
| `S07` | Requirements, catalogues, revisions, quality scoring, search | `active` | 4 | delivery | G | 35 | 2 / 3 | yes |
| `S08` | Governance, modelling, render and export | `active` | 5 | delivery | G | 35 | 3 / 1 | yes |
| `S09` | Documents, repositories, secrets, workers UI, reports/metrics, billing display | `active` | 4 | delivery | G | 35 | 2 / 4 | yes |
| `S10` | Copilot / AG-UI — one action surface, proposals, conversations | `active` | 6 | delivery | G | 35 | 4 / 3 | yes |
| `S11` | Processes, steps and SOPs — executable documentation | `active` | 6 | delivery | G | 35 | 4 / 6 | yes |
| `S12` | UI build-out | `active` | 10 | delivery | G | 33 | 12 / 1 | yes |
| `S13` | Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored | `active` | 8 | delivery | G | 36 | 4 / 3 | yes |
| `S14` | Cutover — deploy, seed, rehearse, decommission fr / RM / Planka | `active` | 11 | delivery | G | 35 | 4 / 0 | yes |
| `S15` | Capability, knowledge and memory | `active` | 7 | delivery | G | 35 | 4 / 3 | yes |
| `S16` | Inference ledger and prompt audit | `active` | 7 | delivery | G | 35 | 5 / 3 | yes |
| `S17` | Native benchmark harness | `active` | 5 | delivery | G | 35 | 4 / 3 | yes |
| `S18` | Kata continuous improvement | `active` | 9 | delivery | G | 33 | 3 / 2 | yes |
| `S19` | Eval builder | `active` | 8 | delivery | G | 36 | 8 / 2 | yes |
| `S20` | Eval hillclimb | `active` | 9 | delivery | G | 34 | 1 / 1 | yes |
| `S21` | Message construction (the compiled prompt) | `active` | 9 | delivery | G | 33 | 7 / 0 | yes |
| `SPEC-V2` | SPEC V2 — the organisational operating model | `active` | 0 | definition | Preliminary | 58 | 0 / 0 | yes |
| `T0` | Model and contracts | `active` | 0 | capability | G | 36 | 0 / 4 | yes |
| `T1` | Plan spine | `active` | 1 | capability | G | 35 | 2 / 7 | yes |
| `T10` | SAFe cadence and MSP tranches | `active` | 4 | capability | G | 44 | 3 / 3 | yes |
| `T11` | Metrics, metering and maturity | `active` | 1 | capability | G | 35 | 1 / 3 | yes |
| `T12` | One organisation loop | `closed` | 13 | capability | G | 34 | 18 / 0 | yes |
| `T13` | Tool platform | `active` | 3 | capability | G | 43 | 2 / 8 | yes |
| `T14` | Estate toolkits | `active` | 4 | capability | G | 37 | 2 / 1 | yes |
| `T15` | Tool authoring and BYO | `active` | 12 | capability | G | 36 | 3 / 1 | yes |
| `T16` | SOP, RDF/OWL and process-document ingestion | `active` | 4 | capability | G | 42 | 3 / 2 | yes |
| `T17` | Tenant asset authoring | `active` | 5 | capability | G | 36 | 3 / 4 | yes |
| `T18` | The real V2 UI | `active` | 4 | capability | G | 35 | 5 / 0 | yes |
| `T19` | Decision forums (meetings) | `active` | 4 | capability | G | 37 | 4 / 2 | yes |
| `T19F` | Decision-forum governance (follow-on) | `closed` | 6 | capability | G | 36 | 5 / 0 | yes |
| `T2` | Decision ladder | `closed` | 2 | capability | G | 34 | 2 / 10 | yes |
| `T20` | Org charts, the chain of command and RACI | `active` | 10 | capability | G | 20 | 7 / 0 | yes |
| `T3` | PM job | `active` | 3 | capability | G | 42 | 2 / 7 | yes |
| `T4` | Kanban coach | `closed` | 4 | capability | G | 36 | 2 / 2 | yes |
| `T5` | Kata | `active` | 10 | capability | G | 36 | 7 / 3 | yes |
| `T6` | Development project | `closed` | 11 | capability | G | 36 | 3 / 2 | yes |
| `T7` | Operations | `active` | 5 | capability | G | 38 | 4 / 1 | yes |
| `T8` | Organisational memory | `closed` | 11 | capability | G | 35 | 2 / 1 | yes |
| `T9` | TOGAF ADM capability | `active` | 4 | capability | G | 48 | 3 / 4 | yes |
| `W1` | Web presence | `active` | 14 | delivery | A | 0 | 2 / 0 | **missing** |
| `WEBSITE-PROSPECTS` | Website prospects | `active` | 14 | delivery | — | 1 | 0 / 0 | **missing** |

**Briefs:** 56 of 76 live projects carry a published `project-brief` output; the exceptions are 20 rows (A1, ASSET, BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, C1, C2, CODING-DRILL, CONTENT, M1, M3, M4, M5A, M5B, M5C, M5T, M5V, M6, M7, M8, W1, WEBSITE-PROSPECTS).

**Seed membership.** The 76-project snapshot is the 75 `seed/programme.json` rows plus 1 snapshot-only key(s) (BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING); no seed/coverage-only key remains.

## 5. Benefits

**Registered benefit profiles: 13 — B1–B12 and B-LOOP** — 4 `active`, 6 `draft`, 3 `realized` — with 31 measurements (19 baseline, 3 interim, 9 post), 13 transitions and 13 realisation rows: 5 `baselined`, 4 `realised`, 4 `transitioned`.

| Ref | Live profile | Status | Realisation | Latest post & delta | Published profile output / doc |
|---|---|---|---|---|---|
| `B-LOOP` | The loop's operational improvement: from a failed deploy to a resolved incident with a promoted lesson (`01a24254-95b3-7965-a84b-7db46e35d455`, status `draft`) | `draft` | `realised` | 34.51 (delta +24.51) | live profile only (no standalone published benefit-profile output) |
| `B1` | Auditable decisions (`01a1e9de-4e4f-757e-a8c8-bf3522e5adcf`, status `realized`) | `realized` | `transitioned` | — | [docs/output-01a2757c-c301-7265-baa0-9107c0f70fc9.html](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-c301-7265-baa0-9107c0f70fc9.html) |
| `B10` | Content production (text, stills, audio) usable in campaigns (`01a27f47-4899-7328-aeee-80f416ff1699`, status `draft`) | `draft` | `baselined` | — | live profile only (no standalone published benefit-profile output) |
| `B11` | Configuration improvement measured before adoption (`01a27f47-48cc-7737-a4fd-3c90e580de5d`, status `draft`) | `draft` | `baselined` | — | live profile only (no standalone published benefit-profile output) |
| `B12` | One governed integration boundary for the agent platform and its product application (`01a27f47-48ff-7731-8531-75c4fb1eac5c`, status `draft`) | `draft` | `baselined` | — | live profile only (no standalone published benefit-profile output) |
| `B2` | Less bespoke tooling (`01a1e9df-0308-7fdc-8492-32db1e582a2d`, status `active`) | `active` | `transitioned` | — | [docs/output-01a275a9-ae40-759c-8c40-f2f6e692eacf.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ae40-759c-8c40-f2f6e692eacf.html) |
| `B3` | Self-development (`01a1e9df-0c4b-7807-b35c-5810ec418d45`, status `draft`) | `draft` | `realised` | 1 (delta +1) | [docs/output-01a275a9-ad9a-7434-9097-e645fd71cc0e.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ad9a-7434-9097-e645fd71cc0e.html) |
| `B4` | Public collaboration (`01a1e9df-1592-79a5-839e-037d8fe4251b`, status `active`) | `active` | `baselined` | — | [docs/output-01a275a9-afb1-77b9-861a-7980d5b0e25d.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-afb1-77b9-861a-7980d5b0e25d.html) |
| `B5` | One model (`01a1e9df-1e42-7199-87e1-23c577c62f8e`, status `realized`) | `realized` | `transitioned` | — | [docs/output-01a275a9-ae40-76a4-9ae9-1e69c94838bd.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ae40-76a4-9ae9-1e69c94838bd.html) |
| `B6` | Predictable delivery (`01a1e9df-27b8-7827-ae4e-6d48ca5904e8`, status `active`) | `active` | `transitioned` | — | [docs/output-01a275a9-ae9b-773c-b475-3c1dbac4e5a2.html](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ae9b-773c-b475-3c1dbac4e5a2.html) |
| `B7` | Deliberated cross-department decisions (`01a20c80-c0c3-7788-9cc2-bb18a102a2f7`, status `active`) | `active` | `realised` | 1 (delta +1) | live profile only (no standalone published benefit-profile output) |
| `B8` | Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. (`01a21af9-cfcd-73ab-8eff-39cab33f7525`, status `realized`) | `realized` | `realised` | 59 (delta +59) | live profile only (no standalone published benefit-profile output) |
| `B9` | Website content authored and published through one governed path (`01a27f47-4863-7268-b892-d3468bebd96b`, status `draft`) | `draft` | `baselined` | — | live profile only (no standalone published benefit-profile output) |

**Mapping (18 benefit links in `msp.json`):** B1 ← T2 decision ladder; B1 ← T18 real V2 UI; B2 ← T13 tool platform; B3 ← T6 development project; B4 ← DESIGN-PUBLISH public site; B5 ← T0 model and contracts; B6 ← P0 + T1 plan spine; B7 ← T19 decision forums; B7 ← T19F forum governance; B7 ← 01a20277-8d10-702f-a975-4dd6469e7b1d; B8 ← 01a21bf7-39d4-7ba7-b937-a160b74c1308; B8 ← M3 sales capability; B8 ← M4 marketing capability; B-LOOP ← 01a22d2b-11b6-70d3-81ed-0582ec03a182; B9 ← W1 web presence; B10 ← M5A content creation; B11 ← C1 measurement and improvement; B12 ← A1 agent layer capability record. `benefit_dependencies` holds 4 edge(s): B-LOOP → B3; B6 → B4; B7 → B1; B8 → B2.

**The B8 collision and the gaps.** The seed definition and `docs/plans/benefits/B8.md` describe B8 as the M3/M4 marketing and sales benefit (strategic), while the live registered B8 profile is the enabling Gemba Walk profile; the collision is documented in [`benefits/README.md`](benefits/README.md) and [`benefits/B8.md`](benefits/B8.md). Draft profiles are registered live profiles with baselined measurements; the published benefit-profile outputs and realisation rows above state the current record.

## 6. Standards and architecture

**Standards artefacts: 2,694 — 2,234 evidenced, 224 partial, 236 absent** (standard version 7; 65 findings; mandatory 2,365; due 2,043 of which 1,927 evidenced, 109 partial, 7 due-absent; 651 scheduled).

| Body | Artefacts | Evidenced | Partial | Absent |
|---|---|---|---|---|
| Delivery | 404 | 274 | 130 | 0 |
| MSP | 78 | 63 | 9 | 6 |
| PMP | 500 | 372 | 7 | 121 |
| SAFe | 67 | 42 | 2 | 23 |
| SPEC | 339 | 339 | 0 | 0 |
| TOGAF | 1,306 | 1,144 | 76 | 86 |
| **Total** | **2,694** | **2,234** | **224** | **236** |

**Partial classes (224):** Delivery `acceptance-criteria` 71; TOGAF `compliance-review` 51; Delivery `definition-of-done` 17; Delivery `definition-of-ready` 17; Delivery `user-stories` 17; TOGAF `architecture-artifact` 17; Delivery `work-package-spec` 8; PMP `project-registers` 7; TOGAF `phase-g` 7; MSP `benefit-evaluation` 6; MSP `blueprint` 1; MSP `business-case` 1; MSP `programme-brief` 1; SAFe `pi-objectives` 1; SAFe `safe-portfolio` 1; TOGAF `architecture-governance-log` 1.

**Absent classes (236):** SAFe `epic` 23; PMP `closure-review` 21; PMP `change-control` 20; PMP `project-baseline` 20; PMP `project-registers` 20; TOGAF `compliance-review` 20; TOGAF `delivery-contract` 18; PMP `inception-analysis` 17; PMP `project-brief` 17; TOGAF `architecture-analysis` 17; TOGAF `architecture-design` 17; TOGAF `statement-of-intent` 12; MSP `benefit-profile` 6; PMP `project-wbs` 6; TOGAF `waiver` 2.

**ADR register: 118 governed-asset rows of kind `adr`** in `docs/design/data/artefacts.json`; statuses: 106 approved, 7 archived, 4 draft, 1 superseded.

**Architecture record (`docs/design/data/architecture.json`).** 935 artefacts (430 catalog, 380 diagram, 118 matrix, 7 principles_catalog); 766 links (416 derivation, 170 realization, 150 dependency, 30 reuse); 319 contracts (168 delivery_contract, 105 statement_of_architecture_work, 41 statement_of_intent, 5 request_for_architecture); 173 compliance reviews; 72 phase-progress rows; 18 maturity rows; 42 skills rows; 38 standard rows; 2 board entries; 1 profile(s). The action census (`docs/design/data/actions.json`) holds **1182 actions across 204 families**; the largest families are architecture 44, blog 38, github 37, compliance 29, media 28, projects 24, storyboards 24, studio 24, benefits 22, produce 22, book 21, ops 21.

Architecture and plateau documents: [`current-state.md`](architecture/current-state.md) (as-is), [`future-state.md`](architecture/future-state.md) (target and gap closure), [`capability-model.md`](architecture/capability-model.md), [`plateau-plan.md`](architecture/plateau-plan.md), [`service-catalogue.md`](architecture/service-catalogue.md), [`resource-gap-analysis.md`](architecture/resource-gap-analysis.md), [`programme-architecture.md`](architecture/programme-architecture.md) and [`state-by-tranche.md`](architecture/state-by-tranche.md).

## 7. Evidence, claims and provenance

**Claims verdict table (`docs/evidence/claims.json`, 3,565 rows).**

| Verdict | Rows | Share |
|---|---|---|
| PROVEN | 3,120 | 87.52% |
| UNPROVEN | 427 | 11.98% |
| HONEST-EMPTY | 17 | 0.48% |
| MISSING | 1 | 0.03% |
| FALSE | 0 | 0.00% |
| **Total** | **3,565** | 100.00% |

| Kind | Rows | PROVEN | UNPROVEN | HONEST-EMPTY | MISSING | FALSE |
|---|---|---|---|---|---|---|
| action | 1,178 | 794 | 381 | 2 | 1 | 0 |
| instrument | 3 | 3 | 0 | 0 | 0 | 0 |
| output | 2,203 | 2,164 | 39 | 0 | 0 | 0 |
| output-category | 72 | 71 | 1 | 0 | 0 | 0 |
| project | 75 | 54 | 6 | 15 | 0 | 0 |
| screen | 34 | 34 | 0 | 0 | 0 | 0 |

**Closure debt.** `docs/evidence/closure-open-items.json` (generated from the published closure-review outputs, 2026-12-18) carries **133 closure reviews and 155 open items**: 149 carried by a GitHub issue, 6 marked historical and 0 by decision. 79 reviews record no open item (explicit None./no-open-items sections are kept with an empty item list).

**Provenance.** 2,203 of 2,203 outputs carry `provenance.commit` in `outputs.js`; the snapshot's `programme_health.provenance` reads documents 2,203, unrecorded 2,203, with_source_commit 0.

The snapshot also carries 38 proof certificates, 6 operations incidents, 1 delivery units and 3 feedback issues.

## 8. Documentation map

How the studio destinations map to their sources, and where the programme documentation renders:

| Studio destination | Source(s) | Rendered documentation |
|---|---|---|
| `#programme` — Definition, Dossier, Benefits map & profiles, Tranches & reviews, Benefits realization, Stakeholders, and the #2841 Progress tab | `docs/design/data/programme.json`, `msp.json`, `snapshot.js` (`programme`, `msp`, `programme_health`); signed-in `documents.list`; `docs/design/docs/outputs.js` for the P0 definition outputs | `plans/PROGRAMME-PROGRESS.html` (this dossier), `plans/P0-programme-definition.html`, `plans/CAPABILITY-PROGRAMME-DOSSIER.html`, `design/Program_Architecture_and_Benefits_Realization.html` |
| `#projects` / `#projects/<projectId>` | `programme.projects` (76 rows), `outputs.js` project outputs, `register.json` coverage rows | `plans/merqi/00-INDEX.html`, `plans/merqi/M0/projects-dossier.html`, `plans/CAPABILITY-PROGRAMME-DOSSIER.html` |
| `#portfolio` / `#delivery` | `programme.projects`, `msp.dependencies` (175 typed edges, 28 untyped edges), `msp.project_dependencies` (203 rows), `work.progress` | `plans/00-INDEX.html`, `plans/architecture/programme-architecture.html` |
| `#documents` | `docs/design/docs/documents.js` + `documents.json`, built by `docs/design/scripts/build-docs.py` from every tracked `docs/**/*.md` and `README.md` | every plan, evidence and decision page, including `plans/PROGRAMME-PROGRESS.html` |
| `#standards` / `#validation` | `docs/design/data/standards.json` (from `scripts/generate-standards.py`), `register.json`, `seed/output-standard.json`, `coverage.json` (from `scripts/build-coverage.py`), `docs/evidence/claims.json` | `docs/standards/index.html` and one page per artefact |
| `#architecture` / `#adm` / `#plan` | `architecture.json` (935 artefacts, 766 links, 319 contracts, 173 compliance reviews), `programme.json`, `msp.json` | `plans/architecture/*.html` |
| `#outputs` / `#contribute` | `docs/design/docs/outputs.js` (2,203 outputs) and `docs/output-<id>.html` pages | each published output page |
| `#organisation`, `#jobs`, `#procedures`, `#meetings`, `#operations`, `#toolkits`, `#metering`, `#authoring`, `#improve`, `#scope`, `#control` | `organisation.json`, `config.json`, `work.json`, `ops.json`, `measure.json`, `register.json`, `proofs.json`, `delivery.json`, `actions.json`, `seed/*.json` | the matching `plans/*` and `docs/decisions/*` pages |

**Programme definition and architecture pages.**

- [`P0-programme-definition.md`](P0-programme-definition.md) — [`P0-programme-definition.html`](P0-programme-definition.md) (rendered `plans/P0-programme-definition.html`): the 36-category definition set, including the dated "Progress and the live record" pointer and the published-output staleness note.
- [`CAPABILITY-PROGRAMME-DOSSIER.md`](CAPABILITY-PROGRAMME-DOSSIER.md) — [`CAPABILITY-PROGRAMME-DOSSIER.html`](CAPABILITY-PROGRAMME-DOSSIER.md): the capability envelope and its realization model.
- [`benefits/README.md`](benefits/README.md), [`benefits/BENEFITS-STRATEGY.md`](benefits/BENEFITS-STRATEGY.md) and [`benefits/REALIZATION-PLAN.md`](benefits/REALIZATION-PLAN.md): the benefits index, strategy and realization plan.
- [`architecture/current-state.md`](architecture/current-state.md), [`architecture/future-state.md`](architecture/future-state.md), [`architecture/capability-model.md`](architecture/capability-model.md), [`architecture/plateau-plan.md`](architecture/plateau-plan.md), [`architecture/service-catalogue.md`](architecture/service-catalogue.md), [`architecture/resource-gap-analysis.md`](architecture/resource-gap-analysis.md), [`architecture/programme-architecture.md`](architecture/programme-architecture.md) and [`architecture/state-by-tranche.md`](architecture/state-by-tranche.md).
- [`00-INDEX.md`](00-INDEX.md) (plan inventory and statuses), [`03-DELIVERY.md`](03-DELIVERY.md) (the delivery contract), [`merqi/00-INDEX.md`](merqi/00-INDEX.md) and [`merqi/M0/projects-dossier.md`](merqi/M0/projects-dossier.md).
