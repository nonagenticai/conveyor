# Research capability — next session (long-lift lane)

**Lane:** `lane/research-capability` · **Worktree:** `.worktrees/research-capability` ·
**Design:** `README.md` · **Plan:** `PLAN.md` · **Tracking issue:** the long-lift issue created with
this lane (search `gh issue list --search "research capability long-lift"`).

## Lane rule

One long-lived lane, slices committed locally on `lane/research-capability`. Push the lane branch
when a slice integrates. Open **one** non-draft PR per **major work item** (a coherent capability
group, e.g. R1–R3 as "research kernel: organisation, protocol, corpus, evidence spine"): push the
lane HEAD to `issue/<lead-n>-<slug>` and open the PR carrying `Closes #<lead>` plus one
`Closes #<each absorbed issue>` line. Slices never get their own PR. No draft PRs, no CI probing,
no force-push, no local Rust compile (`preflight.yml` is the compile loop on the pushed lane
branch). One bounded check per CI wait, then leave.

## Where things stand

- Design and plan authored on the lane (R0), 2026-12-22, baseline `origin/main@e14904175c`.
- Nothing implemented yet. The lane's first commit is the claim marker.

## First steps

1. Read `README.md` and `PLAN.md` in the worktree; `git fetch origin` and check `origin/main` for
   new work touching the files a slice names (re-measure before editing; the design's line numbers
   are not pinned).
2. Start with **R1** (research organisation + profile). Before writing the migration, measure:
   - `seed/organisation.json` and `crates/store/src/seed_organisation.rs` (how departments/jobs are
     seeded; AHTAPol's draft jobs);
   - the latest migration number (`git ls-tree origin/main migrations/ | tail`), `migrations/README.md`,
     `crates/store/src/migrate.rs` MIGRATOR vector, `scripts/check-migration-ledger.py`,
     `scripts/grants-runtime.sql`;
   - the `ActionSpec` macro pattern in a recent action module and `crates/actions/tests/parity_http_mcp.rs`
     `samples(&ctx)`;
   - the design pack / served-spec regeneration (`bash scripts/ci/design-pack.sh`) if actions or
     entities change.
3. Implement R1 as commits on the lane; run `bash scripts/ci/early-gate.sh` and
   `bash scripts/ci/push-check.sh`; push `lane/research-capability`; the push runs `preflight.yml`
   (the compile/lint verdict). Fix preflight reds locally and push again — that is the compile
   loop, not a PR.
4. R1 → R2 → R3 are the first major work item (research kernel). When they are mostly done and the
   affected gate is green (`bash scripts/ci/gate-affected.sh`), push the lane HEAD to
   `issue/<lead-n>-research-kernel` and open the one non-draft PR.

## Boundaries that must not drift

- No new microservice, no separate research database, no graph database, no n8n orchestration.
- No canonical regulatory table/API/event/schema/migration/activation before the regulatory ADR is
  accepted by the architecture owner **and** a seated legal-governance owner; ordinary legal source
  documents may always be captured as source + document + evidence.
- Interpretation ceiling while the legal-governance seat is vacant: nothing above `machine_proposed`
  / `non_authoritative_summary` may be accepted.
- Automatic exclusion, appraisal, interpretation and publication stay human by default; an
  automation policy is tenant configuration and never code.
- Archived repos are reference only; no runtime dependency.
- No human approval, owner, or ADR signature is ever written by a session.
