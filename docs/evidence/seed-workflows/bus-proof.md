# The care-bus proof beside the build

The committed proof is the integration test **`crates/actions/tests/bus_delivery.rs`**, next to the
code it proves. It runs in the workspace CI suite (`ci-public.yml`'s nextest shards), not in a shell
step with no source beside it.

Its cases:

- `two_consumers_of_one_group_carry_the_same_envelope`
- `an_unacked_entry_is_reclaimed_and_only_an_ack_clears_it`
- `five_deliveries_dead_letter_the_envelope_and_its_reason`
- `a_large_job_round_trips_intact`
- `a_flushall_replays_from_postgres_without_a_double_outcome`

`bash scripts/ci/tests/seed_workflows.sh --bus-proof` asserts this file ships with at least five
committed tests and that this note still names it. No live run is claimed here; the proof is the
committed test, and the CI run is its execution record.
