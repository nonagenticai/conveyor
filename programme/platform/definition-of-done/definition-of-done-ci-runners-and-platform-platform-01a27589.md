---
document_id: "01a27589-790e-7784-ba97-adc6a69046eb"
version: 1
title: "Definition of done — CI, runners and platform (PLATFORM)"
project: "PLATFORM"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:32:53.256930+00:00"
---

# Definition of done — CI, runners and platform (PLATFORM)

## Acceptance criteria

| Criterion | Verify |
|---|---|
| The public mirror is canonical and gate-parity with the archetype's rust-library set | `git grep -n 'cargo fmt\|cargo clippy\|cargo nextest\|cargo audit' origin/main -- .github/workflows/ci-public.yml`; no `ci.yml` at main (#17 P1 and P2) |
| A run at the final head concludes inside its declared timeouts | `gh run view` on the 2026-11-24 run recorded on #17 — shard 1 19m33s, shard 2 12m40s against 120 minutes, image 14m42s against 60 minutes |
| Every completed run records queue wait and wall time | the checks job's job summary — 18:35:16Z, queue 0 s, wall about 19m56s at `83f774c3` |
| A cancelled run is classified from its job timeline | `gh run view` with the jobs and event fields (#17 P3.3) |
| PLATFORM's declared gate discharges on a fresh snapshot | `python3 scripts/verify-project.py --project PLATFORM --snapshot retained-snapshot/81e9ec6d653cd8d337d4c82aee693afb7a78405e` — green, nine checks, zero failures |
| No P0/P1 conformance entry for PLATFORM | `python3 scripts/audit-programme-conformance.py --strict` |
| The Delivery documents carry the standard's required headings | `python3 scripts/check-output-standard.py` |

## Evidence at completion

#17 carries a full evidence row per part at `83f774c3`: P1.1 the absent `ci.yml`, P2.1 the five gates, P3.1 the times inside the ceilings, P4.1 the queue-wait instrument. #526 is closed; tranche 0 was closed and reviewed 2026-11-17, and the rework instrument is re-runnable — `governance/conformance.json`, `audit-programme-conformance.py` with `--strict` and `--self-test`, `programme-record.py`, `verify-project.py` with `acceptance/programme/PLATFORM.toml`. Under the 2026-11-27 scope change, #526 lands tranches 0 to 5 and the tranche-6 governance, with the tranche-6 member packs and tranches 7 to 13 continuing in #838 and its successors. PLATFORM's record: `docs/evidence/rework/PLATFORM.json` green at nine checks and zero failures, generated 2026-11-26; the note of 2026-11-21 green at six checks at `d7293f96`. #16 remains open; this document does not claim the queue sweep complete.

## Repo gate

The PR's CI is `ci-public.yml`: `checks-shard` runs fmt, clippy with `-D warnings`, nextest, doctests and cargo audit, and the image job builds beside it. `issue-dor.yml` refuses an unready issue, and repository guards deny a PR unless the head is `issue/<n>-*` and the body carries `Closes #<n>`, failing open only on an unparseable command. Since the 2026-11-20 owner direction local Rust compilation is retired: the git hooks run `cargo fmt --all -- --check`, `cargo metadata --locked --format-version 1` and actionlint on changed workflows; the compile/lint verdict is the GitHub-hosted `preflight.yml`, and `cargo-guard.py` on m4 is for interactive work only. Commits are signed off for DCO; the CI budget is two runs per issue.

## Merge and closure

Each issue closes through its one PR on `issue/<n>-<slug>`; slices are commits and never get their own PR. The merge queue is the single integration gate, and a squash merge is verified by its merge commit and an empty tree diff before the branch is deleted. Closure evidence follows the #302 gate. PLATFORM itself does not close: the standing row's gate reads "The standing platform row carries an approved charter and a baseline; it does not close."

## Links

- Plan: `docs/plans/development-process-speed.md`; `docs/plans/03-DELIVERY.md` issue content contract.
- Units: #16 (open), #17 (closed), #526 (closed), #838 (successor).
- Record: `acceptance/programme/PLATFORM.toml`; `docs/evidence/rework/PLATFORM.json`.
