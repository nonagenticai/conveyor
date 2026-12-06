# SAFe 6.0 conformance — implementation plan

**Unit:** issue #1595 · **Lane:** `issue/1595-safe-60-conformance` · **Baseline:** `main@5286f0283`
(2026-12-05) · **Decision record:** SPEC_V2 §15.1 D79 (proposed)

## Context

`docs/SPEC_V2.md` §8.2 borrows SAFe as the programme cadence and §8.6 honestly disclaims a
compliance badge — but the borrowing stops being load-bearing at the structural level. A verified
gap analysis (`docs/evidence/2026-12-05-safe-gap-analysis.md`, W1–W13) found missing levels,
taxonomy, PI commitments, portfolio instruments, roles, flow measurement, runway/NFR rows, gate
kinds and any framework version pin. Meanwhile `seed/output-standard.json` already declares eight
**mandatory SAFe templates** (`safe-portfolio`, `safe-art`, `safe-cadence`, `pi-plan`,
`pi-objectives`, `system-demo`, `inspect-adapt`, `epic`) whose verifiers pass on proxies — for
example "Strategic themes" derives from `benefit_profiles` and "Value streams" from `benefit_links`
— because the typed rows do not exist.

The owner's instruction is to **fully and durably enhance the implementation**: pin SAFe 6.0 as the
conformance target and close the gaps (option A), with the Large Solution level explicitly excluded
as correct scoping for a single-value-stream programme. Delivery is **one work-package issue, one
lane, one worktree, one pull request**.

## Review of the gap analysis (what stands, what is overstated)

Re-verified against `origin/main`, not the analysis's own claims.

**Stands:** W1 (levels: portfolio → programme → project → card; no value-stream/team/epic row),
W3 (the `capability` name collision), W4 (no PI timebox or tranche link), W5 (no commitment half),
W6 (no portfolio instruments), W7 (no SAFe role titles), W10 (no runway/NFR rows), W11 (Large
Solution absent and unstated), W12 (no edition pin), W13 (gate keys are free text).

**Overstated — this plan corrects them:**

- **W2:** `seed/catalogue.json` carries `architecture_epic`, `development_feature_new/update` and
  `research_spike`. The gap is that card types are tenant templates, not a hierarchy: no
  epic→feature→enabler links, no portfolio/ART binding.
- **W8:** flow metrics **exist** — `crates/actions/src/metrics/mod.rs:754` computes throughput,
  lead time, cycle time and flow efficiency. The gap is velocity, predictability / PI-objective
  attainment and team/ART rollups (they depend on W2/W5).
- **W1 (partly):** §8.2 maps Programme/ART to `programme`, so an ART-shaped row exists — but it
  carries no teams, no PI link and no ART instruments, and it is conflated with the MSP programme.
  The owner's model (2026-12-05) is that the **tranche** is the ART; this plan adopts it.
- **W4 (partly):** §8.3 states "a tranche is not a PI" — the axes are deliberately distinct. The
  defects are the missing PI timebox and the missing containment link, not their distinctness.
- **W13 (partly):** `approval_policy` making a gate waivable is a deliberate tenant control; the
  defect is that gate keys are unenumerated free text.

## Decisions (taken, not open)

1. **Option (A): pin SAFe 6.0 and close the gaps.** Large Solution (solution trains, solution
   intent, supplier coordination) is excluded and stated in §8.2/§8.6, in D79 and in the output
   standard's concept map.
2. **Additive naming, no rename.** `capability` stays the AI-agent aggregate; the business
   capability becomes `business_capability`, plus `COMMENT ON TABLE capability` and a §8.2 note.
   Renaming a live aggregate is blast radius with no conformance gain (migrations are expand-only).
3. **The programme tranche is the ART** — a group of projects around a common topic/area within a
   programme. No separate `art` table. Teams are persistent rows joined to a tranche; PI cadences
   belong to a tranche; features are tranche-scoped; the RTE seat scopes to a tranche.
4. **Tranche ≠ PI, but a PI is contained in a tranche** (`programme_cadence.tranche_id`) and every
   PI carries a timebox (`starts_on`/`ends_on`).
5. **Two conformance instruments, both truthful.**
   - The pin is machine-checked: `seed/output-standard.json` gains `standards.editions` and a
     concept→implementation map; a Rust test asserts every template's standard declares an edition
     and every `implemented` claim resolves to a `CREATE TABLE` in `migrations/` or an action in the
     live registry. Completeness (every required concept present) is added by P9.
   - The record is strengthened, never worsened: a new `msp.json` source is marked
     `projection: live` (design-pack CI resolves pointers against the published pack) and
     `optional: true`; a proxy is re-pointed only after the same migration backfills a row that
     keeps the section evidenced on the live snapshot. Removing the fallbacks is a post-publish
     commit on merged main — the one residual cost of the single-PR shape.
6. **Roles are seed rows** (`seed/organisation.json` jobs), not a new role table.
7. **Flow metrics are computed on read**, never stored (the WSJF precedent).
8. **Gates become schema:** a **global** `gate_kind` vocabulary + FK `approval.gate → gate_kind.key`,
   the distinct existing gates backfilled first, and a `BEFORE INSERT OR UPDATE OF gate` trigger
   that auto-registers an unknown gate as boundary `other`. Global rather than tenant-scoped because
   `approvals.request` accepts arbitrary gates and fixtures insert approvals directly; a trigger
   cannot be bypassed. The SAFe value-boundary gates are seeded with their real boundary.
9. **One work-package issue with nine parts.** Absorbed work is checklist items and commits on the
   lane, never its own PR.
10. **Release on demand (W9) is a mapping, not a pipeline:** add `release` to the cadence kinds, map
    the existing release evidence in §8.2, and state the non-claim (conveyor records releases; it
    does not deploy estates).

## Target shape (all additive)

```
portfolio
  └ value_stream            (new; programme.value_stream_id)
      └ programme           (exists)
          └ tranche (ART)   (exists; + name/topic; shares the programme's `shared_config`)
              ├ team ⟷ tranche membership (new persistent team rows)
              ├ PI cadence   (programme_cadence kind='pi', tranche_id, starts_on/ends_on)
              │    ├ pi_objective (per team; planned/actual business value)
              │    ├ pi_risk      (ROAM: resolved|owned|accepted|mitigated)
              │    └ pi_confidence_vote (per team, 1–5)
              └ project     (exists; + tranche_id backfilled from meta.tranche)
                    └ card  (work package = SAFe story)

epic (portfolio; horizon, lean business case, funding, kanban state)
  └ feature (tranche = ART, team, enabler kind)
      └ card (card.feature_id)
business_capability (new; feature.realises via trace_link)
nonfunctional_requirement (new profile; governed_asset kind='requirement')
gate_kind (new registry; approval.gate FK)
strategic_theme / value_stream_budget (new; portfolio governance)
```

## Parts (dependency order)

Each part is a commit group on the lane. Migration numbers are provisional until the design pass of
each part confirms the next free number.

| Part | Gap | Delivers | Acceptance |
|---|---|---|---|
| **P1 — Pin & statement** | W12, W11, W9 (docs) | SPEC_V2 §8.2 rewritten to the tranche-as-ART model, §8.6 updated, §15.1 **D79** (proposed); `standards` editions + concept→implementation map in `seed/output-standard.json` (version 5→6); `crates/actions/tests/framework_targets.rs`; in-repo plan + analysis; SPEC digest re-pin | `framework_targets.rs`; `check-output-standard.py`; `seed-adr-register.py --check`; docs link check |
| **P2 — Levels** | W1 | migration 0144: `value_stream`, `team`, `tranche_team`; `programme.value_stream_id`; `programme_tranche.name`; `project.tranche_id` (backfilled from `meta.tranche`); position scopes `value_stream|tranche|team`; 11 actions (`value_streams.*`, `teams.*`, `tranche_teams.*`); snapshot rows; safe-portfolio/safe-art sources | round-trip + backfill + position-scope tests; `--check-category safe-portfolio` |
| **P3 — Work items** | W2, W3 | migration 0145: `business_capability`, `epic`, `feature`, `card.feature_id`; `COMMENT ON TABLE capability`; 12 actions + `cards.remove_feature` (P3.4, the unlink the absent-means-unchanged convention could not express); snapshot; epic template sources | epic→feature→card chain; feature-team membership refused outside the tranche; a card's feature link is clearable; `--check-category epic` |
| **P4 — Cadence & PI commitments** | W4, W5 | migration 0146: cadence `tranche_id`, `starts_on`/`ends_on` + window CHECK, `release` kind; `pi_objective`, `pi_risk`, `pi_confidence_vote`; 10 actions; snapshot; pi-plan/pi-objectives sources | PI in a tranche with per-team objectives/risks/votes; `--check-category pi-plan`, `pi-objectives` |
| **P5 — Portfolio governance** | W6 | migration 0147: `strategic_theme`, `value_stream_budget` (whole cents: `amount_cents`), epic horizon/business case/funding (`funded_cents`) + the guardrail; 9 actions; snapshot; safe-portfolio sources | budget guardrail refuses over-allocation; epic transition state machine |
| **P6 — Roles** | W7 | nine SAFe jobs in `seed/organisation.json` (draft catalogue rows, `definition: {}`) | `cargo test -p conveyor-store --test organisation --test seed_organisation_limits` |
| **P7 — Flow & predictability** | W8 | `metrics.flow` accepts `programme_id`/`tranche_id`/`team_id`; `metrics.predictability` (planned vs actual objective value, team breakdown, nulls never zeros), computed on read; snapshot `msp.predictability` | fixture: two teams, two PIs → expected velocity and predictability; no stored metric rows |
| **P8 — Gates as schema** | W13 | migration 0149: global `gate_kind` (key PK, boundary CHECK, required_decisions); backfill distinct gates; trigger auto-registers unknown gates as `other`; FK; SAFe value-boundary kinds; `gate_kinds.list` | arbitrary gate inserts and registers; seeded SAFe kinds carry their boundary |
| **P9 — Runway & NFR** | W10 | migration 0148: `nonfunctional_requirement` profile (ISO 25010 quality attribute, exactly-one scope, target, measurement, status) + 4 actions; enabler→artefact trace endpoint types; snapshot; §8.2 | NFR round-trip; enabler→artefact trace resolves; completeness assertion on the concept map |

Build order rationale: P1 pins the target; P2 precedes P5 (budgets hang off value streams) and P3
(features may reference teams); P4 needs P2+P3; P7 needs P4 (predictability reads PI objectives);
P9 needs P3's enabler kind and lands before P8; P8 touches approval creation and lands after every
new action exists, so it takes the final part and the PR's full CI.

**Migration numbering (S5, 2026-12-05):** `origin/main` landed
`0137_process_step_routing.sql` and the open peer PR #1590 claims 0135/0136/0138/0139, so the
lane renumbered above every current claim: P2 = `0142_safe_levels`, P3 = `0143_safe_work_items`,
P4 = `0144_safe_cadence`, P5 = `0145_safe_portfolio_governance`, P9 = 0146, P8 = 0147 (S7
renumbered again when the peer #1596 merged 0140/0141). The
ledger check compares sets (main already carries 134 -> 137), so the gap below 0140 is legal.
Every later session re-checks main's and every open PR's highest migration before a push and
renumbers again if the head collides.

**S10 renumber (2026-12-06):** main landed `0142_project_stage_backfill_rls.sql` (#1644), so the
lane moved up one: P2 = `0143_safe_levels`, P3 = `0144_safe_work_items`, P4 =
`0145_safe_cadence`, P5 = `0146_safe_portfolio_governance`, P9 = `0147_safe_runway`, P8 =
`0148_gate_kind` (files, headers and the embedded ledger).

**S13 renumber (2026-12-06):** main then landed `0143_inference_refusal_ledger.sql` (#1660), so the
six moved again: P2 = `0144_safe_levels`, P3 = `0145_safe_work_items`, P4 = `0146_safe_cadence`,
P5 = `0147_safe_portfolio_governance`, P9 = `0148_safe_runway`, P8 = `0149_gate_kind`.

## Session protocol (sequential sessions, one lane, one worktree)

- Branch `issue/1595-safe-60-conformance`; work in `.worktrees/issue-1595`; never commit in the
  shared root checkout.
- Before a branch: the four claim checks (`gh issue view`, `gh pr list`, `git ls-remote --heads`,
  `git log origin/main --grep`). The pushed branch is the claim.
- Each session takes the first part whose DoD row is still `to fill`; never re-plans a part.
- Commit per coherent change with `-s`; run the non-compiling local checks, the full mirror set and
  `bash scripts/ci/gate-affected.sh`; SQL-prove each migration on a disposable PostgreSQL 19.
- **Local phase (owner 2026-12-05):** no branch push at S4–S6. S7 carries P9 and the first push of
  the lane (P2–P7 + P9 + the P3.4 unlink), and reads the push-triggered `preflight.yml` conclusion
  once (≤10 minutes) — never dispatch it separately, because the dispatch cancels the push run.
  S8 carries P8, the full gate and the one PR. The `## Claim` HEAD moves at the S7 push.
- Fill the part's DoD row with the command, result and SHA; post a `<!-- handoff -->` comment even
  when continuing.
- Only the session that completes P8 opens the PR: one full local gate (`bash scripts/ci/gate.sh`)
  at the final head, then one non-draft PR with `Closes #1595`, the DoD table and the evidence.
  Budget: PR run, merge run, at most one fix run.
- Never publish the design pack from the lane; merged main publishes.

## Every session's mirrors

A new action or schema change touches all of them:

- `python3 scripts/check-registry-invariants.py --write` (registry.rs EXPECTED + length, API lib
  count, parity samples, `docs/design/data/actions.json`), then the same script without `--write` at
  a committed HEAD.
- Build `conveyor-server` through the sanctioned build route, then regenerate and check
  `served-spec.lock.json`; trust only a binary whose freshness is verified.
- `python3 scripts/build-walk-coverage.py --freeze` + the pinned counts in
  `scripts/ci/tests/walk_coverage.sh` (baseline 60 routes / 693 actions; this plan lands ~47 new
  actions, no new scopes).
- `python3 scripts/check-data-architecture.py --write` then `--check` (new tables and columns need
  the `CONTEXT_RULES` entries; a global vocabulary like `gate_kind` needs its allowlist).
- `python3 scripts/build-coverage.py --check` and `python3 scripts/build-v2-coverage.py --check`.
- `python3 docs/design/scripts/build-docs.py` when a document is added; expect to regenerate
  `documents.js/json` if main moves.

## Verification

Local, non-compiling (every session, at the exact head):

```bash
cargo fmt --all -- --check
cargo metadata --locked --format-version 1
python3 scripts/check-migration-ledger.py --check
python3 scripts/check-registry-invariants.py
bash scripts/ci/gate-affected.sh
```

SQL proof without a local Rust build: apply `migrations/*.sql` in order to a disposable PostgreSQL
19 database outside this repository, exercise the new CHECKs/FKs, then drop it. Compile and test
verdicts come from `preflight.yml` during the build and from the PR's CI at the end; the standards
categories are proven by `generate-standards.py --check-category` against a locally built snapshot.

Final acceptance = the issue's Definition of Done: every `@verify` scenario has a command, a result
and the SHA; the PR's full CI is green; the merge goes through the queue.

## Risks and open questions

1. **`approval.gate` FK (P8)** — `approvals.request` accepts arbitrary gate names and raw fixtures
   insert approvals directly, so a plain FK would break existing paths. The design is a global
   `gate_kind` vocabulary + a trigger that auto-registers an unknown gate as boundary `other`, with
   the distinct existing gates backfilled before the FK. The table is reference vocabulary (the
   `commercial_price` precedent) and is documented in the data-architecture `TENANCY_REASONS`.
2. **Output-standard re-pointing must never worsen the live record.** The snapshot is built from the
   live database, and design-pack CI resolves pointers against the published pack, so a new
   `msp.json` pointer without `projection: live` fails `pointer_defects` on the branch. Therefore
   every new collection source is marked `projection: live`; a source is re-pointed only by
   *adding* it (the old source stays) until a same-migration default row keeps it evidenced on the
   live snapshot.
3. **Snapshot shape** — a new row family is invisible to the pack until the snapshot carries it and
   the publish script writes it. Every part that re-points a template also extends the snapshot and
   proves the JSON pointer resolves.
4. **SPEC_V2 digest** — every SPEC edit re-pins `SPEC_V2_SHA256` and must pass `proof_programme`.
5. **Seed counts** — the nine role jobs move `crates/store/tests/organisation.rs` (created and
   skipped 28→37); each carries `definition: {}` so `releases_published` stays 5 and
   `seed_organisation_limits.rs` stays at five limits.
6. **Walk census / served-spec lock** — invisible to the local diff gate; every action part runs
   `check-registry-invariants.py`, the lock regeneration and `build-walk-coverage.py --freeze` with
   its pinned counts.
7. **Migration number** — 0134 is next at the baseline; each session re-checks and takes the next
   free number (other lanes may land first). Rebase on main before the PR; the merge queue squashes
   on the latest base.
8. **Peer lanes** — several sessions work in this repository. The lane stays file-disjoint where
   possible; the four claim checks and a `gh pr list` read happen before the claim and again before
   opening the PR. Generated-file overlap is handled by a commit on this lane, never a second PR.
9. **CI budget** — one PR run, one merge run, at most one fix run. Preflight dispatches are the
   compile loop and are not counted.
10. **Public-tree scrub** — the committed plan and analysis must pass `scripts/ci/no-private-refs.sh`
    (no internal hostnames, addresses or private repository slugs).

Open questions (defaults stated, not blocking):

- **Board authorisation** — the issue records tranche 0 (the `PLATFORM` project) as programme
  context; the board's authorisation of later tranche work is a separate human act.
- **Large Solution** — excluded; if a solution train is ever needed, that is a new decision, not a
  retrofit of these rows.
- **Release on demand (W9)** — mapped in §8.2 and given a `release` cadence kind; conveyor records
  releases, it does not deploy estates.
- **Portfolio-level standards subject** — the standards generator has no `portfolio` subject kind;
  `epic` instances stay project-level filtered by `programme_id` and the portfolio roll-up is
  documented. Adding a portfolio subject is a separate generator change.

## Out of scope

- Large Solution: solution trains, solution intent, supplier coordination (W11) — deliberate.
- Renaming the AI-agent `capability` aggregate — additive disambiguation only.
- A deployment/pipeline engine: conveyor records release evidence; it does not deploy estates (W9).
- Publishing the design pack from the lane — merged main publishes.
- Backward-compatibility shims: pre-prod is forward-only.
