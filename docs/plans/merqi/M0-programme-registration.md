---
slice: M0
title: Programme registration — merqi consolidation increment (marketing, sales, w2v toolset)
status: draft
depends_on: []
spec_sections: ["§8.1", "§8.2", "§8.3", "MSP", "TOGAF", "SAFe"]
adds_tables: []
adds_actions: []
adds_events: []
adds_modules: []
parity_ids: []
kind: programme-definition
---

# M0 — Programme registration and definition

Programme project: M0 · issue #1513

**Track:** programme / `merqi` · **Capabilities:** programme management, project management,
business analysis, architecture · **Gate:** the definition set is published and adopted; no project
unit is claimed before it.

## 1. Objective

Register the merqi consolidation increment in the `conveyor-buildout` programme and produce the M0
definition set: mandate, programme brief, blueprint delta, projects dossier, tranche plan,
governance, stakeholder profiles, reuse and dependency map, as-is evidence register and the project
briefs. The increment delivers the owner's target — **"pull-based marketing and agentic sales" run
inside the conveyor application** — with the four source repositories as read-only inputs and no
runtime dependency, under the programme's existing MSP/TOGAF/SAFe/BDD standard.

This project does **not** build the capability. It makes the next sessions possible: analysis of
the existing applications (M1), the target architecture and dependency decisions (M2), and only
then work packages and delivery issues.

## 2. Starting state (measured 2026-12-04, `main@251640e2`)

- The programme holds 53 projects (`S00`–`S21`, `T0`–`T20`, `P0`, the cross-cutting keys) and
  tranches 0–13 in `seed/programme.json` and `seed/programme-definition.json`.
- No `merqi` project, plan, label, or issue exists. No `docs/plans/merqi/` tree exists.
- The existing merqi applications — the sales application, the marketing application, the growth
  application, the open-source Twenty fork — live outside this repository and outside its tests.
  Their current behaviour is **not** covered by conveyor CI; every claim about them starts as
  `unverified` in `M0/as-is-evidence-register.md`.
- The w2v absorption record (`docs/plans/05-W2V-ABSORPTION.md`) disposes of every component: the
  media executor group, `analyse.*`, `decks.render` and `produce.script` are absorbed; the
  orchestrator, the Studio SPA and six predecessor microservices are out. The measured tree is
  ahead of that document's "still missing" list: `crates/produce/src/manifest.rs` (the blueprint
  manifest type) and sixteen blueprints under `crates/produce/blueprints/` exist on main;
  `produce.still`, `produce.render` and `produce.qc` do not.
- The Gemba Walk names Marketing and Sales as fixed staff **roles** and the Go-To-Market room on
  Strategic 2, but neither department has a room, route or destination; the GTM room renders the
  honest gate (`docs/design/GEMBA-WALK-SPEC.md` §3, §4.1). The walk spec is Proposed, not built.

## 3. The definition set (this project's outputs)

1. **Mandate** — `M0/mandate.md`: drivers, objectives, boundaries, success and constraints.
2. **Programme brief** — `M0/programme-brief.md`: vision, benefit candidates, cost/timescale
   unknowns, risks, options including doing nothing, candidate projects and timing.
3. **Blueprint delta** — `M0/blueprint-delta.md`: the to-be capability in conveyor and the two
   client surfaces; it amends the programme blueprint, it does not replace it.
4. **Projects dossier** — `M0/projects-dossier.md`: M1–M4, M5A–M5C, M6–M7 with outputs,
   dependencies, tranche and the condition under which each registers.
5. **Tranche plan** — tranches 14 (define), 15 (deliver), 16 (retire), registered in
   `seed/programme-definition.json` with entry and exit criteria.
6. **Governance** — `M0/governance.md`: roles, decision ladder, separation of duties, the session
   doctrine and the evidence rule.
7. **Stakeholder profiles** — `M0/stakeholders.md`.
8. **Reuse and dependency map** — `M0/reuse-and-dependency-map.md`: every reuse source and external
   dependency with the analysis question it raises.
9. **As-is evidence register** — `M0/as-is-evidence-register.md`: measured facts with sources,
   unverified claims, and the distrust register the owner's direction requires.
10. **Analysis plan** — `M0/analysis-plan.md`: the M1 method and acceptance.
11. **Project briefs** — `M0/briefs/M1…M4`, `M5A…M5C`, `M6…M7`, each in the P0 §4 template.
12. **Programme record** — the M0 seed row with issue #1513, and the registration staging below.
13. **Session playbook** — `M0/session-playbook.md`: the start gate, the first-unit recipe, one
    card per project and the registration procedure a session follows to open the projects with the
    existing agents and skills.
14. **Decision set** — `M0/decisions/DECISION-REGISTER.md` with D1 (Gemba placement, amended by
    D5), D2 (w2v scope, amended in part by D8), D3 (Twenty/growth, amended by D4), D4 (input-only
    fresh build), D5 (Marketing/Sales operating model), D6 (design-first delivery), D7 (content
    capability scope, amended in part by D10), D8 (three content projects), D9 (autonomous content
    and the per-programme budget) and D10 (the M5T content tool estate); the owner answered them on
    2026-12-04 (D1–D9) and 2026-12-06 (D10). D11 (the M5V video editing studio, decided
    2026-12-07) is in flight on the #1749 lane and lands with its PR.
15. **Owner-vision coverage** — `M0/owner-vision-coverage.md`: the strategy/marketing/sales/
    content/growth/CRM vision mapped to conveyor primitives, the delivering project and the client
    surface, with the honest gates named.
16. **Autonomy-governance coverage** — `M0/autonomy-governance-coverage.md`: growth's claimed
    autonomy surface and RACI per agent/area measured against conveyor's existing primitives, with
    the covered/partial/absent verdict and the gaps M2/M6 must design.

The MSP business case and benefit profiles are **not** in this set: P0 §6 refuses a profile without
a measured baseline, and M1 measures baselines while the old practice is still observable. The
programme brief carries candidate measures only, marked `unmeasured`. The mandate and programme
brief are on-demand document categories in `seed/output-standard.json`; they are produced by this
pack but are not part of the `merqi-definition` class's required set.

## 4. Project brief template (mandatory, P0 §4)

Every candidate brief carries: outcome; boundary and the surfaces it must not fork; reuse sources
with their analysis questions; the two inception units (`analysis`, `architecture`); typed
dependencies; BDD acceptance with a `Verify:` per scenario; capabilities; plan link.

## 5. Inception standard (P0 §5)

Each candidate project starts with an **analysis** unit (current state, reuse inventory with
`path:symbol`, contract and licence constraints, build-vs-reuse decision, risks) and an
**architecture** unit (aggregates, tables, actions, modules, integrations, decision record and
acceptance; the PSA/HLD/SD artefacts its phase and plateau require; a live `architecture_contract`
or `pending #<issue>`). A project without both published is an inception gap; its build units are
not claimed.

## 6. Benefits

MSP measures benefits after the projects close. This pack records benefit **candidates** only, with
baselines `unmeasured`: lead response time, campaign-to-lead conversion, manual touches per closed
deal, cost per produced asset, duplicated-surface count and incident rate on marketing/sales flows.
M1 measures each baseline while the current applications still run; a benefit profile is created
only then, with a target, a measurement method and a named owner (`benefits-manager`).

## 7. Tranches

| Tranche | Projects | Entry | Exit |
|---|---|---|---|
| 14 | M0, M1, M2 | the owner authorises the increment; M0 is registered | M0's definition set is accepted; M1 and M2 publish their inception outputs; the design is validated by fresh agents; the review records continue, pause or stop |
| 15 | M3, M4, M5A, M5B, M5C, M5T, M5V, M6 | the tranche-14 review decides continue and the owner records the implementation decision | every project meets its BDD acceptance with published evidence; the review records continue, pause or stop |
| 16 | M7 | the tranche-15 review decides continue | the remaining w2v services are retired with parity evidence; the old applications remain untouched |

The tranche-14 review is the owner's act (`programme-manager` prepares the evidence). No delivery
project starts before it.

## 8. Registration and the design gate

- **M0 is registered** in `seed/programme.json` with `meta.issues: [1513]`, `meta.track: "merqi"`,
  `meta.tranche: 14` and the `merqi-definition` output class. The definition set was published and
  adopted; in the 2026-12-15 snapshot the row is `active` with `measured_status: "built"` (seed
  status `active`; tranche-14 review 2026-12-15 decided continue).
- **All 71 seed projects are registered rows** (2026-12-13, #2450; M8 added by #2779; the merqi
  increment is M0–M7 and M5A–M5C, M5T, M5V). M1 (#2079) is delivered and closed; M2 (#2104) has its
  design published and is **paused** in tranche 14 by ADR 0037 (2026-12-15), not closed; M3, M4, M6
  and M7 carry their first units (#2453–#2456); M5A–M5C carry the in-flight content units. The
  earlier staging — register a project only when its first unit opens — was replaced because the
  queue now carries a unit for every planned project and the design-pack gate's "no non-built
  project without an open unit" rule still holds.
- The seed's frozen counts are **71 projects / 72 created rows** at this registration (#2450; M8 added by #2779);
  `crates/store/tests/seed_programme.rs` states the same numbers.

## 9. Acceptance

- The pack is landed with its frontmatter, `Programme project:` lines and the doctrine.
- M0 is registered with issue #1513; tranches 14–16 exist; no benefit row is added.
- `seed/output-standard.json` carries the `merqi-definition`, `merqi-proposed` and `merqi-built`
  classes; `check-output-standard.py` is green.
- `docs/plans/00-INDEX.md` lists the pack; `build-docs.py --check` is green.
- The session playbook is landed and names the start gate, the first-unit recipe and the project
  cards; its claims are exercised by the M0 acceptance test.
- The decision register and the ten decision records D1–D10 are landed; D1, D2, D4–D10 are
  `decided` with the owner's date, D1 and D3 are marked amended in part, D2 is amended in part by
  D8, D7 is amended in part by D10, and the autonomy-governance coverage note is published; D11 is
  in flight on the #1749 lane and lands with its PR; the M0 acceptance test asserts them.
- The design-pack data checks are green (coverage, output standard, conformance, standards).
- The definition set is accepted by the owner at the tranche-14 review; the M1 and M2 units are
  created only after that.

## 10. Corrections to the record

- `05-W2V-ABSORPTION.md`'s "still missing" list predates the produce crate: the blueprint manifest
  type and sixteen blueprints exist at `crates/produce/{src/manifest.rs,blueprints/}`. The pack
  records the measured state; the remaining production gap is `produce.still`, `produce.render`
  and `produce.qc`.
- The Gemba Walk spec is Proposed. Its marketing/sales coverage is role-level only; the pack cites
  it as design input, not as a live destination.
- On 2026-12-04 the owner answered the two open questions: the Marketing/Sales placement uses the
  existing tactical (CCO/CMO) and staff floors and a campaign is a regular MSP programme with SAFe
  projects (D1), and w2v scope is the tools plus the orchestrator procedures converted into
  database-resident conveyor procedures and knowledge (D2).
- On 2026-12-04 the owner answered a second interview: the four repositories are read-only inputs
  with no runtime dependency and the old applications stay untouched (D4); Marketing/Sales are work
  plus role presets, a lead is a typed card with linked contact/company cards, and no walk rooms are
  built (D5); M1 comes first, then one full capability design validated by fresh agents, then the
  owner's implementation decision (D6). D1 is amended in part by D5 and D3 by D4; the register is
  the authority.
- On 2026-12-04 the owner answered a third interview on content creation and analysis: v1 covers
  text/documents, still images, audio/voice and website review/redesign, with QC, campaign
  performance and market research; video/render is out; outputs are documents only (D7). The work is
  three projects, M5A/M5B/M5C (D8), run autonomously with audit and a per-programme budget (D9). D2
  is amended in part by D8.
