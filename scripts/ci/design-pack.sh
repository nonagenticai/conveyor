#!/usr/bin/env bash
# design-pack.sh — the ONE design-pack command list. CI and the local gates execute this file.
#
#   bash scripts/ci/design-pack.sh --data        # the CI "pack's data and claims" step
#   bash scripts/ci/design-pack.sh --surfaces    # the CI "pack's surfaces" step (needs playwright)
#   bash scripts/ci/design-pack.sh --precheck    # the fast admission-control subset (no rebuild)
#   bash scripts/ci/design-pack.sh --list --data # print the commands; run nothing
#   bash scripts/ci/design-pack.sh --self-test   # every listed script exists; no workflow literals
#   DESIGN_PACK_REPORT_ALL=1 bash scripts/ci/design-pack.sh --data   # collect every failure
#
# ⛔ ONE SOURCE. `ci-public.yml`'s two design-pack steps, `scripts/ci/gate.sh` and
# `scripts/ci/gate-affected.sh` all call this file. A check added here runs everywhere; a check
# typed into a workflow instead is drift — and drift is what produced 2026-11-30's red wave: PRs
# #1056, #1057 and #1058 each passed the declared local gate and each failed `design-pack` in CI
# (`build-coverage.py --check`, the documents index, `check-v2`).
#
# The pack is a build output (#1215): before the checks run, --data/--surfaces materialise the
# published ref (scripts/ci/fetch-design-pack.sh) and regenerate the source-derived half
# (scripts/ci/build-design-pack.sh). Set DESIGN_PACK_PREBUILT=1 to skip that when a caller in the
# same job has just built it (the CI job's second step), never to skip it across jobs.
#
# --surfaces needs the pinned playwright installed IN THIS CHECKOUT, exactly as CI does it:
#   npm install --prefix "$PWD" --no-save --no-package-lock playwright@1.62.1
#   npx playwright install chromium
# An ancestor install (~/node_modules) resolves `playwright` but pairs a different browser build
# and produced a false "failed assets" red on 2026-11-30 — hence the local-directory test below.
# When the module is absent the surfaces are SKIPPED with a named line; CI still runs them.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# The CI step's report directory; $RUNNER_TEMP exists only on a runner.
export RUNNER_TEMP="${RUNNER_TEMP:-$(mktemp -d "${TMPDIR:-/tmp}/design-pack.XXXXXX")}"

DATA=(
  # #2071: a delivered status exists only on a PROVEN claim row. The ledger is committed; the
  # statuses build-coverage publishes are taken from it, and a live/built row without proof is red.
  "python3 -I scripts/verify-claims.py --check"
  "python3 -I scripts/ci/tests/test_verify_claims.py"
  # #2414: the output record's re-authoring batch, decision driver and publish driver —
  # classification buckets, owner resolution, worklist seal/validate, refusal mutations.
  "python3 -I scripts/ci/tests/test_reauthor_outputs.py"
  "python3 -I scripts/ci/tests/test_decide_gates.py"
  "python3 -I scripts/ci/tests/test_publish_reauth.py"
  # #2496: every non-PROVEN action row is proven or owned — the residual set is exact and every
  # residual names a class, an owner and a review date. The self-test proves the pure rules (an
  # unowned / PROVEN-as-residual / honest-empty-as-residual entry is refused) and the test proves
  # the classifier, so the instrument cannot rot unnoticed.
  "python3 -I scripts/claims/action-residuals.py --check"
  "python3 -I scripts/claims/action-residuals.py --self-test"
  "python3 -I scripts/ci/tests/test_action_residuals.py"
  "python3 scripts/build-coverage.py --check"
  # #2495: the coverage document's claim feed is held to the ledger and the open-unit registry.
  "python3 -I scripts/ci/check-claims-feed.py"
  "python3 -I scripts/ci/tests/test_claims_feed.py"
  "python3 scripts/build-v2-coverage.py --check"
  # #1221: the modelling instrument is CI-enforced — the harness self-test, the register's
  # consistency with the record, and the skills' drift check. One source, both local gates.
  # #1425: the skills checker's own self-test runs here too, so the seeded-key and prose checks
  # are witnessed failing on their fixtures in the same list that runs them green.
  "python3 -I scripts/model-artefacts.py --self-test"
  "python3 -I scripts/model-artefacts.py --coverage --check"
  # #2503: ensure_all_links keys each artefact by authoring_key, not artifact_type_key, so every
  # process flow of a repeated type receives its own derivation edge; the self-test's two-flow
  # fixture and its fake Live pin both the two writes and the idempotent re-run.
  "bash scripts/ci/tests/model_artefacts_link_key.sh"
  # #2056: SPEC-V2's UML use-case artefact — the offline check and the committed live read-back.
  "bash scripts/ci/tests/model_artefacts_spec_v2_uml.sh"
  # #2099: every SPEC-V2 §15.2 open question this slice decides (#6, #14, #15, #16, #18, #20,
  # #21) and D61–D63 carry a recorded decision in docs/evidence/spec-v2-decisions.json, the
  # ledger's question set equals the document's, and no ADR row reads "proposed" only. A missing
  # or mismatched decision is refused naming the question; the negative fixtures run in-script.
  "python3 -I scripts/ci/tests/spec_v2_open_questions.py"
  # #1987: the corpus finish line — every approved diagram row is backed or authored+evidenced,
  # and every project carrying approved rows has a recorded UML/BPMN determination. The harness
  # self-test above proves the refusal's negative arm.
  "python3 -I scripts/model-artefacts.py --coverage --complete"
  # #2163: the merged contract states the bound the binary enforces (32), the S15 plan names the
  # widened caps, and the S18 evidence file carries the measured probe receipts.
  "bash scripts/ci/tests/ceiling_docs.sh"
  # #1633: P0's standing notation findings are asserted over the committed models (the
  # profile check does not police layer-skipping serving, parallel edges, row layers or the
  # pinned motivation edges of the two principle views), and the two live scenarios assert
  # their committed evidence (the operator path cannot run in CI).
  "bash scripts/ci/tests/check-p0-notation.sh"
  "bash scripts/ci/tests/check-p0-live-evidence.sh"
  # #3146: PF-1 v5 (AP-01…AP-33) snapshot ↔ SPEC §3 ↔ P0 model/views equality, evidence-path
  # existence, and the legacy principle-citation lint (crosswalk alias table not exempt elsewhere).
  "bash scripts/ci/tests/check-principles.sh"
  # #3161 P-U3: the principles derivation/realization refresh, Preliminary phase-gate refusal,
  # evidence truth and compliance-review citation resolution — one @verify scenario per command.
  "bash scripts/ci/tests/arch_principles_derivation.sh PU3.1"
  "bash scripts/ci/tests/arch_principles_derivation.sh PU3.2"
  "bash scripts/ci/tests/arch_principles_derivation.sh PU3.3"
  "bash scripts/ci/tests/arch_principles_derivation.sh PU3.4"
  "bash scripts/ci/tests/arch_principles_derivation.sh PU3.5"
  "bash scripts/ci/tests/arch_principles_derivation.sh PU3.6"
  "bash scripts/ci/tests/arch_principles_derivation.sh PU3.7"
  # #3162 C-U7: the strategy-architect skill, viewpoints and allowlist — one @verify scenario
  # per command.
  "bash scripts/ci/tests/arch_strategy_architect.sh CU7.1"
  "bash scripts/ci/tests/arch_strategy_architect.sh CU7.2"
  "bash scripts/ci/tests/arch_strategy_architect.sh CU7.3"
  "bash scripts/ci/tests/arch_strategy_architect.sh CU7.4"
  # #1666: the live tranche-close evidence (the four-decision wording on the live heads); the
  # operator path cannot run in CI, so the committed read-backs are asserted.
  "bash scripts/ci/tests/check-tranche-close-live-evidence.sh"
  # #1575: every registered architecture.* action is declared by at least one plan's
  # adds_actions; the union is the vocabulary the record is measured against.
  "bash scripts/ci/tests/architecture_record_invariants.sh declared_action_set"
  "bash scripts/ci/tests/architecture_record_invariants.sh self-test"
  # #1575: the live repair driver's plan (dry-run) and self-test, so the mapping that repairs the
  # 20 untyped and 14 superseded-contract artefacts cannot rot unnoticed.
  "python3 -I scripts/repair/architecture_record_invariants.py --self-test"
  # #1578: every T19F use case has an owner (or a recorded descope), the realization link is
  # per use case, and the data family declares one owner.
  "bash scripts/ci/tests/use_case_owners.sh"
  "bash scripts/ci/tests/model_artefacts_endpoints.sh"
  # #2171: the S08 Archi 5.12.1 round-trip evidence — the document names the build, the imported
  # multiset and unsupported[], every hash and count is recomputed from the committed XMIs, and
  # the live verifier runs when its operator transport env is present.
  "bash scripts/ci/tests/archi_roundtrip_evidence.sh"
  # #2340: the principles catalogue re-issue — the committed receipt and measurement assert the
  # v4's project, approval and ten entries, the retirement of the null-project row, the reviewed
  # derivation edge, and the post-fix zero std-togaf packages; the two live rows are re-read when
  # the operator transport env is present.
  "bash scripts/ci/tests/architecture_reissue_evidence.sh"
  # #2277: the Links packages — the committed receipt and measurement assert the eleven live rows,
  # both halves' togaf verdicts and the per-pair justification; the last stranded package closed
  # with #2340's project-scoped re-issue.
  "bash scripts/ci/tests/architecture_links_evidence.sh"
  # #1724: a process-less SOP applies and verifies (the harness must not index an omitted process).
  "bash scripts/ci/tests/model_artefacts_processless_sop.sh"
  # #1828: the T20 local pack validates and the coverage matrix binds its two approved
  # artefacts; the live apply stays the operator path and is not attempted in CI.
  "bash scripts/ci/tests/t20_artefact_pack.sh"
  # #1737: a process-backed head is current only when it verifies; a retired journal row is not resumed.
  "bash scripts/ci/tests/model_artefacts_stale_process.sh"
  # #2011: a placed-view rebuild is destructive — it refuses without an approval, the delete
  # carries the approval id into the journal, and the live proof's receipt is asserted.
  "bash scripts/ci/tests/model_artefacts_destructive_view.sh"
  # #1815: the three SC2337 pipeline forms stay in the rewrite the lint names.
  "bash scripts/ci/tests/prepush_actionlint.sh"
  # conveyor#2316: §9's verification assets stay safe and byte-exact — the smoke profile's
  # read-only, bounded shape and the checked-in golden-byte manifest's offline integrity.
  "bash load/tests/smoke_contract.sh"
  "bash scripts/ci/tests/golden_bytes.sh"
  # #1850: the acceptance harness reads every check-run page; a short page ends the read.
  "bash scripts/ci/tests/acceptance_pages.sh"
  # #1 instrument defect (measured 2026-12-10, main 75fd451e): a duplicate context is judged on
  # its latest run, so the merge-queue run's successes cannot mask the later push run's reds.
  "bash scripts/ci/tests/acceptance_contexts.sh"
  # #1939: the queue gate's disk budget — the floor and account at the gate boundary, and
  # check 2b's cache-compatible whole-workspace nextest build filtered to the affected packages.
  "bash scripts/ci/tests/merge_gate_budget.sh"
  "python3 -I scripts/ci/check-modelling-skills.py --all"
  "python3 -I scripts/ci/check-modelling-skills.py --self-test"
  "python3 scripts/audit-programme-conformance.py --self-test"
  "python3 scripts/audit-programme-conformance.py --check-standard"
  # #1442: the register checker's findings are ratcheted against their measured high-water
  # mark (no growth), and the audit converts them into rework packages. The register checker
  # runs before the audit because the audit reads its report.
  "python3 -I scripts/check-registers.py --self-test"
  "python3 -I scripts/check-registers.py --snapshot docs/design/data --out \"\$RUNNER_TEMP/conformance/registers.json\""
  "python3 -I scripts/check-evidence-ratchet.py --registers \"\$RUNNER_TEMP/conformance/registers.json\""
  # #1943: every open register issue carries a review date after the review day, the three
  # evidence-resolved rows are closed, and the two register gates agree on the same pack.
  "bash scripts/ci/tests/register_review.sh"
  # #1980: open risk rows inside the 14-day look-ahead are re-dated before they cross, so a
  # merge group does not red on an overdue review date.
  "bash scripts/ci/tests/risk_review_renewal.sh"
  # #1944: the scheduled PMO review card lists exactly the due cohort, updates the one card and
  # mutates no register.
  "bash scripts/ci/tests/pmo_review_card.sh"
  # conveyor#2961 (RUP-SHORTCUT.7): the two cited acceptance self-tests run in the one CI list —
  # programme-record's self-test (passes since #2004) and pmo-review's pure in-memory self-test
  # (no pack, no gh, no network). pmo_review_card.sh also asserts both are listed here.
  "python3 -I scripts/programme-record.py --self-test"
  "python3 -I scripts/ci/pmo-review.py --self-test"
  # conveyor#3734 (U3.5): the tranche-exit gate — check-tranche-exit CLI, programme-record gate,
  # conformance rule tranche_exit_unmet and the programme-manager skill precondition.
  "bash scripts/ci/tests/tranche_exit_gate.sh"
  # conveyor#2961: the per-scenario rollup for RUP-SHORTCUT.1-14 — static checks plus their
  # mutation controls, the executable script/gate/node checks, and the live receipts parse.
  "bash scripts/ci/tests/shortcut_rollup.sh all"
  # #1978: the hourly catch-up dispatches a daily workflow only when its newest run is stale (and
  # suppresses fresh and in-flight runs); the fake gh covers stale, fresh, missing, in-flight and
  # forced, and the workflow's shape is asserted in the same fixture.
  "bash scripts/ci/tests/assurance_catchup.sh"
  # #1993: a failing web run uploads its Playwright evidence — the failure condition, the pin,
  # the path and the empty-directory rule are asserted on the workflow itself.
  "bash scripts/ci/tests/web_trace_upload.sh"
  "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --report --registers \"\$RUNNER_TEMP/conformance/registers.json\" --rework-out \"\$RUNNER_TEMP/conformance/rework.json\" --out \"\$RUNNER_TEMP/conformance\""
  # #1442: the four rules, the register, the rework packages and the ratchet in one test the
  # PR contract binds the unit's scenarios to.
  "bash scripts/ci/tests/conformance_instrument.sh"
  # conveyor#3731: the accepted 2026-12-25 baseline names the owner, the decision and the
  # measured snapshot; the committed baseline passes the strict gate against the installed
  # snapshot; the gate matches on snapshot identity, not the re-pinned manifest, and checks
  # manifest_sha256 against the snapshot pin.
  "bash scripts/ci/tests/conformance_baseline_acceptance.sh"
  # #1481/#1977: the typed MSP set — 20 kinds composed across two applies (15 + 5), 5 archives,
  # the refined_vision determination and the untouched GEMBA-WALK rows, witnessed from the
  # committed receipts.
  "bash scripts/ci/tests/msp_definition_set.sh"
  # #1977: the five guide-paired plan artefacts — the four standard categories, the coverage
  # entries, the P0 determination, the published source document, the live apply's receipts and
  # the study evidence, in one fixture the PR contract binds the unit's scenarios to.
  "bash scripts/ci/tests/msp_plan_artefacts.sh"
  # #2033: the four categorised plan documents — the live compose/publish receipts, the record
  # rows and the in-scope flags, in one fixture the PR contract binds the unit's scenarios to.
  "bash scripts/ci/tests/msp_plan_documents.sh"
  # #1468: the record packages — the 52 determinations, the 68 published outputs and the 2
  # GEMBA-WALK archives, witnessed from the committed receipts.
  "bash scripts/ci/tests/rework_record_packages.sh"
  # #1010 P2: a baseline entry whose gap the committed pack no longer carries is stale; it is
  # caught here, on the pull request, naming the entry — never at the live publish.
  "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --stale-baseline-check --baseline docs/evidence/conformance-baseline.json"
  # conveyor#4330 (close plan B5): the A3 re-derived plan, dependency order and WBS skeleton
  # checked against the real tree — every traced project re-baselined, typed needs edges, zero
  # tranche inversion, untyped edge, cycle or orphan phase, every work package traced to a
  # requirement, output and scenario. Cheap (sub-second), reads committed plan artefacts only.
  "python3 -I scripts/check-remediation-plan.py --check"
  # conveyor#4330 (close plan B5): every programme delivery in the committed unit corpus is
  # recorded as a development_project row or covered by a dated exemption — reconciled against
  # the real corpus and the installed snapshot's delivery rows. Cheap (sub-second).
  "python3 -I scripts/check-development-project-deliveries.py --check"
  # U2: the record's data architecture cannot drift from the migrations (the required half is
  # the `delivery-governance` job; this list is the one local/design-pack command list).
  "python3 scripts/check-data-architecture.py --self-test"
  "python3 scripts/check-data-architecture.py --check"
  # conveyor#2784 (C2/H2): the master entity register, source-of-truth matrix and identity
  # crosswalk — one system of record per entity, deterministic lookup, no copied row or merge.
  "bash scripts/ci/tests/master_data.sh"
  "bash scripts/ci/tests/data_architecture_review.sh"
  # #2781: metadata management — the column dictionary, glossary, declared lifecycle classes and
  # external-store inventory; the fixture harness proves every @verify scenario.
  "bash scripts/ci/tests/data_metadata_management.sh"
  # #2782 P2: data quality rules, read-time measures and data incidents (DATA-GOV.3/4; DA-R10);
  # the offline checker verifies the migration/catalogue set adds no metric table (D37).
  "python3 -I scripts/check-data-quality.py --self-test"
  "python3 -I scripts/check-data-quality.py --check"
  # #2782: data governance — ownership, classification and retention rows, the coverage read
  # model and the refusal of a retention policy with no enforcing path; the fixture harness
  # proves the @verify scenarios.
  "python3 scripts/check-data-governance.py --self-test"
  "python3 scripts/check-data-governance.py --check"
  "bash scripts/ci/tests/data_governance.sh"
  "python3 scripts/check-output-standard.py --self-test"
  "python3 scripts/check-output-standard.py"
  "python3 scripts/generate-standards.py --self-test"
  # The check reads the gap register the audit above wrote in this run (the same gaps the
  # build used); the live-pack-carried docs/evidence/conformance-gap-register.json can lag
  # the snapshot, and a stale covered-key set made the built record read as stale.
  "python3 scripts/generate-standards.py --check --snapshot docs/design/data --gaps \"\$RUNNER_TEMP/conformance/conformance-gap-register.json\""
  # #2337: a projectless artefact owes no Links package it can never evidence — the fixture
  # case and the committed published-snapshot receipt.
  "bash scripts/ci/tests/projectless_artefact_links.sh"
  # #1242/#1364: the gap ledger is a build output — built from the materialised pack and
  # checked here; no branch carries it, so no pack refresh can leave it stale.
  "python3 -I scripts/check-v2-gap-ledger.py --self-test"
  "python3 -I scripts/check-v2-gap-ledger.py"
  # #1568: the Build Control snapshot's classification — a cancelled run is not a failure, the
  # latest run per check name wins — is a pure-function gate, no network in CI.
  "python3 -I scripts/ci/control_snapshot.py --self-test"
  "docs/design/scripts/publish-standards.sh --check"
  "bash scripts/ci/tests/standards_pack.sh"
  # #1776 P1: a declared category that loses its population fails the gate. The job materialises
  # the record before this list runs; an absent record is exit 2 with a named remedy, never a pass.
  "bash scripts/ci/tests/standards_coverage.sh --self-test"
  "bash scripts/ci/tests/standards_coverage.sh"
  # conveyor#1925: the decision artefact's subject and section cases.
  "bash scripts/ci/tests/standards_decisions.sh"
  # #1928: the standards generator's acceptance cases (evidence from terminal runs; the epic
  # trigger) and the exemption discipline's post-publish wiring.
  "bash scripts/ci/tests/generate_standards.sh"
  "bash scripts/ci/tests/exemption_discipline.sh"
  # #1950: every absent, due epic owes a published package; the register must carry them all.
  "bash scripts/ci/tests/epic_register_keys.sh --self-test"
  "bash scripts/ci/tests/epic_register_keys.sh"
  # #2411: the live conformance view supplies the tracked record inputs, and the demo-credit
  # check counts the same deliverable set the credit action does.
  "python3 -I scripts/ci/tests/test_rework_register_inputs.py"
  "python3 -I scripts/ci/tests/test_demo_credit_kind.py"
  "bash scripts/ci/tests/rework_live_inputs_evidence.sh"
  # #1776 P2: the agreement check's fixtures. The live canonical-vs-export comparison is the
  # hourly record-agreement workflow, never this gate — no network here.
  "bash scripts/ci/check-record-agreement.sh --self-test"
  # #1929: the freshness check's transfer fixtures (slow, retry, exhausted exit 3) and the
  # agreement divergence case, offline against a local stub.
  "bash scripts/ci/tests/record_transfer.sh"
  # #1522: the Documents group indexes the standards record and the rails' counts are anchors.
  "bash scripts/ci/tests/documents_library.sh"
  "bash scripts/ci/tests/publish_audit.sh"
  "bash scripts/ci/tests/design_pack_guard.sh"
  "bash scripts/ci/tests/record_ref.sh"
  "bash scripts/ci/tests/build_docs_preserve.sh"
  "bash scripts/ci/tests/walk_coverage.sh"
  # conveyor#2506: the S15 record reports step 5 as proven, and stays that way.
  "python3 -I scripts/ci/tests/s15_step5_record.py"
  # conveyor#2037: the walk-gate decision names the census, and the suite is never vetoed by it.
  "bash scripts/ci/tests/walk_gate_decision.sh"
  # conveyor#2038: the committed v2 coverage must be the generator's projection (COV.1).
  "bash scripts/ci/tests/v2_coverage_current.sh"
  # #1200: the walk coverage is a build output on walk-live; a tree that tracks it fails here.
  "bash scripts/ci/check-walk-coverage-untracked.sh --self-test"
  "bash scripts/ci/check-walk-coverage-untracked.sh"
  # #1364: the v2 gap ledger is derived at check time; a tree that tracks it fails here.
  "bash scripts/ci/check-v2-gap-ledger-untracked.sh --self-test"
  "bash scripts/ci/check-v2-gap-ledger-untracked.sh"
  # #1405: the record's analysis page is generated by build-design-pack.sh from the pack; a tree
  # that tracks it — or carries a copy that disagrees with a fresh generation — fails here.
  "bash scripts/ci/check-record-analysis-page-untracked.sh --self-test"
  "bash scripts/ci/check-record-analysis-page-untracked.sh"
  # #1451: the asset-authoring register is generated by build-design-pack.sh from its template and
  # the pack; a tracked copy, a missing ignore rule or a stale built copy fails here.
  "bash scripts/ci/check-record-asset-authoring-untracked.sh --self-test"
  "bash scripts/ci/check-record-asset-authoring-untracked.sh"
  # #1451's two scenarios: a fresh generation is the register, and a stale built copy is refused.
  "bash scripts/ci/tests/asset_authoring_register.sh"
  # #1711: the blog programme's ten plans, its register's live-apply journal and its queue receipt.
  "bash scripts/ci/tests/blog_programme_register.sh"
  "bash scripts/ci/tests/gate_affected.sh"
  # #1678: the changed packages' own tests run in the local gate, and the #1596 shape reds it.
  "bash scripts/ci/tests/gate_affected_scope.sh"
  # #2586: the remote (m1) gate route — pinned-commit push, exact exit-code propagation, dirty
  # refusal, unreachable-host fail-closed, self-test locality and the inner sentinel.
  "bash scripts/ci/tests/gate_remote.sh"
  # #2610: the full-gate remote wrapper/runner, native-services mode in gate.sh, required
  # betterleaks 2.0.3 and the offline parity checks in gate-affected check 5.
  "bash scripts/ci/tests/gate_remote_full.sh"
  # #2755: the gate host pool — comma-separated host lists, a busy host falls through to the
  # next free lock, a verdict is not retried, 75 at pool exhaustion, 69 when none is reachable.
  "bash scripts/ci/tests/gate_remote_pool.sh"
  # #3104: gate-pack cache hygiene — stale cargo build-hash pruning, symlinked debug/build
  # refusal and the prune-before-gate order in both remote runners.
  "bash scripts/ci/tests/gate_remote_cache.sh"
  # #3104: remote wrappers push the current origin design-pack-live tip, never a stale local one.
  "bash scripts/ci/tests/gate_remote_pack.sh"
  # #1708: the study freshness checker's parity/drift fixture, run beside the other gate fixtures.
  "bash scripts/ci/tests/check_study_freshness.sh"
  # #1755: the study re-measure acceptance — the three sections against the newest evidence and the page.
  "bash scripts/ci/tests/study_remeasure.sh"
  # #2841: the public programme progress record — the dossier, the V2 Progress tab and the
  # corrected benefits/programme/architecture corpus (PROGDOC.1–11; browser check when the full
  # pack and playwright are present).
  "bash scripts/ci/tests/programme_progress_docs.sh all"
  # #1773: serde_json stays at or above the RUSTSEC-2026-0649/-0650 patched floor, never ignored.
  "bash scripts/ci/tests/serde_json_audit.sh"
  # #1871: the acceptance live probes retry a transient roll-window failure.
  "bash scripts/ci/tests/acceptance_probes.sh"
  # #1775: the T20 pack, the seed agreement, the portfolio design and the driver profile.
  "bash scripts/ci/tests/t20_delivery.sh"
  # #1808: the T20 design document states its delivered typed rows; the check binds it to the pack.
  "REQUIRE_PACK=1 bash scripts/ci/tests/t20_design_doc.sh"
  # #1987: the live backing's committed receipts (the operator path cannot run in CI), tagged
  # T20LIVE.1-4 so the PR contract binds every scenario of the unit.
  "bash scripts/ci/tests/t20_live_evidence.sh"
  # #1811: the publication gate's policy row follows the action to tools.publish (carrier proof).
  "bash scripts/ci/tests/tools_publish_gate.sh"
  # #1769: the YAML swap keeps unsafe-libyaml (RUSTSEC-2024-0449) out of the lock, never ignored.
  "bash scripts/ci/tests/yaml_lock.sh"
  "bash scripts/ci/tests/design_pack.sh"
  # #1656 P1 (redo of #1415): the 30-minute cap, the one pinned cache with both install paths
  # and the per-check elapsed output are asserted at the head, in this list.
  "bash scripts/ci/tests/design_pack_cap.sh"
  # #2378: the job's final `if: always()` step kills a Playwright-detached browser that #2344's
  # worker-group reaper cannot reach; the test proves a setsid survivor escapes the group kill,
  # dies in the sweep, and that the workflow's last step is wired to run it.
  "bash scripts/ci/tests/design_pack_teardown.sh"
  # #2343 (this unit): a failing surface check cannot leave a child alive past the launcher;
  # the two checkers that skipped cleanup on failure now close the browser/server there.
  "bash scripts/ci/tests/design_pack_surfaces.sh"
  # #1579: the delivery record carries the unit corpus, one contract baseline and one rule.
  "bash scripts/ci/tests/delivery_record.sh"
  # #1318/#1364: the gap ledger's test — a fresh tree builds and passes, a tracked ledger is
  # refused, an on-disk stale copy cannot affect the check, and two builds are byte-identical.
  "bash scripts/ci/tests/gap_ledger_group_test.sh"
  "bash scripts/ci/tests/evidence_ratchet_base.sh"
  "bash scripts/ci/tests/seed_status_drift.sh"
  "bash scripts/ci/tests/design_pack_ref.sh"
  # #3438: the v2.js toolkit fixture, ribbon and STUDIO-SPEC Tool estate counts follow
  # seed/toolkits without a stale hard-coded count pair; the same check runs here so CI refuses
  # fixture drift when a toolkit manifest is added or published.
  "bash scripts/ci/tests/design_pack_readiness_truth.sh DPT3.1"
  # conveyor#2783: the end-to-end lineage read model — the data.lineage_query scenarios and
  # the committed gap register, the served operation mirrors and the read-model source bindings.
  "bash scripts/ci/tests/data_lineage.sh"
  # #2285: the database-derived data bundle — verified install, refusals, the no-input carry and
  # the --data-only producer — plus the PACK_DATA_REF materialisation order.
  "bash scripts/ci/tests/design_pack_data.sh"
  # #3463: PR gates pin the design-pack data snapshot to the immutable design-pack-data-at/<sha>
  # tag at their base instead of the shared mutable staging ref; the publisher tags every publish.
  "bash scripts/ci/tests/design_pack_pin.sh"
  # #1675: the pre-merge validation contract — body digest, pinned pack SHA, report-all, the
  # walk/publish scope and the sanctioned publisher dispatch.
  "bash scripts/ci/tests/pre_merge_validation.sh"
  # #2201: the served-spec lock writer — one shared command that CI and both local gates call.
  # The fixture proves a stale lock is refused with the named operation, a write regenerates from
  # a provided binary without a compile, and the workflow carries no inline lock command.
  "bash scripts/ci/tests/served_spec_lock.sh"
  # #2012: the stale-entitlement refusal names the sanctioned resync route, and the runbook
  # documents the job, its schedule and the manual trigger with every cited path present.
  "bash scripts/ci/tests/licence_resync_runbook.sh"
  "python3 scripts/ci/board.py --self-test"
  "python3 scripts/tranche-readiness-apply.py --self-test"
  "python3 scripts/proof/collect_units.py --self-test"
  "node docs/design/scripts/check-coverage.cjs --self-test"
  # #3040: the open-unit set excludes closed seed issues and rollup containers; the gate refuses
  # both, and the studio's linked count reads the filtered set.
  "bash scripts/ci/tests/coverage_open_units.sh"
  "node docs/design/scripts/check-data.cjs"
  # #3026: the studio Proofs destination renders the published certificates and named gaps.
  "node docs/design/scripts/check-proofs.cjs"
  "node docs/design/scripts/check-game.cjs"
  # #1763: the two public design pages carry canonical, OG/Twitter cards and JSON-LD, and the
  # mutation test proves each check fails by naming its page.
  "node docs/design/scripts/check-seo.cjs"
  "bash scripts/ci/tests/design_page_seo.sh"
  # #2165: the studio screens' offline half — the probe records exercised controls and their
  # API outcomes, the verifier proves only from one or a declared snapshot, the static
  # destinations are labelled, meetings reads the tenant, and the toast-only controls are gone.
  "bash scripts/ci/tests/screen_truth.sh"
  # #2498: the screen-control inventory is derived from the manifest (read/write/client per
  # control), an unmapped control is refused, and the recording rule holds on fixtures — a bare
  # load is UNPROVEN with a remediation, an exercised read control or a declared snapshot is
  # PROVEN, and a failing control is FALSE naming the control and its status. The live re-probe
  # (`claim_screens_inventory.py --controls` on the deployed build's evidence) is deployment-gated.
  "python3 -I scripts/ci/tests/claim_screens_inventory.py --inventory"
  "python3 -I scripts/ci/tests/claim_screens_inventory.py --unmapped"
  "python3 -I scripts/ci/tests/claim_screens_inventory.py --self-test"
  # #2498: the recorded per-control evidence is well-shaped — every exercised control names its
  # control, manifest action and API status; every failure names its control and status. A shape
  # check, not coverage: an UNPROVEN screen is the measured truth, never a problem here.
  "python3 -I scripts/ci/tests/claim_screens_inventory.py --controls"
  # #1234's P1 verify: the landing standard control, the Work-packages room and the four live links.
  "bash scripts/ci/tests/game_standard.sh"
  # #1291: the image job logs in before the buildx cache export; a cache failure is non-fatal.
  "bash scripts/ci/tests/image_cache_auth.sh"
  # #1754: the CI timing step's parse — a raw timestamp yields the true wait, a quoted, null
  # or unreadable one yields no number, and the step runs the same helper the fixture does.
  "bash scripts/ci/tests/ci_timing.sh"
  # #1780/#2242: a closure review carries NO open item (owner ruling 2026-12-11). The eleven
  # record-only closures are listed as reopen debt, not as closures; the list may only shrink.
  "bash scripts/ci/tests/closure_reviews.sh"
  # #3042: every open closure-review item has an OPEN owner (ledger + registry), the 16 P1 item
  # texts are carried by 5 distinct OPEN unit issues, and the Rust close-gate witness is present.
  "bash scripts/ci/tests/closure_item_owner.sh"
  # #3064/#3065/#3066: the T10, T2 and T4 closure P1 findings are carried by their OPEN owner
  # units and the delivered code/test witnesses exist in the tree. (#3068's harness stays out of
  # the standing gate while its two S07 findings are blocked.)
  "bash scripts/ci/tests/closure_t10_governance_gates.sh"
  "bash scripts/ci/tests/closure_t2_decision_ladder.sh"
  "bash scripts/ci/tests/closure_t4_systemic_kata.sh"
  # #2237: every closure-reopen-debt scenario id is bound to its executed live receipt in the
  # tree, so a cleaned closure review cannot outlive its proof.
  "bash scripts/ci/tests/test_closure_live_receipts.sh"
  # #2592: the package-C shell gates were scripts nobody ran. They are standing CI checks now.
  "bash scripts/ci/tests/no_second_vector_store.sh"
  "bash scripts/ci/tests/seed_workflows.sh"
  "bash scripts/ci/tests/seed_workflows.sh --bus-proof"
  "bash scripts/ci/tests/seed_workflows.sh --rls"
  "bash scripts/ci/tests/seed_workflows.sh --retention"
  "bash scripts/ci/tests/seed_workflows.sh --decisions"
  # #2970/#3459: the retired seedproof scaffolding stays absent and this guard is wired in.
  "bash scripts/ci/tests/seed_scaffolding_retired.sh"
  "bash scripts/ci/tests/package_c_review.sh"
  # #2592: T17's one reproducing gate command (the closure review's item 1).
  "bash scripts/ci/tests/t17_gate.sh"
  # #2487: the nine owner-decided rework packages (tranche 14 review, placements, six ADRs) close on evidence.
  "bash scripts/ci/tests/rework_owner_decisions_evidence.sh"
  "bash scripts/ci/tests/standing_gates.sh"
  # #2150: the T0 project brief carries the output standard's eight headings, its cited paths
  # resolve, and its committed live receipt shows the published row and the live output page.
  "bash scripts/ci/tests/t0_project_brief.sh --receipt docs/evidence/closure-residuals/t0-project-brief.json"
  # conveyor#4330 (close plan B5): the M8 acceptance manifest and receipt reconciliation
  # (RECP1.3 — M8 names its manifest and receipt and its claims verdict follows the receipt).
  # The other RECP scenarios are red on this tree today and are not wired: RECP1.1/RECP1.2
  # (A1's manifest status pin reads active while the snapshot measures closed; A1 binds no
  # closure_outputs check) and RECP1.4 (project_acceptance.sh: ARCH-BIZ has no receipt).
  "bash scripts/ci/tests/t0_record_manifests.sh RECP1.3"
  # #1656 P2 (#190): the two media executor rows, their TOOLS wiring and `--list` smoke.
  "bash scripts/ci/tests/media_images.sh"
  # #2380: a live `media.record_browser` on the deployed runner writes proof.mp4 — a named SKIP
  # without a deployment and a bearer, never a pass on an unexercised runner.
  "bash scripts/ci/tests/live_record_browser.sh"
  # #2303: the publish matrix's concurrency key is unique per row. Three rows share the
  # `conveyor-research` package; a package-keyed group cancelled one of them and made run
  # 48864673091 read `cancelled` while three checks shards failed.
  "bash scripts/ci/tests/publish_matrix_concurrency.sh"
  # #1656 P3 (#212): the scientific cutover — one image declaration, one evidence row per P1–P4
  # Verify, and the read-only live re-probe (a named SKIP without the documented kubectl access).
  "bash scripts/ci/tests/scientific_cutover.sh"
  # #1656 P4 (#1475): the PR contract binds every @verify id to a tagged test and refuses a bare
  # DoD cell; the merge verdict reads the checks-shard jobs at the merge SHA and refuses a red or
  # skipped shard. Both harnesses run their own case tables (the shard helper's included).
  "bash scripts/ci/tests/pr_contract.sh"
  "bash scripts/ci/tests/merge_verdict.sh"
  # #1476: the live delivery-contract Phase-G reviews — 23 receipts on the live contract ids.
  "bash scripts/ci/tests/live_contract_reviews.sh"
  # #1607: the role bindings — three bound roles, the authority matrix and the refusal probe.
  "bash scripts/ci/tests/role_bindings.sh"
  # #1921: the agent layer's durable wiring — the repo check (dispositions, grants, role text,
  # models) and the committed live receipts the operator path recorded, plus their negative arms.
  "bash scripts/ci/tests/agent_wiring_check.sh"
  "SELFTEST=1 bash scripts/ci/tests/agent_wiring.sh"
  # conveyor#2826: the coding-surface Lean obligation and its generated proof artefacts stay in
  # lockstep (the full lake build + axiom check run in proof.yml).
  "bash scripts/ci/tests/coding_surface_proof.sh"
  # #1609: the coach-run proof — the inference refusal class and the lawful coach-run path.
  "bash scripts/ci/tests/coach_run_proof.sh"
  # #1485: the choice analysis — 52 dossiers, 14 tranche summaries, the shortcut register and the
  # anomaly dispositions.
  "bash scripts/ci/tests/choice_analysis.sh"
  # #1781: the safe-portfolio outputs derive from the live record — the proxy sources are gone
  # and every declared pointer resolves in the materialised pack.
  "REQUIRE_PACK=1 bash scripts/ci/tests/safe_portfolio_sources.sh"
  # #2043: the delivery assessment producer — fixtures, NOT MEASURED, determinism.
  "bash scripts/ci/tests/design_pack_assessment.sh"
  "node docs/design/scripts/check-delivery.cjs"
  "node docs/design/scripts/check-standards.cjs --self-test"
  "node docs/design/scripts/check-standards.cjs --data docs/design/data --documents docs/design"
  "python3 scripts/check-standards-served.py"
  "node docs/design/scripts/check-outputs.cjs --self-test"
  "node docs/design/scripts/check-outputs.cjs"
  # #2857/#2918: the data-only precheck snapshot still carries commit: null until the published
  # ref is republished; --allow-unrecorded-commit keeps the gate check while the built pack
  # (normalized from the manifest by build-design-pack.sh) is held to the strict default above.
  "node docs/design/scripts/check-outputs.cjs --allow-unrecorded-commit"
  "python3 -I scripts/normalize-outputs-provenance.py --self-test"
  "bash scripts/ci/tests/output_provenance.sh"
  # #2492: the M5T tool-estate spec catalogue mirrors the 325-row register, the BYO surface
  # names the seven live services and video_gen NOT-RUN, the M5V design carries the final
  # overlay/still/caption contract, and the fixture harness proves both negative arms.
  "bash scripts/ci/tests/spec_covers_register.sh"
  "bash scripts/ci/tests/spec_covers_register.sh --fixtures scripts/ci/tests/fixtures/spec"
  "node docs/design/scripts/check-docs.cjs"
  # #1915: the P3.2 refusal wait is a shared helper; its unit test pins the order, the bound
  # and the non-throwing timeout, none of which the browser half can fail on for the right reason.
  "node --test docs/design/scripts/p32-refusal.test.js"
  "node docs/design/scripts/check-vocabulary.cjs --self-test"
  "node docs/design/scripts/check-vocabulary.cjs"
  "python3 docs/design/scripts/build-docs.py --check"
  # #1238: the egress property is enforced here, not only green in a log — the whole-workspace
  # scan and its self-test run in the one list CI and both local gates execute.
  "python3 -I scripts/check-egress.py --self-test"
  "python3 -I scripts/check-egress.py --check"
  # #1421: the merge-queue alarm's reconcile is exercised against a fake gh — a run measured on
  # an older head never labels and clears a stale queue-red, and a current head still labels.
  "bash scripts/ci/tests/queue_alarm_test.sh"
  # #1470: the decision register's seed, its live rows and its published register are checked here.
  "bash scripts/ci/tests/seed_adr_register.sh"
  # conveyor#2653: the deferred ADR duplicates stay gone, the ADR register gate passes, and the
  # shortcut register re-built from the materialised snapshot matches the committed register.
  "bash scripts/ci/tests/record_hygiene.sh"
  "bash scripts/ci/tests/claims27.sh"
  "RECON_REQUIRE_SNAPSHOT=1 bash scripts/ci/tests/closure_record_reconciliation.sh"
  # conveyor#3654: T10 SAFe record completion for tranches 15-17 — cadences, PI outputs,
  # superseding closure review, receipt/claims and study snapshot pins, negative fixtures.
  "bash scripts/ci/tests/safet_tranches_15_17.sh"
  # #1778: the L1 rows group by the portfolio membership the snapshot carries.
  "bash scripts/ci/tests/portfolio_membership.sh"
  # #1848: the programme view rolls its live member projects' cards up from their existing boards.
  "bash scripts/ci/tests/programme_board.sh"
  # #1861: the portfolio view rolls its in-flight programmes' and solo projects' cards up.
  "bash scripts/ci/tests/portfolio_board.sh"
  # conveyor#2505: the slice prose caps stay met and the registers name the delivered CCR.
  "python3 -I scripts/ci/tests/slice_prose_caps.py"
  # conveyor#2796 (C2-D5): the Data governance destination — four views, the four states, the
  # served data.* operations, the UI map/BDD tags and the C2 typed architecture record.
  "bash scripts/ci/tests/data_app_surface.sh"
  # conveyor#2796: the C2 data-governance chunk roll-up (governance, quality, lineage, master, registration, surface).
  "bash scripts/ci/tests/c2_data_rollup.sh"
  # conveyor#2935: the MEDIA-STUDIO chunk roll-up (demo-film chain, verify-recording, folded studio suites).
  "bash scripts/ci/tests/studio_rollup.sh"
  # conveyor#3337/#3341/#3336/#3346/#3345: merqi M-A/M-B/M-C and Wave D offline harness scenarios
  # (attestation-harvestable `ok:` lines, negative fixtures; no network, clock, database or compile).
  "bash scripts/ci/tests/merqi_tenant_a_content.sh MA.1"
  "bash scripts/ci/tests/merqi_tenant_a_content.sh MA.2"
  "bash scripts/ci/tests/merqi_request_publish_gate.sh RPUB.1"
  "bash scripts/ci/tests/merqi_request_publish_gate.sh RPUB.2"
  "bash scripts/ci/tests/merqi_ci_evidence_pin.sh PIN.1"
  "bash scripts/ci/tests/merqi_ci_evidence_pin.sh PIN.2"
  # conveyor#3733 U3.1: verify-project requires behavioural scenario-keyed evidence, mandatory
  # scope coverage, fresh live-probe receipts and merge-SHA CI pins; refuses paperwork.
  "bash scripts/ci/tests/verify_project_behavioural_checks.sh VPB.1"
  "bash scripts/ci/tests/verify_project_behavioural_checks.sh VPB.2"
  "bash scripts/ci/tests/verify_project_behavioural_checks.sh VPB.3"
  "bash scripts/ci/tests/verify_project_behavioural_checks.sh VPB.4"
  "bash scripts/ci/tests/verify_project_behavioural_checks.sh VPB.5"
  # conveyor#3828: scenario_files binds the scenario command scripts, acceptance manifest and
  # manifest command-check scripts by sha256 at HEAD (content binding, no ancestry requirement).
  "bash scripts/ci/tests/verify_project_behavioural_checks.sh VPB.6"
  "bash scripts/ci/tests/verify_project_behavioural_checks.sh VPB.7"
  "bash scripts/ci/tests/verify_project_behavioural_checks.sh VPB.8"
  # conveyor#4288: B3 live-probe and B4 CI-evidence pin producers, and the merge-SHA CI pin
  # comparison in verify-project and claim_truth (close plan P1.2).
  "bash scripts/ci/tests/evidence_producers.sh B3.1"
  "bash scripts/ci/tests/evidence_producers.sh B3.2"
  "bash scripts/ci/tests/evidence_producers.sh B4.1"
  "bash scripts/ci/tests/evidence_producers.sh B4.2"
  "bash scripts/ci/tests/evidence_producers.sh B4.3"
  # #4290 B6a: the G9 per-project benefit_measurement gate and the scope_coverage claim-proof
  # repairs (B6A.1/B6A.2) wired into the gate source.
  "bash scripts/ci/tests/verify_project_behavioural_checks.sh B6A.4"
  "bash scripts/ci/tests/merqi_verify_docs.sh MVDOC.1"
  "bash scripts/ci/tests/merqi_verify_docs.sh MVDOC.2"
  "bash scripts/ci/tests/merqi_verify_docs.sh MVDOC.3"
  "bash scripts/ci/tests/merqi_verify_docs.sh MVDOC.4"
  "bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.1"
  "bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.2"
  "bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.3"
  "bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.4"
  "bash scripts/ci/tests/merqi_wave_d2_article.sh WVD2.1"
  "bash scripts/ci/tests/merqi_wave_d2_article.sh WVD2.2"
  # session 17 (2026-12-22): #3185/#3182/#3183/#3186 arch harnesses and the Wave E definitions
  # (WVE.1–WVE.8 run by the no-arg all-scenarios form).
  "bash scripts/ci/tests/phase_g_compliance_coverage.sh PT2GOV.1"
  "bash scripts/ci/tests/phase_g_compliance_coverage.sh PT2GOV.2"
  "bash scripts/ci/tests/phase_g_compliance_coverage.sh PT2GOV.3"
  "bash scripts/ci/tests/principles_page_successor.sh PF5PAGE.1"
  "bash scripts/ci/tests/principles_page_successor.sh PF5PAGE.2"
  "bash scripts/ci/tests/principles_page_successor.sh PF5PAGE.3"
  # #3737 U3.3: a claim is PROVEN only by a hash-bound behavioural probe; page existence
  # proves a page. Wired into the gate source so the proof rule cannot rot unwatched.
  "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.1"
  "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2"
  "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.3"
  "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.4"
  "bash scripts/ci/tests/verify_claims_proof.sh B6A.1"
  "bash scripts/ci/tests/verify_claims_proof.sh B6A.2"
  "bash scripts/ci/tests/d100_live_register.sh D100REG.1"
  "bash scripts/ci/tests/d100_live_register.sh D100REG.2"
  "bash scripts/ci/tests/benefit_baselines_pt1.sh PT1BASE.1"
  "bash scripts/ci/tests/benefit_baselines_pt1.sh PT1BASE.2"
  "bash scripts/ci/tests/merqi_wave_e_definitions.sh"
  # session 20 (2026-12-22): the architecture buildout harnesses — ADM phase coverage (ADMC.1–6),
  # Phase D technology model (ARCHTECH.1–4), ArchiMate 3.2 profile and registry matrix
  # (ARCHPROF.1–4), the independent matrix cross-check (ARCHMTX.1–2) and the prepared maturity
  # re-assessment (MATR.1). All static/offline.
  "bash scripts/ci/tests/adm_phase_coverage.sh ADMC.1"
  "bash scripts/ci/tests/adm_phase_coverage.sh ADMC.2"
  "bash scripts/ci/tests/adm_phase_coverage.sh ADMC.3"
  "bash scripts/ci/tests/adm_phase_coverage.sh ADMC.4"
  "bash scripts/ci/tests/adm_phase_coverage.sh ADMC.5"
  "bash scripts/ci/tests/adm_phase_coverage.sh ADMC.6"
  "bash scripts/ci/tests/arch_technology_model.sh ARCHTECH.1"
  "bash scripts/ci/tests/arch_technology_model.sh ARCHTECH.2"
  "bash scripts/ci/tests/arch_technology_model.sh ARCHTECH.3"
  "bash scripts/ci/tests/arch_technology_model.sh ARCHTECH.4"
  "bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.1"
  "bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.2"
  "bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.3"
  "bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.4"
  "bash scripts/ci/tests/archimate_matrix_crosscheck.sh ARCHMTX.1"
  "bash scripts/ci/tests/archimate_matrix_crosscheck.sh ARCHMTX.2"
  "bash scripts/ci/tests/arch_maturity_reassessment.sh MATR.1"
  # session 21 (2026-12-22): Wave E local build-out harnesses (WVE.1 sdr, WVE.2 sales
  # pipeline, WVE.3 proposals/pricing/contracts, WVE.4 client-tenant B/C content, WVE.5
  # locales, WVE.7 GTM engine) and C2 H3 data maturity (DATA-MAT.1–3 in the no-arg form).
  # All static/offline with their negative fixtures.
  "bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.1"
  "bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.2"
  "bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.3"
  "bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.4"
  "bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.5"
  "bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.6"
  "bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.7"
  "bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.fixtures"
  "bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.1"
  "bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.2"
  "bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.3"
  "bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.4"
  "bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.5"
  "bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.6"
  "bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.7"
  "bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.8"
  "bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.9"
  "bash scripts/ci/tests/merqi_wave_e_proposals.sh WVE.3.1"
  "bash scripts/ci/tests/merqi_wave_e_proposals.sh WVE.3.2"
  "bash scripts/ci/tests/merqi_wave_e_proposals.sh WVE.3.3"
  "bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.1"
  "bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.2"
  "bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.3"
  "bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.4"
  "bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5.1"
  "bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5.2"
  "bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5.3"
  "bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5.4"
  "bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.1"
  "bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.2"
  "bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.3"
  # session 29 (2026-12-24): wire the orphan CONTENT harnesses (WP2 8 scenarios, WP4 10).
  "bash scripts/ci/tests/content_wp2.sh"
  "bash scripts/ci/tests/content_wp4.sh"
  # session 31 (2026-12-25): CONTENT WP3 (5 scenarios) and WP5 (7 scenarios).
  "bash scripts/ci/tests/content_wp3.sh"
  "bash scripts/ci/tests/content_wp5.sh"
  "bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.4"
  "bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.5"
  "bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.6"
  "bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.7"
  "bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.8"
  "bash scripts/ci/tests/data_maturity.sh"
  # session 21 (2026-12-22): C2 demand-generation sequences, campaign-scoped diagnostics,
  # typed CRM lead links + D3 approval policy, the C3 console routes and the Wave E.6 U7
  # retirement guard. All static/offline with their negative fixtures.
  "bash scripts/ci/tests/merqi_demand_sequences.sh"
  "bash scripts/ci/tests/merqi_campaign_diagnostics.sh"
  "bash scripts/ci/tests/merqi_crm_links_d3.sh"
  "bash scripts/ci/tests/merqi_console_screens.sh"
  "bash scripts/ci/tests/merqi_u7_retirement.sh"
  # session 22 (2026-12-22): architecture role split (ARCHROLE.1–4, ARCHROLE.LMA.1–4,
  # ARCHROLE.CMA.1–3), the ArchiMate 3.2 standard viewpoint catalogue (ARCHVP.1–3), the
  # 18 compliance-review re-author payload check (REF.1–3) and the R-04 capability catalogue
  # adoption evidence (R04.1–2). All static/offline with their negative fixtures.
  "bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.1"
  "bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.2"
  "bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.3"
  "bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.4"
  "bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.LMA.1"
  "bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.LMA.2"
  "bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.LMA.3"
  "bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.LMA.4"
  "bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.CMA.1"
  "bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.CMA.2"
  "bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.CMA.3"
  "bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.1"
  "bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.2"
  "bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.3"
  "bash scripts/ci/tests/p_series_refactor_reports.sh REF.1"
  "bash scripts/ci/tests/p_series_refactor_reports.sh REF.2"
  "bash scripts/ci/tests/p_series_refactor_reports.sh REF.3"
  "bash scripts/ci/tests/r04_catalogue_adoption.sh R04.1"
  "bash scripts/ci/tests/r04_catalogue_adoption.sh R04.2"
  # session 23 (2026-12-22): wire the WP-1…WP-15 architecture acceptance harnesses
  # (METAENF/GOVP/MSH/RCDAP/PREAG/TABC/OUTG/KPI/BA1/PLAT/CU3/CU4/CU5/CU9/CU6/DU4/
  # ADMP1/ADMP2/PGST/WFK/CADR/CU1/CU0/CU2/CLOWN/ARCH3100/MAT/SKL/PU1). Each command is
  # one @verify scenario, static/offline with its negative fixtures. GOVP.1 and RCDAP.1
  # follow the peer pin refresh (a96132ee1a); 100 scenarios in total.
  "bash scripts/ci/tests/artefact_metadata_enforcement.sh METAENF.1"
  "bash scripts/ci/tests/artefact_metadata_enforcement.sh METAENF.2"
  "bash scripts/ci/tests/governance_followup.sh GOVP.2"
  "bash scripts/ci/tests/governance_followup.sh GOVP.3"
  "bash scripts/ci/tests/maturity_skills_hardening.sh MSH.1"
  "bash scripts/ci/tests/maturity_skills_hardening.sh MSH.2"
  "bash scripts/ci/tests/rcda_procedure_publication.sh RCDAP.2"
  "bash scripts/ci/tests/preliminary_agent_roles.sh PREAG.1"
  "bash scripts/ci/tests/preliminary_agent_roles.sh PREAG.2"
  "bash scripts/ci/tests/table_c_artefacts.sh TABC.1"
  "bash scripts/ci/tests/table_c_artefacts.sh TABC.2"
  "bash scripts/ci/tests/table_c_artefacts.sh TABC.3"
  "bash scripts/ci/tests/table_c_artefacts.sh TABC.4"
  "bash scripts/ci/tests/out_catalogue_edges.sh OUTG.1"
  "bash scripts/ci/tests/out_catalogue_edges.sh OUTG.2"
  "bash scripts/ci/tests/out_catalogue_edges.sh OUTG.3"
  "bash scripts/ci/tests/arch_kpi_heatmap_view.sh KPI.1"
  "bash scripts/ci/tests/arch_kpi_heatmap_view.sh KPI.2"
  "bash scripts/ci/tests/arch_kpi_heatmap_view.sh KPI.3"
  "bash scripts/ci/tests/business_layer_extension.sh BA1.1"
  "bash scripts/ci/tests/business_layer_extension.sh BA1.2"
  "bash scripts/ci/tests/business_layer_extension.sh BA1.3"
  "bash scripts/ci/tests/plateau_profile_extension.sh PLAT.1"
  "bash scripts/ci/tests/plateau_profile_extension.sh PLAT.2"
  "bash scripts/ci/tests/arch_model_artefacts.sh CU3.1"
  "bash scripts/ci/tests/arch_model_artefacts.sh CU3.2"
  "bash scripts/ci/tests/arch_model_artefacts.sh CU3.3"
  "bash scripts/ci/tests/arch_model_artefacts.sh CU3.4"
  "bash scripts/ci/tests/arch_model_artefacts.sh CU3.5"
  "bash scripts/ci/tests/arch_model_artefacts.sh CU3.6"
  "bash scripts/ci/tests/arch_strategy_join.sh CU4.1"
  "bash scripts/ci/tests/arch_strategy_join.sh CU4.2"
  "bash scripts/ci/tests/arch_strategy_join.sh CU4.3"
  "bash scripts/ci/tests/arch_strategy_join.sh CU4.4"
  "bash scripts/ci/tests/arch_strategy_join.sh CU4.5"
  "bash scripts/ci/tests/arch_strategy_join.sh CU4.6"
  "bash scripts/ci/tests/arch_strategy_join.sh CU4.7"
  "bash scripts/ci/tests/arch_strategy_join.sh CU4.8"
  "bash scripts/ci/tests/arch_benefits_trace.sh CU5.1"
  "bash scripts/ci/tests/arch_benefits_trace.sh CU5.2"
  "bash scripts/ci/tests/arch_benefits_trace.sh CU5.3"
  "bash scripts/ci/tests/arch_benefits_trace.sh CU5.4"
  "bash scripts/ci/tests/arch_benefits_trace.sh CU5.5"
  "bash scripts/ci/tests/arch_programme_model_core.sh CU9.1"
  "bash scripts/ci/tests/arch_programme_model_core.sh CU9.2"
  "bash scripts/ci/tests/arch_programme_model_core.sh CU9.3"
  "bash scripts/ci/tests/arch_companion_projects.sh COMPANION.1"
  "bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.1"
  "bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.2"
  "bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.3"
  "bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.4"
  "bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.5"
  "bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.6"
  "bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.7"
  "bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.8"
  "bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.9"
  "bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.10"
  "bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.11"
  "bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.12"
  "bash scripts/ci/tests/arch_drop_business_capability.sh DU4.1"
  "bash scripts/ci/tests/arch_drop_business_capability.sh DU4.2"
  "bash scripts/ci/tests/arch_drop_business_capability.sh DU4.3"
  "bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP1.1"
  "bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP1.2"
  "bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP1.3"
  "bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.1"
  "bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.2"
  "bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.3"
  "bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP3.1"
  "bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP3.2"
  "bash scripts/ci/tests/arch_phase_model_stale.sh PGST.1"
  "bash scripts/ci/tests/arch_phase_model_stale.sh PGST.2"
  "bash scripts/ci/tests/arch_waiver_calendar_fk.sh WFK.1"
  "bash scripts/ci/tests/arch_waiver_calendar_fk.sh WFK.2"
  "bash scripts/ci/tests/arch_campaign_anchor_validation.sh CADR.1"
  "bash scripts/ci/tests/arch_campaign_anchor_validation.sh CADR.2"
  "bash scripts/ci/tests/arch_campaign_anchor_validation.sh CADR.3"
  "bash scripts/ci/tests/arch_campaign_anchor_validation.sh CADR.4"
  "bash scripts/ci/tests/arch_capability_catalogue.sh CU1.1"
  "bash scripts/ci/tests/arch_capability_catalogue.sh CU1.2"
  "bash scripts/ci/tests/arch_capability_catalogue.sh CU1.3"
  "bash scripts/ci/tests/arch_capability_catalogue.sh CU1.4"
  "bash scripts/ci/tests/arch_capability_catalogue.sh CU1.5"
  "bash scripts/ci/tests/arch_capability_catalogue.sh CU1.6"
  "bash scripts/ci/tests/arch_capability_catalogue.sh CU1.7"
  "bash scripts/ci/tests/arch_capability_catalogue.sh CU1.8"
  "bash scripts/ci/tests/arch_capability_catalogue.sh CU1.9"
  "bash scripts/ci/tests/arch_capability_catalogue.sh CU1.10"
  "bash scripts/ci/tests/arch_capability_catalogue.sh CU1.11"
  "bash scripts/ci/tests/arch_capability_catalogue.sh CU1.12"
  "bash scripts/ci/tests/arch_capability_reconcile.sh CU0.1"
  "bash scripts/ci/tests/arch_capability_reconcile.sh CU0.2"
  "bash scripts/ci/tests/arch_capability_reconcile.sh CU0.3"
  "bash scripts/ci/tests/arch_capability_reconcile.sh CU0.4"
  "bash scripts/ci/tests/arch_capability_reconcile.sh CU0.5"
  "bash scripts/ci/tests/arch_trace_ends.sh CU2.1"
  "bash scripts/ci/tests/arch_trace_ends.sh CU2.2"
  "bash scripts/ci/tests/arch_trace_ends.sh CU2.3"
  "bash scripts/ci/tests/arch_trace_ends.sh CU2.4"
  "bash scripts/ci/tests/arch_trace_ends.sh CU2.5"
  "bash scripts/ci/tests/arch_trace_ends.sh CU2.6"
  "bash scripts/ci/tests/closure_t9_board_contracts.sh"
  "bash scripts/ci/tests/arch3100_architecture_package.sh"
  "bash scripts/ci/tests/arch_maturity_skills.sh MAT.1"
  "bash scripts/ci/tests/arch_maturity_skills.sh SKL.1"
  "bash scripts/ci/tests/arch_pf1_v5.sh PU1.1"
  "bash scripts/ci/tests/arch_pf1_v5.sh PU1.2"
  "bash scripts/ci/tests/arch_pf1_v5.sh PU1.3"
  "bash scripts/ci/tests/arch_pf1_v5.sh PU1.4"
  "bash scripts/ci/tests/arch_pf1_v5.sh PU1.5"
  "bash scripts/ci/tests/governance_followup.sh GOVP.1"
  "bash scripts/ci/tests/rcda_procedure_publication.sh RCDAP.1"
  # session 23 (peer): diagram-development standardized process harness (DIAG.1–6).
  "bash scripts/ci/tests/diagram_development_process.sh DIAG.1"
  "bash scripts/ci/tests/diagram_development_process.sh DIAG.2"
  "bash scripts/ci/tests/diagram_development_process.sh DIAG.3"
  "bash scripts/ci/tests/diagram_development_process.sh DIAG.4"
  "bash scripts/ci/tests/diagram_development_process.sh DIAG.5"
  "bash scripts/ci/tests/diagram_development_process.sh DIAG.6"
  # session 23 (2026-12-22): WP-CB/IGC/PRICE/M5B-M4/M6M2/EXTENT/SKILLS harness scenarios.
  # Static/offline with fail-closed negative fixtures.
  "bash scripts/ci/tests/merqi_campaign_budget.sh CBUDGET.1"
  "bash scripts/ci/tests/merqi_campaign_budget.sh CBUDGET.2"
  "bash scripts/ci/tests/merqi_campaign_budget.sh CBUDGET.3"
  "bash scripts/ci/tests/merqi_icp_gtm.sh ICPGTM.1"
  "bash scripts/ci/tests/merqi_icp_gtm.sh ICPGTM.2"
  "bash scripts/ci/tests/merqi_icp_gtm.sh ICPGTM.3"
  "bash scripts/ci/tests/merqi_campaign_management.sh CAMGMT.1"
  "bash scripts/ci/tests/merqi_campaign_management.sh CAMGMT.2"
  "bash scripts/ci/tests/merqi_campaign_management.sh CAMGMT.3"
  "bash scripts/ci/tests/merqi_pricing_acceptance.sh PRICING.1"
  "bash scripts/ci/tests/merqi_pricing_acceptance.sh PRICING.2"
  "bash scripts/ci/tests/merqi_pricing_acceptance.sh PRICING.3"
  "bash scripts/ci/tests/merqi_campaign_performance.sh CPERF.1"
  "bash scripts/ci/tests/merqi_campaign_performance.sh CPERF.2"
  "bash scripts/ci/tests/merqi_campaign_performance.sh CPERF.3"
  "bash scripts/ci/tests/merqi_discovery.sh DISC.1"
  "bash scripts/ci/tests/merqi_discovery.sh DISC.2"
  "bash scripts/ci/tests/merqi_discovery.sh DISC.3"
  "bash scripts/ci/tests/merqi_m6_m2.sh M6R.1"
  "bash scripts/ci/tests/merqi_m6_m2.sh M6R.2"
  "bash scripts/ci/tests/merqi_m6_m2.sh M6R.3"
  "bash scripts/ci/tests/merqi_coverage_family.sh COVR.1"
  "bash scripts/ci/tests/merqi_coverage_family.sh COVR.2"
  "bash scripts/ci/tests/merqi_coverage_family.sh COVR.3"
  "bash scripts/ci/tests/arch_artifact_type_extent.sh EXTENT.1"
  "bash scripts/ci/tests/arch_artifact_type_extent.sh EXTENT.2"
  "bash scripts/ci/tests/arch_artifact_type_extent.sh EXTENT.3"
  "bash scripts/ci/tests/arch_skills_assessment.sh SKLAS.1"
  "bash scripts/ci/tests/arch_skills_assessment.sh SKLAS.2"
  # session 23 (2026-12-22): WP-WEB strategy/ICP/campaign screens (WEBREAD.1–3) and the
  # pr-arch-01..14 procedure acceptance harness (PRARCH.1–3). Static/offline.
  "bash scripts/ci/tests/merqi_web_strategy_reads.sh WEBREAD.1"
  "bash scripts/ci/tests/merqi_web_strategy_reads.sh WEBREAD.2"
  "bash scripts/ci/tests/merqi_web_strategy_reads.sh WEBREAD.3"
  "bash scripts/ci/tests/arch_procedure_acceptance.sh PRARCH.1"
  "bash scripts/ci/tests/arch_procedure_acceptance.sh PRARCH.2"
  "bash scripts/ci/tests/arch_procedure_acceptance.sh PRARCH.3"
  # WP-6 (2026-12-23): wire the passing offline scenarios of the previously unreferenced harnesses
  # — studio roadmap static scenarios (REM.2, ROADMAP-DOC, M8-PLAN, ROADMAP-ROWS; the live and
  # public-studio ones need a token/network), the offline studio claim-record checks (P1.1, P1.2,
  # P4.1, P5.1, P5.2; the v2/browser ones run in SURFACES via check-v2.cjs), derived-data currency
  # (STUD.1–3), DB-truth remainder DBT.4 and DBT.2 (now wired: its migration-counter
  # expectation matches the current ledger) and tranche-17 activation (T17ACT.1–3). All
  # static/offline.
  "bash scripts/ci/tests/studio_roadmap.sh REM.2"
  "bash scripts/ci/tests/studio_roadmap.sh ROADMAP-DOC"
  "bash scripts/ci/tests/studio_roadmap.sh M8-PLAN"
  "bash scripts/ci/tests/studio_roadmap.sh ROADMAP-ROWS"
  "bash scripts/ci/tests/studio_claims.sh P1.1"
  "bash scripts/ci/tests/studio_claims.sh P1.2"
  "bash scripts/ci/tests/studio_claims.sh P4.1"
  "bash scripts/ci/tests/studio_claims.sh P5.1"
  "bash scripts/ci/tests/studio_claims.sh P5.2"
  # #3735 U3.4: studio / build-programme-progress evidence-based completion, provenance.commit,
  # declared tranche timeline, latest-closure-review truth and the programme truth summary /
  # per-project what-is-still-todo view (positive and negative fixtures).
  "bash scripts/ci/tests/studio_progress_truth.sh STUDIO.COMPLETE.1"
  "bash scripts/ci/tests/studio_progress_truth.sh STUDIO.COMPLETE.2"
  "bash scripts/ci/tests/studio_progress_truth.sh STUDIO.PROVENANCE.1"
  "bash scripts/ci/tests/studio_progress_truth.sh STUDIO.TIMELINE.1"
  "bash scripts/ci/tests/studio_progress_truth.sh STUDIO.CLOSURE.1"
  "bash scripts/ci/tests/studio_progress_truth.sh STUDIO.TRUTH.1"
  "bash scripts/ci/tests/studio_progress_truth.sh STUDIO.TRUTH.2"
  # #4170: the studio A3 programme plan view — the generated programme-plan.js projection
  # (Ready/Blocked from the needs graph, retired tranches 14-17, the 27 owner decisions, the
  # Projects board link) and its render assertions in the studio browser harnesses.
  "bash scripts/ci/tests/studio_programme_plan.sh STUDIOPLAN.1"
  "bash scripts/ci/tests/studio_programme_plan.sh STUDIOPLAN.2"
  "bash scripts/ci/tests/studio_programme_plan.sh STUDIOPLAN.3"
  "bash scripts/ci/tests/studio_programme_plan.sh STUDIOPLAN.4"
  "bash scripts/ci/tests/studio_derived_data_checks.sh STUD.1"
  "bash scripts/ci/tests/studio_derived_data_checks.sh STUD.2"
  "bash scripts/ci/tests/studio_derived_data_checks.sh STUD.3"
  "bash scripts/ci/tests/db_not_seed_refactor.sh DBT.4"
  "bash scripts/ci/tests/tranche17_activation.sh T17ACT.1"
  "bash scripts/ci/tests/tranche17_activation.sh T17ACT.2"
  "bash scripts/ci/tests/tranche17_activation.sh T17ACT.3"
  "bash scripts/ci/tests/db_not_seed_refactor.sh DBT.2"
  # session 24 (2026-12-23): UML 2.5.1 profile completion (UMLPROF.1–3), the seeded standard
  # diagram/viewpoint types (STDTPL.1–2), the four architecture service BDDs (SVCBDD.1–2) and
  # the prepared live-act payload pack (LIVEACT.1–2). All static/offline with negative fixtures.
  "bash scripts/ci/tests/arch_uml_profile_full.sh UMLPROF.1"
  "bash scripts/ci/tests/arch_uml_profile_full.sh UMLPROF.2"
  "bash scripts/ci/tests/arch_uml_profile_full.sh UMLPROF.3"
  "bash scripts/ci/tests/arch_standard_diagram_types.sh STDTPL.1"
  "bash scripts/ci/tests/arch_standard_diagram_types.sh STDTPL.2"
  "bash scripts/ci/tests/arch_service_bdd.sh SVCBDD.1"
  "bash scripts/ci/tests/arch_service_bdd.sh SVCBDD.2"
  "bash scripts/ci/tests/arch_live_acts_prepared.sh LIVEACT.1"
  "bash scripts/ci/tests/arch_live_acts_prepared.sh LIVEACT.2"
  "bash scripts/ci/tests/arch_live_acts_prepared.sh LIVEACT.3"
  # session 29 (2026-12-24): wire the orphan architecture harnesses — the TOGAF artifact
  # taxonomy and mandatory metadata standard (META.1–2) and the twelve TOGAF artefact
  # instances (TI.1–3). Static/offline with fail-closed negative fixtures.
  "bash scripts/ci/tests/togaf_taxonomy_metadata.sh META.1"
  "bash scripts/ci/tests/togaf_taxonomy_metadata.sh META.2"
  "bash scripts/ci/tests/togaf_artefact_instances_evidence.sh"
  # standards/claims harness green on the pinned 121-row snapshot (ADR-0042 row present).
  "bash scripts/ci/tests/standards_artefact_claims.sh"
  # session 25 (2026-12-23): M0 merqi programme-registration acceptance (10 scenarios); its
  # build-docs scenario regenerates only when `build-docs.py --check` is not already green.
  "bash scripts/ci/tests/merqi_m0_registration.sh"
  # session 25 (2026-12-23): tracked-input standards-coverage checks (map parity, spec/standard,
  # manifest clauses, live actions); snapshot-dependent checks are skipped and named by
  # --static-only (never a full-coverage verdict).
  "python3 scripts/check-standards-coverage.py --check --static-only"
  # wave-2 acceptance truth (issues #3723/#3724/#3725): the superseding T1 and T2 closure
  # reviews with Open items None., the T20 closure gate approved by the distinct human
  # approver, and project:T1/T2/T20 PROVEN in the claims ledger. Static/offline with
  # negative fixtures.
  "bash scripts/ci/tests/wave2_acceptance_truth.sh W2CLOSE.T1.1"
  "bash scripts/ci/tests/wave2_acceptance_truth.sh W2CLOSE.T1.2"
  "bash scripts/ci/tests/wave2_acceptance_truth.sh W2CLOSE.T2.1"
  "bash scripts/ci/tests/wave2_acceptance_truth.sh W2CLOSE.T2.2"
  "bash scripts/ci/tests/wave2_acceptance_truth.sh W2CLOSE.T20.1"
  "bash scripts/ci/tests/wave2_acceptance_truth.sh W2CLOSE.T20.2"
  # conveyor#4168: the entry points name the conveyor programme board and the Ready/Blocked
  # meaning, the design README records the programme-truth.js provenance and refresh step, and
  # the committed PROGRAMME-PROGRESS.md equals the owning generator's output for the installed
  # snapshot (skipped, named, when the design pack is not installed).
  "bash scripts/ci/tests/programme_surface_truth.sh all"
  # wave-2 acceptance truth unit #3831 / #3840 post-reset re-baseline: T1/T2/T10 acceptance
  # receipts are honestly red at the post-reset snapshot; the T2/T13/T16/T20 keyed
  # scenario-runs receipts bind the post-reset snapshot/source_sha/scenario_files; the claims
  # ledger records 0 PROVEN projects (T20 UNPROVEN on the U3.3 missing scenario run); derived
  # records agree with the installed post-reset bundle; verify-project evidence root and
  # binding refusals pass.
  "bash scripts/ci/tests/wave2_acceptance_truth.sh W2BEH.1"
  "bash scripts/ci/tests/wave2_acceptance_truth.sh W2BEH.2"
  "bash scripts/ci/tests/wave2_acceptance_truth.sh W2BEH.3"
  "bash scripts/ci/tests/wave2_acceptance_truth.sh W2BEH.4"
  # conveyor#4330 (close plan B5/B8): the G1–G9 nine-gate evaluator composed over the real
  # installed snapshot for T0 (the project this lane closes). Exit 0 = the report was produced
  # (the gate verdicts are evidence, not this command's exit); exit 2 = an unreadable snapshot
  # or unknown project, so snapshot drift is named in CI. Read-only on the tree (temp --out).
  "python3 -I scripts/ci/nine_gate_evaluator.py --project T0 --quiet"
)


# The DATA list is partitioned into three contiguous, equal-sized groups for the parallel
# `design-data` matrix job. Contiguous slices keep every producer/consumer pair ordered (for
# example check-registers writes $RUNNER_TEMP/conformance/registers.json then
# check-evidence-ratchet reads it), and each job has its own checkout and RUNNER_TEMP so groups
# cannot race on shared outputs. Every DATA command runs in exactly one group. Local `--data`
# runs the same three groups concurrently too, with a per-part RUNNER_TEMP and the shared-output
# writers/readers below run in one serial barrier (see run_data_parallel). `data_part_lines N`
# is the single source for both the runner and the self-test's exact-partition assertion.
DATA_PARTS=3
data_part_lines() {
  local part="$1" total=${#DATA[@]} start end count
  case "$part" in
    1|2|3) ;;
    *) echo "design-pack: data part must be 1, 2 or 3 (got '$part')" >&2; return 2 ;;
  esac
  start=$(( (part - 1) * total / DATA_PARTS ))
  end=$(( part * total / DATA_PARTS ))
  count=$(( end - start ))
  printf '%s\n' "${DATA[@]:start:count}"
}

# Commands in DATA that mutate shared working-tree build outputs while they run, or read the
# files those writers replace. Local `--data` runs the three parts concurrently in one checkout
# (CI gives each matrix job its own checkout), so these commands are lifted out of the parallel
# workers and run serially in their original DATA order: asset_authoring_register temporarily
# rewrites and restores docs/plans/asset-authoring.md (read by model-artefacts, check-docs and
# build-docs); design_pack_ref rewrites docs/design/data/assessment.json and manifest.json (read
# by check-data). The 3 workers each get their own RUNNER_TEMP, so $RUNNER_TEMP/conformance is
# never shared. Every writer precedes its readers in DATA, so the barrier preserves the serial
# contract.
DATA_SHARED_WRITERS=(
  "bash scripts/ci/tests/asset_authoring_register.sh"
  "bash scripts/ci/tests/design_pack_ref.sh"
)
DATA_SHARED_READERS=(
  "node docs/design/scripts/check-data.cjs"
  "node docs/design/scripts/check-docs.cjs"
  "python3 docs/design/scripts/build-docs.py --check"
)
data_command_is_shared_io() {
  local cmd="$1" entry
  for entry in "${DATA_SHARED_WRITERS[@]}" "${DATA_SHARED_READERS[@]}"; do
    [ "$entry" = "$cmd" ] && return 0
  done
  return 1
}

# PRECHECK — the admission-control subset (#2657). `checks-shard` needs `design-precheck`
# instead of the full `design-pack`, so the shards start at minute 2-3 rather than after the
# ~12-minute pack. Every entry is also in DATA, and every entry passes on the data-only
# materialisation (fetch + install of the database-derived snapshot, no source-derived
# `build-design-pack.sh`): measured 2026-12-15 on worktree fa3f6da2fb after
# install-design-pack-data.sh — verify-claims 2s, action-residuals 1s, data-architecture 1s,
# check-delivery 2s, check-outputs 1s, check-vocabulary 1s (~8s total). Checks that need the
# regenerated outputs (coverage, standards, rendered docs, check-data/check-docs) stay in DATA
# only, because a PR may rely on the full build to regenerate them.
PRECHECK=(
  "python3 -I scripts/verify-claims.py --check"
  "python3 -I scripts/claims/action-residuals.py --check"
  "python3 scripts/check-data-architecture.py --check"
  "bash scripts/ci/tests/master_data.sh"
  # conveyor#2782: the governance coverage gate and its fixture harness (cheap, offline).
  "python3 scripts/check-data-governance.py --check"
  "bash scripts/ci/tests/data_governance.sh"
  "node docs/design/scripts/check-delivery.cjs"
  "node docs/design/scripts/check-outputs.cjs --allow-unrecorded-commit"
  "bash scripts/ci/tests/output_provenance.sh"
  "node docs/design/scripts/check-vocabulary.cjs"
)

SURFACES=(
  "node docs/design/scripts/check-game-surfaces.cjs"
  "node docs/design/scripts/check-console.cjs"
  "node docs/design/scripts/check-v2.cjs"
  # #2557: the V2 delivery/portfolio and revision surfaces were split from check-v2.cjs so every
  # browser checker fits the 300 s per-check deadline while the surfaces runner runs them in
  # parallel.
  "node docs/design/scripts/check-v2-delivery.cjs"
  "node docs/design/scripts/check-v2-portfolio.cjs"
  "node docs/design/scripts/check-v2-revisions.cjs"
  # #2841: the programme Progress tab, P0 definition set, benefits/realisation and tranches.
  "node docs/design/scripts/check-v2-progress.cjs"
  "node docs/design/scripts/check-studio.cjs"
  "node docs/design/scripts/check-learning.cjs"
  "node docs/design/scripts/check-workbench.cjs"
  "node docs/design/scripts/check-architecture.cjs"
  # #1045's P2/P4 DoD rows name this checker as their verify; it is a gate, not a claim.
  "node docs/design/scripts/check-portfolio.cjs"
)

MODE=""
DATA_PART=""
LIST=0
NO_FETCH=0
while [ "$#" -gt 0 ]; do
  arg="$1"
  shift
  case "$arg" in
    --data|--surfaces|--precheck) MODE="$arg" ;;
    --data-part)
      MODE="--data-part"
      if [ "$#" -eq 0 ]; then
        echo "design-pack: --data-part needs 1, 2 or 3" >&2
        exit 2
      fi
      DATA_PART="$1"
      shift
      ;;
    --data-part=*)
      MODE="--data-part"
      DATA_PART="${arg#--data-part=}"
      ;;
    --list) LIST=1 ;;
    --self-test) MODE="self-test" ;;
    --no-fetch) NO_FETCH=1 ;;
    -h|--help) sed -n '2,21p' "$0"; exit 0 ;;
    *) echo "design-pack: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

list_for() {
  case "$1" in
    --data) printf '%s\n' "${DATA[@]}" ;;
    --data-part) data_part_lines "$DATA_PART" ;;
    --surfaces) printf '%s\n' "${SURFACES[@]}" ;;
    --precheck) printf '%s\n' "${PRECHECK[@]}" ;;
  esac
}

playwright_local() {
  # The pinned module must live in THIS checkout (see the header).
  [ -f node_modules/playwright/package.json ]
}

# timed — run one listed command and print its elapsed seconds on BOTH paths (#1415). A killed
# job used to report the step as UNKNOWN STEP with no check named; one line per command makes
# the slow or killed check identifiable from the run log. The format lives here once so the
# runner, the self-test and the cap test all witness the same output.
timed() {
  local cmd="$1" start=$SECONDS rc=0 elapsed
  echo "==> $cmd"
  bash -c "$cmd" || rc=$?
  elapsed=$((SECONDS - start))
  if [ "$rc" -eq 0 ]; then
    echo "==> [${elapsed}s] $cmd"
  else
    echo "==> [${elapsed}s] $cmd (FAILED)" >&2
  fi
  return "$rc"
}

run_list() {
  local label="$1"; shift
  local cmd start=$SECONDS failures=() failed
  for cmd in "$@"; do
    if ! timed "$cmd"; then
      echo "design-pack: FAILED ($label) — $cmd" >&2
      # #1675: with DESIGN_PACK_REPORT_ALL=1 the rest of the list still runs, every failure is
      # reported, and the exit is 1 at the end. The default stays the fail-fast behaviour.
      if [ "${DESIGN_PACK_REPORT_ALL:-0}" = "1" ]; then
        failures+=("$cmd")
        continue
      fi
      exit 1
    fi
  done
  if [ "${#failures[@]}" -ne 0 ]; then
    # Recycle the format per failure: passing the whole array to one printf consumes two
    # arguments per cycle, so with two failures the second line lost its label and the third
    # its command (audit finding 5, #1675).
    for failed in "${failures[@]}"; do
      printf 'design-pack: FAILED (%s) — %s\n' "$label" "$failed" >&2
    done
    echo "design-pack: ${#failures[@]} ${label} check(s) failed (REPORT-ALL)" >&2
    exit 1
  fi
  # The list's own elapsed time, so a job killed between checks still names the phase (#1415).
  echo "==> [$((SECONDS - start))s] $label list complete ($# command(s))"
}

# dp_reap_worker_groups — kill any process still alive in a worker's process group. A surface
# checker that exits without reaping what it started (an HTTP server, a browser driver, a
# browser helper) leaves that process alive in the worker's group; because a non-interactive
# shell keeps background jobs in its own group, the survivor outlives the step and the runner
# then sits in "Complete job" until the job timeout, hiding the real step failure. Measured
# 2026-12-12 (run 48911390407): the surfaces step failed in 1m53s, "Complete job" then hung for
# 26m34s and the run was cancelled at the 30-minute cap. Every worker therefore runs in its own
# process group (job control is enabled only around the launch) and its group is TERM/KILLed
# after the worker exits and on EXIT/INT/TERM. List, so an interrupted run reaps every group.
DP_WORKER_GROUPS=()
dp_reap_worker_groups() {
  local g
  [ "${#DP_WORKER_GROUPS[@]}" -gt 0 ] || return 0
  for g in "${DP_WORKER_GROUPS[@]}"; do
    [ -n "$g" ] && kill -TERM -- "-$g" 2>/dev/null || true
  done
  # A process that ignores TERM (a wedged browser) must still not outlive the step.
  sleep 0.2
  for g in "${DP_WORKER_GROUPS[@]}"; do
    [ -n "$g" ] && kill -KILL -- "-$g" 2>/dev/null || true
  done
  DP_WORKER_GROUPS=()
}

# run_parallel_list — bounded concurrent scheduler for INDEPENDENT checks (the surfaces list,
# #1895). The eight surface checkers are read-only against the prebuilt pack, so they may run
# together. The DATA list has its own scheduler, run_data_parallel below: the three CI data parts
# run concurrently, each with an isolated RUNNER_TEMP, and the commands that write or read shared
# working-tree build outputs run in a serial barrier preserving DATA order.
#
# Measured from the 10m35s design-pack job: 310 s of the 501 s of command time is the serial
# surfaces phase, critical path check-v2 at 123 s. Requirements this keeps:
#   * DESIGN_PACK_JOBS bounds the pool (default 4). A value below 1 is a named error, never a
#     silent fallback — a typo must not quietly turn the surfaces back into a 310 s serial phase.
#   * drain-and-report: every command runs even when one fails; each command's output and exit
#     status are captured and printed in list order, the failures are printed together at the
#     end, and the function returns 1 if any failed (it never stops at the first failure).
#   * the per-command `==> [Ns] command` / `==> [Ns] command (FAILED)` lines match `timed`, so
#     the log keeps the shape the cap test and a killed-job triage already read.
#   * a per-checker deadline (DESIGN_PACK_CHECK_TIMEOUT, default 300 s) bounds every command.
#     A checker that never exits (an open handle, a server, a fetch with no timeout) would
#     otherwise keep the step silent until the job timeout — measured 2026-12-12 (run
#     48936495079): "the pack's surfaces" ran 28m35s with `completed_at: null`, then the job
#     was cancelled. 300 s is 2.4x the slowest measured surface checker (check-v2, 123 s) in a
#     healthy 1.9-4.3 min step. `timeout --foreground` is deliberate: it must NOT create a new
#     process group, because the worker-group reaper above owns every descendant.
#   * a per-command summary (status + elapsed) closes the audit.
run_parallel_list() {
  local label="$1"; shift
  local -a cmds=("$@")
  local n=${#cmds[@]}
  local jobs="${DESIGN_PACK_JOBS:-4}"
  case "$jobs" in ''|*[!0-9]*) echo "design-pack: DESIGN_PACK_JOBS must be a positive integer (got '$jobs')" >&2; exit 2 ;; esac
  if [ "$jobs" -lt 1 ]; then echo "design-pack: DESIGN_PACK_JOBS must be >= 1 (got '$jobs')" >&2; exit 2; fi
  local check_timeout="${DESIGN_PACK_CHECK_TIMEOUT:-300}"
  case "$check_timeout" in ''|*[!0-9]*) echo "design-pack: DESIGN_PACK_CHECK_TIMEOUT must be a positive integer (got '$check_timeout')" >&2; exit 2 ;; esac
  if [ "$check_timeout" -lt 1 ]; then echo "design-pack: DESIGN_PACK_CHECK_TIMEOUT must be >= 1 (got '$check_timeout')" >&2; exit 2; fi
  # A missing coreutils `timeout` is a named refusal, never an unbounded run: the whole point of
  # this list is that one checker cannot hold the step. macOS ships it as `gtimeout`.
  local to
  if command -v timeout >/dev/null 2>&1; then to="timeout"
  elif command -v gtimeout >/dev/null 2>&1; then to="gtimeout"
  else echo "design-pack: no GNU timeout on PATH (coreutils) — refusing to run surface checkers unbounded" >&2; exit 2
  fi
  local tmpdir; tmpdir="$(mktemp -d "${TMPDIR:-/tmp}/design-pack-par.XXXXXX")"
  local start=$SECONDS active=0 i=0
  local -a pids=()
  DP_WORKER_GROUPS=()
  # Reap on every exit path (normal, error, SIGINT/SIGTERM from the runner). Removed once the
  # pool has drained and its groups have been reaped below.
  trap dp_reap_worker_groups EXIT INT TERM

  # launch IDX — one worker in its own subshell; output and status go to files keyed by index.
  # `set -m` makes the subshell a process-group leader ($! is its PGID), so everything it starts
  # shares a group that can be killed without reaching any other session's processes.
  launch() {
    local idx="$1"
    set -m
    (
      c="${cmds[$idx]}"; s=$SECONDS; rc=0; e=0
      echo "==> $c"
      "$to" --foreground --signal=TERM --kill-after=10 "$check_timeout" bash -c "$c" || rc=$?
      e=$((SECONDS - s))
      case "$rc" in
        124|137)
          # The deadline, not the check, ended this one. Record it so the failure block prints
          # the checker's name beside whatever output it managed to capture (a hang usually has
          # none) instead of leaving an anonymous FAILED line.
          printf '%s\n' "$check_timeout" >"$tmpdir/to.$idx"
          echo "==> [${e}s] $c (TIMEOUT after ${check_timeout}s)"
          ;;
        0) echo "==> [${e}s] $c" ;;
        *) echo "==> [${e}s] $c (FAILED)" ;;
      esac
      printf '%s\n' "$rc" >"$tmpdir/rc.$idx"
      printf '%s\n' "$e" >"$tmpdir/el.$idx"
    ) >"$tmpdir/out.$idx" 2>&1 &
    local pid=$!
    set +m
    pids+=("$pid")
    DP_WORKER_GROUPS+=("$pid")
    active=$((active + 1))
  }

  # wait_one — free one slot. `wait -n` (bash >= 4.3, the CI runner and m4) frees the FIRST to
  # finish, so a fast check never waits behind the 123s critical path; bash 3.2 falls back to
  # waiting on the oldest tracked child, which still holds the bound.
  wait_one() {
    if [ "${BASH_VERSINFO[0]}" -gt 4 ] || { [ "${BASH_VERSINFO[0]}" -eq 4 ] && [ "${BASH_VERSINFO[1]}" -ge 3 ]; }; then
      wait -n 2>/dev/null || true
    else
      wait "${pids[0]}" 2>/dev/null || true
      pids=("${pids[@]:1}")
    fi
    active=$((active - 1))
  }

  while [ "$i" -lt "$n" ]; do
    if [ "$active" -ge "$jobs" ]; then wait_one; fi
    launch "$i"; i=$((i + 1))
  done
  while [ "$active" -gt 0 ]; do wait_one; done

  # Every worker has exited. Kill any process it left behind in its group, then drop the trap so
  # a later command in this shell is never signalled by a stale group id.
  dp_reap_worker_groups
  trap - EXIT INT TERM

  # Replay each command's captured output in list order (auditable, never interleaved), then a
  # compact summary, then the consolidated failure block last.
  local -a failed=()
  for ((i = 0; i < n; i++)); do
    cat "$tmpdir/out.$i"
    if [ "$(cat "$tmpdir/rc.$i" 2>/dev/null || printf '1')" -ne 0 ]; then failed+=("$i"); fi
  done
  echo "==> ${label} summary: ${n} command(s), ${jobs} worker(s), ${check_timeout}s/check, $((SECONDS - start))s wall"
  for ((i = 0; i < n; i++)); do
    local rc el status
    rc="$(cat "$tmpdir/rc.$i" 2>/dev/null || printf '1')"
    el="$(cat "$tmpdir/el.$i" 2>/dev/null || printf '?')"
    if [ "$rc" -eq 0 ]; then status="ok"; else status="FAILED"; fi
    printf '==>   %-6s [%ss] %s\n' "$status" "$el" "${cmds[$i]}"
  done
  if [ "${#failed[@]}" -ne 0 ]; then
    for i in "${failed[@]}"; do
      if [ -f "$tmpdir/to.$i" ]; then
        printf 'design-pack: FAILED (%s) — %s exceeded the %ss deadline; captured output:\n' \
          "$label" "${cmds[$i]}" "$(cat "$tmpdir/to.$i")" >&2
        cat "$tmpdir/out.$i" >&2
      else
        printf 'design-pack: FAILED (%s) — %s\n' "$label" "${cmds[$i]}" >&2
      fi
    done
    echo "design-pack: ${#failed[@]} ${label} check(s) failed (PARALLEL)" >&2
    rm -rf "$tmpdir"
    return 1
  fi
  rm -rf "$tmpdir"
  # The list's own elapsed time, matching run_list's completion line so a killed job still
  # names the phase.
  echo "==> [$((SECONDS - start))s] ${label} list complete (${n} command(s), ${jobs} worker(s))"
  return 0
}

# run_data_parallel — local `--data` runs the three CI data parts concurrently in one checkout.
# Each part worker gets its own RUNNER_TEMP (so part 1's $RUNNER_TEMP/conformance outputs are
# isolated and no other part can race on them), runs its part's commands sequentially, and
# captures every command's stdout/stderr/exit/elapsed by its data-list index. The commands in
# DATA_SHARED_WRITERS/READERS are lifted out of the parallel workers and run serially in their
# original DATA order after the workers join (the writers precede their readers in DATA, and the
# barrier stops at the first failure unless DESIGN_PACK_REPORT_ALL=1). Finally every executed
# command is replayed in DATA-list order with the timed/run_list line shape, the same completion
# line and the same `design-pack: FAILED (data) — <cmd>` failure messages. Exit status is 1 when
# any command fails, 0 otherwise. Bash 3.2 compatible: indexed arrays only, no mapfile/wait -n.
data_capture() {
  local idx="$1" cmd="${DATA[$1]}" start rc=0 elapsed
  start=$SECONDS
  bash -c "$cmd" >"$dp_tmpdir/out.$idx" 2>"$dp_tmpdir/err.$idx" || rc=$?
  elapsed=$((SECONDS - start))
  printf '%s\n' "$rc" >"$dp_tmpdir/rc.$idx"
  printf '%s\n' "$elapsed" >"$dp_tmpdir/el.$idx"
  return "$rc"
}

run_data_worker() {
  local label="$1"; shift
  local worker_temp="$dp_tmpdir/runner.$label"
  mkdir -p "$worker_temp"
  export RUNNER_TEMP="$worker_temp"
  local idx rc
  for idx in "$@"; do
    rc=0
    data_capture "$idx" || rc=$?
    if [ "$rc" -ne 0 ] && [ "${DESIGN_PACK_REPORT_ALL:-0}" != "1" ]; then
      break
    fi
  done
  return 0
}

run_data_parallel() {
  local label="data"
  local total=${#DATA[@]}
  local p1_end=$(( total / DATA_PARTS ))
  local p2_end=$(( (2 * total) / DATA_PARTS ))
  local -a part1=() part2=() part3=() serial=()
  local idx cmd rc el earliest_failure=""
  for ((idx = 0; idx < total; idx++)); do
    cmd="${DATA[$idx]}"
    if data_command_is_shared_io "$cmd"; then
      serial+=("$idx")
    elif [ "$idx" -lt "$p1_end" ]; then
      part1+=("$idx")
    elif [ "$idx" -lt "$p2_end" ]; then
      part2+=("$idx")
    else
      part3+=("$idx")
    fi
  done
  dp_tmpdir="$(mktemp -d "${TMPDIR:-/tmp}/design-pack-data.XXXXXX")"
  local start=$SECONDS
  local -a pids=()
  local pid
  if [ "${#part1[@]}" -gt 0 ]; then
    ( run_data_worker part1 "${part1[@]}" ) &
    pids+=("$!")
  fi
  if [ "${#part2[@]}" -gt 0 ]; then
    ( run_data_worker part2 "${part2[@]}" ) &
    pids+=("$!")
  fi
  if [ "${#part3[@]}" -gt 0 ]; then
    ( run_data_worker part3 "${part3[@]}" ) &
    pids+=("$!")
  fi
  if [ "${#pids[@]}" -gt 0 ]; then
    for pid in "${pids[@]}"; do
      wait "$pid" || true
    done
  fi
  # The earliest failure already recorded decides how far the serial barrier proceeds when
  # REPORT_ALL is off: no command after a failure would have run in the serial list.
  for ((idx = 0; idx < total; idx++)); do
    if [ -f "$dp_tmpdir/rc.$idx" ] && [ "$(cat "$dp_tmpdir/rc.$idx")" -ne 0 ]; then
      earliest_failure="$idx"
      break
    fi
  done
  if [ "${DESIGN_PACK_REPORT_ALL:-0}" = "1" ]; then
    if [ "${#serial[@]}" -gt 0 ]; then
      for idx in "${serial[@]}"; do
        rc=0
        data_capture "$idx" || rc=$?
      done
    fi
  elif [ "${#serial[@]}" -gt 0 ]; then
    if [ -z "$earliest_failure" ]; then
      for idx in "${serial[@]}"; do
        rc=0
        data_capture "$idx" || rc=$?
        if [ "$rc" -ne 0 ]; then break; fi
      done
    else
      for idx in "${serial[@]}"; do
        [ "$idx" -lt "$earliest_failure" ] || break
        rc=0
        data_capture "$idx" || rc=$?
        if [ "$rc" -ne 0 ]; then break; fi
      done
    fi
  fi
  # Replay every command that ran in DATA order, with the exact timed/run_list line shape.
  for ((idx = 0; idx < total; idx++)); do
    [ -f "$dp_tmpdir/rc.$idx" ] || continue
    cmd="${DATA[$idx]}"
    rc="$(cat "$dp_tmpdir/rc.$idx")"
    el="$(cat "$dp_tmpdir/el.$idx")"
    printf '==> %s\n' "$cmd"
    cat "$dp_tmpdir/out.$idx"
    cat "$dp_tmpdir/err.$idx" >&2
    if [ "$rc" -eq 0 ]; then
      printf '==> [%ss] %s\n' "$el" "$cmd"
    else
      printf '==> [%ss] %s (FAILED)\n' "$el" "$cmd" >&2
    fi
  done
  local -a failed=()
  for ((idx = 0; idx < total; idx++)); do
    if [ -f "$dp_tmpdir/rc.$idx" ] && [ "$(cat "$dp_tmpdir/rc.$idx")" -ne 0 ]; then
      failed+=("$idx")
    fi
  done
  if [ "${#failed[@]}" -ne 0 ]; then
    for idx in "${failed[@]}"; do
      printf 'design-pack: FAILED (%s) — %s\n' "$label" "${DATA[$idx]}" >&2
    done
    if [ "${DESIGN_PACK_REPORT_ALL:-0}" = "1" ]; then
      echo "design-pack: ${#failed[@]} ${label} check(s) failed (REPORT-ALL)" >&2
    fi
    rm -rf "$dp_tmpdir"
    return 1
  fi
  printf '==> [%ss] %s list complete (%s command(s))\n' "$((SECONDS - start))" "$label" "$total"
  rm -rf "$dp_tmpdir"
  return 0
}

# materialise_design_pack_data — install the database-derived bundle onto the carried ref.
#   PACK_DATA_REF names one explicitly (#2285): the publisher dispatch's `data_ref`, or the
#     current refs/heads/design-pack-data staging ref on the publisher's push/schedule (#2964).
#   PACK_DATA_PIN=1 is the PR-gate mode (#3463, #3590): resolve the snapshot-refresh pin at
#     docs/evidence/design-pack-snapshot-pin.json when the branch carries one (the exact immutable
#     bundle commit its records were generated from, manifest sha verified), else the immutable
#     refs/tags/design-pack-data-at/<sha> tag at or below the base ($PACK_BASE_SHA, or the
#     merge-base with origin/main), and install that commit. A tag or pin commit never moves, so a
#     concurrent publish cannot change the snapshot this checkout is validated against. With no
#     pin and no tag yet at or below the base (bootstrap before the first publisher run), resolve
#     the staging bundle refs/heads/design-pack-data to its tip commit and install that commit
#     through the same pin-mode installer (a commit, never a branch ref), so the branch's
#     regenerated evidence and the snapshot describe the same live record; the first publish tags
#     its main sha and ends the bootstrap.
# A no-op returns 0: the caller's fetch already carried the published ref's data half.
materialise_design_pack_data() {
  if [ -n "${PACK_DATA_REF:-}" ]; then
    bash scripts/ci/install-design-pack-data.sh "$PACK_DATA_REF"
    return 0
  fi
  if [ "${PACK_DATA_PIN:-0}" = "1" ]; then
    local sha="" rc=0
    sha="$(bash scripts/ci/resolve-design-pack-data.sh)" || rc=$?
    if [ "$rc" -eq 0 ] && [ -n "$sha" ]; then
      bash scripts/ci/install-design-pack-data.sh "$sha"
      return 0
    fi
    if [ "$rc" -ne 3 ]; then
      echo "design-pack: resolve-design-pack-data.sh failed (exit $rc)" >&2
      return "$rc"
    fi
    # #3479 bootstrap: no immutable tag exists yet. Resolve the staging bundle tip to its commit
    # now and install that commit through the same pin-mode installer (a commit, never a branch
    # ref, so install-design-pack-data.sh's pin-mode branch-ref refusal stays in force). The
    # first successful publish on main tags its sha and this window closes.
    echo "design-pack: no design-pack-data-at tag at or before the base — installing the staging bundle tip as bootstrap" >&2
    local staging=""
    if git fetch -q origin "+refs/heads/design-pack-data:refs/remotes/origin/design-pack-data" 2>/dev/null; then
      staging="$(git rev-parse --verify --quiet 'refs/remotes/origin/design-pack-data^{commit}' 2>/dev/null || true)"
    else
      # No reachable origin (e.g. the remote gate host): use the local refs/heads staging tip
      # the gate wrapper pushed, never a stale remote-tracking ref.
      staging="$(git rev-parse --verify --quiet 'refs/heads/design-pack-data^{commit}' 2>/dev/null || true)"
    fi
    if [ -z "$staging" ]; then
      echo "design-pack: bootstrap needs refs/heads/design-pack-data on origin or this checkout; neither resolved" >&2
      return 1
    fi
    bash scripts/ci/install-design-pack-data.sh "$staging"
    return $?
  fi
  return 0
}

# materialise_snapshot — the database-derived half only: fetch the carried ref and, when
# PACK_DATA_REF names a bundle or PACK_DATA_PIN=1 resolves one, install its data and docs
# halves. This is the ~20 s half of build_pack; the source-derived regeneration below it is
# the ~2m15s half the precheck skips.
materialise_snapshot() {
  bash scripts/ci/fetch-design-pack.sh
  materialise_design_pack_data
}

build_pack() {
  # DESIGN_PACK_PREBUILT=1 is a workflow-step signal for this file's own modes: the CI data /
  # surfaces jobs unpack the artifact built once by design-pack-build. A harness that sources
  # this file with DESIGN_PACK_LIB_ONLY=1 calls build_pack explicitly to observe its calls, so
  # a job-wide PREBUILT env must never turn that call into a silent no-op (#3332 design-data
  # group 2: SNAPDATA.3, DPPIN.3 and the gate_remote_full offline-calls check all failed only in
  # CI because DESIGN_PACK_PREBUILT=1 leaked into the nested harnesses).
  if [ "${DESIGN_PACK_PREBUILT:-0}" = "1" ] && [ "${DESIGN_PACK_LIB_ONLY:-0}" != "1" ]; then
    return 0
  fi
  # --no-fetch (the remote full gate on a host with no origin) materialises the pack from a
  # local ref only — fetch-design-pack.sh --offline reads refs/heads/design-pack-live or an
  # existing main/HEAD — and rebuilds from source without touching the network.
  if [ "${NO_FETCH:-0}" = "1" ]; then
    bash scripts/ci/fetch-design-pack.sh --offline
    bash scripts/ci/build-design-pack.sh --no-fetch
    return 0
  fi
  # PACK_DATA_REF or PACK_DATA_PIN installs the database-derived bundle between the carried
  # ref's fetch and the source-derived build. The fetch runs here (rather than inside
  # build-design-pack.sh) so the installer layers the bundle on exactly the ref it read;
  # --no-fetch then builds without a second network read. With neither set (a dispatch with
  # empty data_ref, or a local --no-fetch run) the single-build path carries the observed ref's
  # data half unchanged (SNAPDATA.3).
  if [ -n "${PACK_DATA_REF:-}" ] || [ "${PACK_DATA_PIN:-0}" = "1" ]; then
    bash scripts/ci/fetch-design-pack.sh
    materialise_design_pack_data
    bash scripts/ci/build-design-pack.sh --no-fetch
    return 0
  fi
  bash scripts/ci/build-design-pack.sh
}

# DESIGN_PACK_LIB_ONLY=1: definitions only. scripts/ci/tests/design_pack_cap.sh sources this
# file to exercise `timed`/`run_list` without running a mode; sourcing returns, executing exits.
if [ "${DESIGN_PACK_LIB_ONLY:-0}" = "1" ]; then
  return 0 2>/dev/null || exit 0
fi

case "$MODE" in
  --data)
    [ "$LIST" = 1 ] && { list_for --data; exit 0; }
    build_pack
    run_data_parallel
    echo "design-pack: data OK"
    ;;
  --surfaces)
    [ "$LIST" = 1 ] && { list_for --surfaces; exit 0; }
    build_pack
    if ! playwright_local; then
      echo "design-pack: NOTE — surfaces NOT run locally: npm install --prefix \"\$PWD\" --no-save --no-package-lock playwright@1.62.1 && npx playwright install chromium; CI runs them."
      exit 0
    fi
    run_parallel_list surfaces "${SURFACES[@]}"
    echo "design-pack: surfaces OK"
    ;;
  --data-part)
    case "$DATA_PART" in 1|2|3) ;; *) echo "design-pack: data part must be 1, 2 or 3 (got '$DATA_PART')" >&2; exit 2 ;; esac
    [ "$LIST" = 1 ] && { list_for --data-part; exit 0; }
    build_pack
    mapfile -t data_part_cmds < <(data_part_lines "$DATA_PART")
    if [ "${#data_part_cmds[@]}" -eq 0 ]; then
      echo "design-pack: data part ${DATA_PART} is empty" >&2
      exit 2
    fi
    run_list "data-part-${DATA_PART}" "${data_part_cmds[@]}"
    echo "design-pack: data part ${DATA_PART} OK"
    ;;
  --precheck)
    [ "$LIST" = 1 ] && { list_for --precheck; exit 0; }
    # The precheck runs against the data-only snapshot: no source-derived rebuild (the 2m15s
    # half of build_pack), no playwright. DESIGN_PACK_PREBUILT=1 means the caller already holds
    # the materialised snapshot (the local fixtures), never that it may skip a check.
    [ "${DESIGN_PACK_PREBUILT:-0}" = "1" ] || materialise_snapshot
    # #3523: record the derived UNPROVEN row for any published output the ledger lacks before
    # the precheck runs verify-claims --check against the installed outputs index.
    python3 -I scripts/verify-claims.py --intake-missing-outputs
    run_list precheck "${PRECHECK[@]}"
    echo "design-pack: precheck OK"
    ;;
  self-test)
    pass=0; failed=0
    check() { if [ "$2" = "$3" ]; then pass=$((pass+1)); else failed=$((failed+1)); echo "FAIL [$1] want='$3' got='$2'"; fi; }
    check "data list is non-empty" "$([ "${#DATA[@]}" -gt 0 ] && echo yes)" "yes"
    check "surface list is non-empty" "$([ "${#SURFACES[@]}" -gt 0 ] && echo yes)" "yes"
    check "precheck list is non-empty" "$([ "${#PRECHECK[@]}" -gt 0 ] && echo yes)" "yes"
    # Every precheck command must also be in DATA: the precheck is a subset of the one list,
    # never a second command list that can drift from it.
    not_in_data=no
    for pre in "${PRECHECK[@]}"; do
      found=no
      for cmd in "${DATA[@]}"; do
        [ "$cmd" = "$pre" ] && { found=yes; break; }
      done
      if [ "$found" = "no" ]; then
        echo "FAIL [precheck command is not in DATA] $pre"
        not_in_data=yes
      fi
    done
    check "every precheck command is in DATA" "$not_in_data" "no"
    # The three CI data parts must partition DATA exactly, in order, with balanced sizes.
    partition_bad=no
    joined_parts=""
    declare -a part_sizes=()
    for part in 1 2 3; do
      part_cmds="$(data_part_lines "$part")"
      part_count="$(printf '%s\n' "$part_cmds" | grep -c . || true)"
      part_sizes+=("$part_count")
      [ "$part_count" -gt 0 ] || partition_bad=yes
      if [ -n "$joined_parts" ] && [ -n "$part_cmds" ]; then
        joined_parts="${joined_parts}"$'\n'"${part_cmds}"
      else
        joined_parts="${joined_parts}${part_cmds}"
      fi
    done
    if [ "$joined_parts" != "$(printf '%s\n' "${DATA[@]}")" ]; then
      echo "FAIL [data parts do not partition DATA exactly]"
      partition_bad=yes
    fi
    max_part="${part_sizes[0]}"
    min_part="${part_sizes[0]}"
    for size in "${part_sizes[@]}"; do
      [ "$size" -gt "$max_part" ] && max_part="$size"
      [ "$size" -lt "$min_part" ] && min_part="$size"
    done
    if [ "$min_part" -eq 0 ] || [ "$max_part" -gt $(( min_part + 1 )) ]; then
      echo "FAIL [data parts are unbalanced: ${part_sizes[*]}]"
      partition_bad=yes
    fi
    check "the three data parts partition DATA exactly and are balanced" "$partition_bad" "no"
    missing=no
    for cmd in "${DATA[@]}" "${PRECHECK[@]}" "${SURFACES[@]}"; do
      # The script the command runs: the first token that names a path.
      script=""
      for tok in $cmd; do
        case "$tok" in */*) script="${tok//\"/}"; break ;; esac
      done
      [ -n "$script" ] || { echo "FAIL [no script in command] $cmd"; missing=yes; continue; }
      [ -e "$script" ] || { echo "FAIL [listed script is absent] $script"; missing=yes; }
    done
    check "every listed script exists" "$missing" "no"
    # The one-source rule: the workflow calls this file and carries no command literal. Comment
    # lines are exempt — the workflow's own notes may name a check without executing it.
    drift=no
    yml="$(grep -v '^[[:space:]]*#' .github/workflows/ci-public.yml || true)"
    if printf '%s\n' "$yml" | grep -qF "build-coverage.py --check"; then drift=yes; fi
    if ! grep -qF "scripts/ci/design-pack.sh --data-part" .github/workflows/ci-public.yml; then drift=yes; fi
    if ! grep -qF "scripts/ci/design-pack.sh --precheck" .github/workflows/ci-public.yml; then drift=yes; fi
    check "ci-public calls this list, not a copy" "$drift" "no"
    check "no newline in a command" "$(printf '%s\n' "${DATA[@]}" "${PRECHECK[@]}" "${SURFACES[@]}" | grep -c '^$' || true)" "0"
    # #1415: a completed command reports its elapsed seconds; a killed job can then name the
    # slow check instead of reporting UNKNOWN STEP.
    probe="$(run_list probe "true" 2>&1 || true)"
    check "a listed command reports its elapsed seconds" "$(printf '%s\n' "$probe" | grep -cE '^==> \[[0-9]+s\] true$' || true)" "1"
    check "the list reports its own elapsed total" "$(printf '%s\n' "$probe" | grep -cE '^==> \[[0-9]+s\] probe list complete' || true)" "1"
    echo "design-pack self-test: passed=$pass failed=$failed"
    [ "$failed" -eq 0 ]
    ;;
  *)
    echo "design-pack: choose --data, --data-part N, --surfaces, --precheck or --self-test (--list prints without running)" >&2
    exit 2
    ;;
esac
