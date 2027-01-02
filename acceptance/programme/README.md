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
| Script | none: a script prints its own result, and the code it tests can print the same, so it never counts |

On a push to `main`, `scenario-attest-main.yml` records which of these ran and passed for that
commit, when its full test run passed. Pushes take turns, so a commit that a newer push replaced has
no record until the job is run again for it. A row passes only when its evidence class is `executed`. An id may be declared once across
all manifests. A test that was skipped, or that passed only on a retry, does not pass.

A test that returns early is reported as passed. It is refused when its output says `skipped`,
`skipping` or `NOT RUN`, or when a Rust test body holds `return;` or `return Ok(());`. Only the
reviewer can see the rest: another form such as `return Default::default()` or `return Ok(value)`, a
test whose checks stand inside an `if` that was false, and any silent early end in a helper or in a
browser or Python test.

**Nobody is told when there is no record.** If the queue run failed, its files expired or the evidence
was refused, this commit has no record. The workflow run says why, but it is not a required check and
sends no alert.

### Which work package it proves

`wp` names the package: `wp = "01a2c138-0000-7000-8000-000000000001"`.

- One test proves one package. A row may list several ids, but then the engine takes it as proof for
  none of them (`ci_evidence_shared`), and the same holds for a test that rows of two packages name.
  The pull request that adds such a row fails. A test that already closed one card never closes another.
- It is the id of the live WBS node, the one `wbs.get` finds. It is not the plan's id. The same
  package has both, and most `wp:<id>` issue labels carry the plan's id.
- A plan id, or a value that is not a lowercase UUID, makes the row not pass and fails the pull request
  that adds it.
- CI has no access to the live record. It writes `existence not checked`, unless a rendered snapshot
  (`docs/design/data/msp.json`) is present. That never means the package exists.
- A row without `wp` does not pass. There is no default. A row that has a `test` and no `wp` fails the
  pull request that adds it.

### Every test needs a review

Every row's test needs an entry in `scripts/ci/scenario-evidence-review.json`, whatever its kind:

| Field | Meaning |
|---|---|
| `ids` | Every scenario this test proves. An id that is not listed does not pass. |
| `reason` | How the test runs the feature. A check that asserts nothing, only finds text in source files, or reads a saved receipt does not qualify. |
| `never_skips` | `true`: the reviewer checked that the test cannot end early. |
| `sha256` | The whole test file, as reviewed. |
| `reviewed_by`, `reviewed_at` | Who read the test, and the date (`YYYY-MM-DD`). |

Every test helper file needs an entry of its own under `helpers`, with `reason`, `sha256`,
`reviewed_by`, `reviewed_at` and what the reviewer checked, each `true`:

| Field | Meaning |
|---|---|
| `no_silent_skip` | The helper cannot end or skip a test without saying so. |
| `no_swallowed_error` | It hides no error from the test. |
| `no_weakened_assertion` | No assertion it makes was made weaker. |

A test counts only if its own entry and the entries of **all** its helper files are valid, also of
helpers that it uses through another helper.

**An independent reviewer signs, never the author of the change. Nothing enforces that:**
`reviewed_by` is only a claim by the author of the pull request. The pull request job prints each
added, changed or removed entry so that somebody can ask, and the close gate shows the name to its
approver as `reviewed_by_unchecked`.

A complete file:

```json
{
  "schema": "scenario-evidence-review/v1",
  "tests": {
    "scripts/ci/tests/test_example.py::ExampleTests": {
      "ids": ["EXAMPLE.1"],
      "reason": "Calls check_example() in scripts/example.py on temporary records and asserts each verdict.",
      "never_skips": true,
      "sha256": "<64 hex digits>",
      "reviewed_by": "<who read the test; not its author>",
      "reviewed_at": "2026-12-30"
    }
  },
  "helpers": {
    "scripts/ci/tests/example_records.py": {
      "reason": "Builds the temporary records; it makes no verdict itself.",
      "no_silent_skip": true,
      "no_swallowed_error": true,
      "no_weakened_assertion": true,
      "sha256": "<64 hex digits>",
      "reviewed_by": "<who read the helper; not the author of the change>",
      "reviewed_at": "2026-12-30"
    }
  }
}
```

```bash
# the test's file and every helper file it uses, each with its sha256
python3 scripts/ci/scenario_attest_main.py --hash 'scripts/ci/tests/test_example.py::ExampleTests'
python3 scripts/ci/scenario_attest_main.py --check-review origin/main   # after committing
```

In a shell script, a helper is every file it reads in with `source`, `.` or `eval "$(cat <file>)"`, and
every script below `scripts/ci/tests/` whose file name with its suffix (`.sh`, `.bash`, `.inc`, `.py`)
stands in the script, or that `bash`, `sh` or `python3` runs by a written path. Write a path that names
exactly one file of the repository: `source "$HERE/lib/x.sh"` works, `source "$HELPER"` makes the test
not count.

**CI does not see a helper that a script reaches in one of these ways.** It gives no message, and a
change of that helper does not end the approval. Do not approve a test that does this:

- a computed name: `bash "$D/$N.sh"`
- a loop over files: `for f in lib/*.sh; do bash "$f"; done`
- a script as input: `bash < file`, or `cat file | bash`, when the file name has none of those suffixes
  or the file lies outside `scripts/ci/tests/`
- a direct call of a file without a suffix: `./lib/check`
- a program for another interpreter: `awk -f`, `node`
- a file that `BASH_ENV` names, under the same condition as a script as input

A script outside `scripts/ci/tests/` that a test only runs (`bash scripts/dev/x.sh`) counts as the product
under test, not as a helper.

A helper that cannot be found makes the test not count, and the message names it. That includes a Rust
helper in a product crate, such as `conveyor_store::test_tenant`: move it to `tests/`. The entries do
not cover product code or data files such as SQL, and a unit test in `src/` has no helper entries.
Name what matters in `reason`.

An entry stops counting when its file changes, when its test is gone, or when a field is missing. To
renew it, have the change reviewed, then set `sha256`, `reviewed_by` and `reviewed_at`.

- **Changing a helper keeps the pull request green**, unless it also adds or changes a row, a test file
  or an entry that depends on that helper. A warning names the scenarios that stop counting and their
  work packages. CI cannot see which packages are already accepted, so it says so for all of them.
  Checking whether an accepted package lost its proof belongs in the engine, which knows what was
  accepted. **That check does not exist yet.**
- Changing a reviewed test file without renewing its entry fails. So does writing an incomplete entry, or
  a row whose test has an entry that does not count. A row whose test has no entry yet does not fail; it
  only does not count.

Later work: split `crates/actions/tests/support/mod.rs`. Most database tests use it and it changes
almost daily, so its entry needs a renewal that often.

Doctests write no test results, so they cannot be named here.
