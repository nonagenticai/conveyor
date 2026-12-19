# Change log — enhancement pass, 2026-12-19

Baseline: branch `issue/3100-archimate-architecture-docs` at `1dac035a6e` (package commit).
Evidence re-checked against `origin/main` `719bff5352`. **Decision substance is unchanged; owner sign-off
remains pending.** Every new recommendation is labelled `PROPOSED` or `GAP`; nothing here signs a decision.

## Added

| File | What it adds |
|---|---|
| `ARCHITECTURE-VISION.md` | TOGAF Phase-A-style vision: scope, stakeholders, baseline → target, principles, capabilities, data architecture, ADM coverage and gaps, roadmap, benefits, risks, adoption path (13 sections, 4 diagrams). |
| `DECISION-REGISTER.md` | The 17 canonical owner decisions (`R-01…R-17`, all sign-off pending) with recommendations, blocked units, legacy `O-*`/`D-*` crosswalk, blank sign-off record. |
| `UNITS.md` | The 14 canonical delivery units with aliases, dependencies, waves, migrations, source sections, contract-gap codes; explicit C-U8/C-U9 acceptance sources. |
| `TRACEABILITY.md` | Derived matrices AP↔C, C→domain/VS/GO/OUT/AP/consumer, VS→ST→OUT, COA, element↔row bindings, decision→unit; explicit GAP rows for disconnected families. |
| `GLOSSARY.md` | Canonical ID formats, term definitions, do-not-confuse pairs, undefined-in-package flags. |
| `05-model/` | Draft profile-legal target Motivation/Strategy model (`conveyor-target.archimate.json`: 143 elements, 141 relationships, 4 views), `VIEWPOINTS.md` (6 diagrams), `README.md`, `check_model.py`. Input to C-U9, not published. |
| `03-sources/06-framework-application.md` | Sources → architecture: concepts already applied, 10 highest-value gaps as `PROPOSED` follow-ups, considered-not-adopted list. |
| `build_package.py`, `check_package.py`, `MANIFEST.sha256` | Reproducible generation of `ALL-DOCUMENTS.md`, `INDEX.md` manifest, `FILEPATHS.md`; deterministic checks (hashes, links, anchors, Mermaid fences, ID bounds, self-containment). |

## Corrected (factual, against `origin/main` `719bff5352`; full detail in `00-decisions/04` §10)

- **Line references drifted since `d1e3b86951`:** SPEC §8.1 `:1273`→`:1519`; §8.2 `:1360`/`:1380`/`:1387–1389`→`:1606`/`:1626`/`:1633–1636`; D79 `:2455`→`:2718`; SPEC body P# line list and decisions §15 range; P0 model `p1…p10` `:37-94`, relationships `:147-266`; `claims.json` `:1576`→`:1580`; T9 pointer `:47-50`; glossary terms `1466`→`1471`; P0 models list includes `b_hld` (B/HLD).
- **Readiness record `06`:** reconciled to 14 units (C-U9 added per MF-4), gap counts 149/138, dependencies and waves aligned; migrations corrected to `0226`=C-U4, `0227`=C-U1, `0228`=DU4; decks present in `04-originals/`; 16 source files; `togaf_architecture_phases` test exists (`crates/api/tests/togaf_architecture_phases.rs`); stale line refs removed.
- **Data doc `03`:** corrected the false "0223–0225 renumbered from 0217–0219" sentence; §7 notes which DU entries are merged into canonical units.
- **Capability doc `02`:** corrected the `CU#` legend to an explicit prior→canonical crosswalk; wrong script path in `01` fixed.
- **Headers:** all owner-local Downloads input references in `00-decisions/`, `01-prior/`, `02-inputs/` replaced by package-relative paths.
- **Decks:** 15 divider-slide headings fixed in the first transcript; untranscribed image content summarised for the affected slides (compliance categories, ADM steps, RCDA cycle, architecture levels, artifact chart, radar values); coverage claims corrected.
- **Prior/input docs:** PRIOR INPUT banners; illegal/reversed diagram edges fixed (`serves`→`serving`; outcome→goal; capability→COA); old-ID ambiguity documented, not silently renamed.
- **Review records `04`/`05`/`06`:** REVIEW RECORD banners disposing of historical verdicts; `04 §10` is the change log for the decided docs.
- **Markdown:** bare `|` inside inline code spans on table rows escaped so tables render with the intended columns.

## Open (recorded, not decided)

`OUT-xx` catalogue not enumerated; `OUT-04 → GO-01` vs `GO-04` unresolved; disconnected families
(stakeholders, resources, constraints, several goals/COAs/drivers/assessments/RQs, principles in the new
namespace); no Business-layer elements; C-11 deferred; C-U8 has no story in `02 §6`; RCDA, maturity model,
Skills Framework, compliance categories/waiver cycle, contract chain and Board charter remain
`PROPOSED` follow-ups in `03-sources/06-framework-application.md`; owner sign-off on the 17 decisions.

## Checks

`python3 check_package.py` · `python3 05-model/check_model.py` · corpus scripts re-run after every
content change; results are in the issue #3100 comment for this commit.
