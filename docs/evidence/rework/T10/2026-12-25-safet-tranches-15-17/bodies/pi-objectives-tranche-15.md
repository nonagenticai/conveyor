# PI objectives - tranche-15

## Objectives

Tranche 15 (`01a249bc-72cf-700f-b323-eea5181a52b1`) is `authorised` (`authorised_at` `2026-12-15T10:53:46.08644+00:00`, `authorisation_review_id` `01a27956-49c7-70ef-96a9-f24b3e79e6a3`) and carries 14 projects - 12 active, 1 draft, 1 paused (computed from `programme.json` `projects` filtered to the tranche id). Its recorded exit criteria are: "M3, M4, M5 and M6 meet their BDD acceptance with published evidence; the review records continue, pause or stop".

Each objective is the recorded gate of one tranche-15 project, in outcome form:

- **O1 (`ASSET`).** Every register row resolves to governed outputs and no asset publishes itself.
- **O2 (`BLOG-PROGRAMME`).** The blog production seam publishes a commissioned article end to end.
- **O3 (`C1`).** A configuration change names its instrument, held-out case and noise band; adoption is a decision with before/after evidence.
- **O4 (`C2`).** Every catalogued table resolves to an owner, classification and retention class; every column has a definition; a lineage query returns the provenance path or names the missing edge; every roadmap unit is accepted through its own Gherkin scenarios.
- **O5 (`CONTENT`).** A tenant brief becomes a reviewed, evidence-backed, channel-neutral content package that passes deterministic checks and browser QA and is delivered through one governed path to its channel adapter.
- **O6 (`M3`).** A lead is a typed card with linked contact/company cards and a sales procedure runs end to end.
- **O7 (`M4`).** A campaign runs as an MSP programme with SAFe projects and measured pull-based content.
- **O8 (`M5A`).** Text, stills and audio content is authored through governed produce actions with review gates.
- **O9 (`M5B`).** Production QC, campaign performance and market/audience analysis report as governed documents.
- **O10 (`M5C`).** A review report and a redesign specification/mockup are produced as documents; nothing is deployed (D82).
- **O11 (`M5T`).** The M5T brief/spec is adopted and the registry and tools are green before closure.
- **O12 (`M5V`).** The M5V design is adopted and the multi-track NLE build is green before closure.
- **O13 (`M6`).** Reopened only on a measured M1 case; no default port of Twenty or growth (D4).
- **O14 (`M8`).** A strategy set carries positioning, ICP, personas, evidence-backed claims, messaging and brand identity as governed documents; every claim cites an approved source and a person approves every claim and the identity.

## Business value

All 28 tranche-15 WBS nodes record typed `business_value` 0 (sum 0; computed from `msp.json` `wbs_nodes` filtered to the 14 tranche-15 project ids), so the planned business value recorded for each objective is 0. The installed snapshot carries no `pi_objectives` row for tranche-15: `msp.json` `pi_objectives` holds 1 row (`T10-O1`, planned value 8), tied to the tranche-14 cadence `01a249e3-6a82-7eb5-842b-e5ad8fe30b63`. No figure is inferred beyond the recorded typed inputs.

## Measurement

Each objective is judged by the project gate stated under Objectives and the project's acceptance manifest `acceptance/programme/<KEY>.toml` (all 14 manifests exist for the 14 tranche-15 project keys). The installed snapshot records no demo credit for any of the 28 tranche-15 WBS nodes (`msp.json` `demo_credits` filtered to those node ids = 0 rows), so no deliverable is demo-credited until an accepted deliverable carries typed evidence. The tranche exit criteria require M3, M4, M5 and M6 to meet their BDD acceptance with published evidence and the review to record `continue`, `pause` or `stop`.

## Evidence

- Tranche 15 row `01a249bc-72cf-700f-b323-eea5181a52b1`: state `authorised`, `authorised_at` `2026-12-15T10:53:46.08644+00:00`, `authorisation_review_id` `01a27956-49c7-70ef-96a9-f24b3e79e6a3`, `baseline_ref` null, in `docs/design/data/msp.json`.
- Project rows (14): `ASSET` `01a27f47-42d7-70aa-8036-1f97a5933ebe` (active), `BLOG-PROGRAMME` `01a24d28-ff17-713e-9270-5e00b83ee86a` (draft), `C1` `01a27f47-3da5-794e-afe2-10fe9d88ae9e` (active), `C2` `01a289d0-adb4-79d1-b732-27a2ff7476d1` (active), `CONTENT` `01a289d0-b16c-77b5-adc0-faad7e8b5ead` (active), `M3` `01a27f47-2843-770b-80e2-0e4821115c34` (active), `M4` `01a27f47-2a50-7a33-bd8a-6cf5b3e444a8` (active), `M5A` `01a27f47-2d6d-7559-8c0e-9a1de884cc11` (active), `M5B` `01a27f47-3096-7487-bb12-46dc25901bdf` (active), `M5C` `01a27f47-32c3-7d99-ae9c-6cadb535e3b6` (active), `M5T` `01a27f47-2054-7c29-984c-b0de3731a89c` (active), `M5V` `01a27f47-22d3-7b9d-a733-ef2cc91a9149` (active), `M6` `01a27f47-34e3-7784-8844-d093820ed121` (paused), `M8` `01a27f47-395f-77ae-96d6-4c2acfed80ca` (active).
- WBS nodes and states: `msp.json` `wbs_nodes`; 28 rows (19 `milestone`, 9 `phase`), all `open`, filtered to the 14 project ids; 0 `project_baselines` rows for those ids.
- Published PI plan for this tranche: document `01a28060-7448-71fe-b38f-a960c797eea9`, category `pi-plan`, unit `tranche-15`, published `2026-12-16T19:42:30.894189+00:00` (`docs/design/data/artefacts.json`).
- No `pi-objectives` document for tranche-15 is recorded in the installed snapshot (`artefacts.json` `documents` filtered to category `pi-objectives`, unit `tranche-15` = 0 rows). No `tranche_reviews` row and no `cadences` row with `meta.tranche_number` 15 is recorded (both filters = 0 rows).
- Audit issue #2890 (T10 SAFe cadence and MSP tranches); packages `pi_objectives_missing:tranche-15`, `pi_cadence_missing:tranche-15`, `backlog_refinement_missing:tranche-15`; acceptance `acceptance/programme/T10.toml`.

## Risks

- `BLOG-PROGRAMME` is `draft` and carries 11 open WBS rows (9 phases, 2 milestones); `M6` is `paused`.
- 18 open `blocks` dependency edges enter the tranche-15 projects from outside the tranche (M0, M1, M2, T9, T11, T17) and 5 further open edges leave M3, M4, M5A, M5B and M5C into M7 in tranche-16 (computed from `msp.json` `project_dependencies`: 23 edges touch the 14 project ids, 18 incoming).
- `ASSET`, `C2` and `CONTENT` carry 0 WBS rows in the installed snapshot.
- No `tranche_reviews` row and no `project_baselines` row exists for this tranche's 14 projects in the installed snapshot (0 rows each).

## Links

- PI plan: `01a28060-7448-71fe-b38f-a960c797eea9` (PI Plan - tranche-15, published 2026-12-16).
- Programme project `P0` `01a1dcb8-d24b-76de-b901-56fd56e001bc`; tranche 15 `01a249bc-72cf-700f-b323-eea5181a52b1`.
- Acceptance: `acceptance/programme/T10.toml`; evidence `docs/evidence/rework/T10/`.
