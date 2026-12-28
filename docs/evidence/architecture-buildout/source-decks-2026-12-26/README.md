# Source decks and article gap check — 2026-12-26

Owner-supplied authoritative sources re-checked on 2026-12-26 against the architecture
capability built in conveyor:

- `TOGAF ADM - Non-Agentic - English - Reviewed.pptx`
  (59 slides; sha256 `36da8e54fe89bb035bfa5c8b1307800fa0bf7f03ddd6fd871493d1e41c5ec5ac`) —
  byte-identical to the committed copy
  `docs/conveyor-strategy-architecture-2026-12-19/04-originals/TOGAF-ADM-Non-Agentic-English-Reviewed.pptx`.
- `ADM Applied on Architecture Capability.pptx`
  (59 slides; sha256 `814ad16437b23e22ba0cbce168f56b42a951869857eb87eff5cc73e146547d6e`) —
  byte-identical to the committed copy
  `docs/conveyor-strategy-architecture-2026-12-19/04-originals/ADM-Applied-on-Architecture-Capability.pptx`.
- Nine BizzDesign/ArchiMate URLs from the session brief (eight unique; the
  relating-capabilities URL was listed twice). Seven were readable by WebFetch; the
  Bizzdesign Horizzon "ArchiMate strategy elements" page was an unreadable JavaScript shell,
  so no content from it is claimed — matching
  `docs/conveyor-strategy-architecture-2026-12-19/03-sources/03-articles-digest.md`.

This pack records the re-check; it does not copy long copyrighted source text. The committed
faithful transcripts (`docs/conveyor-strategy-architecture-2026-12-19/03-sources/01-deck-togaf-adm-non-agentic.md`,
`02-deck-adm-applied-architecture-capability.md`) and article digest remain the repository
source record, and the owner dispositions remain
`docs/conveyor-strategy-architecture-2026-12-19/03-sources/06-framework-application.md`.

## Files

| File | Content |
|---|---|
| `source-manifest.json` | Deck hashes, committed original/transcript paths, slide counts, eight article URL records and their raw fetch sha256s |
| `slide-index.json` | Sanitized 59-slide title index for each deck keyed by the deck sha256 |
| `gap-register.json` | Measured gap register: 12 themes, 10 absent-buildable items (A1–A10), live-pending items |

## Outcome

- **Existing coverage:** all deck and article themes had an owner disposition in
  `06-framework-application.md`; the implementation states are recorded theme-by-theme in
  `gap-register.json` with file evidence.
- **Reused, not re-authored:** preliminary foundations, ADM phase content, Board/compliance/
  contract chain/governance, SoAW/vision/capability project plan, roles/RCDA, business
  architecture, KPI/heat-map, strategy artefacts, taxonomy/metadata, plateau/roadmapping and the
  ArchiMate 3.2 profile were present and verified against the named files.
- **Authored this pass (A1–A10):** the grounded, explicitly drafted practice artefact
  `docs/plans/architecture/preliminary/architecture-capability-practice.md`:
  A1 practice operating model/ways of working; A2 maturity-stage development plan and
  scope-by-stage; A3 stakeholder power/interest grid; A4 skills radar and assessment pack;
  A5 communication plan; A6 seven architecture areas target+roadmap register; A7 business/IT
  domains map; A8 enterprise constraints register; A9 templates by maturity stage; A10 reuse
  policy and three-level repository map. Status is **draft for Board review**; no adoption,
  approval or live row is claimed.
- **GAPs kept explicit:** owner-supplied interview notes, enterprise-constraint values
  EC-1…EC-5, dated maturity targets, cost/importance weights and blank strategy cells are not
  invented. Design Board (`ADM-H-GAP-02`), typed plateau rows (`ADM-F-GAP-03`), live
  waiver/SoI proof and G-07 coverage remain live-pending owner/Board acts.

Checker: `bash scripts/ci/tests/architecture_capability_practice.sh ARCHPRAC.1|ARCHPRAC.2|ARCHPRAC.3`
(static, offline; wired into `scripts/ci/design-pack.sh` DATA).
