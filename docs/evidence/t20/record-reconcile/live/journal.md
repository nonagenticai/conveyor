# T20 record reconciliation — live act journal (conveyor#3192)

Transport: `scripts/programme-record.py` (ssh + `conveyor admin action invoke --tenant nonagentic`)
to the deployed pod (`CONVEYOR_GIT_SHA ae6c9ae6f5c7578a2adb97c3ff9ebd357b03ff42`), tenant
`nonagentic`. No credential is recorded. No snapshot under `docs/design/data` and no seed file was
hand-edited to record the result; the seed changes are the repository seed PR and the live record
was written through the programme's own actions.

| Step | Action | Target / id | Result | Evidence |
|---|---|---|---|---|
| 1 | `projects.get` / `benefits.link_list` / `wbs.list` (before) | T20 `01a249bc-6380-7de8-bf09-8367397aa880` (version 3); programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`; T20 WBS node `01a26f28-ed8e-7c0e-a1d3-5f958eeecd58` | `meta.issues` `[1070]`; 18 `benefit_links` with 3 B7 edges (T19, T19F, inference ledger `01a20277-8d10-702f-a975-4dd6469e7b1d`) and no T20 edge | `before-projects-get.json`, `before-benefit-links.json`, `wbs-list.json` |
| 2 | `projects.update` (`If-Match: 3`) | T20 `01a249bc-6380-7de8-bf09-8367397aa880` | version 4; `meta.issues` merged to `[1070, 1130, 1136, 1141, 1169, 1182, 1183, 1194]`; every other `meta` key preserved (`plan`, `tranche`, `adm_phase`, `gate`, `expected_outputs`, `closure_outputs`, `depends_on`, …) | `01-projects-update-input.json`, `01-projects-update.txt` |
| 3 | `benefits.link` | programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`, benefit B7 `01a20c80-c0c3-7788-9cc2-bb18a102a2f7`, output_ref T20 WBS `01a26f28-ed8e-7c0e-a1d3-5f958eeecd58` | created `benefit_link` `01a297a1-0b10-7bd8-8fc6-832ec75682c4` (kind `benefit`, version 1) with the msp-profile §3 `capability_ref`, `operational_outcome` and `strategic_objective`; read back from `benefits.link_list` | `02-benefits-link-input.json`, `02-benefits-link.txt` |
| 4 | `projects.get` / `benefits.link_list` (after) | same ids | T20 row version 4 with the eight issues; 19 `benefit_links` with exactly one T20→B7 edge (T19, T19F and inference-ledger edges unchanged) | `after-projects-get.json`, `after-benefit-links.json` |

Deployed head: `deployed-git-sha.txt` (`ae6c9ae6f5c7578a2adb97c3ff9ebd357b03ff42`).

**Output level.** `docs/plans/T20/msp-profile.md` §3 names the benefits-map `output_ref` level
"T20 position graph and `benefits.accountable_seat`", and the seed link row carries that text. The
`benefits.link` action requires `output_ref` to resolve to a `wbs_node` of a project in the same
programme (`crates/store/src/spine.rs:3515-3545`), so the live edge stores T20's WBS work-package
node `01a26f28-ed8e-7c0e-a1d3-5f958eeecd58` ("Deliver T20's org charts, chain of command and RACI"),
as recorded in msp-profile §3. The live read-back is therefore an edge for benefit B7 whose output
level is T20's WBS node, with the §3 capability, outcome and objective.
