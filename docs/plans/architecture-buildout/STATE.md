# Architecture buildout — shared-lane state ledger

**Lane:** `lane/architecture-buildout` · **Worktree:**
`/Users/georgedekker/Movies/nonagenticai/conveyor/.worktrees/architecture-buildout`

**Operating mode (owner direction 2026-12-21):** systematic build-out over multiple sessions, using
agents with their specific skills, in this one shared worktree; **no push and no GitHub/live-state
write until the owner approves**. All work is signed local commits. Full plan:
`~/.claude/plans/investigate-which-parts-of-linear-prism.md`.

## Session protocol

1. Read this file and `NEXT-SESSION.md`. `git status` must be clean. `git fetch origin` (read-only).
2. Pick the next pending, unblocked WP below. Dispatch the named agent/skill; one WP per slice.
3. Run the WP's harness scenarios + `bash scripts/ci/early-gate.sh`; record command + exit + SHA
   here; commit signed locally (`~/.claude/scripts/commit-with-retry.sh`).
4. Independent read-only audit (`validator-deep`) over the WP diff before moving on.
5. End of session: handoff block below (DONE / NEXT / NOT THIS LANE / BLOCKED) + the deferred
   checks that need a push or live access. Never push, never open a PR or issue.

## Phase 0 — adopt wave 1 into the shared lane (done 2026-12-21)

| Step | Result |
|---|---|
| `git fetch origin`; `origin/main` | `43bce1c4f7`; lane behind 0 after merges |
| Merge `issue/3146-pf1-v5-principles` (`98f1001cb4`) | `15b4b1c1c7` — clean, signed off |
| Merge `issue/3147-capability-domains` (`bd6757c1dd`) | `17305e66a3` — clean, signed off |
| Fix merge interaction: registry internal count 1092→1093 (`capabilities.portfolio`) via `scripts/check-registry-invariants.py --root . --write` | `4415f1e382` |

Migrations now present: `0232_capability_domain_vocabulary` (#3147), `0233_trace_link_meta`,
`0234_authoring_materialisation` (main) → **next free id is 0235**.

### Baseline verification (at `4415f1e382`, local static only)

| Check | Result |
|---|---|
| `bash scripts/ci/early-gate.sh` | OK (exit 0) |
| `arch_pf1_v5.sh` PU1.1–PU1.5 (#3146) | 5/5 PASS |
| `arch_capability_catalogue.sh` CU1.1–CU1.12 (#3147) | 12/12 PASS (CU1.12 after `4415f1e382`) |
| `artefact_metadata_enforcement.sh` METAENF.1–2 (#3152) | 2/2 PASS |
| `plateau_profile_extension.sh` PLAT.1–2 (#3115) | 2/2 PASS |
| `table_c_artefacts.sh` TABC.1–4 (#3116) | 4/4 PASS |
| `out_catalogue_edges.sh` OUTG.1–3 (#3119) | 3/3 PASS |
| `arch_kpi_heatmap_view.sh` KPI.1–3 (#3121) | 3/3 PASS |
| `preliminary_agent_roles.sh` PREAG.1–2 (#3156) | 2/2 PASS |
| `bash scripts/ci/tests/check-principles.sh` + `scripts/ci/check-principles.py --root .` | OK (AP-01…AP-33) |
| `python3 scripts/check-skills.py --check` | OK (35 skills, 4 agents) |
| `python3 scripts/check-migration-ledger.py --check` | OK (230 migrations) |

**Deferred until the owner approves a push / live checks:** Rust compile and lint
(`preflight.yml`), migration execution, API/integration tests, Playwright, any live probe.
No local cargo compile. Static harnesses prove source shape, not runtime.

## Queue

| WP | Issues | Status | Notes |
|---|---|---|---|
| WP-1 | #3153 (with #3152 done) | **next** | governance baseline: Design Board, procedures, contract chain, waiver PDCA. Live acts prepared only. Agents: `governance-manager` + `general-purpose` (`architecture-board-operation`, `programme-architect`, `bdd-delivery`). Verify `governance_followup.sh` GOVP.1–3 |
| WP-2 | #3154, #3155 (#3156 done) | pending | `general-purpose` (`architecture-maturity`, `architecture-rcda`, `standards-author`, `bdd-delivery`) |
| WP-3 | #3157 (#3119 done) | pending | `general-purpose` (`programme-architect`, `archimate-modeller`, `artifact-taxonomy`, `bdd-delivery`); `validator-deep` |
| WP-4 | #3115/#3116/#3121 verification | baseline PASS | re-run after later merges if touched |
| WP-5 | #3117 re-scope, #3120 re-key | pending | #3120: do **not** open GitHub issues locally |
| WP-6 | #3137 | pending | live acts prepared only |
| WP-7…WP-15 | #3150, #3151(+#3111), #3159, #3160, #3161, #3162, #3163, #3164(+#3111), #3165 | pending | model chain, order per `NEXT-SESSION.md` |
| P3 | #3182, #3183, #3185, #3067; #3184/#3186 needs-human | pending | GAP-01…GAP-14 folded into WP-3/WP-8, source-grounded only |
| M-A | tenant A strategy + brand content (merqi M8) | pending | local content + harness; live authoring + person approval are owner acts |
| M-B | acceptance receipts M8/M4/W1/BLOG/M5A–C/M5V/C1; missing M4 verify docs | pending | evidence only; mark live-pending truthfully |
| M-C | Wave D D1–D3, D5–D6 | pending | D2 blocked by other worktrees' blog fixes; live runs wait for bridge + approval |

**Do not touch:** other sessions' worktrees/branches — blog fixes #3248, #3250, #3273, #3274,
#3275; #2441; #2417.

## Session handoff (2026-12-21, session 1)

- **DONE (local commits only):** `15b4b1c1c7`, `17305e66a3`, `4415f1e382` on
  `lane/architecture-buildout` — wave 1 (#3146, #3147) adopted into the shared worktree; registry
  count fixed; baseline harnesses 33/33 PASS; early-gate, principles, skills, migration ledger OK.
- **NEXT (this lane):** WP-1 (#3153) — governance baseline, starting from the issue body and the
  `governance_followup.sh` GOVP.1–3 acceptance harness.
- **NOT THIS LANE:** blog fixes #3248, #3250, #3273, #3274, #3275 (own worktrees); #2441, #2417.
- **BLOCKED / PENDING APPROVAL:** push + `preflight.yml` compile verdict; PR creation; GitHub
  claim labels/comments; #3120 opening issues; #3183 live seed; #3184/#3186 human signatures;
  tenant-A live authoring/approval; Wave D live runs.
