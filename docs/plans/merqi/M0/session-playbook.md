---
document: merqi/M0-session-playbook
version: 1
status: draft
project: M0
category: governance
owner: pmo-lead
reviewer: SRO
review_date: 2027-01-15
---

# Session playbook — how a Claude session embarks on the merqi projects

This is the **operational** companion to `M0/governance.md`. It names the start gate, the first-unit
recipe, and one card per project, so a session that has never seen this programme can open a valid
unit without inventing a process. It does not restate the standards table, the role catalogue, the
project Gherkin or the lane rules: `M0/governance.md`, the `M#` brief, `docs/plans/03-DELIVERY.md`
and the owning skill are the authority. A conflict resolves to those, not to this page.

The repo pack is the source of record. A live `documents.compose` publication happens only when the
project row exists in the live register, and is never a substitute for the repo artefact.

## 1. Start gate — check before you open a unit

No M1, M2, M5A–M5C, M6 or M7 unit is claimed before the owner records acceptance of the M0
definition set and authorises tranche 14 (`M0-programme-registration.md` §7, §9; `governance.md`
§2); M3, M4, M5A–M5C and M6 also wait
for the tranche-14 review to record continue, and M7 for the tranche-15 review. **M5T is the
exception:** D10 (2026-12-06) authorises the M5T definition and SAFe unit (#1725) directly; M5A–M5C
remain gated by M2 and the owner's implementation decision. D10 authorises that definition/SAFe
unit only, not any other merqi unit. Check the decision sources; absence is not a yes:

1. The owner's recorded acceptance on issue #1513 or PR #1517 (a comment, not an inference).
2. The tranche-14 decision: `programme-manager` reads `tranches.review_list` for tranche 14. A
   **planned** tranche is not authorised; a seed row is never a gate event.

If either is absent, stop and ask the owner; do not treat the merge, a green PR or this pack's
existence as authorisation. **Status at 2026-12-04: the definition set is awaiting the owner's
acceptance; no M1 unit is open.**

**Owner kickoff checklist.** The owner supplies, in the kickoff handoff:

- acceptance of the M0 definition set and the tranche-14 authorisation;
- M1 source access: the location of the three private applications, the w2v stack and the public
  CRM checkout, the read-only live access for row counts/logs/licence records, and any credential
  the session must not write down. The focused first unit needs the **w2v/production sources and
  the orchestrator procedure set first**; the other four sources follow in later units;
- M2: the D4/D5/D6 directions are fixed; the design is the deliverable, and no further placement or
  fork decision is requested;
- M6: only if M1 confirms an autonomy-governance gap; otherwise the project retires;
- the implementation decision after the design and its fresh-agent validation (D6).

An absent item is a `status:needs-human` blocker with an owned register row, not a silent default.

## 2. First-unit recipe — common to every project

Do this in a session whose prompt names the project (`M1`, `M2`, …):

1. **Read** `CLAUDE.md`, `docs/plans/03-DELIVERY.md`, `docs/plans/P0-programme-definition.md` §4–§5,
   this pack's index and the project's brief and source document (the card in §3 names them).
2. **Baseline.** `git fetch origin && git rev-parse origin/main`; record the date. Every count,
   project number and seed state is **re-measured** — the M0 pack's `251640e2`/54-project state is
   historical the moment a later merge lands.
3. **Labels.** Check with `gh label list --search M#`; create the project label if absent, in the
   M0 pattern:
   `gh label create M1 --color 6E7781 --description "Merqi programme M1"`.
   The unit gets `unit`, its merqi project label (`M1`–`M8`; e.g. `M5A`/`M5B`/`M5C`/`M5T`/`M5V`/
   `M4`/`M8`, as the Brief names it) and the status label. **Never** apply the V2 slice
   project-key labels `T14`/`T15`/`T16` to a merqi unit: they name V2 slice projects (T15 = Tool
   authoring and BYO) and the collision credits the wrong project (decision #2450 in
   `docs/plans/00-INDEX.md`: content units are `M5A`–`M5C`, never `T15`).
4. **Rollup.** There is **no** tranche rollup for merqi units (they carry no `T14`/`T15`/`T16`
   label; measured 2026-12-04). Follow `issue-create` §7: the unmapped-tranche fallback is the
   programme rollup (`gh issue list --label rollup --label programme` → currently **#1290**).
   Require exactly one result; link the unit as its native sub-issue and read the parent back
   through GraphQL. No tranche-14–16 milestone exists; record that in the issue, never create one.
5. **`## Programme` fields.** Use the project's actual tranche: M1/M2 = `14`, M3/M4/M5A–M5C/M5T/M6 =
   `15`, M7 = `16`. Brief = the project's `M#`/`M5x` brief path. ADM phase/plateau and Benefits are
   in the card.
6. **Create the unit** with `issue-create` (load `bdd-delivery`). The source substitution for
   `issue-create`'s "slice plan" step: the merqi pack is the plan — cite the brief and the source
   document, with `git rev-parse <ref>:<path>` blob shas in the Baseline section. Run
   `python3 scripts/ci/board.py --contract-body` on the draft and
   `python3 scripts/ci/board.py --repo nonagenticai/conveyor --dor <n>` after creation; both must
   exit 0.
7. **Register the project row in the same unit** (§4). The design-pack gate refuses a non-built
   project with no open unit, so the issue must exist before the registration commit is checked.
8. **Claim.** `issue-pickup` (four checks), worktree `.worktrees/issue-<n>`, branch
   `issue/<n>-<slug>`. Push the branch as the claim before the work (an empty marker commit is
   enough; the branch is the claim).
9. **Deliver.** Docs-only projects (M0–M2) use `issue-deliver`: PR body carries the issue's story,
   Gherkin and one evidence row per `@verify`; no draft, one PR. Build projects (M5T, M3, M4,
   M5A–M5C, M6, M7) use
   `delivery-unit` when a deploy/live check is in scope (§5).
10. **Verify independently.** `validator-deep` once before push; for a GitHub PR, `aa-pr-auditor`;
    where the user-level agents are absent, `quality-manager`'s independent acceptance is the repo
    fallback. The builder never signs its own gate. **M2's design validation is the gate:** a fresh
    `validator-deep`, then `aa-pr-auditor`, whose verdict is recorded in `M2/design-validation.md`
    before the owner's implementation decision (D6).

## 3. The project cards

Each card is a starting point, not a substitute for the brief's Gherkin.

### M1 — As-is capability audit (tranche 14)

- **First unit:** `analysis: audit the merqi content and production surface` — the focused first
  slice: `crates/produce` (manifest and sixteen blueprints), the unresolved phases and their
  actions, `produce.*`/`media.*`/`analyse.*`/`decks.*`/`youtube.*`/`webscraper.*`, the website
  blueprints, the licensing/metering of stills and audio, and the orchestrator procedure set. The
  sales, marketing, growth and CRM sources follow in later M1 units.
- **Sources:** `M0/briefs/M1-as-is-analysis.md`, `M0/analysis-plan.md`,
  `M0/as-is-evidence-register.md`, `M0/reuse-and-dependency-map.md`,
  `M0/decisions/DECISION-REGISTER.md`.
- **Skills in order:** `business-analyst` (brief/analysis premise), `benefits-manager` (only after
  the baselines are measured), `issue-create`, `issue-pickup`, `issue-deliver`.
- **Artefacts:** `docs/plans/merqi/M1/capability-inventory.md`, `disposition-register.md`,
  `duplication-map.md`, `benefit-baselines.md`, `drop-register.md`.
- **Registration:** `B` / `capability`; `measured_status: "proposed"` with the `merqi-proposed`
  output set.
- **Benefits:** the candidate measures in `M0/programme-brief.md`, baselines `unmeasured` — M1
  measures them; no benefit profile exists before the baseline.
- **Owner decision:** the drop register is signed by the owner; an unsigned `unknown` is not a drop.
- **Verifier:** `validator-deep` → `aa-pr-auditor`; the owner signs the disposition.
- **Access:** the three private applications, the w2v stack and the public CRM checkout come from
  the owner's handoff. An inaccessible source is a blocker; `unverified` is not a substitute for an
  audit that was not run.

### M2 — Full capability design (tranche 14)

- **First unit:** `architecture: design the merqi capability end to end`.
- **Sources:** `M0/briefs/M2-target-architecture.md`, `M0/blueprint-delta.md`, M1's published
  outputs, `M0/decisions/D4…/D5…/D6…`, `M0/autonomy-governance-coverage.md`,
  `docs/plans/T9-architecture-capability.md`.
- **Skills in order:** `solution-architect`, `programme-architect`,
  `archimate-modeller`/`uml-modeller`/`bpmn-modeller` where a view is required, `issue-create`,
  `issue-pickup`, `issue-deliver`.
- **Artefacts:** `docs/plans/merqi/M2/architecture-design.md`, `client-surface-map.md`,
  `dependency-decisions.md`, `design-validation.md`; typed `architecture_artifact` rows and their
  documents; a live `delivery_contract` (the Board approves; a missing contract is `pending
  #<issue>`, never invented).
- **Registration:** `A` / `definition`; `merqi-proposed`.
- **Benefits:** enabling — it produces the contract and artefacts the delivery projects need; no
  direct benefit.
- **Owner decision:** the directions are fixed by D4/D5/D6; the Board approves the contract (never
  the requester). The owner decides implementation after the fresh-agent verdict.
- **Verifier:** `programme-architect` for Phase-G; `validator-deep` then `aa-pr-auditor` for the
  design; `check-modelling-skills` with `--require-model` is the modelling gate.

### M5T — Content tool estate (tranche 15)

- **First unit:** #1725, `M5T: the content tool estate and per-tenant service credentials` — the
  one work package; multi-session slices are commits on `issue/1725-m5t-definition`, one PR.
- **Sources:** `M0/briefs/M5T-content-tool-estate.md`, `M5T/tool-estate-spec.md`,
  `M0/decisions/D10-m5t-content-tool-estate.md` and the D7/D8 amendments.
- **Skills in order:** `solution-architect`, `programme-architect` (contract/Phase-G),
  `bdd-delivery`, `project-manager`, `issue-create`, `rust-build`, `delivery-unit`.
- **Registration:** `G` / `delivery`; `merqi-proposed` until closure, then `merqi-built`; the seed
  row registers now with issue #1725.
- **Benefits:** enabling — no direct benefit; M1 measures the candidate baselines.
- **Authorisation:** D10 authorises the M5T definition/SAFe unit only; M5A–M5C stay gated by M2 and
  the owner's implementation decision.
- **Owner decision:** the platform exposure and conveyor-tenant licences; video stays blocked until
  an external provider is designated.
- **Verifier:** `validator-deep` → `aa-pr-auditor`; Phase-G compliance is prepared, the Board/owner
  signs.

### M3 — Sales capability in conveyor (tranche 15)

- **First units:** the project inception (`analysis` + `architecture`), then build units.
- **Sources:** `M0/briefs/M3-sales-capability.md`; M2's contract and destinations.
- **Skills in order:** `solution-architect`, `programme-architect` (contract/Phase-G),
  `bdd-delivery`, `issue-create`, `rust-build`, `delivery-unit`.
- **Registration:** `G` / `delivery`; `merqi-proposed` until closure, then `merqi-built`.
- **Benefits:** lead response time and manual touches per closed deal (`M0/programme-brief.md`);
  baseline from M1.
- **Owner decision:** the live contract; every approval gate the server requires.
- **Verifier:** `validator-deep`/`aa-pr-auditor`; `quality-manager` for a live acceptance.

### M4 — Marketing capability in conveyor (tranche 15)

- Same shape as M3; sources `M0/briefs/M4-marketing-capability.md`; it consumes M5A's production
  actions, M5B's analysis and M5C's review/redesign outputs, and M2's contract. Registration
  `G` / `delivery`. Benefits: campaign-to-lead conversion and lead response time; baseline from M1.

### M5A — Content creation (tranche 15)

- **First units:** inception (`analysis` + `architecture`) for the production layer.
- **Sources:** `M0/briefs/M5A-content-creation.md`, `M0/decisions/D2-w2v-scope.md`,
  `M0/decisions/D7-content-capability-scope.md`, `M0/decisions/D9-autonomous-content-and-budget.md`,
  `docs/plans/05-W2V-ABSORPTION.md`, the measured
  `crates/produce/{src/manifest.rs,blueprints/}` state, `docs/design/data/actions.json`.
- **Skills in order:** `solution-architect`, `programme-architect`, `bdd-delivery`, `issue-create`,
  `rust-build`, `delivery-unit`.
- **Registration:** `G` / `delivery`; the gap is `produce.still`, the text/asset phases, the audio
  path and the orchestrator production-procedure conversion, plus the per-programme budget.
- **Benefits:** cost per produced asset; baseline from M1.
- **Owner decision:** the budget enforcement point and the licence/metering gate on paid actions.

### M5B — Content analysis (tranche 15)

- **First units:** inception (`analysis` + `architecture`) for the analysis layer.
- **Sources:** `M0/briefs/M5B-content-analysis.md`, `M0/decisions/D7…`, `D8…`, the measured
  `analyse.*`/`webscraper.*` state, the sixteen blueprints' analysis set, the orchestrator analysis
  procedure inventory.
- **Skills in order:** `solution-architect`, `programme-architect`, `bdd-delivery`, `issue-create`,
  `rust-build`, `delivery-unit`.
- **Registration:** `G` / `delivery`; the gap is `produce.qc`, the analysis procedures and the
  performance/research read; a missing performance source is recorded `unmeasured`.
- **Benefits:** analysis turnaround and evidence coverage; baseline from M1.
- **Owner decision:** the performance data sources and the document standard.

### M5C — Website review and redesign (tranche 15)

- **First units:** inception (`analysis` + `architecture`) for the website family.
- **Sources:** `M0/briefs/M5C-website-review-redesign.md`, `M0/decisions/D7…`, `D8…`, the
  website-family blueprints (`website_review`, `web_design`, `web_design_v2`, `cro_audit`,
  `seo_audit`), the measured `analyse.site`/`analyse.app`/`media.render_html` state.
- **Skills in order:** `solution-architect`, `programme-architect`, `bdd-delivery`, `issue-create`,
  `rust-build`, `delivery-unit`.
- **Registration:** `G` / `delivery`; the deliverable is the review report and the redesign
  specification/mockup as documents, never a live site change.
- **Benefits:** review-to-redesign turnaround and evidenced recommendations; baseline from M1.
- **Owner decision:** the document standard and the boundary that no deployment is in scope.

### M5V — Video editing studio (tranche 15)

- **First unit:** #1749, `M5V: the video editing studio and the multi-track NLE` — the definition
  unit; multi-session slices are commits on `issue/1749-*`, one PR.
- **Sources:** `M0/briefs/M5V-video-editing-studio.md`, `M5V/video-editor-design.md`,
  `M0/decisions/D11-video-editing-studio.md`, the M5T service registry and the D7/D8 amendments.
- **Skills in order:** `solution-architect`, `programme-architect` (contract/Phase-G),
  `bdd-delivery`, `project-manager`, `issue-create`, `rust-build`, `delivery-unit`.
- **Registration:** `G` / `delivery`; `merqi-proposed` until closure, then `merqi-built`; the seed
  row registers now with issue #1749.
- **Benefits:** enabling — no direct benefit; M1 measures the candidate baselines.
- **Authorisation:** D11 authorises the M5V definition/design unit; video generation stays
  tenant-resolved through the M5T registry, never a local service.
- **Owner decision:** the NLE scope and the human-accepts-AI boundary; every render runs on the
  existing media executor.
- **Verifier:** `validator-deep` → `aa-pr-auditor`; Phase-G compliance is prepared, the Board/owner
  signs.

### M6 — Native CRM cards and the confirmed autonomy-governance gap (tranche 15)

- **First units:** the inception that decides whether a confirmed gap justifies the project.
- **Sources:** `M0/briefs/M6-growth-and-twenty.md`, M1's growth/CRM disposition,
  `M0/autonomy-governance-coverage.md`, M2's contract and card model.
- **Skills in order:** `business-analyst`/`solution-architect`, `programme-architect`, `bdd-delivery`,
  `issue-create`, `delivery-unit` only if a gap is built.
- **Registration:** `G` / `delivery`; if no gap is confirmed, close without a build and record the
  retirement in the dossier.
- **Benefits:** the native card model carries the used CRM facts; a confirmed governance gap is
  closed. Baseline from M1.
- **Owner direction:** D4 makes Twenty/growth default no; the inception must record a measured M1
  case before any build, and the project retires if none exists.
- **Owner decision:** reopen/no-reopen, recorded with the measured cost and who approved it.

### M7 — w2v service retirement (tranche 16)

- **First units:** the retirement plan (`analysis` + `architecture`), then the retirement units.
- **Sources:** `M0/briefs/M7-cutover-decommission.md`, M5A–M5C's retirement parity records,
  M3/M4 closure evidence. Video/render retirement is deferred until the capability exists (D10).
- **Skills in order:** `project-manager`/`programme-manager`, `release-manager`, `operations`,
  `quality-manager`, `issue-create`, `delivery-unit`.
- **Registration:** `G` / `delivery`.
- **Benefits:** the remaining w2v services retired with parity evidence; the old applications stay
  untouched (D4).
- **Owner decision:** the retirement go; the release receipt proves the deployed state, it does not
  sign it.

## 4. Registering a project (when its first unit opens)

Only the project whose first unit exists is registered — never a placeholder. M0
(`M0-programme-registration.md` §8 and its commits) and M5T (D10, #1725) are the worked precedents.

1. `seed/programme-definition.json` — add the project with its `{adm_phase, plateau}` from the
   card (M0: `Preliminary`/`definition`; M1: `B`/`capability`; M2: `A`/`definition`; M3, M4,
   M5A–M5C, M5T, M6, M7: `G`/`delivery`). Do not invent a parallel project list.
2. `seed/programme.json` — add the row: `status: "active"`, `meta.track: "merqi"`,
   `meta.tranche`, `meta.plan` (the project's plan/ brief path), `meta.issues: [<n>]` (the open
   unit), `meta.depends_on`, `meta.plan_status`, `meta.measured_status: "proposed"`,
   `meta.expected_outputs`/`closure_outputs` from the class (`merqi-proposed`; switch to
   `merqi-built` only when the project closes), `adm_phase`, `plateau`, `gate`.
3. Re-measure the frozen counts and update **both** seed tests:
   `crates/store/tests/seed_programme.rs` and `crates/store/tests/seed_runnability.rs`. Never copy
   the M0 numbers.
4. Refresh the design-pack issue registry (`scripts/fetch-issues.sh`) and re-pin the manifest
   (`docs/design/scripts/repin-manifest.py`) so the seed test's `meta.issues` resolves.
5. Index the project's plan in `docs/plans/00-INDEX.md` with its `Programme project:` line.
6. Run `python3 -I scripts/check-output-standard.py`, `node docs/design/scripts/check-coverage.cjs`
   (the open unit must exist) and `python3 docs/design/scripts/build-docs.py --check`.

## 5. Closure — docs-only versus build

- **M0–M2 (documents):** `issue-deliver`. The DoD is the per-scenario evidence at the PR head plus
  an independent verdict; there is no deploy and no `development_projects` charter. A
  `delivery-unit` closure requires `deploy` and `live_verify`, so it does not apply.
- **M3, M4, M5A–M5C, M5T, M6, M7 (build):** `delivery-unit` once a deploy/live check is in scope; record
  branch → PR → CI →
  review gate → merge → rollback plan → deploy → live check, in order. A red CI verdict is never
  retried into green.
- One issue = one branch = one PR. A defect found mid-flight is another commit; a second unit is a
  new issue only when its files are disjoint.

## 6. Evidence and access rules (non-negotiable)

- No as-is claim without a source (`path:symbol`, a command output, a log line, a row count);
  otherwise `unverified`.
- Code existence is not function. A surface is carried only if it serves the objective; a drop is
  recorded and signed.
- Baselines are measured while the old practice is observable; `unmeasured` is never zero.
- Source locations, hostnames and credentials never enter this public repository, an issue or a
  document. The session takes them from the owner handoff and records only the evidence and the ref.
- A missing source access is a blocker with an owner and a date, not a page of `unverified` rows.
- No invented metrics, no placeholder success, no "done" without the acceptance command's output.

## 7. Stopping

Post the `<!-- handoff -->` comment from `docs/plans/03-DELIVERY.md` — state, done, exactly one
next step, blocker/register row, gate command and result. Never end on a verbal status.
