---
document_id: "01a27589-77b4-723c-b5c4-0b8ee30e3ce7"
version: 1
title: "Acceptance criteria — CI, runners and platform (PLATFORM)"
project: "PLATFORM"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:32:54.691936+00:00"
---

# Acceptance criteria — CI, runners and platform (PLATFORM)

## Scenarios

- The public mirror is canonical: no `ci.yml` exists at main, and `ci-public.yml` runs fmt, clippy with `-D warnings`, nextest, doctests and cargo audit (#17 P1 and P2).
- A run at the final head concludes every job inside its declared timeout — `checks-shard` declares 120 minutes, the image job 60 minutes (#17 P3.1).
- Every completed run records its queue wait (`run_started_at - created_at`) and wall time in the job summary (#17 P4.1).
- A cancelled run is classified from its job timeline as superseded, timed out or evicted (#17 P3.3).
- One issue is one branch and one PR carrying `Closes #<n>`; the PR opens only after the acceptance command is green locally; the CI budget is two runs per issue.
- A documentation-only change runs the cheap checks and the final gate still verifies every applicable check (plan section 1.3).
- The PLATFORM row discharges its declared gate on a fresh snapshot: approved charter, three approved baselines, a PI cadence and refinement row for tranche 0, five WBS nodes carrying the four WSJF inputs, demo credits on accepted deliverables, no open P0 product finding, no due mandatory artefact, no unresolved P0/P1 package (`acceptance/programme/PLATFORM.toml`).
- The strict conformance audit carries no P0/P1 entry for PLATFORM.
- The tranche-0 rework publishes each project's Delivery set to the design site.

## Verify commands

- `gh run view 42680838271 --json jobs,event` — the audit's measured run; timeouts and cancellation classification read from the job timeline.
- `git grep -n 'cargo fmt\|cargo clippy\|cargo nextest\|cargo audit' origin/main -- .github/workflows/ci-public.yml` — the rust-library gate parity.
- `python3 scripts/verify-project.py --project PLATFORM --snapshot retained-snapshot/81e9ec6d653cd8d337d4c82aee693afb7a78405e` — the standing-row gate.
- `python3 scripts/audit-programme-conformance.py --strict` — no P0/P1 entry for PLATFORM.
- `python3 scripts/check-output-standard.py` — the Delivery headings.
- `node docs/design/scripts/check-data.cjs` — the design pack's data is consistent.

## Results

- **Met.** The public mirror is canonical and gate parity is recorded (#17 P1 and P2 at `83f774c3`). The suite verdict lands inside its ceilings: shard 1 19m33s and shard 2 12m40s against 120 minutes, image 14m42s against 60 minutes. Queue wait and wall time are recorded: `created_at = run_started_at = 18:35:16Z`, 0 s queue, about 19m56s at the checks job, written to the job summary. The standing row is green: nine checks, zero failures, verdict `green` at snapshot `81e9ec6d`, generated 2026-11-26. #17 and #526 are closed.
- **Not met or not evidenced at tranche 0.** The plan's heavy-queue p95 under two minutes, warm full validation under fifteen minutes and docs-only feedback under two minutes have no recorded measurement; shard 1's 19m33s is the best measured full-suite figure. sccache hit rates, Cargo and Docker cache persistence, one disposable Postgres 18 per job and nextest bounded concurrency are proposed pilots with no recorded acceptance.
- **Superseded.** The plan's local commit-hook budget was rewritten by the 2026-11-20 owner direction: local Rust compilation is retired, and the compile/lint verdict is the GitHub-hosted `preflight.yml`.

## Status

met for the tranche-0 scope — the CI truth, the unit protocol and the rework instrument are delivered and green. The plan's remaining speed targets are open, continuing platform work carried by the live registry; they are not waived, and #16 remains open.

## Links

- Plan: `docs/plans/development-process-speed.md` "Findings", sections 1 to 4, "Acceptance targets".
- #17 evidence table at `83f774c3`; `docs/evidence/rework/PLATFORM.json`; `acceptance/programme/PLATFORM.toml`.
