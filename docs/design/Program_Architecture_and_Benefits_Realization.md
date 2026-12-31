# Programme architecture and benefits realization

**Status:** a public, reconstructed study. The workshop document this programme was designed from was
input only and was never committed to this public repository; this page reconstructs its substance
from the merged record — `docs/SPEC_V2.md` §8.1 and §8.3, `docs/plans/P0-programme-definition.md`
§3–§7, and the design pack's programme and architecture layers — and cites what it rests on. The
programme state is measured at a stated date; where a fact is a live row, the date is given.

## 1. Purpose and provenance

The conveyor buildout is delivered as a **programme**, not as one large project: a temporary
organisation that exists to deliver benefits through projects, judged on the improvement operations
realizes after those projects close. The design has two interlocking bodies of practice:

- **Managing Successful Programmes (MSP)** supplies the programme's definition and its benefit
  track: the mandate, brief, blueprint, business case, benefits map and profiles, projects dossier,
  tranches and their reviews, and the measured realization of each benefit (SPEC_V2 §8.3).
- **TOGAF's ADM** supplies the architecture capability: the Preliminary phase, the phase rail A–H,
  the typed artefacts and the contracts that close each phase, compliance and waivers (SPEC_V2
  §8.1).

The rigour layer was merged in #216: the V2 rows, the gates, the P0 definition set and the design
study. T9 (#81) then built the architecture capability, T10 (#82) the tranche and benefits rows,
and T11 (#84) the metrics that measure realization. The design pack's `programme` and `adm` screens
are the design study; signed in, they read the live rows through the `programmes.*`, `benefits.*`,
`tranches.*`, `stakeholders.*`, `cadences.*` and `architecture.*` action families.

Two distinctions run through the whole model and are the reason it is rows rather than a document
library:

1. **A capability is not a benefit.** A delivered capability gives a team a new option. Whether the
   team uses it, and whether use improves performance, are separate questions. A benefit is a
   measurable improvement resulting from an outcome, valued by at least one stakeholder, that
   contributes to an organisational objective.
2. **A tranche review is a programme decision, not a demo.** A demo shows a deliverable; a tranche
   review decides **continue, pause or stop** on evidence — the baselines, the benefit status
   against the profiles, the risk register and the blueprint alignment. The last tranche closes terminally.

## 2. The programme architecture

P0's definition set is the programme's mandate for the buildout. Every item is a row with a parent,
a version and a gate; the list is not a reading list.

| Definition-set item (P0 §3) | V2 row / action family | Gate |
|---|---|---|
| Mandate — strategic fit, position, drivers, boundaries, assurance, success and constraints | a `governed_asset` of the programme-definition project | the sponsoring group approves the mandate |
| Programme brief — vision, benefit categories, cost/timescale/effort, risks, delivery options including doing nothing, candidate projects | `governed_asset(kind='programme_brief')` | the brief is approved and definition is authorised |
| Blueprint — the target architecture and operating model | `governed_asset(kind='blueprint')`; the architecture artefacts | the blueprint contract |
| Business case — the options including doing nothing, the appraisal and cash flow, how the investment delivers the capabilities the benefits depend on | `governed_asset(kind='business_case')` | the investment decision |
| Benefit profiles and the benefits map | `benefit_profile`, `benefit_link`; `benefits.*` | the BCM and SRO accept the profiles and the map |
| Projects dossier — every project with its outputs, resources, timescales, dependencies, budget, contribution and risks | `project` rows plus programme membership | first-tranche authorisation |
| Programme plan and tranches — the definitive project list, sequencing, entry/exit criteria and review dates | the T1 plan spine and `programme_tranche`; `tranches.*` | the end-of-tranche review |
| Governance and organisation — roles (sponsoring group, SRO, programme board, programme office, programme manager, programme architect, BCM, PMO, quality), the decision ladder, assurance, the strategy set and the baseline trio | `governance_body`, positions and authority rows; `programme_baseline(kind='management'\|'governance'\|'boundary')` | the governance baseline |
| Stakeholder profiles | `stakeholder_profile`; `stakeholders.profile_*` | the engagement plan |
| Benefits management strategy and realization plan | `governed_asset(kind='benefits_strategy'\|'benefits_realization_plan')` | transition readiness |
| Reuse map, project briefs, the architecture/analysis pack, the Preliminary capability baseline | the artefact repository and the project documents; the T9 capability | the architecture contract per project |

The programme is also a **ledger of registrations**: a risk, issue, assumption, dependency, benefit
or change is a `project_register_item` of one of six kinds, and a dependency that slips names the
benefits it puts at risk through the benefit-map edges. The tranche is the unit the programme
manages and reviews together; the PI cadence is the delivery rhythm inside it.

### 2.1 The capability envelope — registered 2026-12-13

SPEC_V2 §0 and D80–D86 state what the programme is *for*; this registration is where the record
matches that statement. The envelope is one multi-agent framework carrying an outcome from
strategy to completed work package, and serving product applications the tenant owns.

| Layer | The work | Projects | What the tenant gets |
|---|---|---|---|
| Strategy | mandate, portfolio, programme, benefits, tranches | P0, T1, T10, T11 | a governed portfolio and tranche plan |
| Tactical | blueprint, ADM phases, contracts, compliance | T9, T16, T20 | an architecture capability and a chain of command |
| Operational project execution | charter, WBS, baseline, gates | T3, T4, T6, T7, T19, T19F | projects that start, gate and close on evidence |
| Work-package completion | story, scenarios, DoR/DoD, card, run | T0, T2, T5, T8, T12, T13–T15 | work that completes with proof |

Beside the spine sit the product capabilities: **M1–M7** (marketing and sales), **M5A–M5C**
(content creation, analysis and website review) and **M5T/M5V** (the w2v content toolset and the
video editing studio it already registered), **W1** (web presence — content authored and published
into a shared harness the conveyor does not own), **C1** (measurement and improvement — the CMMI-5
loop) and the delivered **A1** agent-layer record. The in-flight `BLOG-PROGRAMME` and `ASSET`
registers are project rows rather than unattached labels.

**Product applications.** merqi.nl, raisemytickets.com and the w2v estate are the current product
applications; the conveyor authors their marketing, sales and website content, and the agent
platform — a separate product — powers the raisemytickets.com conversation as an MCP consumer.
The conveyor owns no product runtime and no shared website harness (D81–D82).

**Surfaces.** `apps/web` (Leptos), `apps/walk` (Bevy) and `/mcp` are the only user surfaces
(D83); every other client consumes one of them.

**Measurement.** Evals, benchmarks, hillclimb, the inference ledger and metering measure the
configuration; C1 makes the loop standing — a baseline, a causal analysis, a versioned change and
an adoption decision against the measurement (D85–D86). The status of each project in this table
is the coverage record, not this page's claim.

## 3. Benefits realization

A benefit profile carries six field groups, and a profile missing a baseline, a target, a
measurement method or an owner is refused:

1. **Identification and purpose** — reference, description, category, objectives, observable outcome.
2. **Performance** — the affected KPIs, the baseline, the target, the measurement method and the
   financial value where it can be expressed.
3. **Cost** — the cost of realizing the benefit, including the business change it needs.
4. **Conditions** — the capabilities required, the outcomes that must already exist, and the changes
   to operating practice.
5. **Uncertainty and dependencies** — related risks and issues, and dependencies outside the
   programme.
6. **Responsibility and attribution** — who realizes it, the benefit owner (the BCM) and the
   operational area to which the improvement is attributed.

The **benefits map** records each path — project output → capability → operational outcome →
benefit or disbenefit → strategic objective — and the dependencies between benefits, on outputs and
on capabilities. It answers two questions at every review: which benefit is put at risk when a
project slips, and which operational area must change its practice before delivery creates value.

Two edges make those questions rows rather than prose. A **benefit-on-benefit dependency** is one
typed edge per pair (`benefit_dependency`, #1591); the store refuses a cycle in the creating
transaction with an advisory-locked recursive reach, and the reverse edge is never implied. A
**realization plan's schedule** is a binding to each profile it covers
(`governed_asset_benefit_binding`): approving a plan that names no benefit is refused, so the plan
cannot exist as a schedule for nothing.

The **baseline is measured while the old practice is still observable**. A benefit whose baseline
was never measured cannot claim an improvement, and a project output is not a benefit. The
transition record carries the baseline measurement, readiness, enactment, the post-transition
measurement and the legacy retirement, with a post-closure owner. A profile's measurement fields,
once the profile is approved, change only through a cited, approved change request; a benefit with
an open transition cannot be retired.

The programme metrics (T11) are read-time aggregates over those rows: benefits realised versus
planned, tranche gate outcomes, the benefit-at-risk count, and the never-refused check. An
**unmeasured baseline is reported `unmeasured`, never zero.**

## 4. The TOGAF ADM capability

The ADM is implemented as a capability first and a project second. The **Preliminary phase**
establishes six things before architecture work starts:

- the architecture principles catalogue — statement, rationale and implications per principle;
- the tailored ADM profile — which phases run, which artefacts are mandatory per phase and
  plateau, and which contract closes each phase;
- the artefact standard and its repository — typed catalogues, matrices and diagrams, each with its
  common metadata (owner, reviewer, review date, version, purpose, stakeholders, scope, project,
  and its published document or contract);
- the Architecture Board — its charter, membership and decision limits;
- the governance, contract and waiver baseline;
- the maturity (nine dimensions, 0–5) and skills (seven categories) baselines with their
  development milestones.

The **phase rail A–H** then produces typed artefacts: vision and stakeholders at A; the business
architecture at B; the information-systems architectures at C; the technology architecture at D;
opportunities, solutions and the work packages at E; the migration plan at F; implementation
governance at G; and change management at H, which records exactly one change or kata. A phase
cannot close while a mandatory artefact is still draft, and a delivery project's design gate is
refused when it has no live architecture contract. Reviews record one compliance level; a waiver
names its accepting owner and its review date.

The **programme stage a project sits in** (`project.programme_stage`: definition, capability or
delivery) is a separate, CHECK-constrained field from the **architecture plateau an artefact
targets** (`psa`, `hld`, `sd`); the free-text `meta.plateau` that carried both meanings is retired
(0141). An **architecture iteration** records one `core`, `light` or `informal` focus per artefact
type (`architecture_iteration`, `architecture_iteration_focus`, #1593): a mandatory type cannot be
`informal`, and the focus is an additional tailoring layer over the mandatory-set phase gate,
never a substitute for it.

The capability is a **tailored ADM profile** for software delivery, not a claim of TOGAF
certification or full conformance; what is claimed is testable: the artefacts and gates the
organisation uses are rows, the process runs, and a deviation is a decision record rather than a
silent fork.

## 5. The buildout under its own capability — measured 2026-12-31

The programme does not only describe MSP and TOGAF; it runs under them. The figures below are read
from the installed design-pack-data bundle **d93d77a9e1** (`docs/design/data/snapshot.js`) of the
live programme at **2026-12-30** (the snapshot generated stamp is 2026-12-30T07:19:56.067332+00:00 and its git
sha is `8d5494d8dd`; the bundle manifest carries generated_at 2026-12-30T07:19:56.067332+00:00 /
git_sha `8d5494d8dd919e56a472a8fb45180325251dfb4c`, migration **332** `wbs dependency`, tenant
`nonagentic`, carrying the rework register of 298 open packages derived from the same snapshot).
The command, the transport and the sha256 of the four source projections are
committed in `docs/evidence/study-snapshot-2026-12-31/figures.json`; no count below is typed from
memory. The 2026-12-16 re-measure answered the daily freshness check (#1708) and the
bundle refresh: #1977 put the five guide-paired plans and their source document on the record
(against the 15:12Z measure, documents moved 1,785→1,859, governed assets 277→283 and approved
plan assets 1→6), the 19:29Z republish then published two rendered T20 architecture artefacts
(documents 1,859→1,861), #2033 published the four categorised plan documents against the four
standard categories (documents 1,861→1,865; no other cited figure moved), #2126 re-measured after
the live probe host `CONVEYOR-1921-SRE-GRANT-PROBE` was retired with its receipt (projects 56→55,
active 5→4, streams' unassigned 1→0), #2142 re-measured after `M2` and `WEBSITE-PROSPECTS` were
registered and the record was republished (projects 55→57, active 4→5 with one paused, documents
1,865→1,872, governed assets 283→289, contracts 268→269, streams' unassigned 0→2), #2282
re-measured after the T0 project brief `T0 — Model and contracts` was published (documents
1,872→1,873) and five B1/B2/B4/B5/B6 baseline measurement rows were added (measurements 22→27;
every other cited figure unchanged), #2320 re-measured on 2026-12-11 after the record was
republished as the day's merges landed and `CODING-DRILL` was registered (documents 1,873→2,131,
projects 57→58, active 5→6, projects without a live contract 4→5, streams' unassigned 2→3; every
other cited figure unchanged), **#2841 re-measured on the 2026-12-15 bundle 923d557ac7**
(documents 2,131→2,164, governed assets 289→303, tranches 14 closed / 3 planned → 15 closed /
1 authorised / 1 planned, tranche reviews 16→17 with continue 13→14), and **#2841 re-measured
on the 2026-12-16 bundle e399b0e9**: documents 2,164→**2,167**, projects 58→**73**, active
6→**17**, closed 49→**51**, draft 1→**2**, paused 1→**2**, contracts 269→**272** (151 live, 121
superseded), compliance reviews 124→**127**, benefit profiles 9→**13** (draft 2→**6**, baselined
1→**5**), measurements 27→**31**, transitions 9→**13**, links 12→**18**, streams' unassigned
3→**18**; governed assets 303 and the tranche states/reviews unchanged. **The same day's later
bundle b72fa98e9c** re-measured again: documents 2,167→**2,203** (all **2,203** published),
projects 73 (active 17→**57**, closed 51→**11**), contracts 272→**319** (151 live, 167
superseded, 1 draft; 168 delivery contracts), compliance reviews 127→**173**; governed assets,
benefit, tranche, stream and register figures unchanged. **On 2026-12-18 the bundle 289b12db0b**
re-measured the live record: documents 2,203 (all published) unchanged; governed assets 303→**310**
(the seeded ADR 0040 and SPEC D95–D99 rows); projects 73→**76** (active 57→**60**; ADM phase G
54→**55**, A 10→**11**, 4 unset); programme stage delivery 39→**42**, capability 24→**25**, 1 unset;
issues 134→**137** (93 open→**96 open**); streams' unassigned 18→**20**; contracts, tranches,
benefits and iterations unchanged. **On 2026-12-20 the bundle 7867867c1f** re-measured the live
record: documents 2,203→**2,204** (all published); projects 76→**81** (active 60→**61**, closed
11→**10**, draft 2→**7**; ADM phase A 11→**12**, B 0→**1**, C 0→**1**, Preliminary 6→**8**;
programme stage unset 1→**6**); projects without a live contract 23→**28**; tranches 17→**18**
(planned 1→**2**; numbers 0–17); streams' cells 85→**90** and tranches 17→**18**; contracts,
benefits, registers and iterations unchanged. **On 2026-12-21 the bundle 4d317d19c9** re-measured
the live record: documents 2,204→**2,208** (all published); governed assets 310→**311**; benefit
profiles realized 3→**5** and draft 6→**4**; links 18→**19**, measurements 31→**35**, realisation
4→**8** `realised` and 5 `baselined` (the `transitioned` bucket is gone); compliance reviews
173→**174** (consistent 39→**40**; live contracts without a compliance review 100→**99**); benefit
register open 93→**99** (benefits 123→**129**); projects, tranches, contracts, streams, issues,
iterations, dependencies and plan bindings unchanged. **On 2026-12-22 the bundle ba0a0ec5a5**
re-measured the live record: documents 2,208→**2,209** (all published); projects active 61→**66**
and draft 7→**2** (the five `ARCH-*` projects moved out of draft); tranches 15 closed / 1
authorised / 2 planned → **16 closed / 2 authorised** (tranche 17 authorised at
2026-12-21T20:42:25Z); tranche reviews 17→**18** (continue 14→**15**); realisation 5 baselined / 8
realised → **5 baselined / 4 realised / 4 transitioned**; governed assets, contracts, compliance
reviews, benefit profiles, measurements, streams, issues, iterations, dependencies and plan
bindings unchanged. **On 2026-12-23 the bundle d63966eb6c** re-measured the live record after the
2026-12-23 closure-review reconciliation (issue #3479): documents 2,209→**2,215** (all published);
governed assets 311→**313**; realisation 4 realised / 5 baselined → **8 realised / 5 baselined**
(the `transitioned` bucket is gone); projects, tranches, contracts, compliance reviews, benefit
profiles, measurements, registers, streams, iterations, dependencies and plan bindings unchanged.
**On 2026-12-24 the bundle 4a205e3633** re-measured the live record (issue #3590): documents
2,215→**2,219** (all published); governed assets 313→**315**; projects 81→**82** (active 66→**67**;
ADM phase unset 4→**5**; programme stage unset 6→**7**); projects without a live contract 28→**29**
(the new unlinked project `PROCESS-FLOW-PROBE-2026-12-24`); streams' unassigned 20→**21**;
tranches, contracts, compliance reviews, benefit profiles, measurements, registers, iterations,
dependencies and plan bindings unchanged.
**On 2026-12-24 the bundle 17b17c4c6d** re-measured the live record after the superseding T14
closure review (issue #3610): documents 2,219→**2,220** (all published); governed assets,
projects, tranches, contracts, compliance reviews, benefit profiles, measurements, registers,
streams, iterations, dependencies and plan bindings unchanged.
**On 2026-12-25 the bundle d0281e071a0f** re-measured the live record after the T10 tranche 15–17
SAFe record (issue #3654, bundle ff33a12d02) and the superseding T1/T2
closure reviews and the T20 closure gate (issues #3723/#3724/#3725): documents 2,220→**2,227**
(all published); governed assets 315→**316**; projects 82→**83** (active 67→**68**; ADM phase
unset 5→**6**; programme stage unset 7→**8**); contracts 319→**321** (153 live, 167 superseded,
1 draft; request for architecture 5→**6**, statement of architecture work 105→**106**); projects
with a live contract 53→**54**; live contracts without a compliance review 99→**101**; risk
register accepted rows absent→**2**; streams' unassigned 21→**22**. Tranches, compliance reviews,
benefit profiles, measurements, iterations, dependencies and plan bindings unchanged.
**On 2026-12-26 the ADR 0043 carry** added the seeded ADR 0043 governed asset to the bundle
d0281e071a0f: governed assets 316→**317**; documents, projects, tranches, contracts, compliance
reviews, benefit profiles, measurements, registers, streams, iterations, dependencies and plan
bindings unchanged, committed in `docs/evidence/study-snapshot-2026-12-26/figures.json`.
**On 2026-12-27 the bundle ecc8e60520** re-measured the live record after the U2 record reset
(migration 331 `tranche reopen`): documents 2,227→**2,261** (all published); governed assets
317→**319** (318 from the bundle plus the carried ADR 0044 row); contracts 321→**406** (153→**155** live, 167→**170** superseded;
statement-of-architecture-work 106→**129**, statement-of-intent 41→**101**, delivery contracts
168→**170**); compliance reviews 174 unchanged, live contracts without one 101→**104**; projects
83→**84** (active 68→**79**, closed 10→**0**; ADM phase G 55→**58**, unset 6→**4**; programme stage
unset 8→**9**); projects without a live contract 29→**30** (the live-only
`OPENPLANNER-V2-DEMO-PACKAGE-ASSE-2` joins); benefit links 19→**12**; streams' unassigned 22→**23**;
tranches 16 closed / 2 authorised → **14 planned / 4 retired**; benefit profiles, measurements,
registers, iterations, dependencies and plan bindings unchanged, committed in
`docs/evidence/study-snapshot-2026-12-28/figures.json`.
**On 2026-12-29 the bundle e579cd6255** re-measured the live record after the T0 architecture
work packages (#4338), the ADR register seed (`adr-0043` approved, `adr-0044` draft, migration
332 `wbs dependency`), the Tranche 0 authorisation (2026-12-29T06:45Z) and the closure of the five
`ARCH-*` projects (2026-12-29T07:24Z): documents 2,261→**2,281** (the five `ARCH-*` closure packs
— brief, WBS, registers, closure-review); governed assets 319→**329** (the five `ARCH-*-CHARTER`
and five `ARCH-*-CLOSURE-4` assets; the ADR rows are seeded in the live record, so the build's ADR
carry adds none); contracts 406→**411** (155→**159** live, 170→**171** superseded; delivery
contracts 170→**175**); compliance reviews 174→**181** (consistent 40→**47**; live contracts
without one 104→**102**); projects 0 closed / 79 active → **5 closed / 74 active** (`ARCH-BIZ`,
`ARCH-DATA`, `ARCH-MODEL`, `ARCH-PRELIM`, `ARCH-PRINCIPLES` closed); projects with a live contract
54→**58**, without one 30→**26** (drops the same four); register rows: risks 156→**161** (146
open), issues 137→**142** (101 open), assumptions 118→**123** (57 open), dependencies 112→**117**
(79 open), changes 69→**75** (62 approved), benefits 129 unchanged; tranches 14 planned / 4
retired → **1 authorised / 13 planned / 4 retired**; benefit profiles, measurements, streams,
iterations, dependencies and plan bindings unchanged, committed in
`docs/evidence/study-snapshot-2026-12-29/figures.json`.
**On 2026-12-29 the bundle 0572b41fd0** re-measured the live record at 2026-12-29T11:45Z after the
T0 delivery (#4423: DESIGN-PUBLISH, P0 and SPEC-V2 delivered, the P0 and DESIGN-PUBLISH
retrospective closure-review documents replaced by the delivered closure reviews), the
programme-remediation lane (owner decision OD-49 admitting the `REMED` project, project charters,
26 draft benefit profiles, their baseline readings recorded) and the day's later live acts:
documents 2,281→**2,279**; governed assets 329→**353** (24 project charters); projects 84→**85**
(5 closed / 74→**75** active; `REMED` admitted, active; ADM phase G 58→**59**; programme stage
unset 9→**10**; projects without a live contract 26→**27**, adding `REMED`); benefit profiles
13→**39** (4 active, 5 realized, 30 draft; baselined 5→**31**; links 12→**15**; measurements
35→**61**); contracts 406→**411** (155→**159** live, 170→**171** superseded; delivery contracts
170→**175**); compliance reviews 174→**182** (consistent 40→**47**; non-conformant 3→**4**; live
contracts without one 104→**101**); register rows: risks 156→**162** (147 open), issues
137→**143** (102 open), assumptions 118→**124** (58 open), dependencies 112→**118** (80 open),
changes 69→**82** (69 approved), benefits 129 unchanged; streams' unassigned 23→**24**; tranches
14 planned / 4 retired → **1 authorised / 13 planned / 4 retired**; iterations, dependencies and
plan bindings unchanged, committed in `docs/evidence/study-snapshot-2026-12-29/figures.json`.
**On 2026-12-30 the bundle d93d77a9e1** re-measured the live record at 2026-12-30T07:19Z after the
day's live delivery and governance acts (the two new active projects `PROMPT-PARTS` and
`2013-THE-RESEARCHER-TOOL-SCHEMAS`, the expanded closure reviews, project charters and
contracts): documents 2,279→**2,716** (all published); governed assets 353→**371** (charters
81→**86**, closures 76→**89**); projects 85→**87** (active 75→**76**, paused 2→**4** — the two
OPENPLANNER demo projects pause — draft 2→**1**); contracts 411→**435** (159→**180** live,
171→**174** superseded; delivery contracts 175→**198**, statement of intent 101→**102**; 81 draft);
compliance reviews 182→**204** (compliant 127→**149**); projects with a live contract 58→**78**,
without one 27→**9**; benefit profiles 39→**44** (4→**14** active, 30→**23** draft, 5→**7**
realized), links 15→**50**, measurements 61→**75**, transitions 13→**17** (realisation 31→**32**
baselined, 8→**12** realised); register rows: risks 162→**199** (147→**184** open), issues 143→**195**
(102→**151** open), assumptions 124→**155** (58→**87** open), dependencies 118→**150** (80→**112**
open), changes 82→**152** (69→**138** approved), benefits 129→**145**; projects without a live
contract 27→**9**; streams' unassigned 24→**26**; ADM phase G 59→**61**, programme stage unset
10→**12**; tranches, iterations (165), benefit dependencies (4), plan bindings (9) and reviews
unchanged, committed in `docs/evidence/study-snapshot-2026-12-31/figures.json`.

- **The programme carries 87 projects**: 5 closed, 76 active, 4 paused (`M2`, under the owner's
  2026-12-10 merqi pause, `M6`, and the two `OPENPLANNER-V2-DEMO-PACKAGE-ASSE` projects), 1 draft
  (`M7`) and 1 archived (`S06a`). The five closed are `ARCH-BIZ`, `ARCH-DATA`, `ARCH-MODEL`,
  `ARCH-PRELIM` and `ARCH-PRINCIPLES` (closed 2026-12-29 with their brief, WBS, registers and
  closure-review outputs). `PROMPT-PARTS` and `2013-THE-RESEARCHER-TOOL-SCHEMAS` joined as active
  projects on 2026-12-30. 61 are declared at ADM phase G, 8 at Preliminary, 12 at phase A, 1 at
  phase B and 1 at phase C; 4 carry neither yet. The programme stage is the CHECK-constrained
  `project.programme_stage` — delivery 42, capability 25, definition 8, and 12 unset; the 0142
  repair removed the last legacy `meta.plateau` keys, so no project carries one.
- **P0's definition set is published** — all **36** declared outputs, plus its `evidence` and
  `closure-review` closure outputs. **2,716 of 2,716 documents are published**, and the record
  carries **371 governed assets** (all from the bundle; the ADR 0043 and ADR 0044 rows are seeded
  in the live record).
- **The 18 live tranches (numbers 0–17) are 1 authorised / 13 planned / 4 retired.** The 2026-12-27 record reset
  (migration 331 `tranche reopen`) retired tranches 14–17 and reopened every tranche as planned;
  Tranche 0 was authorised on 2026-12-29T06:45Z.
  **18 reviews (15 continue, 1 pause, 1 stop, 1 close)** — the terminal close is the final tranche
  review. The committed seed carries 17 tranches and **86 seed projects** (`RESEARCH` is
  seed-only; the record adds the live-only `2013-THE-RESEARCHER-TOOL-SCHEMAS` and
  `OPENPLANNER-V2-DEMO-PACKAGE-ASSE-2`); the record carries **87 live projects**. This study
  measures the record, not the seed.
- **The benefit profiles are live.** Forty-four profiles (14 active, 7 realized, 23 draft), 50
  benefits-map links, 75 measurements and 17 transitions; the realization projection reads 32
  `baselined` and 12 `realised`. The unmeasured-baseline rule still refuses a
  claim without a reading; the record now carries both measured baselines and post-transition
  readings.
- **435 architecture contracts: 180 live and 174 superseded** (and 81 draft). 78 of the 87 projects carry a live contract; the 9 without one are `A1`, `ASSET`, `C2`, `M6`, `M7`, `M8`, `OPENPLANNER-V2-DEMO-PACKAGE-ASSE-2`, `S06a`, `W1`.
  204 compliance reviews cover 78 of the 180 live contracts, so **102 live contracts carry no compliance review** — the Phase-G gap the #526 rework lane tracks.
- **The six-kind register is live**: 199 risks (184 open, 10 archived, 3 mitigated, 2 accepted), 195 issues
  (151 open, 21 accepted, 22 closed, 1 cancelled), 145 benefits, 155 assumptions, 150 dependencies
  and 152 changes (138 approved).
- **Six plan kinds are live and approved** — the realization plan
  (`benefits_realization_plan_programme_definition`) and the five guide-paired plans
  (`information_plan_programme_definition`, `communications_plan_programme_definition`,
  `quality_plan_programme_definition`, `resource_plan_programme_definition`,
  `programme_plan_programme_definition`) — alongside the eight approved strategy assets (the seven
  governance strategies and the benefits strategy). The 0136 binding table is live; the
  realization plan carries **9** plan↔profile bindings, and the approval gate is forward-only — it
  refuses a **new** approval, never backfills history. The four guide-paired plan documents carry
  their standard categories — `information-plan`, `communications-plan`, `quality-plan`,
  `resource-plan` — one published document each (`artefacts.plan_documents`), and the four
  categories are in scope for the coverage gate (86 categories, **76** in scope), so the plan
  population is gated, not merely audited.
- **Streams, iterations and benefit dependencies are measured, not assumed.** The stream × tranche
  matrix (0140) reports **5 streams, 90 cells, 18 tranches and 26 unassigned projects**; the
  architecture iterations (0141) carry **165** rows with
  **1,760** focus cells, and the benefit dependency edges (0136) number **4**. The public snapshot
  now carries all three
  (`architecture.iterations`, `msp.benefit_dependencies`, `msp.plan_bindings`), so this page, the
  evidence and the public record read the same rows.

The historical decision-forum chains remain live: T19 (decision forums) closed at tranche 4 with
its TOGAF chain, and `scripts/t19-governance-chain.py --check` reads all 16 assertions; T19F
(decision-forum governance) is **closed** at tranche 6 — its `closure-review` documents were
published on 2026-12-15 (T19F closure: the closure review is published, the closure gate is
approved, the delivered scope, its contracts and Phase-G review are live) following its ledgered
closure deferral (`docs/plans/T19F-meeting-bindings.md`).

The units that deepened the model are rows in the same programme: #1590 adds the register's
assurance fields, #1591 the plan kinds, the plan↔profile binding and the benefit dependencies,
#1592 the streams and the stream × tranche matrix, and #1593 the programme-stage field and the
iteration focus matrix. #1594 was the first re-measure; #1637, the #1708 first-run re-measure,
#1755 (after #1710's projections) and #1829 followed; #1946 was the 15:12Z re-measure after the
register repair (#1943) and the 2026-12-09 landings; #2019 was the evening's parallel measure;
#1977 was the 2026-12-10 re-measure after the five guide-paired plan assets and their source
document went live, #2033 was that day's re-measure after the four categorised plan documents went
live (documents 1,861→1,865) and their four categories joined the in-scope set, #2126 re-measured
after the live probe host's retirement (projects 56→55, streams' unassigned 1→0), #2142
re-measured after `M2` and `WEBSITE-PROSPECTS` were registered and the record was republished
(projects 55→57, active 4→5 with one paused, documents 1,865→1,872, contracts 268→269, streams'
unassigned 0→2), #2282 re-measured after the T0 project brief was published and five baseline
measurement rows were added (documents 1,872→1,873, measurements 22→27), #2320 re-measured on
2026-12-11 after the record was republished as the day's merges landed and `CODING-DRILL` was
registered (documents 1,873→2,131, projects 57→58, active 5→6, projects without a live contract
4→5, streams' unassigned 2→3), and #2841 is this one, re-measured on the 2026-12-15 bundle
923d557ac7 (documents 2,131→2,164, governed assets 289→303, tranches 14 closed / 3 planned →
15 closed / 1 authorised / 1 planned, tranche reviews 16→17 with continue 13→14), with the
mapping below.

### 5.1 Decision forums — where MSP, TOGAF and SAFe meet

The meeting is the one mechanism all three frameworks name. A programme board and a tranche review
are MSP's decision and review forums; the Architecture Board and the Design Board are TOGAF's
governing bodies; PI planning, the system demo and inspect & adapt are SAFe's cadence events. V2
models each as a `meeting_type` over the same rows — the convener supplies the schedule, the
meeting supplies the record (D66).

| Framework | Named procedure | Convener | Agenda sources | Decision rule | Outcome |
|---|---|---|---|---|---|
| MSP | programme board | sponsoring group / SRO | programme register, benefit-at-risk, tranche decisions | chair (type policy) | decision / commitment |
| MSP | tranche review | sponsoring group | baselines, benefit status, risk register | unanimous or chair (type policy) | continue / pause / stop, with the last tranche closing terminally |
| TOGAF | Architecture Board sitting | `governance_body` | architecture contracts, compliance reviews, waivers, change requests | majority | decision / action |
| TOGAF | Design Board sitting | `governance_body` | solution designs, design gate, deviations | majority | decision / action |
| SAFe | PI planning | programme manager | backlog by WSJF, capacity, plan approval | majority | decision / commitment |
| SAFe | system demo | programme manager | completed deliverables and evidence | chair | information / decision |
| SAFe | inspect & adapt | coach | retro findings, lessons, kata candidates | majority | action / commitment |
| Operations | incident review | incident commander | incident, postmortem, runbook findings | chair | decision / action |

T19's set is the executable form of this table: `docs/plans/T19-decision-forums.md` (the delivery
plan), `docs/plans/T19/project-brief.md` and `inception-analysis.md` (the project's inception),
`docs/plans/T19/architecture-design.md` (the PSA and HLD set), `docs/plans/T19/msp-profile.md`
(B7, R20 and the tranche-4 evidence), `docs/plans/T19/safe-epic.md` (features, enablers, WSJF and
PI objectives) and `docs/plans/T19/artifact-register.md` (the typed catalogue). The
`governance_body` and `programme_cadence` rows are the consumer seams; T19F
(`docs/plans/T19F-meeting-bindings.md` and its artefact set) binds them explicitly: the body names
its standing type, the cadence row names its forum and materialises one meeting, and a policy
change is a reviewed authoring release.

### 5.2 The guide mapped to the record

The 2016 workshop guide is the input-only source (it is not committed to this public repository);
this table makes each of its sections auditable to the row, kind or action that implements it. The
slide groups are the guide's own.

| Guide section (slides) | Conveyor row, kind or action | Migration / unit |
|---|---|---|
| Mandate (2–8) | `governed_asset(kind='mandate')`; `governed_assets.compose\|submit\|approve`; the management, governance and boundary baselines | 0044 |
| Identification and the brief (9–30) | `programme_brief`; `stakeholder_profile`; `job_catalogue` positions; `governance_body` | 0044, 0054 |
| Definition: benefits and the map (31–40) | `benefit_profile`, `benefit_link`; `benefits.*`; `project`, `wbs_node`, `projects_dossier` | 0044 |
| Governance pairs: a strategy **and** a plan (41–48) | the eight `*_strategy` kinds and the six `*_plan` kinds | 0044, 0136 (#1591) |
| Plan → profile binding (41) | `governed_asset_benefit_binding`; `governed_assets.bind_benefit\|unbind_benefit`; approval refuses an unbound realization plan | 0136 (#1591) |
| Benefit → benefit dependency (37–38) | `benefit_dependency`; `benefits.dependency_add\|dependency_list`, with the transactional cycle check | 0136 (#1591) |
| Risk and issue registers (43–44) | `project_register_item`; the risk/issue assurance fields; `registers.*` | 0044, 0135 (#1590) |
| Workstreams × tranches (21) | `programme_stream`, `project_stream_membership`, `project_tranche_membership`; `programmes.stream_*`, `programmes.project_assign\|project_unassign`, `programmes.stream_matrix` | 0140 (#1592) |
| Project stage vs artefact plateau (21–22) | `project.programme_stage` (definition, capability, delivery) vs `artifact_type.plateau` and `architecture_artifact.plateau` (psa, hld, sd) | 0141 (#1593) |
| Architecture iterations (22) | `architecture_iteration`, `architecture_iteration_focus`; `architecture.iterations_*`; a mandatory type cannot be `informal` | 0141 (#1593) |
| Manage a tranche (52) | `programme_tranche`, `programme_tranche_review`; `tranches.review\|authorise` | 0044, 0051 |
| Deliver the capability (53–54) | `architecture_contract`, `architecture_compliance_review`; `architecture.contracts_*`, `architecture.phases_advance` | 0054 |
| Realize benefits in operations (55–56) | `benefit_transition`, `benefit_measurement`; `benefits.measure\|transition_upsert\|retire` | 0089, 0092 |


## 6. The measurement and refusal discipline

The programme's claims rest on four rules that are enforced in code, not prose:

- **Metrics are computed from rows, never stored as opinion.** A change to the source rows changes
  the figure; reading a metric writes nothing.
- **A gate that never refused is flagged.** A gate with recorded decisions and no rejection is
  reported as never-refused with its counts, so a stamp cannot read as health.
- **A declared output that is unpublished blocks closure.** A project cannot close while an output
  it declared is missing.
- **A retirement is a record, not a delete.** A retired benefit or tranche keeps its row and its
  reason; an open transition blocks the retirement of its benefit.

These are the mechanisms that let a tranche review or a benefit realization be taken on evidence.
They are deliberately narrow: rows, gates and read models, with no certification badge and no
second register.

### 6.1 The strict conformance gate, measured 2026-11-25

`docs/design/scripts/publish-data.sh` runs the conformance audit strict (`--strict --fail-on
P0,P1 --baseline docs/evidence/conformance-baseline.json`) before it replaces the pack. The
publish of 2026-11-25T09:52Z passed: **strict audit OK**. The remediation that made it pass was
records, not waivers:

- the five closed projects **T5, T6, T8, T15 and T17** published their declared `closure-review`,
  and **T5, T6, T12, T15 and T17** their declared `evidence`; T8 also published the brief its
  declaration names;
- the ledger gained one time-boxed entry — **T19F `project_in_unauthorised_tranche` P1**,
  disposition `rework`, owner `programme owner`, expires 2027-02-18 — because T19F stays active at
  tranche 6 until the tranche-6 review; T12's tranche-13 P1 is ledgered the same way;
- the baseline's severity for the five closed projects' tranche gaps moved to **P0** (they closed
  before their tranches were authorised — still #526's chain), and eight resolved entries
  (S18/S21/SPEC-V2 closure records; T5/T6/T8 seed drift) were removed;
- two further time-boxed entries accept **seed/live drifts** that the registry refresh surfaced:
  T14's and S21's seeds derive `closed` from their closed unit issues while the live rows stay
  `active`; closing them in planned tranches 13 and 9 would manufacture tranche P0s, so each
  synchronisation waits on its tranche's authorisation (#526 chain) or a seed install;
- the seed's declared `closure_deferred_to_tranche` keeps T19F active instead of deriving
  `closed` from its closed issues, and `seed/programme-definition.json` carries the declaration.

The strict set is 162 P0/P1 gaps (29 P0, 133 P1): each is either fixed or an accepted, owned and
expiring ledger entry. No tranche is authorised by this record.

## 7. What this study does not claim

It does not claim MSP or TOGAF certification, or a compliance badge. It does not claim a live
metamodel, a portfolio optimiser, a schedule solver or a benefit-forecasting model. It does not
replace the charging system: `billing_service` remains the charging authority, and the conveyor's
reconciliation compares its own derived figures with that roll-up and opens an incident on a
difference; the transport and its TLS policy belong to the platform's external-action path. And it
does not claim that every programme benefit is yet realized: the 2026-12-30 record reads 12
`realised` and 32 `baselined` profiles (44 benefit profiles in all), and a
baselined benefit is not promoted to realized without a post-transition reading — exactly what
a benefits discipline is supposed to make visible.

## 8. References

- `docs/SPEC_V2.md` §8.1 (TOGAF ADM), §8.3 (MSP), §10.3–§10.4 (the row and action families), §12
  (the T0–T17 slices and their gates).
- `docs/plans/P0-programme-definition.md` — the definition set (§3), the brief template (§4), the
  inception standard (§5), the benefit profiles and map (§6), the tranches and reviews (§7).
- `docs/plans/03-DELIVERY.md` — the unit protocol, including the programme context every unit
  declares (tranche, brief, ADM phase/plateau, benefits).
- `docs/design/README.md` — the design pack's own description of the programme and architecture
  surfaces.
- `docs/evidence/study-snapshot-2026-12-31/` — the measured figures behind §5 on the 2026-12-30
  record, bundle d93d77a9e1 (2,716 documents, 371 governed assets, 1 authorised / 13 planned / 4
  retired tranches, 18 reviews — 15 continue, 1 pause, 1 stop, 1 close; 86 seed / 87 live
  projects, 5 closed / 76 active), the command, the transport and the sha256 of the source
  projections.
- `docs/evidence/study-snapshot-2026-12-29/` — the prior record on the 2026-12-29
  bundle 0572b41fd0 (2,279 documents, 353 governed assets, 1 authorised / 13 planned / 4
  retired tranches, 18 reviews — 15 continue, 1 pause, 1 stop, 1 close; 86 seed / 85 live
  projects, 5 closed / 75 active), the command, the transport and the sha256 of the source
  projections.
- `docs/evidence/study-snapshot-2026-12-28/` — the prior record on the 2026-12-27
  bundle ecc8e60520 (2,261 documents, 319 governed assets, 14 planned / 4 retired
  tranches, 18 reviews — 15 continue, 1 pause, 1 stop, 1 close; 75 seed / 84 live projects),
  the command, the transport and the sha256 of the source projections.
- `docs/evidence/study-snapshot-2026-12-26/` — the prior record on the 2026-12-25
  bundle d0281e071a0f (2,227 documents, 316 governed assets, 16 closed / 2 authorised
  tranches, 18 reviews — 15 continue, 1 pause, 1 stop, 1 close; 75 seed / 83 live projects),
  the command, the transport and the sha256 of the source projections.
- `docs/evidence/study-snapshot-2026-12-24/` — the prior record (measured 2026-12-24) on the
  bundle 17b17c4c6d (2,220 documents, 315 governed assets, 16 closed / 2 authorised
  tranches, 18 reviews — 15 continue, 1 pause, 1 stop, 1 close; 75 seed / 82 live projects),
  the command, the transport and the sha256 of the source projections.
- `docs/evidence/study-snapshot-2026-12-23/` — the prior record (measured 2026-12-23) on the
  bundle d63966eb6c (2,215 documents, 313 governed assets, 16 closed / 2 authorised
  tranches, 18 reviews — 15 continue, 1 pause, 1 stop, 1 close; 75 seed / 81 live projects),
  the command, the transport and the sha256 of the source projections.
- `docs/evidence/study-snapshot-2026-12-22/` — the prior record (measured 2026-12-22) on the
  bundle ba0a0ec5a5 (2,209 documents, 311 governed assets).
- `docs/evidence/study-snapshot-2026-12-21/` — the prior record (measured 2026-12-21) behind §5 on the 2026-12-21
  bundle 4d317d19c9 (2,208 documents, 311 governed assets, 15 closed / 1 authorised / 2 planned
  tranches, 17 reviews — 14 continue, 1 pause, 1 stop, 1 close; 75 seed / 81 live projects),
  the command, the transport and the sha256 of the source projections.
- `docs/evidence/study-snapshot-2026-12-20/` — the prior measured figures behind §5 on the 2026-12-20
  bundle 7867867c1f (2,204 documents, 310 governed assets, 15 closed / 1 authorised / 2 planned
  tranches, 17 reviews — 14 continue, 1 pause, 1 stop, 1 close; 75 seed / 81 live projects),
  the command, the transport and the sha256 of the source projections.
- `docs/evidence/study-snapshot-2026-12-18/` — the prior measured figures behind §5 on the 2026-12-18
  bundle 289b12db0b (2,203 documents, 310 governed assets, 15 closed / 1 authorised / 1 planned
  tranches, 17 reviews — 14 continue, 1 pause, 1 stop, 1 close; 71 seed / 76 live projects),
  the command, the transport and the sha256 of the source projections.
- `docs/evidence/study-snapshot-2026-12-16/` — the prior measured figures behind §5 on the 2026-12-16
  bundle b72fa98e9c (2,203 documents, 303 governed assets, 15 closed / 1 authorised / 1 planned
  tranches, 17 reviews — 14 continue, 1 pause, 1 stop, 1 close; 71 seed / 73 live projects),
  the command, the transport and the sha256 of the source projections (the prior measures are
  `docs/evidence/study-snapshot-2026-12-11-p2320/`,
  `docs/evidence/study-snapshot-2026-12-11-p2282/`,
  `docs/evidence/study-snapshot-2026-12-10-p2142/`,
  `docs/evidence/study-snapshot-2026-12-10-p2126/`,
  `docs/evidence/study-snapshot-2026-12-10-p2033/` and `docs/evidence/study-snapshot-2026-12-10/`).
- The units that built the layer: #216 (the rigour layer), #81/T9 (the ADM capability), #82/T10
  (tranches and benefits), #84/T11 (metrics, metering and maturity), #302 (closure gate), #303
  (retirement path), and the deepening units #1590–#1594.
