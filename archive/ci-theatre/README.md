# CI theatre archive (2026-12-28)

Archived under the owner direction of 2026-12-28: **"archive the scripts in a directory, and rip
it all out"** (conveyor#4369, Phase 4 of the CI-theatre cut). Every file here was moved out of
its live path; the relative path under `archive/ci-theatre/` is the original repository path, so
each archived byte stays traceable (`git log --follow archive/ci-theatre/<path>`).

Nothing under this directory is executed by CI, hooks, the application, or any kept script. The
live tree is free of the originals; no workflow or retained script invokes or reads them.

## What was removed from the live tree

- **Process-automation cron workflows (10)** — `queue-alarm.yml`, `board.yml`,
  `issue-registry.yml`, `issue-dor.yml`, `issue-integrity.yml`, `project-board.yml`,
  `pmo-review.yml`, `assurance-catchup.yml`, `delivery.yml`, `record-agreement.yml`.
- **PR policy/checks-fast theatre gate scripts and harnesses** — the strict conformance gate
  (`scripts/ci/conformance_gate.py`, `scripts/ci/conformance-gate.sh`,
  `scripts/audit-programme-conformance.py`), the evidence ratchet
  (`scripts/check-evidence-ratchet.py`), the register checker (`scripts/check-registers.py`),
  the data-governance and data-quality checks (`scripts/check-data-governance.py`,
  `scripts/check-data-quality.py`), the retired committed issue registry
  (`docs/design/data/issues.json`) and its refresh script (`scripts/fetch-issues.sh`), the
  issue-registry freshness/trigger harnesses, and 21 dedicated gate harnesses whose only subject
  was one of those gates (27 archived harnesses under `scripts/ci/tests/` in total, including the
  six `gate_remote*` harnesses below).
- **Remote gate wrappers (5)** — `scripts/ci/gate-remote*.sh` and their six `gate_remote*`
  harnesses; `gate.sh` and `gate-affected.sh` run locally only.
- **Baseline blocker record** — `docs/evidence/conformance-baseline-blocker.json` was already
  absent from the tracked tree at the cut baseline (it is not in the archive; the corresponding
  live references were removed with the conformance audit).

## What stayed live

The cut list did **not** include the product-embedded data catalogue guard:
`scripts/check-data-architecture.py` remains live (its `policy` step `gov_dataarch` stays), because
`docs/design/architecture/data-entities.json` is embedded in the application (`include_str!`) and
served by the `data.*` actions.

`scripts/ci/standards_coverage.py` remains live because retained scripts still import it
(`scripts/ci/control_snapshot.py`, `scripts/ci/check_exemptions.py`). Its harness
`scripts/ci/tests/standards_coverage.sh` remains live with it.

`scripts/ci/nine_gate_evaluator.py` remains live and was reworked in this unit: G3 (accepted work
package with verified DoD) and G5 (conformance clean) compute their verdicts from retained
snapshot/programme/work-projection evidence instead of the removed audit; G6 no longer defaults to
the archived issue registry and requires a retained closure owner-state input; an unfinished
project still fails. Its fixture harness `scripts/ci/tests/nine_gate_evaluator.sh` stays live.

## Kept gates

The product, contract and migration gates are unaffected: `policy` still runs
`check-registry-invariants.py`, `registry_gen.sh`, `actionlint`, `zizmor`,
`check-migration-ledger.py`, DCO, the data-architecture drift gate, and the phase-4 cut harness;
`checks-fast` still runs `pr_contract.sh`, `issue_dor.sh`, `migration_reservation.sh` and
`served-spec-lock.sh --check`; `ci-public.yml` keeps `checks`, `checks-fast`, `policy`,
`secret-scan`, `no-private-refs`, `pr-contract`, `image` and `service-image`; `walk.yml` and
`web.yml` keep `walk-gate` and `web-gate`.
