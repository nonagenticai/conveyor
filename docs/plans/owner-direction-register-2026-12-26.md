---
document: owner-direction-register
title: Owner-direction register — owner additions after the programme start
version: 1
status: current
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: programme-governance
programme: conveyor buildout
related_project: P0
rationale: one governed register of every requirement or feature the owner added after the programme started, each dispositioned against the architecture and the programme plan so nothing is lost, duplicated or built out of sequence
---

# Owner-direction register — 2026-12-26

Phase A, unit A1 of the approved 2026-12-25 programme remediation plan. It is the input to the
architecture truth pass (A2) and the re-derived plan (A3): every owner direction that entered the
programme after its initial P0 definition is dispositioned here, once, with its source.

## 1. Method

**What counts as an owner direction.** A requirement, capability, scope change or governance
ruling the owner added after the programme start (P0 definition baseline, 2026-11-17): recorded in
an ADR, a decision record, a plan, a later-ask lane, or a session-record owner ruling.

**Sweep sources (measured 2026-12-26 at `origin/main@9226a38fe9`).**
- `seed/programme.json` diff: 48 projects at the 2026-11-18 baseline (`80010da5dd`) → 75 at
  `origin/main` — **27 project keys added, 0 removed**.
- `docs/decisions/` — 22 post-start ADRs: `0021`–`0042`.
- `docs/plans/` — the project plans and decision records of the added projects and later asks
  (`merqi/M0`–`M8`, `blog`, `maturity`, `content-production.md`, `asset-authoring*`,
  `web-presence.md`, `GEMBA-WALK.md`, `T18`/`T19`/`T19F`/`T20`, `SAFe-6.0-conformance.md`,
  `architecture/`, `architecture-buildout/`, `conveyor-strategy-architecture-2026-12-19/`).
- Later-ask lanes (open issues and PRs): `#3714`/`#3720`, `#3682`/`#3689`, `#3681`/`#3687`,
  `#3680`, `#3654`/`#3697`, `#3722`/`#2942`/`#3758`.
- Owner rulings recorded only in the session memory index (no in-tree decision document at the
  baseline); each is listed and marked **session record** so the record gap is visible.

**Disposition vocabulary (closed set).**
- `in-scope-architected` — inside a registered project's recorded scope and traced in the
  capability model (`docs/plans/architecture/capability-model.md` §2, §4).
- `in-scope-unarchitected` — inside a registered project, but not traced in the capability model
  (a gap for A2; no claim about proof — the nine-gate proof is Phase B's question).
- `new-requirement` — outside every registered project's recorded scope; needs an architecture
  change request (`CR-OD-nn`) and a plan placement in A2/A3.
- `supersedes` — replaces an earlier recorded direction or decision; the requirement cell names
  what it supersedes.
- `retire` — the owner direction withdraws or retires scope; the requirement cell names what it
  retires.

**Confirm column.** `-` means the disposition follows from the record; `owner` means it is a
judgement call queued for the owner in §3. `owner` rows are the only ones that may be overridden.

**Limits.** This register records dispositions from the record; it does not create live rows
(`architecture_requirement` / `architecture_change_request` / `programmes.*` writes are Phase A
change-control acts, A4). Benefit links are quoted from the 16 `seed/programme-definition.json`
links where they exist; `none recorded` is a measured gap, not an omission.

## 2. Register

| ID | Source | Requirement added | Disposition | Capability | Target project / WP | Benefit | Slot | Confirm |
|---|---|---|---|---|---|---|---|---|
| OD-01 | `docs/decisions/0021-gemba-walk-client.md`, `docs/decisions/0022-bevy-ecs-world-layer.md`, `docs/decisions/0023-gemba-walk-renderer.md`, `docs/decisions/0024-gemba-walk-host-and-identity.md`, `docs/decisions/0026-nine-floor-renderer.md`, `docs/decisions/0027-bevy-game-ui.md`, `docs/plans/GEMBA-WALK.md` | The Gemba Walk: a separate game-style client of the programme record (Bevy ECS world, nine-floor 3D renderer, own host identity and hostname) | in-scope-unarchitected | unmapped — pending A2 | GEMBA-WALK | none recorded — pending A2 | 0 -> pending A3 | decided |
| OD-02 | `docs/plans/T18-real-v2-ui.md` | The real V2 UI is the app, not the design pack | in-scope-architected | C-04 | T18 | B1 | 4 -> pending A3 | - |
| OD-03 | `docs/plans/T19-decision-forums.md`, `docs/plans/T19F-meeting-bindings.md` | Decision forums (meetings) and the forum-governance follow-on | in-scope-architected | C-05 | T19, T19F | B7 | 4 (T19) and 6 (T19F) -> pending A3 | - |
| OD-04 | `docs/decisions/0038-t20-org-charts-decision-record.md`, `docs/plans/T20-org-charts-and-chain-of-command.md` | Org charts, the chain of command and the RACI | in-scope-architected | C-06 | T20 | B7 | 10 -> pending A3 | - |
| OD-05 | `docs/plans/inception/agent-layer/2026-12-08-agent-layer-state.md` | Agent layer capability record | in-scope-architected | C-17 | A1 | B12 | 13 -> pending A3 | - |
| OD-06 | `docs/plans/asset-authoring-synthesis.md` | Asset-authoring register | in-scope-architected | C-12 | ASSET | none recorded — pending A2 | 15 -> pending A3 | - |
| OD-07 | `docs/decisions/0034-blog-programme-decision-record.md`, `docs/plans/blog/00-INDEX.md` | The conveyor-native blog programme | in-scope-architected | C-10, C-12 | BLOG-PROGRAMME | none recorded — pending A2 | 15 -> pending A3 | - |
| OD-08 | `docs/decisions/0042-c1-d1-improvement-baseline.md`, `docs/plans/maturity/C1-measurement-and-improvement.md` | Measurement and improvement (the CMMI-5 loop) and the improvement baseline | in-scope-architected | C-07 | C1 | B11 | 15 -> pending A3 | - |
| OD-09 | `docs/plans/maturity/C2-data-governance-and-management.md` | Data governance and management (the data maturity roadmap) | in-scope-architected | C-07, C-22 | C2 | none recorded — pending A2 | 15 -> pending A3 | - |
| OD-10 | `docs/decisions/0035-coding-drill-decision-record.md` | coding-drill — the live ladder proof | in-scope-unarchitected | unmapped — pending A2 | CODING-DRILL | none recorded — pending A2 | 14 -> pending A3 | - |
| OD-11 | `docs/plans/content-production.md` | Content production capability | in-scope-unarchitected | unmapped — pending A2 | CONTENT | none recorded — pending A3 | 15 -> pending A3 | - |
| OD-12 | `docs/decisions/0036-m0-programme-registration-decision-record.md`, `docs/plans/merqi/M0-programme-registration.md` | M0 — the merqi programme registration increment | in-scope-unarchitected | unmapped — pending A2 | M0 | none recorded — pending A2 | 14 -> pending A3 | - |
| OD-13 | `docs/plans/merqi/M1/capability-inventory.md` | M1 — the as-is audit of the merqi applications | in-scope-architected | C-21 | M1 | none recorded — pending A2 | 14 -> pending A3 | - |
| OD-14 | `docs/decisions/0037-m2-full-capability-design-decision-record.md`, `docs/plans/merqi/M0/briefs/M2-target-architecture.md` | M2 — full capability design: content workspace and fabric orchestration | in-scope-unarchitected | unmapped — pending A2 | M2 | none recorded — pending A2 | 14 (paused — owner decision D4) | decided |
| OD-15 | `docs/plans/merqi/M0/briefs/M3-sales-capability.md` | M3 — sales capability | in-scope-architected | C-11 (DEFERRED) | M3 | B8 | 15 -> pending A3 | - |
| OD-16 | `docs/plans/merqi/M0/briefs/M4-marketing-capability.md` | M4 — marketing capability | in-scope-architected | C-10 | M4 | B8 | 15 -> pending A3 | - |
| OD-17 | `docs/plans/merqi/M0/briefs/M5A-content-creation.md` | M5A — content creation | in-scope-architected | C-12 | M5A | B10 | 15 -> pending A3 | - |
| OD-18 | `docs/plans/merqi/M0/briefs/M5B-content-analysis.md` | M5B — content analysis | in-scope-architected | C-13 | M5B | none recorded — pending A2 | 15 -> pending A3 | - |
| OD-19 | `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md` | M5C — website review and redesign | in-scope-architected | C-14 | M5C | none recorded — pending A2 | 15 -> pending A3 | - |
| OD-20 | `docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md` | M5T — content tool estate | in-scope-architected | C-12 | M5T | none recorded — pending A2 | 15 -> pending A3 | - |
| OD-21 | `docs/plans/merqi/M0/briefs/M5V-video-editing-studio.md` | M5V — video editing studio (multi-track NLE) | in-scope-architected | C-12 | M5V | none recorded — pending A2 | 15 -> pending A3 | - |
| OD-22 | `docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md` | M6 — growth and Twenty | in-scope-architected | C-10, C-11 | M6 | none recorded — pending A2 | 15 (paused — owner decision D4) | decided |
| OD-23 | `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md` | M7 — w2v cutover and decommission | in-scope-unarchitected | unmapped — pending A2 | M7 | none recorded — pending A2 | 16 -> pending A3 | - |
| OD-24 | `docs/plans/merqi/M8/strategy-capability.md` | M8 — strategy capability: the strategy and brand set | in-scope-architected | C-18 | M8 | none recorded — pending A2 | 15 -> pending A3 | - |
| OD-25 | `docs/plans/web-presence.md` | W1 — web presence | in-scope-architected | C-15 | W1 | B9 | 14 -> pending A3 | - |
| OD-26 | `docs/decisions/0039-website-prospects-decision-record.md` | WEBSITE-PROSPECTS — website prospects | in-scope-unarchitected | unmapped — pending A2 | WEBSITE-PROSPECTS | none recorded — pending A2 | 14 -> pending A3 | - |
| OD-27 | `docs/plans/architecture-buildout/PROGRAMME.md`, `docs/plans/architecture-buildout/TOGAF-ARCHIMATE-GAP-INVENTORY.md`, `docs/conveyor-strategy-architecture-2026-12-19/00-decisions/02-capability-catalogue-decision.md` | Architecture buildout: five ARCH projects (ARCH-PRELIM, ARCH-PRINCIPLES, ARCH-DATA, ARCH-MODEL, ARCH-BIZ), the TOGAF/ArchiMate surface and the 21-capability catalogue C-01…C-22 | in-scope-unarchitected | C-02, C-18, C-19, C-20, C-21, C-22 | ARCH-PRELIM, ARCH-PRINCIPLES, ARCH-DATA, ARCH-MODEL, ARCH-BIZ | none recorded — pending A2 | 17 -> pending A3 | decided |
| OD-28 | `docs/plans/architecture-buildout/LEGACY-MODEL-REAUTHOR-2026-12-22.md` | Re-author the legacy model files under the ArchiMate 3.2 registry relationship matrix (ruleset v2) and drop the legacy permissive-model carve-out; supersedes the legacy carve-out in `scripts/model-artefacts.py` | supersedes | C-02 | T9 | none recorded — pending A2 | rework inside T9/T17 | - |
| OD-29 | `docs/decisions/0028-role-prompt-decision.md` | Role prompts: the shared recipe is the default, and a binding triggers the role section | in-scope-architected | C-04 | T0, S21 | none recorded — pending A2 | 0 -> pending A3 | - |
| OD-30 | `docs/decisions/0029-package-a-truth-surfaces.md`, `docs/decisions/0030-package-b-governance-contracts.md`, `docs/decisions/0031-package-a-bcm-and-homepage-gate.md` | Package A truth surfaces, the BCM seat and homepage gate; Package B governance contracts (absorbed review decisions) | in-scope-architected | C-01, C-19 | T10, T5, T11 | none recorded — pending A2 | 4, 10, 11 -> pending A3 | - |
| OD-31 | `docs/decisions/0032-budget-binding.md` | The budget binding is tenant-default with programme and job overrides | in-scope-architected | C-08 | T13, T14 | none recorded — pending A2 | 4, 11 -> pending A3 | - |
| OD-32 | `docs/decisions/0033-seed-catalogue-decisions.md` | Seed catalogue decisions (#2115 package C, absorbed unit #2098) | in-scope-architected | C-08 | T13 | none recorded — pending A2 | 4 -> pending A3 | - |
| OD-33 | `docs/plans/SAFe-6.0-conformance.md`, #3654, #3697 | CR-OD-33: SAFe 6.0 conformance — portfolio/ART/PI levels, taxonomy, PI commitments, gate kinds and framework version pin (SPEC_V2 D79); the T10 SAFe record for tranches 15-17 (#3654, #3697) | in-scope-architected | C-01, C-20 | T10 (SAFe record) | none recorded — pending A2 | pending A3 | decided |
| OD-34 | #3714, #3720 | CR-OD-34: research capability delivered end to end — store kernel, 119 research.* actions, screens, seed and proof | new-requirement | C-23 | RESEARCH | none recorded — pending A2 | pending A3 | decided |
| OD-35 | #3682, #3689 | CR-OD-35: Strategy contract decision record — BMC/OM/GTM decision and data contract | in-scope-architected | C-18 | M8 | none recorded — pending A2 | pending A3 | decided |
| OD-36 | #3681, #3687 | CR-OD-36: HR staffing contract decision record — staffing-case lifecycle and authority boundary | new-requirement | C-24 | GEMBA-WALK | none recorded — pending A2 | pending A3 | decided |
| OD-37 | `docs/decisions/0040-conversation-surface-decision-record.md`, #3680 | CR-OD-37: conversation surface, A2UI canvas, seat-bound conversations, project-request intake, the definition meeting; principal presence contract for the shared player view | in-scope-architected | C-04 | GEMBA-WALK | none recorded — pending A2 | pending A3 | decided |
| OD-38 | `docs/decisions/0041-prompt-parts-preparation-and-improvement-loop.md` | CR-OD-38: three knowledge parts (knowledge, procedure, context), prompt preparation and compaction, and the closed prompt-improvement loop | in-scope-architected | C-04 | PROMPT-PARTS | none recorded — pending A2 | pending A3 | decided |
| OD-39 | #3758, git b9b96f9849 | CR-OD-39: marketing/GTM core authored inside the architecture buildout lane; no registered project | in-scope-architected | C-10 | M4 | none recorded — pending A2 | pending A3 | decided |
| OD-40 | #3722, #2942, #3758 | CR-OD-40: prepared ADM live-act payloads, 512 KiB model cap, sales-acceptance invoice bridge, CONTENT WP3/WP5 and the ARCH companion projects | in-scope-architected | C-02, C-18, C-19, C-20, C-21, C-22 | ARCH-PRELIM, ARCH-PRINCIPLES, ARCH-DATA, ARCH-MODEL, ARCH-BIZ | none recorded — pending A2 | pending A3 | decided |
| OD-41 | session record (owner ruling 2026-11-17; no in-tree decision document at the baseline) | CR-OD-41: conveyor replaces fr, n8n, kanban and w2v — their functions are absorbed into conveyor and the legacy applications do not return | new-requirement | C-16, C-17 | none — no in-tree record | none recorded — pending A2 | pending A3 | decided |
| OD-42 | session record (owner ruling 2026-12-04; no in-tree decision document at the baseline) | CR-OD-42: leave MinIO where it is — no migration or absorption (upstream archived); owner decision 2026-12-27 reverses the retire disposition: MinIO stays in scope | in-scope-architected | C-16 | none (infrastructure in scope) | none recorded | in scope | decided |
| OD-43 | session record (owner ruling 2026-12-14; no in-tree decision document at the baseline) | CR-OD-43: tenant-only licences; member_entitlement dropped (migration 0277); reissue and remint need the expected id | in-scope-architected | C-07 | T11 | none recorded — pending A2 | pending A3 | decided |
| OD-44 | session record (owner ruling 2026-12-23; no in-tree decision document at the baseline) | CR-OD-44: record the owner's decision that the broad MCP grant surface stands; narrowing declined | new-requirement | C-17 | none — no in-tree record | none recorded — pending A2 | pending A3 | decided |
| OD-45 | `docs/plans/programme-governance-decisions-2026-12-22.md` | D1 T15 review continue; D2 tranches 16 and 17 authorised; D3 reopen closed tranches with active projects; D4 extension tranches for T18/T20 scope; D5 snapshot refresh after recording; supersedes the 2026-12-22 governance direction (D1 and D2 voided by the 2026-12-25 remediation decision) | supersedes | C-01 | tranches 15-17 | none recorded — pending A2 | superseded by A4 re-baseline | - |
| OD-46 | #3721, #3726 | The 2026-12-25 remediation decision: nine-gate done standard, record reset, closure-evidence void, tranche-0-first sequence, gate repair, no deferrals; supersedes the 2026-12-22 D1/D2 direction and the 2026-12-21 tranche review burst | supersedes | C-01 | all | all | current authority | - |
| OD-47 | `docs/decisions/0012-no-deferrals.md` | No deferrals: every finding executes; no dated instrument or waiver | in-scope-architected | C-01 | all | all | current authority | - |
| OD-48 | `docs/decisions/0025-two-client-uis.md` | Two permanent clients: the operator UI and the game UI; supersedes ADR 0021 decisions 2 and 7 on candidate primacy | supersedes | C-04 | T18, GEMBA-WALK | none recorded — pending A2 | 4 and 0 -> pending A3 | - |
| OD-49 | owner decision 2026-12-27 (verbatim: "record the REMED project as an owner decision"); `docs/plans/architecture/owner-decisions-2026-12-27.md` §5 | CR-OD-49: admit the REMED — Programme remediation project (tranche 0, capability C-04, 11 work packages) into the A3 plan | new-requirement | C-04 | REMED | none recorded — enabling | 0 | decided |
| OD-50 | owner decision 2026-12-31 (answer: "As its own project"); `docs/plans/architecture/owner-decisions-2026-12-29.md` §5 | CR-OD-50: register the existing project 2013-THE-RESEARCHER-TOOL-SCHEMAS as its own project in tranche 0 | new-requirement | C-23 | 2013-THE-RESEARCHER-TOOL-SCHEMAS | none recorded — enabling | 0 | decided |

## 3. Owner decisions — decided 2026-12-27

The owner answered all 27 pending decisions on 2026-12-27 (interview record); OD-49 (the REMED
project admission) was decided by the owner the same day. Each row carries the owner's
verbatim answer and the date; the 18 `Confirm` = `decided` rows (the 16 A1 rows plus OD-49 and
OD-50, decided 2026-12-31) are listed here. The acceptance signature in
`docs/plans/architecture/a4-owner-decision-request-2026-12-26.md` §4 remains unsigned.

| Decision | Owner answer (2026-12-27) |
|---|---|
| `OD-01` | Keep GEMBA-WALK in scope, tranche 0 |
| `OD-14` | Confirm M2 in tranche 1 (C-02) |
| `OD-22` | Resume M6 in tranche 3 |
| `OD-27` | Confirm the five ARCH-* projects in tranche 0 |
| `OD-33` | Keep SAFe 6.0 conformance under T10, tranche 4 |
| `OD-34` | New capability C-23 (research) |
| `OD-35` | Fold Strategy contract into M8 / C-18 |
| `OD-36` | New capability C-24 (HR staffing) |
| `OD-37` | Fold conversation surface / principal presence into GEMBA-WALK |
| `OD-38` | Own project under C-04 (prompt-parts loop) |
| `OD-39` | Fold marketing/GTM core into M4 / C-10 |
| `OD-40` | Register all architecture companion items |
| `OD-41` | Record conveyor-replaces-fr/n8n/kanban/w2v as an in-tree scope decision |
| `OD-42` | No retirement — MinIO stays in scope (REVERSES the A3-recorded retire disposition; the record must carry the reversal) |
| `OD-43` | Record tenant-only licences, map to T11 / C-07 |
| `OD-44` | Confirm broad MCP grant surface (narrowing declined) |
| `DEC-M3-DEFERRAL` | Open M3 now — needs its own design/requirements session (precondition); prior sales implementation re-architected |
| `DEC-M7` | Narrow M7 to non-render (video/render deferred until M5V proves parity) |
| `DEC-W1` | Build W1 in tranche 6 |
| `DEC-ASSET` | Build ASSET in tranche 6 |
| `DEC-ORPHAN-WBS` | Re-home the 9 orphan phases to owning project M5V (owner-confirmed 2026-12-27) |
| `DEC-PROBES` | Register the 3 untranched snapshot rows as projects (need tranche, WBS and owner — derive from A3 and flag for confirmation) |
| `ADR-0043-1` | One Projects v2 board per project |
| `ADR-0043-2` | Required work-package anchor issue |
| `ADR-0043-3` | wp/<project-key>-<wp8>-<slug> branch convention |
| `ADR-0043-4` | GitHub App org Projects permission |
| `ADR-0043-5` | Merge queue HEADGREEN/build-1 + Claude architect agent signs ADR adoption |
| `OD-49` | Record the REMED project as an owner decision — REMED — Programme remediation, tranche 0, C-04, 11 work packages |

Decided 2026-12-31 (`docs/plans/architecture/owner-decisions-2026-12-29.md` §5); the capability C-23
in the register row was proposed by the maker and judged by the approver, not decided by the owner:

| Decision | Owner answer (2026-12-31) |
|---|---|
| `OD-50` | As its own project |

### Structural consequences recorded in the plan (derived, flagged for A4 confirmation)

- `OD-34` adds capability **C-23 Research** (domain `measurement_data`) delivered by the new
  project `RESEARCH` (derived tranche 7).
- `OD-36` adds capability **C-24 HR staffing** (domain `organisation_governance`) delivered by
  `GEMBA-WALK` (tranche 0).
- `OD-38` adds the project `PROMPT-PARTS` under C-04 (derived tranche 9).
- `DEC-PROBES` registers the 3 untranched snapshot rows as projects: `BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING`
  (C-10, tranche 0, owner BLOG-PROGRAMME), `OPENPLANNER-V2-DEMO-PACKAGE-ASSE` (C-04, tranche 4,
  owner T18) and `PROCESS-FLOW-PROBE-2026-12-24` (C-04, tranche 8, owner S13).
- `DEC-ORPHAN-WBS` re-homes the 9 orphan phases to owning project `M5V` (owner-confirmed
  2026-12-27).
- `DEC-M7` narrows M7 to non-render: video/render retirement is deferred until M5V proves parity.
- `DEC-M3-DEFERRAL` opens M3 now: C-11 Sales is active, M3 needs its own design/requirements
  session as a precondition, and the prior sales implementation is re-architected.
- `OD-42` reverses the A3-recorded `retire` disposition: MinIO stays in scope.
- `OD-35` folds the Strategy contract into M8 / C-18; `OD-37` folds the conversation surface and
  principal presence into GEMBA-WALK; `OD-39` folds the marketing/GTM core into M4 / C-10;
  `OD-33` keeps SAFe 6.0 conformance under T10 (tranche 4); `OD-43` records tenant-only licences
  mapped to T11 / C-07; `OD-40` registers all architecture companion items.
- `OD-41` records the 2026-11-17 conveyor-replaces-fr/n8n/kanban/w2v ruling as an in-tree scope
  decision in `docs/plans/architecture/owner-decisions-2026-12-27.md`.
- `ADR-0043-1..5` are recorded decided: one Projects v2 board per project; a required work-package
  anchor issue; the `wp/<project-key>-<wp8>-<slug>` branch convention; GitHub App organisation
  Projects permission; merge queue HEADGREEN/build-1 with the Claude architect agent signing the
  ADR 0043 adoption.

## 4. Findings for A2 and A3

1. The seven later-added projects not traced in the capability model (GEMBA-WALK, CODING-DRILL,
   CONTENT, M0, M2, M7, WEBSITE-PROSPECTS) and the `new-requirement` rows are mapped by A2/A3;
   C-23 and C-24 are the two new capabilities the owner decided on 2026-12-27.
2. Benefit links without a `project_key` remain an A2/A4 input (`G9`).
3. The four session-record rulings (OD-41 to OD-44) are now recorded in-tree with their
   2026-12-27 owner answers; OD-41's scope decision is in
   `docs/plans/architecture/owner-decisions-2026-12-27.md` and OD-42's reversal is in the plan.
4. The 16 benefit links carry no `project_key` column value (all `None`); A2 re-links them to
   output ids and projects.
5. `OD-33`..`OD-44` are placed by the 2026-12-27 decisions (folded, new capability, new project,
   registered, or scope decision); A4 records the live dispositions.

## 5. Evidence

- Seed diff command: `git show 80010da5ddce567d6b7a51b597af4a89028daba7:seed/programme.json` vs
  `seed/programme.json` at `origin/main@9226a38fe9` — 48 → 75 projects, 27 added.
- ADR sweep: `ls docs/decisions/` — 42 files; post-start set `0021`–`0042`.
- Later-ask lanes: `gh issue view` / `gh pr view` at 2026-12-26 for #3714, #3720, #3682, #3689,
  #3681, #3687, #3680, #3654, #3697, #3722, #2942, #3758.
- Harness: `bash scripts/ci/tests/owner_direction_register.sh all` (§ ODR.1–ODR.6 in issue #3774).
