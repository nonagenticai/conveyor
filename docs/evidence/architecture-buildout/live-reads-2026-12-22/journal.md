# Architecture buildout — read-only live reads (2026-12-22)

Read-only observations taken for the session-13 work order (owner decision: read-only live
checks only; **no live writes**). Executed on the deployed conveyor pod through the strato
control plane (`kubectl -n conveyor exec deploy/conveyor -- conveyor admin action invoke
--tenant nonagentic --name <read-action> --input /dev/shm/wp12_in.json`), tenant `nonagentic`.
Every invoked action is `effect = "read"`; no migration, approval, publish or other write ran.

Deployed image at read time: `ghcr.io/nonagenticai/conveyor:latest@sha256:4f9f9ca900dc50050c677e89a6fa86219fc9453aa861b874699e84b753f980e9`
(2/2 replicas). It is the main-built image; the WP-1…WP-11 lane code is not deployed yet — the
findings below are facts about the live rows, not a live execution of the lane's new checks.

## 1. WP-11 open question — live v5 `principles_catalog` meta

Question recorded in `STATE.md` (WP-11): does the live approved, non-superseded v5
`principles_catalog` architecture artefact carry `meta.snapshot_sha256`?

**Answer: no.** The live row's `meta` has no `snapshot_sha256` key.

| Field | Value |
|---|---|
| Live approved, non-superseded row | `01a29265-dc42-7a32-9421-fda93f18518e` — "Conveyor architecture principles — PF-1", `artifact_kind=principles_catalog`, `phase_code=preliminary`, `plateau=psa`, `status=approved`, `version=2`, `artifact_version=1` |
| Project | `01a1d039-0d39-79ce-84b6-1173b94bc67f` — key `PLATFORM` ("CI, runners and platform"; active, v22) |
| Supersedes | `01a26a20-e88e-71d6-87b4-8aaacace8015` (v4, now `superseded`, `superseded_by = 01a29265-…`) |
| `meta` keys | `author`, `crosswalk`, `reissue`, `related_initiative`, `review_date`, `reviewer`, `status`, `version` — **no `snapshot_sha256`** |
| Entries | **33**, `axis_a` exactly `AP-01…AP-33` (one each), e.g. `AP-01` `axis_b` "Decision ladder" |
| Committed snapshot | `docs/architecture/principles/catalogue.v5.json` `snapshot_sha256 = fa01db2eb8efc0519da27ffe33fe43989f9bb67c1b88aadeaf1b202885bde238`, 33 entries |
| Content comparison | **0 mismatches**: every live entry's `statement`, `rationale`, `implications`, `axis_b`/`short_name` and (where present) `short_name`, `enforcement`, `category`, `origin` equals the committed v5 snapshot entry for the same `AP-##` |

Note (2026-12-29): the snapshot hash recorded here is that of the date of this record. #4533 changed `docs/architecture/principles/catalogue.v5.json` on 2026-12-29 (two evidence paths of archived scripts); its `snapshot_sha256` is now `5485c819885e409d3d5117451fd40bcd5a875b9794d7bb33d114752df98651a0`.

Consequence for the lane's WP-11 code (`aa54ea8759`/`bb27366b2b`,
`preliminary_principles_check`): a catalogue with no `meta.snapshot_sha256` is accepted only
after entry-content verification against the embedded v5 snapshot — and this live catalogue
passes that comparison (33/33 entries match). The "missing evidence" / "mismatch" refusals do
not fire on this live row. (On the currently deployed main image the older rule applies; the
lane rule takes effect when the lane deploys.)

Evidence: `principles-catalog-rows.json` (all 9 `principles_catalog` rows among 941 live
artefacts), `principles-catalog-entries.json` (33 live entries).

## 2. Deployed tranche 17 and the five ARCH projects

| Fact | Live value |
|---|---|
| Tranche 16 | `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6`, state `closed`, v3, `review_at 2026-12-21T20:42:25.957917Z` |
| Tranche 17 — Architecture buildout | `01a29281-cf55-7e8a-82bb-903f1b6a28e5`, state `authorised`, v2, `authorised_at 2026-12-21T20:42:25.957917Z`, `authorisation_review_id 01a29a57-6339-7860-bf80-284235ea0fd9` |
| ARCH-BIZ | `01a29282-a9f9-7212-8798-0311e8be4fc7`, `active`, v3 — 2 milestones / 7 work packages |
| ARCH-DATA | `01a29282-637c-76e6-8ce2-c2f8c39a71f4`, `active`, v3 — 2 / 5 |
| ARCH-MODEL | `01a29282-86e1-788b-8aaf-0b0dae1aa37d`, `active`, v3 — 3 / 7 |
| ARCH-PRELIM | `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, `active`, v3 — 2 / 6 |
| ARCH-PRINCIPLES | `01a29282-42d1-725f-b781-b520b50b6b6b`, `active`, v3 — 2 / 3 |
| WBS totals | **11 milestones / 28 work packages**, 0 unparented work packages |

Matches the 2026-12-21 activation read-back (`17-wbs-projects-readback.json` on the #3184
branch): the authorisation and project activation persist on the live record.

Evidence: `tranches-16-17.json`, `projects-arch.json`, `programmes.json`.

## Files

| File | Content |
|---|---|
| `programmes.json` | the one live programme (`conveyor buildout`, `01a1d039-0d24-7d16-ae52-4841e96ccfac`) |
| `principles-catalog-rows.json` | the 9 `principles_catalog` artefacts from the 941-row `architecture.artifacts_list` read |
| `principles-catalog-entries.json` | the 33 entries of the live approved PF-1 row `01a29265-…` |
| `tranches-16-17.json` | tranches 16 and 17 from the 18-row `tranches.list` read |
| `projects-arch.json` | the five ARCH projects, their WBS summary and WBS nodes |
