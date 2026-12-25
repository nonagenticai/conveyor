---
document: architecture/services/AS-21-eval-and-benchmark
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: S17-S20, T11
---

# AS-21 — Eval and benchmark

Layer: application · Capability: **C-07** Measurement and improvement · Business service: **BS-07**
· Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.2, §6.

## Action family

| Action | Effect |
|---|---|
| `evals.create`, `evals.get`, `evals.list`, `evals.update`, `evals.retire`, `evals.draw_split` | the eval definition and its train/test split |
| `eval_versions.create`, `eval_versions.get`, `eval_versions.list` | immutable eval versions and their frozen digest |
| `eval_cases.create`, `eval_cases.update`, `eval_cases.delete`, `eval_cases.list`, `eval_cases.import` | cases, the write-only gold answer key and all-or-nothing import |
| `eval_metrics.create`, `eval_metrics.update`, `eval_metrics.delete` | metric definitions |
| `eval_runs.start`, `eval_runs.get`, `eval_runs.list`, `eval_runs.cancel`, `eval_runs.export`, `eval_runs.regrade`, `eval_runs.report` | runs, grading and the derived report |
| `eval_grades.create`, `eval_grades.get`, `eval_results.get`, `eval_results.label`, `eval_results.list` | per-case grades and results |
| `eval_signoffs.request`, `eval_signoffs.decide` | the two human readiness gates |
| `eval_audits.start`, `eval_audits.get`, `eval_audits.list` | eval audits and judge-slot accounting |
| `eval_findings.list`, `eval_findings.decide` | eval findings |
| `eval_climbs.start`, `eval_climbs.get`, `eval_climbs.list`, `eval_climbs.round`, `eval_climbs.stop`, `eval_climbs.compare` | improvement climbs over a signed instrument |
| `benchmark_suites.list`, `benchmark_cases.list` | benchmark suites and cases |
| `benchmark_runs.start`, `benchmark_runs.get`, `benchmark_runs.list`, `benchmark_runs.cancel`, `benchmark_runs.compare`, `benchmark_runs.promote`, `benchmark_runs.trend` | benchmark runs, comparison, promotion and trend |
| `benchmark_sandbox.read_file`, `benchmark_sandbox.edit_file`, `benchmark_sandbox.run_tests` | the jailed per-case sandbox surface |

## User story

As a **measurement owner**, I want **an eval instrument whose cases seal their answer key, reaches
ready only through human sign-offs, and benchmark runs that execute in a jailed sandbox bound to
the trusted case**, so that **a quality claim is a measured, signed result rather than an
unverified score**.

## Gherkin acceptance

```gherkin
Feature: Eval and benchmark
  # source: capability-model.md §5.2 (AS-21); action families evals.*, eval_*, benchmark_*

  @verify=svc-21.1
  Scenario: an eval definition is one tenant-scoped draft with one event per transition
    Given an authorised member in a tenant scope
    When evals.create is invoked with a name, subject_kind and entry_action
    Then exactly one draft eval row is written with one eval.created event
    And a viewer is refused and another tenant sees a 404

  @verify=svc-21.2
  Scenario: an eval case never returns its gold answer key
    Given an eval version and a case created with an expected answer
    When eval_cases.create is invoked with the case and its answer key
    Then the response omits the answer key
    And eval_cases.list never returns an answer key

  @verify=svc-21.3
  Scenario: an eval is ready only with both sign-offs, a metric and a locked split
    Given an eval version with cases, a metric and a locked split
    When eval_signoffs.request is invoked for both gates and eval_signoffs.decide approves them
    Then the readiness reports ready with no missing gate
    And editing a case voids both sign-offs while the split stays locked

  @verify=svc-21.4
  Scenario: a benchmark sandbox cannot be forged outside its trusted case and path jail
    Given a benchmark run with two cases and a session executor
    When benchmark_sandbox.read_file is invoked with a case field or a path outside /testbed
    Then the request is refused with a 422 or 403 before any exec
    And a test-patch write is refused with 403
```

## Verification

| @verify | Verify |
|---|---|
| `svc-21.1` | `cargo test -p conveyor-actions --test integration evals` |
| `svc-21.2` | `cargo test -p conveyor-actions --test integration eval_cases` |
| `svc-21.3` | `cargo test -p conveyor-actions --test integration eval_signoff_gate` |
| `svc-21.4` | `cargo test -p conveyor-actions --test integration benchmark_sandbox` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | eval, version, case, sign-off and benchmark rows are owned here; a climb composes eval runs with TS-04 inference and TS-05 judge without changing their stores |
| **Negotiable** | the outcome (a measured eval with human sign-offs and a jailed benchmark sandbox) is fixed; case fields and metric shapes settle at delivery |
| **Valuable** | realises C-07 and BS-07; the instrument supplies the measured basis TS-04 and TS-05 are judged by |
| **Estimable** | the `evals.*`, `eval_*` and `benchmark_*` families are in `actions.json`; the `evals`, `eval_cases`, `eval_signoff_gate` and `benchmark_sandbox` test modules already exist |
| **Small** | one capability slice, one issue, one PR |
| **Testable** | four scenarios, each with an existing command |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-21.1` | one draft eval row, one `eval.created` event, viewer refused, cross-tenant 404 | `cargo test -p conveyor-actions --test integration evals` |
| `svc-21.2` | answer key absent from create and list responses | `cargo test -p conveyor-actions --test integration eval_cases` |
| `svc-21.3` | ready only with both sign-offs, a metric and a locked split; case edit voids both sign-offs; split locked 409 | `cargo test -p conveyor-actions --test integration eval_signoff_gate` |
| `svc-21.4` | 422 schema/path refusal, 403 `benchmark_case_forbidden`, 403 test-patch write, zero forbidden execs | `cargo test -p conveyor-actions --test integration benchmark_sandbox` |

Invariant proved: **INV-SVC-3** (tenant scope), **INV-SVC-4** (fail closed before any exec or
model call) and **INV-SVC-8** (the eval report and climb spend is reconciled to the model-call
ledger). Source refs: `capability-model.md` §5.2 and §6; `service-catalogue.md` §3.1 (delivered service id AS-21; §3.2 defers 0);
`docs/design/data/actions.json`.
