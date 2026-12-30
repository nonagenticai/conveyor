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
`scripts/ci/scenario-evidence-review.json`:

| Field | Meaning |
|---|---|
| `reason` | How the test runs the feature. A check that only finds text in source files, or reads a saved receipt, does not qualify. |
| `sha256` | `shasum -a 256` of the whole test file, as reviewed. |
| `reviewed_by`, `reviewed_at` | Who read the test, and the date (`YYYY-MM-DD`). |

An entry stops counting when its file changes, when the test it names is gone, or when a field is
missing. `main` ignores it with a warning; a pull request that causes it fails. To renew it, have the
changed file reviewed again, then set the last three fields. The pull request job prints every added,
changed or removed entry, and says when the test changed in the same pull request.

The hash covers the test file only. If a script or test calls a helper that does the real work, a
change to that helper does not end the approval, so name the helper in `reason` and review it too.

An entry with `reads` is for a shared constant that only includes one data file, such as the SQL that
creates the test roles. Its `sha256` is that of the data file, and it proves no scenario.

Doctests write no test results, so they cannot be named here.
