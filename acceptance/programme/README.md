# Project acceptance manifests

One TOML manifest per programme project. `scripts/verify-project.py` runs it against a
snapshot (and, for `kind = "command"` clauses, the live engine) and writes
`docs/evidence/rework/<KEY>.json`.

A manifest declares the project's own gate as `[[check]]` rows. A `check` row names either a
shared snapshot check (`project`, `project_baseline`, `closure_outputs`, `contract`, `review`,
`closure_gate`, `waivers`, `benefit_baseline`, `pi_cadence`, `pi_plan`, `pi_objectives`,
`wsjf`, `demo_credits`, `lessons`) or a shell `command`; every row carries a severity. The
`gate` is prose, and `gate_checks = [ids...]` names the checks that discharge it: each id
must resolve to a row in the same manifest that runs and passes. An active or closed project
with no `gate_checks` fails with "the gate names no executable checks". A `[[allow]]` row is
refused as a finding (ADR 0012): no deferral or residual is a disposition. A project closes
only on a green manifest at a named snapshot.

## Which test proves a scenario

A `[[scenario]]` row names its proof in `test`. Keep `command`: `scripts/ci/scenario_runs.py` needs it.

| Kind | `test` |
|---|---|
| Rust | `crates/<crate>/tests/<file>.rs::<fn>`, or `crates/<crate>/src/<file>.rs::<module>::<fn>` |
| Browser | `apps/web/e2e/<file>.spec.ts::@verify=<id>`, with that tag in exactly one test title |
| Python | `scripts/ci/tests/test_<x>.py::<Class>` or `::<Class>.<method>`, a `unittest` class |
| Script | `scripts/ci/tests/<x>.sh::<id>`, which exits 0 and prints `ok: <id>` |

On every push to `main`, `scenario-attest-main.yml` records which of these ran and passed for that
commit. A row passes only when its evidence class is `executed`. An id may be declared once across
all manifests. A test that was skipped, or that passed only on a retry, does not pass.

A script, a Python test, and a Rust or browser test that reads files also need an entry in
`scripts/ci/scenario-evidence-review.json`, with a reason that says how the test runs the feature. A
check that only finds text in source files, or reads a saved receipt, does not qualify. An entry
that names nothing in the tree is ignored on `main` and fails the check on a pull request. Doctests
write no test results, so they cannot be named here.
