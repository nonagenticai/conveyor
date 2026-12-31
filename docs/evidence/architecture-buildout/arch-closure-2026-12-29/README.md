# ARCH-* live closure acts — 2026-12-29

Live closure chain for the five ARCH-* projects (ARCH-BIZ, ARCH-DATA, ARCH-MODEL,
ARCH-PRELIM, ARCH-PRINCIPLES) after the merged delivery PR #4338
(`5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5`), executed from the operator path
(`conveyor admin action invoke` through the deployed pod at `5271e6eaa0`) and recorded
here as inputs and outputs.

- `SUMMARY.json` — the per-project record: closure gate, closure asset, projects.close
  approval, deliverable, change, demo credit, documents, counts of accepted work packages,
  WSJF updates, artefacts and archived cards; the tranche 0 authorisation; the PR fact sync.
- `PROGRAMME/` — tranche 0 authorisation (`tranches.reopen` under the approved human
  `tranche.reopen` gate `01a2be9d-0570-7037-8742-6b108f65d81e`, state `authorised`
  2026-12-29T06:45:07Z) and the GitHub PR fact sync (`development_projects.sync_github`,
  PR #4338 merged at the merge SHA).
- `<KEY>/` — per project: `20-registers_create-*` (risk, issue, assumption, dependency),
  `30-changes_request` + `31-approvals_decide-change` (the approved change citing the scope
  baseline), `40-wbs_update-wsjf-*` (every WBS node), `50-wbs_update-accepted-*` (the work
  packages, `work_package_acceptance/v1`), `52-wbs_create-deliverable` +
  `51-wbs_update-deliverable-accepted` (`deliverable_acceptance/v1`), `60-cadences_credit_demo`,
  `70/71-artifacts_*` (the missing profile artefacts), `30/31/32-cards_archive-*` (the open
  intake cards cleared for the close gate), `80-83-documents_*` (the four mandatory documents
  composed and published), `90-projects_close_request` (closure gate + closure asset),
  `91-approvals_decide-closure` (+ its read-back with the human decision), `92/93/94`
  (`projects.close` destructive gate and the close), `95-projects_programme_meta-measured_status`
  (closed project measured_status `built`).
- `act_close_driver.py` — the idempotent driver that executed the acts.

After the acts: the five receipts (`docs/evidence/rework/ARCH-*.json`) were re-probed at the
post-close snapshot (`git_sha 5271e6eaa0…`), the scenario-run receipts re-recorded at that
snapshot, and the claim ledger refreshed. The nine closure checks pass; the remaining red
checks (`product` P0 `wbs_accepted_without_verified_dod`, `artefact-standard`, `rework`,
`gate`, `closed-on-red`) are the programme-wide standards-audit packages (work-package BDD
card specs, closure outputs declaration, TOGAF artefact metadata, decision record), the same
class the other closed projects carry.
