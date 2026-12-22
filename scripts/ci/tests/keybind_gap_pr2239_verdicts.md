<!--
Offline fixture for scripts/ci/tests/keybind_gap_spec-evidence.sh (RCPT.4).

Excerpt of the GitHub PR #2239 body, state MERGED, merged 2026-12-11T06:23:05Z as commit
9a99e8658d91e8bb773f2a9f71f077df44f1ba8c. Captured 2026-12-22 with
`gh pr view 2239 --json body`; the Gherkin blocks carrying @verify lines are omitted from this
excerpt so the tag binding lives only on the executed harness. The text below is otherwise
verbatim.
-->

Closes #2235

## Per-project verdicts — before → after

Before = `origin/main`@`0119e591b` (receipts dated 2026-11-29T08:0xZ at the 2026-11-28 pack). After = the live pack above.

| Project | Before | After | Failing checks after (owner) |
|---|---|---|---|
| S00 | red — closure-outputs, artefact-standard (4 open), rework (2 unresolved), gate, closed-on-red | **green 15/0** | — |
| S01 | red — closure-outputs, artefact-standard (4), rework (2), gate, closed-on-red | **green 16/0** | — |
| S02 | red — closure-outputs, artefact-standard (4), rework (2), gate, closed-on-red | red 18/3 | `S02-artefact-standard` (P1): 5 open `std-togaf-architecture-artifact-instance-*` packages, each "TOGAF artefact partial … missing required sections: Links"; `gate` (P0); `closed-on-red` (P0). Owner: S02 (the packages' `owner_project`). |
| S03 | red — closure-outputs, artefact-standard (3), rework (1), gate, closed-on-red | **green 18/0** | — |
| DESIGN-PUBLISH | red — artefact-standard (9), rework (3), gate, closed-on-red | red 16/3 | `DESIGN-PUBLISH-artefact-standard` (P1): 5 open `std-togaf-architecture-artifact-instance-*` packages; `gate` (P0); `closed-on-red` (P0). Owner: DESIGN-PUBLISH. |
| P0 | red — closure-outputs, benefit-baseline, artefact-standard (13), rework (6), gate, closed-on-red | red 20/4 | `P0-benefit-baseline` (P1): benefit `01a1e9de-4e4f-757e-a8c8-bf3522e5adcf` baseline is missing evidence; `P0-artefact-standard` (P1): 5 open `std-togaf-architecture-artifact-instance-*` packages; `gate` (P0); `closed-on-red` (P0). Owner: P0. |
| SPEC-V2 | red — closure-outputs, artefact-standard (11), rework (5), gate, closed-on-red | red 16/3 | `SPEC-V2-artefact-standard` (P1): 3 open `std-togaf-architecture-artifact-instance-*` packages; `gate` (P0); `closed-on-red` (P0). Owner: SPEC-V2. |

The genuinely-red checks are live-record facts, not receipt staleness: 18 open `std-togaf-architecture-artifact-instance` packages across S02 (5), DESIGN-PUBLISH (5), P0 (5) and SPEC-V2 (3), each titled "TOGAF artefact partial: architecture-artifact-instance" because the artefact row lacks its required Links section; plus P0's benefit baseline missing evidence. Each package's `owner_project` is the project named in the table; closing them is a record-repair unit of its own — this branch changes no record and no check. The `gate` and `closed-on-red` failures are the manifest/gate consequence of the artefact-standard failures, not separate record facts.

SPEC-V2's generator did not refuse: the run wrote `docs/evidence/rework/SPEC-V2.json` with its measured red verdict (exit 1 is the check failures, not a generator refusal).
