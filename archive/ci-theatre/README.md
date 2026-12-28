# CI-theatre archive

Owner direction 2026-12-28: **"archive the scripts in a directory, and rip it all out."**

This directory holds the retired CI-theatre scaffolding removed from the live tree so it stays
recoverable without remaining in the executable corpus. Each file keeps its original
repo-relative path under `archive/ci-theatre/` (for example
`scripts/ci/tests/acceptance_authority.sh` →
`archive/ci-theatre/scripts/ci/tests/acceptance_authority.sh`).

## Contents

Phase 1 (conveyor#4353):

- the dead `scripts/ci/tests/` files no executable consumer named, at baseline and after the
  cascade (274 files, including unreferenced fixtures); and
- the unreferenced top-level `scripts/ci/` tools that no executable consumer named and no
  plan, decision or runbook documented (11 tools).

Later CI-theatre phases add gate scripts, cron workflows and studio scaffolding to this same
directory.

## Contract

Nothing under `archive/` is executed by CI, hooks or the app. Files here are not part of the
reference manifest (`scripts/ci/check_ci_manifest.py` scans `scripts/ci/` only), and no
workflow, hook, script or application consumer may name a live path or an archived path from
this directory.
