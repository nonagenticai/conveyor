# DRAFT — Table C strategy artefacts (owner-decided 2026-12-19)

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3116 ·
**Status:** **DRAFT package content, authored 2026-12-21** from the Table C dispositions the
owner adopted on 2026-12-19 (`DECISION-REGISTER.md` §2b; `03-sources/06-framework-application.md`
Table C; decision date and adoption date 2026-12-19). This is **not a published
`architecture_artifact`**: no `content_hash`, no `model_id`, no `view_id`, no `graph_hash`, no
`render_sha256`, no database row, no new table, no new migration, no new `artifact_type` row and
no live `models.*` / `architecture.artifacts_*` call. This slice authors the adopted Table C
concepts as package content; the schema and the profile are unchanged.

**Scope boundary.** These artefacts are authored as strategy and reference content only. They do
not adopt external content beyond reference and do not change the `C-01…C-22` capability
vocabulary (the decided catalogue; `00-decisions/02-capability-catalogue-decision.md` §3).
They also do not govern the TOGAF standard's own evolution (The Open Group Architecture Forum and
how TOGAF's own artefacts change): conveyor implements the ADM and governance for the
enterprise's own architecture records only — the absence of a standard-evolution mechanism is
expected scope, not a gap.

**Tags.** **`[S]`** = stated in a cited package source; **`[T]`** = standard framework template
slot, where the package source names the technique only and does not transcribe its detail (the
slot carries no invented conveyor content); **`[N]`** = authored workshop candidate (new framing,
not a source claim); **`GAP`** = not evidenced in the package sources.

**Sources.** `03-sources/01-deck-togaf-adm-non-agentic.md` (deck 1, slides 52–56) and
`03-sources/02-deck-adm-applied-architecture-capability.md` (deck 2, slides 52–56) with the
originals in `04-originals/`; `03-sources/03-articles-digest.md` §3, §4, §5, §6, §7, §8;
`DECISION-REGISTER.md` §2b; `03-sources/06-framework-application.md` Table C;
`BUSINESS-ARCHITECTURE.md` §1–§2, §13; `05-model/README.md`.

**Output-standard mapping (added 2026-12-22).** The seven strategic-artefact categories this page
grounds were added to `seed/output-standard.json` on 2026-12-22 as grounded templates (categories
and templates only; `due: false`; no live rows, no approvals): `business-model-canvas` (§1),
`target-operating-model` and `go-to-market` (`BUSINESS-ARCHITECTURE.md` §2; Workshop 2 in §3),
`three-horizon-planning` (§2.1), `enterprise-continuum` (§4), `swot-balanced-scorecard`
(§2.2–§2.3) and `strategic-workshop-sequence` (§3). The templates cite the authored cells and
keep every unanswered horizon cell, SWOT slot, Balanced Scorecard target and workshop field as
explicit GAP; the LMA-AS-1 recorded gap (#3116 Table C) is closed. TC-GAP-09 (live publication)
stays open.

**Content recorded (2027-01-02).** The canvas blocks, the horizon cells, the SWOT fields and the
scorecard perspectives now have content in `docs/architecture/programme/strategy/`: `business-model-canvas.md`, `three-horizon-planning.md` and `swot-balanced-scorecard.md`. Every statement there
names its source; a field without a source names an open question for the owner (`SQ-1` horizons 2
and 3 and the department strategies, `SQ-2` revenue). The rule is checked by
`scripts/strategy-artefacts.py --check`. The tables below point to that content and do not repeat it.

## 0. Authored artefacts — counts

| Part | Scenario | Authored artefact | Counts |
|---|---|---|---|
| Part 1 | `TABC.1` | Business Model Canvas by planning horizon (§1) | 3 canvases (`H1`, `H2`, `H3`), 9 Canvas blocks, 9 slide prompts |
| Part 2 | `TABC.2` | Three-horizon planning, SWOT and Balanced Scorecard (§2) | 3 horizons, 2 horizon columns; 4 SWOT template slots; 4 Balanced Scorecard template perspectives |
| Part 3 | `TABC.3` | Strategic-workshop sequence (§3) | 4 inputs, 3 workshops, 3 items per workshop, 1 cross-workshop rule |
| Part 4 | `TABC.4` | Enterprise Continuum and industry capability templates (§4) | 3 Continuum levels, 3 ArchiMate approaches, 2 industry template references, 5 capability-identification steps |

**Remaining gaps:** 9 (`TC-GAP-01…TC-GAP-09`, §5). No horizon cell, SWOT slot, Balanced Scorecard
target or external template entry is filled without a source.

---

## 1. Business Model Canvas by planning horizon (Part 1 — `TABC.1`)

**Owner decision.** Table C row "Business Model Canvas by planning horizon (D1 S55; D2 S55;
articles §4)": **ADOPTED** — author the Business Model Canvas by planning horizon as a follow-up
(`DECISION-REGISTER.md` §2b; `03-sources/06-framework-application.md` Table C).

**Source.** Deck 1 slide 54 (three-horizon planning) and slide 55 (Business Model Canvas by
horizon); deck 2 slides 54–55 (the same slides); both originals in `04-originals/` (slide 55
shapes, nine Canvas boxes); slide 55 note; articles §3 (a Business Model Canvas built on
ArchiMate, each Canvas element labelled with the ArchiMate element type used) and §4 (the
"(Key) Activities" box recommendation; the ArchiMate model as backend capturing BMC and
Capability Map concepts). Owner clarification R-05 (`DECISION-REGISTER.md` §1a): the ArchiMate
`value_stream` element is the enterprise/domain value stream related to the Business Model
Canvas.

### 1.1 One canvas per planning horizon `[S]`

Slide 55 note: **"Use one canvas for each planning horizon."** The three canvases are the three
horizons of slide 54; the Business Model Canvas spans Workshops 1 and 2 (slide 53).

| Canvas | Planning horizon (slide 54) | Shared strategy | Department strategy |
|---|---|---|---|
| `H1` | Horizon 1 — Improvements to the current situation | recorded in `three-horizon-planning.md` | open question `SQ-1` |
| `H2` | Horizon 2 — Renewal and new business | open question `SQ-1` | open question `SQ-1` |
| `H3` | Horizon 3 — Innovation and future developments | open question `SQ-1` | open question `SQ-1` |

The horizon labels and the two column headings (`Shared strategy`, `Department strategy`) are
`[S]` from slide 54; every body cell is blank in the deck (`04-originals/` slide 54 table). The
recorded cell comes from the programme's own sources, not from the deck (TC-GAP-01).

### 1.2 The nine Canvas building blocks `[S]`

Slide 55 (both decks and originals) names the nine blocks; the slide 55 note names the prompts.
Each canvas (`H1`, `H2`, `H3`) carries all nine blocks — 3 canvases × 9 blocks = 27 cells.

| # | Block key | Canvas building block (slide 55) | Source prompt (slide 55 note) | ArchiMate anchor |
|---:|---|---|---|---|
| 1 | `key_partners` | Key partners | partners and suppliers | GAP — no canvas-to-element mapping transcribed (TC-GAP-02) |
| 2 | `key_activities` | Key activities | activities | **`capability`** — articles §4: in the "(Key) Activities" box put the key capabilities needed for the business model instead of operational activities |
| 3 | `value_propositions` | Value propositions | value | GAP — articles §6 maps BIZBOK Value Proposition → `Value`; `value` is not a conveyor profile kind (see TC-GAP-02) |
| 4 | `customer_relationships` | Customer relationships | relationships | GAP — no canvas-to-element mapping transcribed (TC-GAP-02) |
| 5 | `customer_segments` | Customer segments | customer segments | GAP — no canvas-to-element mapping transcribed (TC-GAP-02) |
| 6 | `key_resources` | Key resources | resources | GAP — articles §4 links capability → ArchiMate `resource`; no canvas-to-element label is transcribed (TC-GAP-02) |
| 7 | `channels` | Channels | channels | GAP — no canvas-to-element mapping transcribed (TC-GAP-02) |
| 8 | `cost_structure` | Cost structure | cost structure | GAP — no canvas-to-element mapping transcribed (TC-GAP-02) |
| 9 | `revenue_streams` | Revenue streams | revenue streams | GAP — no canvas-to-element mapping transcribed (TC-GAP-02) |

Articles §3 records that the worked-example Canvas labels every Canvas element with the ArchiMate
element type used, and that other mappings between ArchiMate concepts and Canvas elements are
possible; the label table sits in an article figure and is not transcribed in the readable text,
so only the `key_activities` → `capability` recommendation is stated as an anchor (TC-GAP-02).

### 1.3 Canvas cells — no invented content

The horizon 1 canvas in `business-model-canvas.md` holds what the sources state about the business as it is today. No
source assigns content to horizon 2 or 3; those cells ask `SQ-1`. The table below is the list of
source inputs of 2026-12-21, recorded then as **`[N]` candidates only**:

| Block key | Source-stated conveyor input (not horizon-allocated) | Source | Status |
|---|---|---|---|
| `key_activities` | capabilities `C-01…C-22` (22 defined / 21 active, `C-11` deferred) and the canonical capability catalogue | `00-decisions/02-capability-catalogue-decision.md` §3; articles §4 | `[N]` candidate — horizon and cell content GAP |
| `value_propositions` | "Carry strategy → completed work package on positions, gates, baselines and evidence; measure benefits against frozen baselines; run the CMMI-5 improvement loop standing" | `BUSINESS-ARCHITECTURE.md` §2 | `[S]` source-stated value proposition `[N]` candidate |
| `customer_segments` | tenants `nonagentic` (software), `AHTAPol` (health-technology-assessment), `w2v` (media); product applications conveyor, merqi.nl, raisemytickets.com, w2v media estate | `BUSINESS-ARCHITECTURE.md` §2 | `[S]` source-stated consumers `[N]` candidate |
| `channels` | exactly three surfaces: Leptos web UI (`apps/web`), Bevy game UI / Gemba Walk client (`apps/walk`), MCP (`/mcp`) | `BUSINESS-ARCHITECTURE.md` §2; `SPEC V2 §0.3` | `[S]` source-stated channels `[N]` candidate |
| `cost_structure` | GAP — the commercial model (price, revenue, unit cost) is not stated as a business model in the sources | `BUSINESS-ARCHITECTURE.md` §2 commercial-model row | GAP |
| `revenue_streams` | GAP — the commercial model (price, revenue, unit cost) is not stated as a business model in the sources | `BUSINESS-ARCHITECTURE.md` §2 commercial-model row | GAP |

**Canvas invariants.** One canvas per horizon (`H1`, `H2`, `H3`); nine blocks per canvas; the
Business Model Canvas spans Workshops 1 and 2; `key_activities` anchors the key capabilities
(articles §4); a cell has sourced content or names an open question.

---

## 2. Three-horizon planning, SWOT and Balanced Scorecard (Part 2 — `TABC.2`)

**Owner decision.** Table C rows "Three-horizon planning (D1 S54; D2 S54)" and "SWOT and
Balanced Scorecard (articles §3)": **ADOPTED** as follow-ups (`DECISION-REGISTER.md` §2b;
`03-sources/06-framework-application.md` Table C).

### 2.1 Three-horizon planning `[S]`

Source: deck 1 slide 54 and deck 2 slide 54 (`04-originals/` slide 54 table). The deck table
carries the three horizons and the two strategy columns; every body cell is blank.

| Horizon | Planning horizon (slide 54) | Shared strategy | Department strategy |
|---|---|---|---|
| `H1` | Horizon 1 — Improvements to the current situation | recorded in `three-horizon-planning.md` | open question `SQ-1` |
| `H2` | Horizon 2 — Renewal and new business | open question `SQ-1` | open question `SQ-1` |
| `H3` | Horizon 3 — Innovation and future developments | open question `SQ-1` | open question `SQ-1` |

The package's tranches and the canonical units' waves 1–4 (`UNITS.md` §3) are delivery
sequencing, not three-horizon content; no source maps a tranche or wave to `H1`/`H2`/`H3`, so no
such mapping is authored (TC-GAP-01). The horizon table is the same table the canvases use (§1.1).

### 2.2 SWOT analysis artefact `[T]`

**Source.** Articles §3: the starting point is strategic direction expressed in envisaged
business models (e.g. Business Model Canvas) together with assessments such as Balanced
Scorecards, SWOT analyses, and scenario analyses. The package's Motivation assessment inventory
is `AS-01…AS-08` (`01-prior/02-strategy-motivation-analysis.md` §3.3); none of the eight is a
SWOT assessment — no SWOT content is recorded in the package sources (TC-GAP-03).

**Template.** Standard SWOT fields (`[T]` template slots — the package source names "SWOT
analyses" only; it does not enumerate the fields; the content is in `swot-balanced-scorecard.md`):

| Template slot | Standard field `[T]` | Conveyor content | ArchiMate anchor |
|---|---|---|---|
| 1 | Strengths | recorded in `swot-balanced-scorecard.md` | `assessment` (Motivation) is the profile kind for assessments; no SWOT `assessment` element exists in `AS-01…AS-08` |
| 2 | Weaknesses | recorded in `swot-balanced-scorecard.md` | `assessment` (Motivation) — no element |
| 3 | Opportunities | recorded in `swot-balanced-scorecard.md` | `assessment` (Motivation) — no element |
| 4 | Threats | recorded in `swot-balanced-scorecard.md` | `assessment` (Motivation) — no element |

The companion assessment named in the same source sentence, **scenario analyses**, is recorded
the same way: named by articles §3, no conveyor content in the package sources (GAP; no template
structure is stated in the source).

### 2.3 Balanced Scorecard artefact `[T]`

**Source.** Articles §3 names Balanced Scorecards as one of the assessments that, with envisaged
business models, form the starting point of business architecture. The readable source gives no
further definition, perspectives or measures (TC-GAP-04).

**Template.** Standard Balanced Scorecard perspectives (`[T]` template slots — the package
source names "Balanced Scorecards" only; it does not enumerate the perspectives; the content is in
`swot-balanced-scorecard.md`, with a target only where the owner accepted one):

| Template slot | Standard perspective `[T]` | Conveyor content / target | Status |
|---|---|---|---|
| 1 | Financial | recorded in `swot-balanced-scorecard.md` | recorded |
| 2 | Customer | recorded in `swot-balanced-scorecard.md` | recorded |
| 3 | Internal business processes | recorded in `swot-balanced-scorecard.md` | recorded |
| 4 | Learning and growth | recorded in `swot-balanced-scorecard.md` | recorded |

The architecture KPI/measure set (indicator, frequency, method, target) is a separate adopted
follow-up under `P-BA-05` (#3121); no target is invented here (`BUSINESS-ARCHITECTURE.md` §13;
`05-model/README.md` gap list). No ArchiMate kind is named for the Scorecard by the sources: the
package goals `GO-01…GO-12` and outcomes (`OUT-CATALOGUE.md`) are the motivation layer a future
assignment could use, but no source states the mapping (GAP).

---

## 3. Strategic-workshop sequence (Part 3 — `TABC.3`)

**Owner decision.** Table C row "Strategic-workshop sequence (D1 S52–S56; D2 S52–S56)":
**ADOPTED** — author the workshop sequence as a follow-up (`DECISION-REGISTER.md` §2b;
`03-sources/06-framework-application.md` Table C; original reason: "A facilitated exercise, not a
decision artefact; notes blank in the deck").

**Source.** Deck 1 slides 52–56 and deck 2 slides 52–56, with the originals in `04-originals/`
(slides 52–56). The sequence is authored as a facilitated workshop sequence artefact: inputs,
three workshops with their items, the cross-workshop rule, and the source-stated blank notes.

### 3.1 Workshop sequence `[S]`

| Stage | Items | Source |
|---|---|---|
| Inputs | Ambition; Vision; Public policy; Market | slides 53 (both decks and originals) |
| Workshop 1 | Three horizons; Business Model Canvas; Power grid | slides 53 |
| Workshop 2 | Business Model Canvas; Target operating model; Business blueprint | slides 53 |
| Workshop 3 | Adaptive architecture; Value stream map; Capability map | slides 53 |
| Rule | The Business Model Canvas spans Workshops 1 and 2. | slides 53 |
| Notes | blank — slide 56 "Workshop notes" carries no content | slides 56; note text is the style reference only |

**Transcript ordering note.** The deck 1 transcript (`03-sources/01-deck-…` slide 53) prints the
items in shape order, which interleaves the columns; the grouping above follows the on-slide
column geometry. The originals confirm it: in both
`04-originals/TOGAF-ADM-Non-Agentic-English-Reviewed.pptx` and
`04-originals/ADM-Applied-on-Architecture-Capability.pptx` slide 53 the shapes sit in four
columns — Inputs (x = 685800), Workshop 1 (x = 3448050), Workshop 2 (x = 6210300), Workshop 3
(x = 8972550) — matching the deck 2 transcript order. The two decks carry the same slide 53.

**Facilitation fields.** Workshop duration, facilitator role, attendees, entry/exit criteria and
outputs are not in the sources: slide 56 (workshop notes) is blank and Table C records "notes
blank in the deck". They stay GAP and are not invented (TC-GAP-05).

### 3.2 Workshop artefacts linked to other Table C artefacts

- Workshop 1 carries **Three horizons** (§2.1) and the **Business Model Canvas** (`H1`…`H3`, §1).
- Workshop 2 carries the **Business Model Canvas** again — the canvas spans Workshops 1 and 2.
- Workshop 1 carries the **Power grid**; articles §3 describes a Stakeholder Power Grid as
  stakeholder elements with influence arrows to a goal — a worked-example mapping, not a
  conveyor instance (GAP; no conveyor power grid is authored).
- Workshop 3 carries the **Value stream map** and **Capability map**; the package carries value
  streams `VS-01…VS-03` with stages `ST-01…ST-14` and the capability catalogue `C-01…C-22`, but
  no source assigns a specific workshop output to them (GAP; not invented).

---

## 4. Enterprise Continuum and industry capability templates (Part 4 — `TABC.4`)

**Owner decision.** Table C rows "Enterprise Continuum: ABB, SBB, deployed solutions (articles
§7)" and "Industry capability templates — BIAN, Business Architecture Guild (articles §5)":
**ADOPTED** as reference/templates in the follow-up (`DECISION-REGISTER.md` §2b;
`03-sources/06-framework-application.md` Table C).

### 4.1 Enterprise Continuum — ABB, SBB, deployed solutions `[S]`

**Source.** Articles §7 (Using ArchiMate to Visualize the TOGAF Enterprise Continuum). TOGAF
provides the ADM and a classification scheme; ArchiMate supplies the modelling notation. The
article distinguishes **three** levels — Architecture Building Blocks (ABBs), Solution Building
Blocks (SBBs) and deployed solutions — and focuses on ABB and SBB rather than deployed
solutions. The ABB/SBB distinction compares to TOGAF's logical-versus-physical application
distinction; ArchiMate 3.0 §3.6 notes that at the enterprise-architecture abstraction level
types and exemplars are more commonly modelled than instances. The article explicitly does not use "plateaus" for this distinction.

| Continuum level | Source-stated meaning | Conveyor carrier | Status |
|---|---|---|---|
| Architecture Building Block (ABB) | logical/architecture level; compared to TOGAF's logical application distinction | reference level; modelled only through the approaches below — no conveyor instance authored | DRAFT reference |
| Solution Building Block (SBB) | physical/solution level; compared to TOGAF's physical application distinction | reference level; modelled only through the approaches below — no conveyor instance authored | DRAFT reference |
| Deployed solutions | the third continuum level; the readable article focuses on ABB/SBB rather than deployed solutions and promises a final article connecting approach 1 to deployed solutions | none — modelling approach not stated in the readable sources | GAP (TC-GAP-06) |

**Plateaus are a separate abstraction.** The Enterprise Continuum levels are ABB, SBB and
deployed solutions, not plateaus (articles §7; cross-source theme in `03-sources/03-articles-digest.md`);
plateaus are the Implementation & Migration construct adopted separately (Table B #7; `plateau`
profile extension in `docs/architecture/conveyor-plateau/`). The two abstractions are not merged.

### 4.2 Three ArchiMate approaches to the ABB/SBB continuum `[S]`

Articles §7 (illustrated through the application layer) gives three approaches. The profile
column checks the approach against the conveyor `conveyor-archimate-3.2-v1` profile
(`crates/domain/src/profile/archimate.rs`: 61 element kinds, 11 relationship kinds; Application
layer kinds `application_component`, `application_service`, `application_interface`,
`data_object`, `application_collaboration`, `application_function`, `application_interaction`,
`application_process`, `application_event`).

| # | Approach | How ABB/SBB are modelled (articles §7) | Conveyor profile fit |
|---:|---|---|---|
| 1 | New architectures | a physical `application_component` representing the SBB is **assigned** to a logical `application_component` representing the ABB, modelled as an `application_function` (the behaviour column); extendable with `application_service` reflecting architecture-context requirements (functions realize the services; functions grouped into the logical component by composition); suits new project/programme architectures | **profile-compatible since 2026-12-22** — `application_function` is now a profile kind (TC-GAP-07 closed by the 29-kind deferral lift); `application_component`, `application_service`, `assignment`, `realization` and `composition` exist |
| 2 | An additional layer | the logical `application_component` is realized by physical application components modelled as `artifact` (Technology layer); reserves the Application layer for logical and the Technology layer for physical architecture; the author is not enthusiastic (artifacts typically represent files such as `.exe` or `.jar`) and recommends combining it with the other approaches to show which files realize described components and where they are deployed | **profile-compatible** — `application_component`, `artifact` (Technology) and `realization` are profile kinds/relationships |
| 3 | Separate models | logical and physical applications are both modelled as `application_component`, understood as two specializations of the application component; used in the Open Group IT4IT reference model; useful for wholly separate logical/ABB and physical/SBB models; a reference architecture may use one umbrella "business applications" element | **profile-compatible** — `application_component` and `specialization` are profile kinds/relationships (specialization is same-layer) |

**Conclusion (articles §7).** The three approaches are options; because ArchiMate is a framework,
practitioners use what is useful for their situation. No package decision selects one approach
for conveyor, so the choice stays open (GAP; not invented). The article's promised final
installment on deployed solutions is not in the sources (TC-GAP-06).

**Carrier.** Table C's original reason records that the continuum has no mapping to the profile
kinds/relationships and that `architecture_artifact` rows carry deliverables instead; this
artefact is a reference table only — no new table, no new profile kind, no new
`architecture_artifact` row.

### 4.3 Industry capability templates `[S]` (reference only)

**Source.** Articles §5 (Business Capabilities Guide), five-step method step 2: "generic and
industry-specific templates exist (BIAN for banking; Business Architecture Guild)". Table C:
external reference libraries; the `C-01…C-22` catalogue is the decided vocabulary; **ADOPTED**
as reference/templates.

| Reference | Source-stated type | Source | Status |
|---|---|---|---|
| BIAN | industry capability template for banking | articles §5 step 2 | **reference only** — no BIAN content is copied; no package tenant is a bank (`nonagentic` software, `AHTAPol` health-technology-assessment, `w2v` media; `BUSINESS-ARCHITECTURE.md` §2) — no application authored (TC-GAP-08) |
| Business Architecture Guild | generic and industry capability templates | articles §5 step 2 | **reference only** — no template content is copied; no mapping to `C-01…C-22` is stated in the sources — GAP (TC-GAP-08) |

**Five-step capability identification method (articles §5):**

| Step | Practice (articles §5) |
|---:|---|
| 1 | Define the scope — understand the organization's direction and executive strategic goals; use the business motivation model (mission, vision, strategy, tactics, objectives, goals); work with business leaders |
| 2 | Identify capabilities — meet business leaders to agree the detail level and decompose into sub-capabilities; **generic and industry-specific templates exist (BIAN for banking; Business Architecture Guild)**; review with leaders and establish a regular review process |
| 3 | Organize into levels — connect applications to capabilities and analyse; impact analysis from technology components up to business objectives; indicators such as application lifecycle and business criticality support portfolio decisions |
| 4 | Validate with business owners — connect capabilities to customer experience; work with value-stream and product/marketing owners and customer journey maps |
| 5 | Link supporting applications — assess capabilities by priority, complexity and efficiency; identify projects that create or transform capabilities; place them on a strategic roadmap and share it across the organization |

**Boundary.** The `C-01…C-22` catalogue (21 active, `C-11` deferred; 7 L1 domains) is the decided
capability vocabulary (`DECISION-REGISTER.md` R-04, R-11; `00-decisions/02-…` §3). The industry
templates are reference libraries only: no external capability definition is adopted, no external
id is mapped to a `C-NN`, and the vocabulary does not change (issue #3116 Out of scope).

---

## 5. Gap register and verification

| Gap | Artefact | What is missing | Why it stays a gap |
|---|---|---|---|
| TC-GAP-01 | `TABC.1`, `TABC.2` | horizon canvas cells and shared/department strategy cells | horizon 1 recorded 2027-01-02, except the department strategy; horizons 2 and 3 are open question `SQ-1`, because no source assigns a plan to them |
| TC-GAP-02 | `TABC.1` | Canvas-block → ArchiMate element mapping for 8 of 9 blocks | articles §3 says the Canvas is built on ArchiMate with element labels and other mappings are possible; the label figure is not transcribed in the readable text; only `key_activities` → `capability` is stated (articles §4) |
| TC-GAP-03 | `TABC.2` | SWOT content and detailed structure; scenario analysis content | SWOT content recorded 2027-01-02; no scenario analysis has been made |
| TC-GAP-04 | `TABC.2` | Balanced Scorecard perspectives, measures and targets for conveyor | perspectives, measures and accepted targets recorded 2027-01-02; the architecture maturity targets wait for the Board; the KPI/measure set is the separate `P-BA-05` follow-up (#3121) |
| TC-GAP-05 | `TABC.3` | workshop duration, facilitator, attendees, entry/exit criteria, outputs | slide 56 "Workshop notes" is blank; Table C records notes blank in the deck |
| TC-GAP-06 | `TABC.4` | modelling approach for deployed solutions | articles §7 focuses on ABB/SBB and promises a final article on deployed solutions not present in the sources |
| TC-GAP-07 | `TABC.4` | approach 1 needs an `application_function` kind | closed 2026-12-22: `application_function` is an Application-layer kind of the 61-kind profile (`crates/domain/src/profile/archimate.rs`) |
| TC-GAP-08 | `TABC.4` | BIAN / Business Architecture Guild template content and any mapping to `C-01…C-22` | reference-only adoption; no external content copied; no source mapping; no banking tenant |
| TC-GAP-09 | all | live `architecture_artifact` / model publication of these artefacts | package content only; no schema change, no migration, no `artifact_type` row, no live `models.*` / `architecture.artifacts_*` call |

**Verification (offline, no network, no database, no cargo compile):**

```sh
python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_strategy_artefacts.py
python3 docs/conveyor-strategy-architecture-2026-12-19/check_package.py
python3 scripts/strategy-artefacts.py --check
python3 -m unittest scripts/ci/tests/test_strategy_artefacts.py
```

`05-model/check_strategy_artefacts.py` checks this page's structure, counts and source citations;
`strategy-artefacts.py` checks the content, and its test breaks each rule once.
