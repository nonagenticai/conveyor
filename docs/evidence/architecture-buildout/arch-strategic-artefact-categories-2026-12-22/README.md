# Strategic-architecture artefact categories — seed output-standard (2026-12-22)

Status: **templates only — prepared, no live rows, no approvals.** Owner decision 2026-12-22 closes
the LMA-AS-1 recorded gap (#3116 Table C): the seven strategic-architecture artefact categories are
now seeded in `seed/output-standard.json` with grounded templates. No document is published, no
`architecture_artifact` row, approval, waiver or database row is written, and no migration or
Artifact standard (`artifact_type`) row is added.

## 1. Categories added

| Category key | Grounded in | Required headings |
|---|---|---|
| `business-model-canvas` | `05-model/STRATEGY-ARTEFACTS.md` §1 (slides 54–55; articles §3–§4); `BUSINESS-ARCHITECTURE.md` §2 | Planning horizons; Key partners; Key activities; Value propositions; Customer relationships; Customer segments; Key resources; Channels; Cost structure; Revenue streams |
| `target-operating-model` | `BUSINESS-ARCHITECTURE.md` §2; `STRATEGY-ARTEFACTS.md` §3 (Workshop 2, slide 53) | Operating model statement; Operating structure; Outcome chain; Consumers, products and channels; External boundaries; Commercial model |
| `go-to-market` | `BUSINESS-ARCHITECTURE.md` §2; `SPEC_V2.md` §0.3 | Consumers and segments; Value proposition; Channels and surfaces; Commercial model; Go-to-market motion |
| `three-horizon-planning` | `STRATEGY-ARTEFACTS.md` §2.1 (deck slide 54) | Horizon 1 — Improvements to the current situation; Horizon 2 — Renewal and new business; Horizon 3 — Innovation and future developments; Sequencing boundary |
| `enterprise-continuum` | `STRATEGY-ARTEFACTS.md` §4 (articles §7, §5) | Architecture Building Block (ABB); Solution Building Block (SBB); Deployed solutions; ArchiMate approaches; Plateaus are a separate abstraction; Industry capability templates |
| `swot-balanced-scorecard` | `STRATEGY-ARTEFACTS.md` §2.2–§2.3 (articles §3) | Strengths; Weaknesses; Opportunities; Threats; Financial; Customer; Internal business processes; Learning and growth |
| `strategic-workshop-sequence` | `STRATEGY-ARTEFACTS.md` §3 (deck slides 52–56) | Inputs; Workshop 1; Workshop 2; Workshop 3; Cross-workshop rule; Workshop notes |

Each template carries `standard: TOGAF`, `level: programme`, `subject_kind: programme`,
`spec: §8.1`, `document_category`, `document_authored: true`, a `sources` entry for every required
heading (the artefact's own published document, the same self-document pattern as `vision`),
`verifier: generate-standards.py --check-category <category>`, and a `meta` provenance block
(`grounded_in`, `authored: 2026-12-22`, this evidence note).

`mandatory: true` with `due: false` records the templates as standard-mandated but not yet due: no
instance row is generated, no finding or coverage zero is raised, and a live record must declare
the category due before it is instanced. No class, alias, `on_demand` list or standard concept was
changed; `governance/standards-coverage.json` gained the seven matching category entries the WP11
coverage self-test requires for every template.

## 2. What is GAP (templates never invent content)

Every unanswered cell stays an explicit `GAP` in the template skeleton:

- **TC-GAP-01** — horizon canvas cells and shared/department strategy cells (blank in deck slide
  54; no source maps a tranche or wave to H1/H2/H3).
- **TC-GAP-02** — Canvas-block → ArchiMate element mapping for 8 of 9 blocks; only
  `key_activities` → `capability` is stated (articles §4).
- **TC-GAP-03** — SWOT content and detailed structure; scenario-analysis content.
- **TC-GAP-04** — Balanced Scorecard perspectives, measures and targets (the KPI/measure set is the
  separate `P-BA-05` follow-up, #3121).
- **TC-GAP-05** — workshop duration, facilitator, attendees, entry/exit criteria and outputs
  (slide 56 "Workshop notes" is blank).
- **TC-GAP-06** — modelling approach for deployed solutions.
- **TC-GAP-07** — closed 2026-12-22: `application_function` is a profile kind.
- **TC-GAP-08** — BIAN / Business Architecture Guild template content and any mapping to
  `C-01…C-22` (reference only; no external content copied).
- **TC-GAP-09** — live `architecture_artifact` / model publication of these artefacts; remains open.

Commercial model (price, revenue, unit cost) is GAP in `BUSINESS-ARCHITECTURE.md` §2 and is
recorded as GAP in the canvas, operating-model and go-to-market templates; no price, target or
market content is invented.

## 3. Verification (offline, no network, no database, no cargo compile)

```sh
python3 scripts/check-output-standard.py
python3 scripts/check-output-standard.py --self-test
python3 scripts/generate-standards.py --self-test
python3 -I scripts/ci/standards_coverage.py --self-test
python3 -I scripts/check-standards-coverage.py --self-test
bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.LMA.4
python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_strategy_artefacts.py
```

`scripts/ci/tests/architecture_roles_split.sh ARCHROLE.LMA.4` asserts the seven categories exist
in `categories` and `templates`, each template's required headings are in its skeleton with
declared sources and explicit GAP text, LMA-AS-1 names them, and fail-closed negative fixtures
(missing category, missing template, empty required list, invented content, LMA table missing a
category) are refused.
