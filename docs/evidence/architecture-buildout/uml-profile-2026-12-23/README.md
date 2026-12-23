# WP-1 — UML 2.5.1 profile completed (25 kinds, 8 diagram families)

**Status: prepared locally — no compile/test verdict claimed. No live DB, API or deployment
claim; no push, PR or owner approval is recorded here.** `cargo build`/`test`/`clippy` were not
run (owner direction: no local Rust compilation); the compile and runtime verdict is pending
preflight/CI. This note records static checks and their measured exit codes at the worktree HEAD.

## Scope

Complete the `conveyor-uml-2.5.1-v1` profile from 10 to 25 element kinds and from 5 to 8
diagram families, align the `uml-modeller` skill, XMI type map, validator and profile docs, and
add an offline harness proving the profile/skill/XMI/refusal agreement.

### The 25 element kinds

Existing 10 (structure and interaction): `class`, `interface`, `enumeration`, `datatype`,
`package`, `component`, `object`, `actor`, `use_case`, `lifeline`.

The 15 previously deferred (S08 §7.2 categories: activity, state-machine and deployment):

- Activity (7): `activity`, `action`, `initial_node`, `final_node`, `decision_node`,
  `fork_node`, `join_node`
- State machine (4): `state_machine`, `state`, `pseudostate`, `final_state`
- Deployment (4): `node`, `device`, `artifact`, `deployment`

XMI `xmi:type` local names: `Activity`, `Action`, `InitialNode`, `FinalNode`, `DecisionNode`,
`ForkNode`, `JoinNode`, `StateMachine`, `State`, `Pseudostate`, `FinalState`, `Node`, `Device`,
`Artifact`, `Deployment`.

### The 8 diagram families (`model_view.meta.diagram_kind`)

`class`, `package`, `component`, `use_case`, `sequence`, `activity`, `state_machine`,
`deployment`. Each new family admits only its own UML package's in-profile constructs in
`crates/domain/src/validate.rs`.

### Source for the 25-kind list (not invented)

S08 §7.2 records fr's `lib/modeling/uml.ts` (`UML_KIND_LABEL`) as the source of 25 UML kinds.
That TypeScript source is absent from this checkout: `find /Users/georgedekker/Movies -name
uml.ts` and `grep -rn UML_KIND_LABEL` found only the S08 record (also checked git history:
`git log --all -S UML_KIND_LABEL` reaches only the generated S08 HTML). The 10 existing kinds
were unchanged; the 15 missing kinds were derived from S08 §7.2's deferred categories
("activity, state-machine and deployment constructs") using standard UML 2.5.1 metaclass names
in snake_case. The 9 relationship kinds and the ruleset id/version (`conveyor-uml-2.5.1-v1`,
version `1`) are unchanged: adding kinds is a profile data change, not a rule-meaning change.

## Files changed

- `crates/domain/src/profile/uml.rs`: 15 element kinds added; `DIAGRAM_KINDS` extended to 8;
  header records the source limitation.
- `crates/domain/src/profile/mod.rs`: profile unit test updated 10/5 -> 25/8 and module note
  corrected. *(Not in the original allowlist; required because the hardcoded `assert_eq!
  (element_kinds.len(), 10)` test in the profile module would otherwise fail CI.)*
- `crates/domain/src/validate.rs`: `uml_family_element_kinds` maps the three new families;
  family-subject unit test extended to 8 families. *(The allowlisted `crates/validate/src/**`
  does not exist; validator code lives here.)*
- `crates/domain/tests/profile_uml.rs` (new) and `crates/domain/tests/all.rs` (registration).
- `crates/render/src/xmi.rs`: `UML_ELEMENT_TYPES` maps all 25 kinds; export reports an unknown
  UML `diagram_kind` as `Unsupported` while still writing the view.
- `crates/render/tests/xmi_roundtrip.rs`: round-trip for new kinds and all three new families;
  unknown-family reporting test.
- `.claude/skills/uml-modeller/SKILL.md`: 25-kind table, 8-family table, 9 relationships,
  seeded `package_diagram` / `component_diagram` rows (all five families seeded), updated
  procedure/refusals; 219 lines (limit 80–240).
- `docs/plans/slices/S08-governance-modelling.md`: §5.5 profile and §7.2 completion record /
  frozen note / decision 2 updated to 25/25, deferred 0, eight families.
- `docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md`: "one of five
  families" -> "one of eight families" (two UML rows).
- `scripts/ci/tests/arch_uml_profile_full.sh` (new, executable): UMLPROF.1–3.
- `docs/evidence/architecture-buildout/uml-profile-2026-12-23/README.md` (this note).

Not edited (outside allowlist): `crates/store/src/architecture.rs` (another workstream landed
the `component_diagram` / `package_diagram` seed rows at lines 1196/1205),
`scripts/ci/check-modelling-skills.py`, `scripts/ci/design-pack.sh`, migrations, `seed/**`,
ADM-PHASES/ADM-PHASE-ARTEFACTS.

## Commands and exit codes

### Baseline (before edits)

| command | exit |
|---|---|
| `python3 scripts/ci/check-modelling-skills.py --all` | 0 (`seed coverage: ok (24 diagram keys)`) |
| `bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.1` | 0 |
| `bash scripts/ci/tests/model_artefacts_spec_v2_uml.sh` | 0 |
| `python3 scripts/check-skills.py --check` | 0 |

### Final (after edits)

| command | exit | result |
|---|---|---|
| `bash scripts/ci/tests/arch_uml_profile_full.sh UMLPROF.1` | 0 | 25 kinds, 8 families, 9 relationships, ruleset v1 |
| `bash scripts/ci/tests/arch_uml_profile_full.sh UMLPROF.2` | 0 | skill tables == profile; XMI 25/25; tampered-kind fixture rejected; `check-modelling-skills.py --skill uml` ok |
| `bash scripts/ci/tests/arch_uml_profile_full.sh UMLPROF.3` | 0 | endpoint rules + out-of-profile refusal text across profile/skill/validator/XMI |
| `bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.1` | 0 | |
| `bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.2` | 0 | |
| `bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.3` | 0 | |
| `bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.4` | 0 | |
| `bash scripts/ci/tests/model_artefacts_spec_v2_uml.sh` | 0 | SVREC.1/2/5 pass |
| `python3 scripts/ci/check-modelling-skills.py --skill uml` | 0 | `skill uml: ok` |
| `python3 scripts/ci/check-modelling-skills.py --actions uml` | 0 | `actions: ok` |
| `python3 scripts/ci/check-modelling-skills.py --all` | 0 | `seed coverage: ok (39 diagram keys)`; all four skills, actions and integration ok. (Before the peer seed/archimate-skill workstreams landed, this command exited 1 only on 13 ArchiMate keys with no owning skill; no UML key was ever in that failure. The two UML seeded keys `component_diagram` and `package_diagram` are owned by `uml-modeller`.) |
| `python3 scripts/check-skills.py --check` | 0 | 40 skills, 4 agents, 0 failures |
| `rustfmt --edition 2024 --check` on the seven touched `.rs` files | 0 | per file (`tests/all.rs` with `skip_children=true`; a bare traversal also walks peer-owned `profile_viewpoints.rs`, unformatted outside WP-1) |
| `bash -n scripts/ci/tests/arch_uml_profile_full.sh` | 0 | |
| `git diff --check` | 0 | |

## What is NOT claimed

- No local `cargo build`, `cargo test` or `cargo clippy`; `crates/domain/tests/profile_uml.rs`,
  the updated `validate.rs` tests and the new XMI tests are unexecuted until preflight/CI.
- No preflight run, no PR, no push, no live DB/API action, no deployment.
- No seed-standard or migration edit: the two new seeded UML keys are another workstream's.
- Known integration items outside the allowlist (reported, not edited):
  - `crates/api/tests/model_profile.rs:610` asserts `model_elements.create` with kind `"node"`
    on a UML model is `422`; `node` is now in profile, so that test must expect `201` (or use
    an out-of-profile kind).
  - `scripts/ci/tests/diagram_development_process.sh` DIAG.3 hardcodes five UML families and
    fails on the eight-family profile / 39-key seed; DIAG.1 hardcodes 24 keys / 47 rows.
  - `docs/plans/procedures/diagram-development-procedures.md` PR-DIAG-02 still says 10 kinds,
    4 seeded UML keys and five families; `crates/render/src/svg.rs` comment says five values;
    `CLAUDE.md` role row says "(five diagram families)".
  - `docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md` still says
    "Diagram rows (diagram, 24)" and lacks `package_diagram` / `component_diagram` rows.
