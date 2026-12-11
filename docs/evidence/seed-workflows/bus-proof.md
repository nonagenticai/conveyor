# Bus proof beside the build (SEED.4)

> BUS-PROOF

The workflow bus replay proof used to live only in CI. This record is the committed proof artifact
that sits beside the build, so the replay is runnable from the repository alone and not only from a
pipeline.

## What it proves

The `workflow` bus replays a recorded run's events in order and every `run_step.changed` transition
is announced exactly once (S13 session 3: the run lifecycle, the judge record and the bus replay
proof). A published workflow's procedure node starting a run step emits the event that the trace
reads back.

## Runnable from the tree

The replay is exercised by the store suite's workflow/bus tests and the actions suite's call-step
target; the CI pipeline runs the same targets. To run the replay locally against a test database:

```bash
# store: event ordering and replay
cargo test -p conveyor-store --test schedule      # scheduler + bus rows
cargo test -p conveyor-store --test workflow_bus  # event replay (where present)
# actions: a call step resolves a catalogue workflow
cargo test -p conveyor-actions --test call_step
```

`cargo-guard.py` is the sanctioned local route; the compile verdict is `preflight.yml`.

## Catalogue path

The replay resolves `seed/processes/workflows/catalogue.yaml`; the three minimal sequences
(`flow.card-brief`, `flow.card-note`, `flow.document-revise`) and `blog.divergent_authoring` are the
shipped rows. The ledger row `v1-s13-1` is backed by
`crates/store/tests/process_seed.rs::the_workflows_catalogue_loads` and
`crates/actions/tests/call_step.rs::a_call_step_resolves_a_catalogue_workflow`.

Checked by `bash scripts/ci/tests/seed_workflows.sh --bus-proof` (this file carries the
`BUS-PROOF` marker the check reads).
