# Process flow probe 2026-12-24 — evidence record

On 2026-12-24 three conveyor processes were started on a throwaway project. One run succeeded and
two failed. The probe delivered no product code and no feature; this record is its only deliverable.
The rows, step outputs, errors and document hashes are in [`probe-record.json`](probe-record.json),
captured at 2026-12-30T04:14:22Z.

| Run | Process | Result |
|---|---|---|
| `01a2a547-b540-7197-a0d8-899fe5790d43` | `project_start_request_analysis.READY` | failed — `process.judge_rejected` |
| `01a2a548-597b-71f7-9470-17544da4469d` | `merqi.demo_package.assemble.process` | succeeded |
| `01a2a548-c67a-78ab-832b-4a2a0ea7fd89` | `cap.kanban_coach.handle_error.v2` | failed — `coach.not_triaged` |

## Findings

- **F1 (open)** — both attempts of the project-start analysis answered that the
  `project_management` capability has no allowed actions. The judge rejected both, so no analysis
  was produced. The same error failed 5 later runs of this process.
- **F2 (open)** — the coach's `coach.triage` call returned an error, but the `non_empty` checker
  still accepted the step. The next step, `coach.remedy`, then failed because no triage was
  recorded. The same error failed 16 later runs of this process.
- **F3 (noted)** — the assembled package `process-probe-2` 0.1.0 is synthetic. Its film, its one
  proven selector, its "passed" end-to-end result and its "ready" status were typed into the run
  input; none of them is a measurement.

F1 and F2 are engine defects outside this project's scope. This record does not fix them.

## What can be re-checked

The bytes of the probe corpus, the package archive and the delivery manifest are in the record, and
their SHA-256 hashes match. The package manifest and index carry a deployment host address, so only
their hashes are recorded; both were recomputed from the downloaded bytes at capture.

`bash scripts/ci/tests/process_flow_probe.sh` runs the checks offline.
