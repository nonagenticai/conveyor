---
document_id: "01a27589-7a9d-73c8-943c-46d76af9a1da"
version: 1
title: "Closure review — CI, runners and platform (PLATFORM)"
project: "PLATFORM"
unit: ""
category: "closure-review"
published_at: "2026-12-14T17:32:53.395431+00:00"
---

# Closure review — CI, runners and platform (PLATFORM)

## Outcome vs acceptance

The tranche-0 scope is delivered on the closed units #17 and #526 and on the platform row's own rework, with #16 open:

- **The public CI truth.** `ci-public.yml` is the canonical public mirror; the impossibility of calling the private archetype from a public repository is recorded in its header, and the mirror runs the archetype's rust-library gates. A run at the final head produced a verdict inside its declared ceilings, with queue wait and wall time on the run (#17 at `83f774c3`).
- **The rework.** The tranche-0 projects were reworked by the reconstituted lifecycle, and the instrument is re-runnable: `governance/conformance.json`, `audit-programme-conformance.py --strict --self-test`, `programme-record.py`, `verify-project.py` with `acceptance/programme/PLATFORM.toml` (#526, closed).
- **The platform row.** Green on nine executable checks with zero failures, verdict `green` at snapshot `81e9ec6d` (2026-11-26): approved charter, three approved baselines, the PI cadence and refinement rows for tranche 0, five WBS nodes with the four WSJF inputs, demo credits, no open P0 product finding, no unresolved P0/P1 package.

Against the plan's acceptance targets, queue wait and wall time are recorded and the suite fits its ceiling. The p95 heavy-runner queue under two minutes, warm full validation under fifteen minutes and docs-only feedback under two minutes are not evidenced; shard 1 measured 19m33s.

## Evidence

- #17's completion table at `83f774c3`, one row per part; #17 closed.
- #526 closed. Tranche 0 was closed and reviewed 2026-11-17; under the 2026-11-27 scope change #526 lands tranches 0 to 5 and the tranche-6 governance, and the tranche-6 member packs and tranches 7 to 13 continue in #838 and its successors.
- `docs/evidence/rework/PLATFORM.json` — green, nine checks, zero failures at snapshot `81e9ec6d`, generated 2026-11-26.
- `docs/evidence/rework/PLATFORM.md` — the 2026-11-21 note, green at six checks at `d7293f96`.
- `acceptance/programme/PLATFORM.toml` — the manifest those checks discharge, and the repository's `scripts/verify-project.py` as the runner.

## Open items

1. #16, the queue sweep and merged-branch cleanup, is still open; its evidence document `docs/evidence/2026-11-12-delivery-system.md` is the unit's record, and this review does not claim it complete.
2. The plan's speed budgets with no recorded measurement at tranche 0: heavy-runner queue p95 under two minutes, warm full validation under fifteen minutes (19m33s on shard 1 is the best measured), and docs-only PR feedback under two minutes.
3. The plan's pilots not evidenced as accepted: sccache hit rates, Cargo and Docker cache persistence, one disposable Postgres 18 per job with cross-process setup coordinated by a database advisory lock, nextest with bounded concurrency, and the section 1.3 always-running change classifier with its final gate.
4. The 2026-11-20 owner direction supersedes the plan's local-hook budget: no Rust compilation on local hardware; the compile verdict is the GitHub-hosted `preflight.yml`, and the non-compiling hooks remain only as fast local checks.
5. PLATFORM stays `active`; the programme's remaining tranches and the tranche-6 member packs continue in #838 and its successors and may return platform changes to this row.

## Decision

The tranche-0 review accepts the delivered scope, and this closure review records its decision: PLATFORM is a standing row and does not close. The gate's own words are "The standing platform row carries an approved charter and a baseline; it does not close." The open items above are carried by the live registry and the continuing lane; they are named here, not waived, and none is reported as complete.

## Links

- Plan: `docs/plans/development-process-speed.md`.
- Units: #16 (open), #17 (closed), #526 (closed), #838 (successor).
- Record: `acceptance/programme/PLATFORM.toml`; `docs/evidence/rework/PLATFORM.json`; `docs/evidence/rework/PLATFORM.md`; programme registry key `PLATFORM`.
