# INFLIGHTREADS baseline documents

These two JSON files are the `work.progress` documents recorded from the pre-change code at
the merge base of `issue/4641-in-flight-fixed-reads`, for the fixed-id fixture in
`crates/store/tests/snapshot_progress.rs::insert_baseline_fixture`.

- Merge base commit: `8d5494d8dd919e56a472a8fb45180325251dfb4c`
- Evidence branch: `evidence/4641-baseline-capture`
- Capture commit: `a398aeae71255b631ca46163829ae82154ae49e3`
- Capture workflow run: `gate-evidence.yml` run `52977261081` (attempt 1, run number 452)
- Capture job: `work-package-tests` job `164027509297`
- Capture receipt artifact: `wp-test-evidence-a398aeae71255b631ca46163829ae82154ae49e3-1` (id `18335167527`)
- Capture test: `conveyor-store/integration/snapshot_progress::capture_baseline_progress_documents`
- Recorded documents:
  - `inflightreads_action_baseline.json`: `work_progress_tenant_tx` read as the runtime role
  - `inflightreads_snapshot_baseline.json`: `snapshot_tx(...).work["progress"]` read as the owner role

The capture test printed both compact documents between `INFLIGHTREADS_*_BEGIN/END` markers;
the JSON files carry those bytes unchanged (compact JSON, no trailing newline requirement).
