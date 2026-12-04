# Asset authoring — the lane register and the unit template

**The lane.** Every live project that carries an approved diagram row gets one unit that turns
its diagrams from prose rows with empty metadata into model-backed artefacts: a profile-legal
model, a published revision, a deterministic render attached to the row, typed entries, links and
a distinct approver's signature. UML is used where the subject is software structure or behaviour;
BPMN where it is a real business process. The source of record is
`docs/architecture/<project-key>/`; the live rows are the record; a re-run is a no-op.

**One unit per project.** The register below is generated from the record pack by
`python3 scripts/model-artefacts.py --inventory` (re-run it after a publish; the table follows the
live rows). Order: the pilot T19F first (all three notations on an active project), then the game
project GEMBA-WALK, then the active projects, then the closed ones in programme order. A unit
files its GitHub issue when it starts (the queue already carries other work); the register is the
split, not a claim.

**Per unit, the acceptance is the same.**

- The canonical source passes `python3 scripts/model-artefacts.py --check --project <KEY>` offline
  (profile kinds, endpoint rules, a viewpoint or a legal UML family, unique authoring keys).
- Each artefact's row carries `document_id`, `meta.viewpoint`, `meta.building_block`,
  `meta.model_id`, `meta.view_id`, `meta.graph_hash`, `meta.render_sha256`, non-empty entries and
  its links. The validation hash, the publish `content_hash` and the render `graph_hash` are the
  same value; `render.content_sha256` is `meta.render_sha256`.
- A render is byte-backed and published: `documents.create` stores the bytes, then
  `documents.request_publish` → `documents.publish` makes the render a public output. The design
  pack lists it and serves its bytes at `attachment-<id>` (PNG/JPEG embedded, SVG/PDF downloads);
  the artefact's metadata and entries remain the public record alongside the image.
- An approved row is never edited: `architecture.artifacts_supersede` writes the next draft, which
  is updated, re-rendered, re-linked and approved by the tenant's `conveyor-approver` seat under
  its published standing delegation — never the author.
- A BPMN unit additionally ingests the process, validates it, reviews the source, publishes the
  procedure behind the human `procedures.publish` gate, and bridges to `process_flow` with a
  step table and `meta.renderer = "none"` (no BPMN-to-image renderer exists).
- The transport is the operator path in `scripts/programme-record.py` (the pod's
  `conveyor admin action invoke`); the machine channel does not grant the model or procedure
  family, and `documents.create` needs the pod's object storage. The render's
  `documents.request_publish`/`documents.publish` travel on the same operator path.

**The unit template.** One user story — *As a conveyor delivery architect, I want <project>'s
diagram rows recorded as validated, rendered, model-backed artefacts, so that the architecture
record is a real model-and-render instead of prose with empty metadata* — with a part per
notation and a scenario per piece of evidence: the offline check, the idempotent second apply
(`writes: 0`), the hash chain (`models.validate` → `models.publish` → `models.render`), the
entries/links, the supersede of the prior prose row, and — where a process exists — the reviewed
procedure and its step table. The DoD is one row per scenario, each naming the live read-back and
the command that re-runs it.

**The lifecycle a unit drives** (`architecture.profile_get` first, never a hardcoded type id):
`models.create` (or reuse), `model_elements.create`, `model_relationships.create`,
`model_views.create`, `view_objects.create`, `view_connections.create`, `models.validate`,
`models.publish`, `models.render`, `documents.create`, `architecture.artifacts_create` (or
`architecture.artifacts_supersede` then `architecture.artifacts_update`),
`architecture.artifacts_link`, `architecture.artifacts_approve`.


## The register

<!-- register:generated -->

Generated from the record pack at 2026-12-04T06:10:47.825293+00:00 by `scripts/model-artefacts.py --coverage --report`. One row is one unit: the project's approved diagram keys become model-backed artefacts (ArchiMate, plus UML/BPMN where the design names a use-case or process subject). Order: the pilot (T19F), the game project (GEMBA-WALK), the active projects, then the closed ones in programme order.

**Approved diagrams: 128 typed in place (+2 project-less) — 128 backed in the pack, 128 satisfied (backed or authored+evidenced), 0 outstanding; 0 legacy null-type.** Projects: 52 (0 with work outstanding); 51 authored, 51 evidenced; 51 with a recorded determination (0 missing).

| # | Project | Status | Project id | Approved diagram keys | Authored | Evidenced | Backed (pack) | Determination |
|---|---|---|---|---|---|---|---|---|
| 1 | T19F — Decision-forum governance (follow-on) | active | `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` | business_capability_map, business_use_case, process_flow, solution_concept | 4/4 | yes | 4/4 | uml: required (business_use_case); bpmn: required (process_flow) |
| 2 | GEMBA-WALK — The Gemba Walk — a separate game-style client | active | `01a21af4-f064-79b3-b302-7d9d81f9d072` | business_capability_map, principle_derivation, principle_realization, solution_concept | 4/4 | yes | 4/4 | uml: not required; bpmn: not required |
| 3 | PLATFORM — CI, runners and platform | active | `01a1d039-0d39-79ce-84b6-1173b94bc67f` | benefits_diagram, business_capability_map, project_context_diagram, solution_concept | 4/4 | yes | 4/4 | uml: not required; bpmn: not required |
| 4 | S05 — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE | active | `01a1d039-0d29-796d-967b-1e819a4dd40a` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 5 | S06 — Control plane — claims, runs, approvals, andon, comms and notifications | active | `01a1d039-0d2a-7007-bcd8-29bb24f36b54` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 6 | S14 — Cutover — deploy, seed, rehearse, decommission fr / RM / Planka | active | `01a1d039-0d2f-75f2-a1fb-aa95893aa206` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 7 | S15 — Capability, knowledge and memory | active | `01a1d039-0d2f-7ca0-9d3d-534ca7d673fb` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 8 | S17 — Native benchmark harness | active | `01a1d039-0d30-794f-bd53-c72986b18e60` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 9 | S18 — Kata continuous improvement | active | `01a1d039-0d30-7f95-9d93-30eaabfec6da` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 10 | S19 — Eval builder | active | `01a1d039-0d31-77b6-80e2-1c7205d63f99` | business_capability_map, process_flow, solution_concept | 3/3 | yes | 3/3 | uml: not required; bpmn: required (process_flow) |
| 11 | S21 — Message construction (the compiled prompt) | active | `01a1d039-0d32-71f6-bad4-81493c102060` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 12 | T17 — Tenant asset authoring | active | `01a1d039-0d38-7db1-b685-d76bd4cebf47` | business_capability_map, process_flow, solution_concept | 3/3 | yes | 3/3 | uml: not required; bpmn: required (process_flow) |
| 13 | T18 — The real V2 UI | active | `01a20c80-b734-748a-b299-879ea19be681` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 14 | DESIGN-PUBLISH — Publish the SPEC_V2 studio design pack, live | closed | `01a1d039-0d39-7414-b43c-450de170ffe1` | benefits_diagram, business_capability_map, project_context_diagram, solution_concept | 4/4 | yes | 4/4 | uml: not required; bpmn: not required |
| 15 | P0 — Programme definition — vision, blueprint, plan and project briefs | closed | `01a1dcb8-d24b-76de-b901-56fd56e001bc` | benefits_diagram, business_capability_map, project_context_diagram, solution_concept | 4/4 | yes | 4/4 | uml: not required; bpmn: not required |
| 16 | S00 — Usage inventory → parity/parity.yaml | closed | `01a1d039-0d26-7573-9b0c-e0f60af92003` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 17 | S01 — UI spike — Leptos CSR vs Leptos SSR | closed | `01a1d039-0d27-724c-9bae-af96b2d926b1` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 18 | S02 — Skeleton — workspace, tenancy, auth, jobs, SSE | closed | `01a1d039-0d27-7b45-abb5-bf851a4c3d4a` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 19 | S03 — Domain and schema — aggregates, state machines, baseline domain migration | closed | `01a1d039-0d28-743b-86c7-0d0698ed69c1` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 20 | S04 — Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest | closed | `01a1d039-0d28-7eb6-a62a-f420e742595c` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 21 | S06a — mcp_server signed channel — both directions | archived | `01a1d039-0d2a-779c-8d89-3bc79003b513` | — (none) | — | — | — | missing |
| 22 | S06b — Agent direct interface — the conveyor's own MCP surface | closed | `01a1d039-0d2a-7ea9-b809-929452f221fd` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 23 | S06c — MCP tasks — a long-running project asks for input | closed | `01a1d039-0d2b-7542-9574-e961ffd1b597` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 24 | S06d — Interaction connector standard — web, Telegram, MCP first | closed | `01a1d039-0d2b-7b80-93fe-c1daf60c5c1f` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 25 | S07 — Requirements, catalogues, revisions, quality scoring, search | closed | `01a1d039-0d2c-7322-b2f9-4dd041153894` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 26 | S08 — Governance, modelling, render and export | closed | `01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 27 | S09 — Documents, repositories, secrets, workers UI, reports/metrics, billing display | closed | `01a1d039-0d2d-71f1-a403-c9abe52c1888` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 28 | S10 — Copilot / AG-UI — one action surface, proposals, conversations | closed | `01a1d039-0d2d-787e-853e-fef542ec8815` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 29 | S11 — Processes, steps and SOPs — executable documentation | closed | `01a1d039-0d2d-7ec6-aef0-4096ea66e7a4` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 30 | S12 — UI build-out | closed | `01a1d039-0d2e-7585-8cb4-ab197d2e6dab` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 31 | S13 — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored | closed | `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e` | business_capability_map, process_flow, solution_concept | 3/3 | yes | 3/3 | uml: not required; bpmn: required (process_flow) |
| 32 | S16 — Inference ledger and prompt audit | closed | `01a1d039-0d30-72a1-9bba-29fadf6170cf` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 33 | S20 — Eval hillclimb | closed | `01a1d039-0d31-7d0f-ab1f-16240952e223` | business_capability_map, process_flow, solution_concept | 3/3 | yes | 3/3 | uml: not required; bpmn: required (process_flow) |
| 34 | SPEC-V2 — SPEC V2 — the organisational operating model | closed | `01a1d039-0d39-7f3b-bd04-211f7dfe1e50` | benefits_diagram, business_capability_map, process_flow, project_context_diagram, solution_concept | 5/5 | yes | 5/5 | uml: not required; bpmn: required (process_flow) |
| 35 | T0 — Model and contracts | closed | `01a1d039-0d32-7734-98da-fb7f1e2386c7` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 36 | T1 — Plan spine | closed | `01a1d039-0d32-7c81-8365-371217d16ef7` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 37 | T10 — SAFe cadence and MSP tranches | closed | `01a1d039-0d36-70c1-a5e8-f50956c5e3f9` | business_capability_map, process_flow, solution_concept | 3/3 | yes | 3/3 | uml: not required; bpmn: required (process_flow) |
| 38 | T11 — Metrics, metering and maturity | closed | `01a1d039-0d36-782b-8b18-ff07a64dedbe` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 39 | T12 — One organisation loop | closed | `01a1d039-0d36-7de8-891c-4d3dcf110cf5` | business_capability_map, process_flow, solution_concept | 3/3 | yes | 3/3 | uml: not required; bpmn: required (process_flow) |
| 40 | T13 — Tool platform | closed | `01a1d039-0d37-730f-8f8a-2f50e5a0933d` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 41 | T14 — Estate toolkits | closed | `01a1d039-0d37-7896-adfb-fa7bd2279dfd` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 42 | T15 — Tool authoring and BYO | closed | `01a1d039-0d37-7f20-9959-979c31daeb5e` | business_capability_map, process_flow, solution_concept | 3/3 | yes | 3/3 | uml: not required; bpmn: required (process_flow) |
| 43 | T16 — SOP, RDF/OWL and process-document ingestion | closed | `01a1d039-0d38-76fb-9394-b75934d16fcd` | business_capability_map, process_flow, solution_concept | 3/3 | yes | 3/3 | uml: not required; bpmn: required (process_flow) |
| 44 | T19 — Decision forums (meetings) | closed | `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 45 | T2 — Decision ladder | closed | `01a1d039-0d33-7282-b7b0-6dde32c38ab1` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 46 | T3 — PM job | closed | `01a1d039-0d33-7915-8833-75f4dc31cc07` | business_capability_map, process_flow, solution_concept | 3/3 | yes | 3/3 | uml: not required; bpmn: required (process_flow) |
| 47 | T4 — Kanban coach | closed | `01a1d039-0d33-7e7e-890e-b437b0c78db9` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 48 | T5 — Kata | closed | `01a1d039-0d34-73db-975e-5d178d729cef` | business_capability_map, process_flow, solution_concept | 3/3 | yes | 3/3 | uml: not required; bpmn: required (process_flow) |
| 49 | T6 — Development project | closed | `01a1d039-0d34-7973-8989-0b83246fc888` | business_capability_map, process_flow, solution_concept | 3/3 | yes | 3/3 | uml: not required; bpmn: required (process_flow) |
| 50 | T7 — Operations | closed | `01a1d039-0d34-7f89-a0be-f3de3c9f540e` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 51 | T8 — Organisational memory | closed | `01a1d039-0d35-76bb-a22e-be49e3e95d16` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |
| 52 | T9 — TOGAF ADM capability | closed | `01a1d039-0d35-7bd1-945d-cea12c5dfd6d` | business_capability_map, solution_concept | 2/2 | yes | 2/2 | uml: not required; bpmn: not required |

### Anomalies — named, never silently skipped

**Null-type approved diagrams (0)** — no standard type, so no model can bind them; the typed duplicate on the same project carries the modelling obligation. Disposition: named to `programme-architect` (Unit 1).

| Row | Title | Project |
|---|---|---|

**Project-less approved diagrams (2)** — the harness is project-scoped, so these cannot be applied; named to `programme-architect` (Unit 1).

| Row | Title | Type |
|---|---|---|
| `01a2024b-0bc1-7f17-8b1a-d55fc47fcecd` | Principle derivation — benefits to principles | principle_derivation |
| `01a2024b-64c6-722f-9001-bd4ef1df6e49` | Principle realization — principles to the code and gates that enforce them | principle_realization |

**Projects with no approved diagrams (1):** S06a (archived).
