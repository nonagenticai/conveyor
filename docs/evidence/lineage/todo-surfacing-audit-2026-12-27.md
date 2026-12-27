---
document: lineage/todo-surfacing-audit
version: 1
status: current
owner: independent-audit
review_date: 2027-01-27
category: evidence
rationale: independent verification that the real todo work of the programme is surfaced correctly to a session that wants to work, after the ADR 0043 restructure and the U2/A4 record work.
---

# Todo-surfacing audit — 2026-12-27

Independent read-only audit of the conveyor repo at `origin/main@611ddc6982` (2026-12-27
06:14Z). Measured against live GitHub data (issues, PRs, org Projects v2 board #2) and the live
design-pack snapshot (`refs/heads/design-pack-data`, head `d3242e469f`, `msp.json`
`generated_at` `2026-12-27T06:18:36Z`, tranche rows updated 07:01–07:15Z) between 08:20Z and
08:35Z. Numbers are as measured at that time; the A4 recording is in flight and the snapshot
moves.

## Sources

| Source | What was read |
|---|---|
| `docs/plans/architecture/a3-remediation-plan.json` | 80 projects, 14 tranches, 294 `work_package` nodes, 3,155 `wbs_dependencies` (`needs`), 203 project-level `needs` edges |
| Live snapshot `docs/design/data/{msp,programme}.json` on `design-pack-data` | 84 projects (80 A3 + 4 non-programme rows), tranches 0–13 `planned` / 14–17 `retired`, 888 `wbs_nodes` (54 `work_package`, all `open`), **0** `wbs_dependencies`, 144 `project_baselines` (53 approved `scope`), 203 `needs` dependency edges |
| GitHub Projects v2 org #2 `conveyor programme` (`PVT_kwDODoRPGs4BxQSR`) | 297 items: 294 work-package items (`State` 56 Ready / 238 Blocked) + 3 unit-issue items with no `State` |
| GitHub issues | 289 `work-package` anchors (created 2026-12-26T23:49–23:59Z), 131 open `unit` issues, 49–50 open `status:ready` unit issues |
| Open PRs | #3847 (`issue/3834-work-package-lineage`, **OPEN**), #3837 (`issue/3832-work-package-ci-budget`, **OPEN**), #3850/#3849/#4164 (anchor/lineage follow-ups, OPEN) |
| Code at `origin/main` | `scripts/ci/board.py`, `issue_contract.py`, `pr_contract.py`, `sequencing.py`, `work_package_lineage.py`, `project_board.py`, `.claude/hooks/*`, `.github/workflows/{preflight,board,project-board,issue-dor}.yml` |
| Human surfaces | `docs/design/studio.html` + `v2.js` + `delivery.js` + `programme-truth.js`, `docs/plans/PROGRAMME-PROGRESS.md` |

---

## Check 1 — What does the system say is the real next work?

**Verdict: the A3 plan and the GitHub Project board agree with each other (56 Ready, all
tranche 0); the live programme record and the studio/progress surfaces disagree with both.**

Computed from the A3 plan (all 294 WPs `status: open`; an edge `from → to` means `from needs
to`, so a WP is Ready iff it has no `wbs_dependencies` prerequisite that is not `accepted`):

- 56 WPs have no `needs` prerequisite → Ready. They are exactly all WPs of the 18 tranche-0
  projects: ARCH-DATA 5, BLOG-PROGRAMME 4, GEMBA-WALK 4, S01 4, T0 4, ARCH-MODEL 3,
  ARCH-PRINCIPLES 3, CODING-DRILL 3, CONTENT 3, M0 3, P0 3, PLATFORM 3, S00 3, SPEC-V2 3,
  ARCH-BIZ 2, ARCH-PRELIM 2, DESIGN-PUBLISH 2, WEBSITE-PROSPECTS 2.
- 238 WPs have at least one `needs` prerequisite (all open → unmet) → Blocked.
- Tranche order: tranche 0 has `depends_on_tranches: []`; tranches 1–13 each depend on earlier
  tranches. No project-level `needs` edge enters a tranche-0 project.
- Board (`conveyor programme`, org #2): **56 Ready, all Tranche 0; 238 Blocked, tranches 1–13**.
  Set equality with the computation above: `board_ready == computed_ready` (56/56), and the
  Blocked set equals the remaining 238. The board is consistent with the A3 plan's graph.

What the rest of the system says:

- **Live record** (what every gate reads): 54 `work_package` nodes, 0 `wbs_dependencies`, none of
  the A3 WP ids exist (`grep b9e20b7d` over live `msp.json`/`programme.json`/`snapshot.js` = 0
  hits). Its 54 WPs are the pre-A3 WBS (e.g. ARCH-BIZ carries 7 old `P5.M1.x` WPs; A3 gives
  ARCH-BIZ 2 WPs). The 14 tranches 0–13 are `planned` (not `authorised`); 14–17 are `retired`.
- **Studio** (`docs/design/studio.html` loads `data/snapshot.js`, `programme-truth.js`,
  `v2.js`, `delivery.js`): renders the live snapshot — 84 projects, 54 old WPs, all tranches
  planned — plus the static `docs/design/programme-truth.js` audit ledger dated 2026-12-25
  (`snapshot_git_sha` `9881ea20…` vs live `4b68fda4…`, so the "Programme truth — what is done
  and what is still todo" panel renders the HISTORICAL mismatch state with the ledger's own 83
  projects / 54 WPs / classes). It has no A3 plan data and no Ready list.
- **`docs/plans/PROGRAMME-PROGRESS.md`** is dated 2026-12-25 (`Live snapshot stamp
  2026-12-25T18:25:06Z`): 83 projects, 18 tranches "2 authorised · 16 closed", 0 of 54 work
  packages proven, 175 typed `needs` edges. Inconsistent with the live record (84 projects,
  14 planned/4 retired) and with the A3 plan (80/14/294, 203 edges).

## Check 2 — Can a session claim and start a Ready WP today?

**Verdict: NO. There is no working, documented claim-and-start path for a work-package anchor;
the only gate that would enforce sequencing is not in force, and the two PRs that add the
lineage gates (#3847, #3837) are open, not merged.**

Walked end to end for Ready anchor #3861 (`WP b9e20b7d ARCH-BIZ — architecture contract and
scope baseline`, board State=Ready, Tranche 0):

1. **Discovery — invisible to every documented queue.**
   - `CLAUDE.md:146` — "Current queue: `gh issue list --label unit --state open`". The 289
     anchors carry labels `work-package`, the project key and `wp:<uuid>` only — **no `unit`
     label and no `status:*` label** (measured: 0 of 289 have any `status:` label).
   - `.claude/skills/issue-pickup/SKILL.md:16` — `gh issue list --state open --label
     status:ready`. The anchors are not there; the queue returns 49 unit issues, none of the 56
     Ready WPs. `--label unit --state open` returns 131 legacy unit issues.
   - No doc or skill points at the Projects v2 board or the A3 plan for next work (grep over
     `.claude/skills/`, `CLAUDE.md`, `docs/plans/03-DELIVERY.md` for `project_board` /
     `Projects v2` / `conveyor programme`: no hit in the pickup/delivery skills).
2. **Contract / DoR check — vacuous pass.** `scripts/ci/board.py:2011,2027-2028`
   (`readiness_verdict`): `if UNIT not in labels: return 0, [], "#N: not a unit issue; no
   Programme requirement."` Measured: `board.py --contract 3861` → exit 0 "not a `unit` issue";
   `--contract 3861 --json` → `"ready": true`; `--dor 3861` → exit 0. A Blocked anchor (#4048)
   passes the same way. The gate cannot tell Ready from Blocked.
3. **Claim check — admitted.** `board.py --claim-check 3861` → "claim #3861 allowed: 29 active
   lane(s), below the cap of 50" (exit 0). The WIP cap counts `issue/*` lanes only.
4. **Branch creation hooks.**
   - `.claude/hooks/block-unready-claim.py:53-54` matches only `issue/<n>-*`; a `wp/<key>-<wp8>-
     <slug>` branch is silently allowed (measured with the hook payload). `.claude/hooks/
     block-over-cap-lane.py:44` likewise `BRANCH_PREFIX = "issue/"`. The server-side
     `.github/workflows/board.yml:123` `--branch-claim` also fires only on `startsWith(ref,
     'issue/')`.
   - The legacy form `issue/<anchor>-<slug>` passes the hook because `board.py --contract
     <anchor>` says `ready: true` vacuously.
5. **Preflight trigger.** `.github/workflows/preflight.yml:28` —
   `branches: ['issue/**', 'lane/**', 'slice/**']`. **`wp/**` is absent**, so a wp branch push
   gets no compile/lint verdict. (PR #3837 adds it; **OPEN, not merged**.)
6. **PR gate.**
   - `.claude/hooks/block-unissued-pr.py:53,539` — `HEAD_RE = ^issue/[0-9]+-.+`; a
     `gh pr create --head wp/...` is denied ("PR denied: head `wp/…` must be `issue/<n>-<slug>`",
     verified with the hook payload). **PR #3847 is OPEN, not merged.**
   - The legacy `issue/<anchor>-<slug>` head passes that hook, but `scripts/ci/pr_contract.py`
     on main refuses the PR: the anchor issue body carries none of the unit contract. Ran
     `pr_contract.py` with the real #3861 body and a synthetic PR body: exit 1 with
     ``unit_dor_unmet`` for `Goal`/`References`/`Baseline`/`User story`/`Parts and acceptance
     criteria`/`Dependencies`/`Definition of ready`/`Definition of done`, `Programme` row
     `Brief`, `Programme` Tranche 0 is planned, and "Gherkin `@verify` ids on the linked issue
     to evidence".
7. **Sequencing gate — not in force.** `scripts/ci/issue_contract.py:1650-1675`
   (`active_tranche` / `sequencing_state`): with zero tranches in `authorised|in_review` it
   returns `(None, "no tranche is in state authorised|in_review")` and `sequencing_gaps` returns
   `[]`. Measured `python3 scripts/ci/sequencing.py docs/design/data` →
   `{"active_tranche": null, "in_force": false, "reason": "no tranche is in state
   authorised|in_review"}` (live: 14 planned, 4 retired). So no gate blocks any `wp:<uuid>`
   claim — neither a Ready one nor a Blocked one.
8. **Docs.** `docs/plans/03-DELIVERY.md` (Claim, Labels and states) and `issue-pickup` describe
   only `unit` issues and `issue/<n>-<slug>` branches. ADR 0043's design doc records the
   work-package claim path as **deferred**: `docs/plans/work-package-pr-lineage.md:210-216`
   (G1 claim, G2 PR contract, G3 branch naming, G6 closure, G7 issue content — all "Deferred —
   contested by #3788"). Nothing tells a session what to do with a Ready WP.

**PR status checked live:**
- **#3847** `#3834 adopt ADR 0043 and enforce work-package PR lineage at the claim gate, PR
  contract and conformance audit` — **OPEN** (head `issue/3834-work-package-lineage`, created
  2026-12-26T23:30Z, updated 07:24Z, mergeable, checks green, not merged).
- **#3837** `#3832 ci: work-package PR CI budget — per-PR supersession, wp/** preflight and
  duplicate-run guards` — **OPEN** (head `issue/3832-work-package-ci-budget`, created
  22:42Z, updated 07:19Z, mergeable, not merged).

**Even when #3847 merges as written it does not make the 289 anchors claimable** (measured by
checking out its head `e3c317c31a` in a scratch worktree):
- Its `readiness_verdict` (`scripts/ci/board.py` at that head, lines 2049-2051) now includes
  `work-package` issues in the unit contract path, but `contract_gaps` has no anchor exemption,
  and `lineage_gaps` is gated by `LINEAGE_SINCE = 2026-12-27` (`issue_contract.py:1585`) so it
  is skipped for anchors created 2026-12-26.
- Running that head's `board.py --contract-body` on the real #3861 body (live snapshot
  installed) returns `"ready": false` with 12 gaps: missing `Goal`, `References`, `Baseline`,
  `User story`, `Parts and acceptance criteria`, `Dependencies`, `Definition of ready`,
  `Definition of done`; `Programme` row `Brief`; "Tranche 0 is planned"; "a `Verify:` line…".
  Its own WPL.2/WPL.7 fixtures pass only because they feed a full `write_lineage_claim_body`.
- Its `pr_contract.py` still calls `contract_gaps(pr_body, issue_body, …)` (line 1302) against
  the anchor issue body, so a work-package PR must still find `@verify` ids, story, INVEST and
  DoD in the anchor issue — contradicting the anchor body text ("the four delivery artefacts …
  live on the work-package PR body") and design G2 ("no issue body needed for a new
  work-package PR").

## Check 3 — Are the 56 Ready WPs really ready?

**Verdict: NO — "Ready" is a graph fact only. The WPs are not authorised, have no recorded WBS
row and no accepted scope baseline, and the owner acceptance is unsigned.**

- The 56 Ready are Ready only by the absence of a `needs` edge in the A3 plan JSON. Every WP
  node in the plan is `status: open`, so "prerequisite accepted" is vacuous for them.
- **Tranche 0 is `planned`, not `authorised`.** `sequencing_state.in_force = false`. The
  sequencing rule (`wp_baseline_gaps`, `issue_contract.py:1955`) would admit a WP only when its
  project is in the unique authorised active tranche and listed in that project's **accepted
  frozen scope baseline**; today it is not enforced at all.
- **No accepted scope baseline contains any A3 WP**: 0 of 294 A3 WP ids appear in any approved
  `scope` baseline (53 approved scope baselines across 52 projects; all hold pre-A3 WBS ids).
  Of the 18 tranche-0 projects, 10 have no approved scope baseline at all (ARCH-BIZ, ARCH-DATA,
  ARCH-MODEL, ARCH-PRELIM, ARCH-PRINCIPLES, BLOG-PROGRAMME, CODING-DRILL, CONTENT, M0,
  WEBSITE-PROSPECTS); the other 8 (DESIGN-PUBLISH, GEMBA-WALK, P0, PLATFORM, S00, S01, SPEC-V2,
  T0) hold old baselines whose WBS ids are the old 54.
- **The WBS rows do not exist in the live record**: the live snapshot has 54 old WPs and 0
  `wbs_dependencies`; the A3 294 WPs + 3,155 needs edges are not recorded. Once tranche 0 is
  authorised and the sequencing gate turns on, `wp_baseline_gaps` would refuse every A3
  `wp:<uuid>` with "names no WBS node in the sequencing record".
- **A4 acceptance is unsigned**: `docs/plans/architecture/a4-acceptance-dossier.md:4` ("status:
  draft — prepared for the owner; acceptance UNSIGNED") and :143 ("Owner acceptance form —
  UNSIGNED"); :141 records that tranche-0 authorisation is blocked by
  `registry-tranches-reopen` and `surface-authorise-planned-genesis`. The 13 recording gaps
  (:99-107) include `surface-wbs-dependency` ("no governed action creates WBS-to-WBS `needs`
  edges (3,155 edges)"), `prerequisite-work-package-card` (the 294 WPs carry no `card_id`) and
  `prerequisite-owner-acceptance`.
- What A4 has recorded so far (live snapshot): project `meta.tranche` matches A3 on 80/80
  projects, the 203 project-level `needs` edges equal A3's, tranches 0–13 re-baselined to
  `planned`, 14–17 retired. WBS, baselines and architecture contracts are not yet recorded.
- `docs/evidence/architecture/wp-backfill-2026-12-26.md:64-66` says it outright: "The live
  design-pack-data snapshot still lags the A3 plan (54 vs 294 work packages until A4 records
  the re-baseline); until then `wp:<uuid>` labels naming A3 nodes would not resolve in the
  hierarchy gate."

So "Ready" overstates: the honest state before tranche 0 is authorised is "planned / awaiting
tranche authorisation", not Ready.

## Check 4 — Does anything show the todo to a human?

**Verdict: the Projects v2 board shows it and is consistent with the A3 plan; nothing else
does, and the board is private, unlinked and its sync is currently failing.**

- **GitHub Projects v2 org #2 `conveyor programme`**: 294 WP rows with State Ready(56)/Blocked
  (238), Tranche, Project, Work package, Acceptance/Scenarios/Tasks fields. Consistent with the
  A3 plan graph. It is private, not linked from `CLAUDE.md`, `03-DELIVERY.md`, the pickup skill
  or `PROGRAMME-PROGRESS.md`, and it has 3 extra unit-issue items (#2042, #3023, #4146) with no
  `State`, and 5 draft items for S06a WPs (no anchor issues).
- **Board sync is failing**: `.github/workflows/project-board.yml` requires
  `PROJECT_BOARD_TOKEN`; live workflow runs 52073913073 (07:16Z) and 52073376040 (07:11Z) are
  `failure`. PR #4155 ("project-board workflow mints the ci-bot App token and defaults to the
  programme board") is OPEN. The board's current content was produced by a one-off sync, not a
  working schedule.
- **Studio page**: no A3 plan; renders the live snapshot (84 projects, 54 old WPs, 14 planned
  tranches) and the static 2026-12-25 `docs/design/programme-truth.js` ledger (`snapshot_git_sha
  9881ea20…`, 83 projects, 54 WPs, classes CLAIMED_DONE_UNPROVEN 43 etc.) in the "Programme
  truth — what is done and what is still todo" panel (`docs/design/v2.js:8919-9005`), with the
  HISTORICAL mismatch banner because the live snapshot sha is `4b68fda4…`.
- **`docs/plans/PROGRAMME-PROGRESS.md`**: dated 2026-12-25, pre-U2 and pre-A3; figures contradict
  the live record and the A3 plan (see Check 1). Not regenerated after the reset/re-baseline.

## Check 5 — Gaps (what is wrong/misleading, what is missing)

**G1 — Two WBS truths; the gates read the stale one.** The board and the 289 anchors are built
from `docs/plans/architecture/a3-remediation-plan.json` (294 WPs, 3,155 needs edges), while every
gate (`board.py`, `pr_contract.py`, `issue_integrity.py`, `programme_hierarchy.py`) reads the
live `docs/design/data/msp.json` (54 old WPs, 0 `wbs_dependencies`, no A3 WP id). Evidence: live
`msp.json` counts; `grep` for A3 WP id `b9e20b7d` in live snapshot = 0; `wp-backfill` doc :64.
Until A4 records the WBS (blocked by `surface-wbs-dependency` and `prerequisite-work-package-card`)
the sequencing gate, once in force, will refuse every A3 `wp:<uuid>`.

**G2 — "Ready" is misleading and unenforced.** 56 Ready = tranche-0 WPs with no needs edge; but
tranche 0 is `planned`, 0/294 A3 WPs are in any accepted scope baseline, the live WBS lacks them,
and the owner acceptance is unsigned. Meanwhile the sequencing gate is not in force (0 authorised
tranches), so no gate refuses a Blocked WP either: `board.py --contract 4048` (Blocked) exits 0.

**G3 — A Ready WP cannot be claimed or delivered end to end today.**
- Discovery: anchors carry no `unit` and no `status:*` label; `CLAUDE.md:146` and
  `issue-pickup/SKILL.md:16` list only unit issues.
- Contract: `board.py:2027-2028` returns ready for every non-`unit` issue (vacuous); `--dor` same.
- Branch: `block-unready-claim.py:53`, `block-over-cap-lane.py:44`, `board.yml:123` match
  `issue/` only; `wp/` branches bypass all three (and the WIP cap).
- Preflight: `preflight.yml:28` lacks `wp/**` (PR #3837 open).
- PR: `block-unissued-pr.py:53,539` denies `wp/` heads (PR #3847 open); the legacy
  `issue/<anchor>` head fails `pr_contract.py` on main because the anchor body has no unit
  contract (`unit_dor_unmet`, no `@verify` ids, Tranche 0 planned).
- Docs: no skill/doc describes claiming a work-package anchor; design doc G1/G2/G3 deferred.

**G4 — PR #3847 as written would make all 289 anchors "not ready" and still demands the unit
contract on the anchor issue.** Its `readiness_verdict` includes `work-package` labels in
`contract_gaps` with no anchor exemption and `lineage_gaps` skipped for 12-26 issues; measured
`ready:false` with 12 gaps on #3861. Its `pr_contract.py` still calls `contract_gaps(pr_body,
issue_body)` (line 1302) against the anchor issue. The anchor body says the four artefacts live
on the PR body; design G2 says the same; the code contradicts both.

**G5 — Human surfaces are stale or absent.**
- `PROGRAMME-PROGRESS.md` (2026-12-25) contradicts the live record and the A3 plan.
- `docs/design/programme-truth.js` (static 2026-12-25 ledger, `snapshot_git_sha 9881ea20…`) is
  rendered as the studio's "what is still todo" panel and is permanently HISTORICAL against the
  live snapshot (`4b68fda4…`).
- The studio has no A3 plan view and no Ready list; the only Ready view is the private Projects
  board, unlinked from any entry point, whose sync workflow is failing (PR #4155 open).

**G6 — Lineage drift between anchors and legacy units.** Five open `unit` issues carry the same
`wp:<uuid>` as an anchor (`#3834/#3850/#3851/#3852/#4164` ↔ anchor #4045 for T0
`wp:9c5ba6b7…`; `#2042` is `status:ready` and carries `wp:02aa2910…` ↔ anchor #4024 for S18).
`wp_backfill.py` / design G1 assume one work package = one anchor + one PR. The board also
carries those unit issues as 3 extra items with no `State`.

**G7 — Anchor coverage is 289/294 and undocumented.** The 5 missing anchors are all S06a WPs
(S06a is `archived` in the record and plan); the board shows them as 5 draft items in tranche 6
with no issue. Fine if intentional, but nothing records the exclusion rule on the board or in
the anchor script (not in main — issue #3850 is OPEN).

## What should be fixed

1. **Finish the record before anything says Ready.** Record the A3 WBS (294 WPs + 3,155 needs
   edges) and the scope baselines through the governed path (close the `surface-wbs-dependency`
   and `prerequisite-work-package-card` gaps), refresh `design-pack-data`, then re-derive the
   board. Add a guard in `project_board.py`/`work_package_lineage._board_state` (or the sync)
   that refuses to publish `Ready` for a WP absent from the live record or whose tranche is not
   `authorised`/`closed` — show e.g. `Blocked (tranche planned)`.
2. **Define and document "Ready" as authorised work**: no unmet `needs` in the live record AND
   project in the unique authorised active tranche AND WP in the project's accepted scope
   baseline. Until then the board should not use the word Ready for the 56.
3. **Land the claim path**: merge #3847 and #3837, and fix #3847 first — (a) give the anchor
   issue an exemption from the unit content contract (validate the four artefacts on the
   work-package PR body, per design G2), or add the sections to the anchor template and
   backfill the 289; (b) make `lineage_gaps` apply to anchors created 2026-12-26; (c) extend
   `block-unready-claim.py`, `block-over-cap-lane.py`, `block-unissued-pr.py`, `board.yml`
   branch-claim and `preflight.yml` to `wp/<key>-<wp8>-<slug>`; (d) make the sequencing gate
   enforce against the A3 WBS once the record has it.
4. **Surface the todo where sessions look**: add the work-package claim protocol (anchor issue,
   `wp/` branch, board URL) to `CLAUDE.md`, `docs/plans/03-DELIVERY.md` and the `issue-pickup`
   skill; make `issue-pickup`/a script print the Ready WPs from the board/plan; link the Projects
   board from the entry contract.
5. **Regenerate the human records from the current snapshot**: `PROGRAMME-PROGRESS.md` (dated
   2026-12-25) and `docs/design/programme-truth.js` (static 2026-12-25 ledger); land the
   project-board token fix (#4155) so the board syncs on schedule.
6. **Reconcile legacy unit issues carrying A3 `wp:<uuid>` labels** (#2042, #3834, #3850, #3851,
   #3852, #4164, #4146) with the anchors (one WP → one anchor + one PR); remove or annotate the
   3 non-WP board items.
