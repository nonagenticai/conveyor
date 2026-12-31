# CI-theatre archive

Owner direction 2026-12-28: **"archive the scripts in a directory, and rip it all out."**

This directory holds the retired CI-theatre scaffolding removed from the live tree so it stays
recoverable without remaining in the executable corpus. Each file keeps its original
repo-relative path under `archive/ci-theatre/` (for example
`scripts/ci/tests/acceptance_authority.sh` →
`archive/ci-theatre/scripts/ci/tests/acceptance_authority.sh`), so each archived byte stays
traceable (`git log --follow archive/ci-theatre/<path>`).

## Contract

Nothing under `archive/` is executed by CI, hooks, the application or any kept script. Files
here are not part of the live reference manifest (`scripts/ci/check_ci_manifest.py` scans
`scripts/ci/` only), and no workflow, hook, script or application consumer may name a live path
or an archived path from this directory. The live tree is free of the originals.

## Phase 1 — dead CI test files and tools (#4353)

- the dead `scripts/ci/tests/` files no executable consumer named, at baseline and after the
  cascade (274 files, including unreferenced fixtures);
- the unreferenced top-level `scripts/ci/` tools that no executable consumer named and no plan,
  decision or runbook documented (11 tools).

Restored live after the fold because an acceptance manifest calls them (directly or through its
`*proof*.sh` harness): `scripts/ci/tests/test_audit_design_publish.py`,
`test_audit_spec_v2.py`, `test_audit_m0.py`, `test_audit_s00.py`, `test_audit_s01.py`,
`test_audit_website_prospects.py` and `test_queue_sweep.py`. Two unreferenced superseded proof
harnesses were archived instead: `design_publish_acceptance_proof.sh` and
`spec_v2_acceptance_proof.sh`. `scripts/ci/check_acceptance_targets.py` checks that every script
a manifest calls exists.

## Phase 2 — studio mock UI and surface checkers (#4366)

Archived under Phase 2 (remove studio, keep the data path):

- `docs/design/*` studio mock bundles (HTML/CSS/JS), `STUDIO-SPEC.md`, `legacy/`, and the
  tracked rendered `docs/design/docs/**` HTML pages;
- `docs/design/scripts/` — the 12 Playwright/browser SURFACES `check-*.cjs` checkers,
  `check-live-palette.cjs`, `control-fixture.cjs`, `p32-refusal.{cjs,test.js}`, the studio-only
  catalogue builders `build-coding-catalogue.py` / `build-job-catalogue.py`, and the
  rendered-docs generator `build-docs.py` + `doc-template.html`;
- `scripts/ci/tests/` — the studio-mock acceptance harnesses and fixtures that asserted the
  removed UI files.

Kept live: the app data path (`/design/data/*`, standards pages, coverage/standards generation,
Dockerfile data copies, `studio.css`, `scope.js`, `architecture/`, `assets/`, `docs.css`) and
the 11 DATA/PRECHECK `check-*.cjs` checkers.

## Phase 3 — verify-key, design data gates and the gate-laden pack publisher (#4578)

125 files. The `verify-key`, `design-precheck`, `design-pack-build`, `design-data` and `design-pack`
jobs and the 525-command DATA list left the PR and queue path. Archived here: harnesses whose only
runner was that list or the `verify-key` job, and fixtures that assert the removed wiring.

- `.github/workflows/design-pack-publish.yml` — it ran the DATA list before publishing, so a red
  document check stopped publication. `publish-pack.yml` replaces it: production pods sync
  `refs/heads/design-pack-live`, and the image build, `release.yml` and the PR pin start from that
  ref, so the ref keeps one writer (main only, not a required context).
- `scripts/ci/`: `check-record-analysis-page-untracked.sh`, `check-record-asset-authoring-untracked.sh`
  and `check-walk-coverage-untracked.sh` (tracked-file guards for gitignored build output),
  `check-record-freshness.sh` (its workflow left in Phase 4), `design-pack-assessment.py` (wrote
  `assessment.json` for the removed mock; no app screen reads it), `design-pack-teardown.sh` (browser
  cleanup for the removed job) and `pmo-review.py` (its workflow left in Phase 4).
- Pack job fixtures:
  `design_pack.sh`, `design_pack_assessment.sh`, `design_pack_cap.sh`,
  `design_pack_publish_guard.sh`, `design_pack_ref.sh`, `design_pack_teardown.sh`
- `verify-key` harnesses (the Rust `keybind_gap_*` tests still run in the shards):
  `keybind_gap_c2-signup.sh`, `keybind_gap_coding-toolkit.sh`, `keybind_gap_connections.sh`,
  `keybind_gap_content-estate.sh`, `keybind_gap_governance-claims.sh`, `keybind_gap_media.sh`,
  `keybind_gap_produce-decks.sh`, `keybind_gap_provisioning-lsr.sh`,
  `keybind_gap_readiness_cause.py`, `keybind_gap_spec-evidence.sh`, `keybind_gap_superseded-fixes.sh`, `test_keybind_gap_readiness_cause.py`, `test_keybind_gap_walk.py`
- Closed-unit record, evidence, document and roll-up checks. They read committed text or run a
  record tool; none compiles, migrates or calls the product. Where one greps Rust or SQL
  (`merqi_*`, `arch_*`), the behaviour itself is tested by the crates' own suites:
  `arch3100_architecture_package.sh`, `arch_artifact_type_extent.sh`,
  `arch_campaign_anchor_validation.sh`, `arch_capability_reconcile.sh`,
  `arch_companion_projects.sh`, `arch_drop_business_capability.sh`, `arch_kpi_heatmap_view.sh`,
  `arch_live_acts_prepared.sh`, `arch_procedure_acceptance.sh`, `arch_service_bdd.sh`,
  `arch_skills_assessment.sh`, `arch_technology_model.sh`, `arch_uml_profile_full.sh`,
  `archi_roundtrip_evidence.sh`, `architecture_links_evidence.sh`,
  `architecture_roles_split.sh`, `asset_authoring_register.sh`, `benefit_baselines_pt1.sh`,
  `check-p0-notation.sh`, `check-tranche-close-live-evidence.sh`,
  `closure_record_reconciliation.sh`, `closure_t9_board_contracts.sh`, `coach_run_proof.sh`,
  `coverage_open_units.sh`, `diagram_development_process.sh`, `epic_register_keys.sh`,
  `fixtures/spec/spec_byo_missing_rule.md`, `fixtures/spec/spec_missing_row.md`,
  `gap_ledger_group_test.sh`, `merqi_campaign_budget.sh`,
  `merqi_campaign_management.sh`, `merqi_campaign_performance.sh`, `merqi_coverage_family.sh`,
  `merqi_discovery.sh`, `merqi_icp_gtm.sh`, `merqi_m6_m2.sh`, `merqi_pricing_acceptance.sh`,
  `merqi_web_strategy_reads.sh`, `model_artefacts_destructive_view.sh`,
  `model_artefacts_endpoints.sh`, `model_artefacts_link_key.sh`,
  `model_artefacts_processless_sop.sh`, `model_artefacts_spec_v2_uml.sh`,
  `model_artefacts_stale_process.sh`, `msp_plan_documents.sh`,
  `out_catalogue_edges.sh`, `p_series_refactor_reports.sh`, `package_c_review.sh`,
  `phase_g_compliance_coverage.sh`,
  `preliminary_agent_roles.sh`, `principles_page_successor.sh`, `programme_surface_truth.sh`,
  `projectless_artefact_links.sh`, `r04_catalogue_adoption.sh`,
  `rework_live_inputs_evidence.sh`, `rework_owner_decisions_evidence.sh`,
  `rework_record_packages.sh`, `risk_review_renewal.sh`, `role_bindings.sh`,
  `s15_step5_record.py`, `safe_portfolio_sources.sh`,
  `slice_prose_caps.py`, `spec_covers_register.sh`, `spec_v2_open_questions.py`,
  `standards_artefact_claims.sh`, `standards_decisions.sh`, `studio_rollup.sh`, `t0_project_brief.sh`, `table_c_artefacts.sh`, `test_audit_t16.py`,
  `test_audit_t4.py`, `test_demo_credit_kind.py`, `test_rework_register_inputs.py`,
  `togaf_artefact_instances_evidence.sh`, `togaf_taxonomy_metadata.sh`,
  `tranche17_activation.sh`, `use_case_owners.sh`, `v2_coverage_current.sh`

Archived although the name suggests product or deploy behaviour:

| File | Why it is not product coverage |
|---|---|
| `licence_resync_runbook.sh` | greps a runbook and one source string; it never runs the resync |
| `live_contract_reviews.sh` | reads 23 committed review receipts |
| `merge_gate_budget.sh` | greps workflow and gate text; `ci_shard_contract.sh` and the Rust disk tests hold the shard contract |
| `coding_surface_proof.sh` | greps committed proof files; `proof.yml` builds the proof |
| `yaml_lock.sh`, `serde_json_audit.sh` | read the lock for fixed advisories; `cargo audit` in `checks-fast` is the gate |
| `tools_publish_gate.sh` | replays migration 0166, which the applied-migration guard keeps immutable |
| `web_trace_upload.sh`, `prepush_actionlint.sh` | workflow text; `policy` runs actionlint |
| `scientific_cutover.sh` | evidence rows plus a live probe that is a SKIP in CI |
| `live_record_browser.sh` | needs a deployment and a bearer; a SKIP in CI |
| `output_provenance.sh` | tests the pack document checker, which no longer gates |
| `record_transfer.sh` | self-tests of the archived freshness fetch |
| `pre_merge_validation.sh`, `evidence_checkers_wiring.sh`, `standing_gates.sh`, `seed_scaffolding_retired.sh`, `pmo_review_card.sh`, `shortcut_rollup.sh`, `shortcut_rollup_checks.py` | assert the DATA list or the removed jobs |

Kept live with a `checks-fast` step because they cover product, deploy or acceptance behaviour:
`media_images.sh`, `image_cache_auth.sh`, `golden_bytes.sh`, `record_ref.sh`, `design_pack_data.sh`,
`design_pack_pin.sh`, `acceptance_contexts.sh`, `acceptance_pages.sh`, `acceptance_probes.sh`,
`gate_affected_scope.sh`, `gate_1a_end.sh`, `no_second_vector_store.sh`, `test_gate_evidence.py`,
`verify_project_behavioural_checks.sh`, `check_acceptance_targets.py` and
`load/tests/smoke_contract.sh`.

Kept live on the manifest allowlist because a machine-read record binds their scenarios:
`safet_tranches_15_17.sh` (`acceptance/programme/T10.toml`), `msp_plan_artefacts.sh` and
`studio_roadmap.sh` (`a3-remediation-plan.json`).

## Phase 4 — process-theatre gates, cron workflows and gate-remote wrappers (#4369)

- Process-automation cron workflows (10) — `queue-alarm.yml`, `board.yml`, `issue-registry.yml`,
  `issue-dor.yml`, `issue-integrity.yml`, `project-board.yml`, `pmo-review.yml`,
  `assurance-catchup.yml`, `delivery.yml`, `record-agreement.yml`;
- PR policy/checks-fast theatre gate scripts and harnesses — the strict conformance gate
  (`scripts/ci/conformance_gate.py`, `scripts/ci/conformance-gate.sh`,
  `scripts/audit-programme-conformance.py`), the evidence ratchet
  (`scripts/check-evidence-ratchet.py`), the register checker (`scripts/check-registers.py`), the
  data-governance and data-quality checks (`scripts/check-data-governance.py`,
  `scripts/check-data-quality.py`), the retired committed issue registry
  (`docs/design/data/issues.json`) and its refresh script (`scripts/fetch-issues.sh`), the
  issue-registry freshness/trigger harnesses, and 21 dedicated gate harnesses whose only subject
  was one of those gates (27 archived harnesses under `scripts/ci/tests/` in total, including the
  six `gate_remote*` harnesses below);
- Remote gate wrappers (5) — `scripts/ci/gate-remote*.sh` and their six `gate_remote*`
  harnesses; `gate.sh` and `gate-affected.sh` run locally only.

The baseline blocker record `docs/evidence/conformance-baseline-blocker.json` was already absent
from the tracked tree at the cut baseline (it is not in the archive; the corresponding live
references were removed with the conformance audit).

Kept live: `scripts/check-data-architecture.py` (the product-embedded data catalogue guard —
`docs/design/architecture/data-entities.json` is embedded via `include_str!` and served by the
`data.*` actions); `scripts/ci/standards_coverage.py` and its harness
`scripts/ci/tests/standards_coverage.sh` (retained scripts import it: `control_snapshot.py`,
`check_exemptions.py`); `scripts/ci/nine_gate_evaluator.py` and its harness
`scripts/ci/tests/nine_gate_evaluator.sh` (reworked: G3 and G5 compute their verdicts from
retained snapshot/programme/work-projection evidence, G6 requires a retained closure
owner-state input; an unfinished project still fails).

## Dead harness cascade (combined cut)

Archiving a consumer left a few live files with no executable consumer; they are archived here
too, with their original paths, so the live tree holds no dead CI scaffolding:

- Phase 1's consumer: `scripts/ci/tests/record_rollup.sh` (its closure harness
  `scripts/ci/tests/ready_batch_2026_12_28.sh` was archived with it);
- Phase 2's consumer: `scripts/ci/tests/programme_progress_docs.sh` (its harnesses
  `scripts/ci/tests/m0_coherence.sh`, `scripts/ci/tests/t18_record_truth.sh` and
  `scripts/ci/tests/test_record_truth.sh` were archived with it);
- Phase 4's consumers: the `assurance-catchup.yml` workflow and `assurance_catchup.sh` harness
  (`scripts/ci/assurance-catchup.py`), the data-governance/data-quality checkers and harnesses
  (`scripts/ci/tests/fixtures/data-governance/*.json`), and `queue_sweep.sh` and the queue-sweep
  wiring in `ci_wiring.sh` (`scripts/ci/tests/test_queue_sweep.py`).

- `gate-affected.sh` stopped running Rust tests (#4588): its two helpers
  `scripts/ci/gate-nextest-split.sh` and `scripts/ci/gate-queue.sh` lost their last caller. Their
  harnesses were archived earlier.

## Kept gates

The product, contract and migration gates are unaffected: `policy` still runs
`check-registry-invariants.py`, `registry_gen.sh`, `actionlint`, `zizmor`,
`check-migration-ledger.py`, DCO, the data-architecture drift gate, and the phase-4 cut harness;
`checks-fast` still runs `pr_contract.sh`, `issue_dor.sh`, `migration_reservation.sh`,
`served-spec-lock.sh --check` and the phase-1 manifest check; `ci-public.yml` keeps `checks`,
`checks-fast`, `policy`, `secret-scan`, `no-private-refs`, `pr-contract`, `image` and
`service-image`; `walk.yml` and `web.yml` keep `walk-gate` and `web-gate`.
