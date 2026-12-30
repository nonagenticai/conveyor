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
