# Closure follow-up — #1594 design-pack publish and published study URL check

Closure-followup evidence for closed issue **#1594** ("study: the programme page is re-measured
live and the MSP mapping is stated"), recorded by **#3370**. The publish run id, commit sha and
result were read from GitHub run history read-only on 2026-12-22; the URL check result is the
recorded 2026-12-22 observation from #3370, and `scripts/ci/tests/closure_followup_1594.sh`
re-checks the documented URL live with a bounded `curl -fsS` when online (skipped only under
`OFFLINE=1` or when curl is unavailable).

## Source issue, merge and publish run

| Fact | Value | Source |
|---|---|---|
| Issue | #1594 (closed; measured study §5 from the live record and stated the MSP mapping) | GitHub issue record |
| Delivery PR | #1596 "#1590 MSP/TOGAF deepening: registers, plans, streams, stage and study" (closes #1590, #1591, #1592, #1593, #1594) | PR #1596 |
| PR head | `3d0b148188369c5738640db00247df1a817338fc` | PR #1596 `headRefOid` |
| Merge | 2026-12-05T18:21:46Z, commit `1cb15b34e13c4f19707d026512d796e0baf88c5a` | PR #1596 `mergeCommit` |
| Merge contents | carries `docs/design/Program_Architecture_and_Benefits_Realization.md` and `docs/evidence/study-snapshot-2026-12-05/figures.json` | git tree at merge |
| Workflow | `.github/workflows/design-pack-publish.yml` (`design-pack-publish`, on push to `main` for `docs/design/**`, `docs/evidence/**`, `scripts/**`, `seed/**`) | workflow file |
| Publish run id | `47553248345` | GitHub run history |
| Publish run event / head | `push` to `main` at `1cb15b34e13c4f19707d026512d796e0baf88c5a` | GitHub run history |
| Publish result | **success** — job `publish` completed `success` 2026-12-05T18:21:49Z–18:25:02Z | GitHub run history (run `47553248345`) |
| Run URL | https://github.com/nonagenticai/conveyor/actions/runs/47553248345 | GitHub run history |

## Published study URL check result

Published URL:
`https://conveyor.nonagentic.ai/design/docs/design/Program_Architecture_and_Benefits_Realization.html`

Recorded observation of 2026-12-22 (from #3370 Current state, measured 2026-12-22):

| Check | Result |
|---|---|
| HTTP fetch of the published study URL | **HTTP 200** |
| Live re-check by the closure harness (`CF-1594.1`, 2026-12-22) | `curl -fsS --max-time 20` → **HTTP 200**, and the page carries `Managing Successful Programmes (MSP)` and `measured 2026-12-21` |
| Page's measured figures | measured 2026-12-21, from `docs/evidence/study-snapshot-2026-12-21/figures.json` (bundle `4d317d19c9`; snapshot `generated_at` 2026-12-21T08:18:20Z, `git_sha` `6f9428ac72bdeaf2eb153f92f6740631bf70af45`, migration 234 `authoring materialisation`, tenant `nonagentic`) |
| Freshness check recorded 2026-12-22 | `python3 scripts/ci/check-study-freshness.py --live` reports **11 figure differences** against `study-snapshot-2026-12-21` — the live-record drift tracked by **#3350** |

The page's measured figures (from the committed `study-snapshot-2026-12-21/figures.json` and the
page §5 text):

| Figure | Value |
|---|---|
| Projects | **81** (10 closed, 61 active, 2 paused, 7 draft, 1 archived) |
| Documents | **2,208** (all published) |
| Governed assets | **311** |
| Tranches | **18** (15 closed, 1 authorised, 2 planned) |
| Tranche reviews | **17** (14 continue, 1 pause, 1 stop, 1 close) |
| Architecture contracts | **319** (151 live, 167 superseded, 1 draft) |
| Compliance reviews | **174** |

The page also carries the #1594 mapping content: §1 expands "Managing Successful Programmes (MSP)"
at first use, and §5.2 maps the guide to the record. The merge carried the original
#1594 measure in `docs/evidence/study-snapshot-2026-12-05/figures.json` (`measured_at`
2026-12-05T10:02:20.894523Z); the page has since been re-measured and republished on later
merges (latest snapshot `study-snapshot-2026-12-21`).

## Status

`@verify=CF-1594.1` — met: the successful `design-pack-publish` run `47553248345` at merge
`1cb15b34e13c4f19707d026512d796e0baf88c5a` is recorded, and the recorded 2026-12-22 URL check
shows HTTP 200 serving the study page with its measured figures (the 11-figure live drift is
#3350's, not a publish failure). The harness re-checks the documented URL live with a bounded
`curl -fsS` (HTTP 200 and study-page content), and skips only under `OFFLINE=1` or without curl.
