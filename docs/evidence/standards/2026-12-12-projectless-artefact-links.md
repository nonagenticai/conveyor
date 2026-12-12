# A projectless artefact owes no Links package it can never evidence — 2026-12-12

This record is conveyor#2337's evidence. The standard-artefact register instanced an
`architecture-artifact-instance` package for an approved artefact that belongs to no project. Its
`Links` source could never resolve, because `architecture.artifacts_link` refuses a pair whose ends
do not share a project and a NULL project joins nothing. The package was therefore permanently
open, and it held PLATFORM's `artefact-standard` check red.

## The measured case

Read from the primary on 2026-12-12:

```
id      01a2618d-3b2b-7f17-a5e9-71499e5278db
status  approved
version 3
project_id  (NULL)
updated_at  2026-12-10 21:02:56+01
```

The package the register derived for it:

```
std-togaf-architecture-artifact-instance-01a2618d-3b2b-7f17-a5e9-71499e5278db:PLATFORM
```

`owner_of()` (`scripts/generate-standards.py:2510` at `main@b7b66ef1`) falls back to `PLATFORM`
for a subject with no project, so the unclosable package gated PLATFORM. The artefact is
programme-level by content (its metadata names the programme architect and the T9 capability
adoption); it is not a PLATFORM artefact.

## The rule

`build_subjects()` already skips `superseded`/`archived` artefacts because "the old row produced a
package that could never close" (measured 2026-11-25). An artefact with no project is the same
class: a project-level page it can never evidence. `scripts/generate-standards.py:612` now skips an
empty `project_id` for that reason. The artefact stays in `architecture.json#/artifacts`; it simply
owes no project-scoped page.

## Before and after

Materialised the published live snapshot (`refs/heads/design-pack-live` at `cc4c885e6c`; its
database half was generated 2026-12-10T19:55:38Z, git sha `75fd451e`), then ran the same command
with the pre-fix and the fixed generator:

```
python3 -I scripts/verify-project.py --project PLATFORM --kind snapshot \
  --snapshot docs/design/data --evidence-dir <out>
```

| Generator | `PLATFORM-artefact-standard` | Detail |
|---|---|---|
| `origin/main@b7b66ef1` | `fail` | `1 mandatory artefact package(s) open: std-togaf-architecture-artifact-instance-01a2618d-…:PLATFORM` |
| this branch | `pass` | `no open standard artefact package for this project` |

PLATFORM's other snapshot checks remain red for unrelated reasons (`PLATFORM-demo-credits`,
`gate`, `closed-on-red`); this unit does not claim them.

## The guard — the register is not weakened

The fixture now carries three artefacts: `a1` (project-owned, linked), `a0` (no project),
`a3` (project-owned, no link). The self-test asserts the two directions:

- `std-togaf-architecture-artifact-instance-a0` does not exist; `a0` is still in
  `fixture["architecture"]["artifacts"]`;
- `std-togaf-architecture-artifact-instance-a3` exists and is not `evidenced`.

Mutation check: removing the new skip makes the self-test fail with
`AssertionError: a projectless artefact must instance no project-level package`; restoring it
passes.

```
python3 scripts/generate-standards.py --self-test
generate-standards: self-test OK (99 artefact instances)
```

## Scope

No live write, no schema change, no store or action change. The register is derived at
build/publish time; the corrected rule takes effect at the next owner-gated data publish. The
served page is not part of this unit.
