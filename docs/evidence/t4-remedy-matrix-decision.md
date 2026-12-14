# T4-AM-01 — the coach remedy matrix's thirty cells

Unit: conveyor#2091 / #2124 (package B) · recorded 2026-12-11 · bound by
`crates/actions/tests/coach.rs` (`@verify=COACH.1`, `@verify=COACH.2`).

This is the recorded decision for the T4-AM-01 matrix. It is evidence, not a new ADR source: the
ADR register binds each `docs/decisions/` file to a live `governed_asset(kind='adr')` row's content
hash, and a branch cannot carry that live hash update. The same rule is stated in
`crates/store/src/coach.rs`'s `REMEDY_MATRIX` comment and the test's doc comment.

`REMEDY_MATRIX` holds five triage rows × six remedy columns. Each row has exactly one `Default`,
the class's documented instrument:

| triage class | documented Default |
|---|---|
| transient | `retry` |
| conveyor_defect | `block` |
| job_defect | `repull` |
| project_decision | `ask` |
| external | `note` |

`move` is `Allowed` in every class (a bounded card placement); `ask` and `note` are `Allowed`
outside their own class (they never act). The three fault instruments (`retry`, `block`, `repull`)
are `Refused` in every class but their own. `resolve_remedy` refuses a `Refused` cell with the typed
`409 coach.remedy_refused` naming both the triage class and the remedy.

Verify: `cargo nextest run -p conveyor-actions --test coach the_remedy_matrix_classifies_every_cell`
and `cargo nextest run -p conveyor-actions --test coach a_refused_matrix_cell_is_refused_by_the_action`.
