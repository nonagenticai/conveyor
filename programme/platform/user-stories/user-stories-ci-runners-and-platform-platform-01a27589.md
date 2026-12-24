---
document_id: "01a27589-77b2-70b0-9fdd-2749a7e615f5"
version: 1
title: "User stories — CI, runners and platform (PLATFORM)"
project: "PLATFORM"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:32:52.863003+00:00"
---

# User stories — CI, runners and platform (PLATFORM)

## Personas

- **The delivery session** — claims one issue, pushes one lane branch, runs the acceptance command locally, delivers one PR.
- **The reviewer and second approver** — reads the issue's Definition of Ready, the PR's evidence and the CI verdict; the builder never certifies its own gate.
- **The programme office** — keeps the unit protocol, the issue content contract, the two-run CI budget and the rework queue.
- **The release manager** — needs the deployed revision distinguishable from a green PR.
- **The public reader** — reads the standards, the design pack and the reworked projects on the design site.
- **The CI operator** — owns `ci-public.yml`, the runner pool and the run-time instrument.

## Stories

- As a delivery session, I want the unit claimed by a pushed lane branch before the first commit, so that no two sessions build the same thing.
- As a reviewer, I want exactly one PR per issue carrying `Closes #<n>`, its Definition of Ready and its evidence, so that the merge is a decision on facts.
- As a delivery session, I want a public CI mirror that runs the archetype's gates — fmt, clippy `-D warnings`, nextest, doctests and cargo audit — so that a green verdict means what it says.
- As the CI operator, I want every run to record its queue wait and wall time, so that the plan's speed budgets are measured, not inferred.
- As the programme office, I want each tranche-0 project reworked by the book and verified by an executable manifest, so that a standing row is green on evidence.
- As the public reader, I want the Delivery documents and the design pack published, so that the platform's claims are inspectable.

## Scenarios

- Given one issue, when a session starts, then the lane branch `issue/<n>-<slug>` is pushed before the work and the issue's Definition of Ready holds.
- Given the public repository, when CI runs, then no private `uses:` caller exists and `ci-public.yml` carries the rust-library gate set; the private archetype cannot be called from a public repo (#17 P1).
- Given a completed run, when it ends, then its queue wait and wall time are written to the job summary (#17 P4.1).
- Given a run at the final head, when it completes, then every job concludes inside its declared timeout (#17 P3.1).
- Given the PLATFORM row, when `verify-project.py` runs against a fresh snapshot, then the standing-row gate discharges with zero failures.
- Given the tranche-0 rework, when the conformance audit runs strict, then PLATFORM carries no P0/P1 finding.

## Verify

- `python3 scripts/verify-project.py --project PLATFORM --snapshot retained-snapshot/81e9ec6d653cd8d337d4c82aee693afb7a78405e` — the nine-check standing-row gate: charter, baselines, PI cadence, WSJF, demo credits, product findings, artefact standard, rework resolution, gate.
- `python3 scripts/audit-programme-conformance.py --self-test` — the conformance contract holds.
- `python3 scripts/check-output-standard.py` — the Delivery class carries its required headings.
- `node docs/design/scripts/check-data.cjs` — the design pack's derived data is consistent.
- `gh run view` on the run recorded on #17 — every job inside its timeout, and the job summary carrying queue wait and wall time.

## Links

- Plan: `docs/plans/development-process-speed.md` sections 1 to 4 and "Acceptance targets".
- Units: #16 (queue sweep, open), #17 (public CI truth, closed), #526 (programme rework, closed).
- Record: `acceptance/programme/PLATFORM.toml`; `docs/evidence/rework/PLATFORM.json`; `docs/evidence/rework/PLATFORM.md`.

## Notes

Reconstructed from the delivered record on 2026-11-28 for the standard v4 Delivery set. The tranche-0 evidence is the issue evidence tables and the acceptance manifest; this document is the Delivery narrative, not a new claim.
