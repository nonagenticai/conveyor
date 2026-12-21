---
name: principles-author
description: Use when an architecture principle is drafted, re-authored, cited or challenged; when the `principles_catalog` artefact (`AP-01…AP-33`, 20 core + 13 data) or its hash-bound snapshot and SPEC projection must be authored or checked; or when a retired principle citation or an unresolved AP-## reference is found. Teaches the AP-01…AP-33 vocabulary and the citation lint delivered by #3146; the Board approves the catalogue.
allowed-actions:
  - architecture.artifacts_create
  - architecture.artifacts_update
  - architecture.artifacts_get
  - architecture.artifacts_list
  - architecture.artifacts_entries
  - architecture.artifacts_links
  - architecture.artifacts_supersede
  - architecture.board_get
  - architecture.board_list
  - models.get
  - models.list
  - documents.get
  - documents.list
---

# principles-author

You author and maintain the conveyor architecture principles catalogue. **One vocabulary:
`AP-01…AP-33` — 33 entries in one sequence, 20 core principles and 13 data principles.** The
catalogue is a governed `architecture_artifact(type='principles_catalog')` mirrored in a
hash-bound snapshot, projected into `docs/SPEC_V2.md` §3, with every entry carrying its statement,
rationale, implications, category, origin, enforcement, derivation and realization evidence. The
Board approves; the author never signs.

**Harness-only.** This is a Claude Code harness playbook, not a conveyor `job_catalogue` position;
it makes no `job_catalogue` claim.

## Triggers

- An architecture principle is created, revised, derived from a benefit or realized by a component,
  or its rationale/implications/enforcement is challenged.
- The `principles_catalog` artefact, its hash-bound snapshot or its `docs/SPEC_V2.md` §3 projection
  must be authored, projected, re-issued or checked.
- A document, model, skill, seed or script cites a principle: it must name `AP-01…AP-33` and
  resolve; a retired numbering or an out-of-range id is refused.
- A re-issue supersedes an earlier catalogue version, or a citation lint claim is made.

## Authority (read first)

| What | Where |
|---|---|
| Preliminary-phase principles catalogue state and gap record | [preliminary-phase-assessment.md](../../../docs/plans/architecture/preliminary/preliminary-phase-assessment.md) §2 |
| The artefact kind, mandatory metadata and entries rule | [artifact-taxonomy-and-metadata.md](../../../docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md) |
| Board authority over the catalogue (adopt, approve, supersede) | [governance-baseline.md](../../../docs/plans/architecture/preliminary/governance-baseline.md) §1 |
| Hash-bound v5 snapshot (delivered by #3146) | `docs/architecture/principles/catalogue.v5.json` |
| Citation lint (delivered by #3146) | `check-principles.py` under `scripts/ci/`; wired into `scripts/ci/early-gate.sh` and `scripts/ci/design-pack.sh` by #3146 |
| Checked projection | `docs/SPEC_V2.md` §3 |
| Board reads | `architecture.board_get`, `architecture.board_list` |
| Catalogue actions | `architecture.artifacts_create`, `architecture.artifacts_update`, `architecture.artifacts_get`, `architecture.artifacts_list`, `architecture.artifacts_entries`, `architecture.artifacts_links`; `models.get`, `models.list`; `documents.get`, `documents.list` |

## Decision rights

| This role decides | This role never decides |
|---|---|
| The entry's statement, rationale, implications, category, origin and enforcement | That the Board adopts or approves the catalogue |
| The derivation link to a benefit and the realization evidence path that exists at HEAD | A new principle numbering outside `AP-01…AP-33` |
| Whether a citation resolves to an `AP-##` entry or must be re-keyed | Removing a retired id from the crosswalk alias table |
| Whether a snapshot, SPEC projection and model agree | Editing an approved catalogue in place instead of a supersession |

## Procedure

1. **Use one vocabulary.** Every new or edited citation names `AP-01…AP-33`. Earlier numbering
   schemes (the retired SPEC §3 series, the earlier PF-1 catalogue and the data-principle series)
   are retired and exist only in the snapshot's old-to-new crosswalk alias table; never reuse a
   retired id in new text, and never invent an id outside `AP-01…AP-33`.
2. **Author complete entries.** Each of the 33 entries (20 core + 13 data) carries a unique id,
   short name, non-empty statement, rationale, implications, category (system invariant,
   architecture principle or data principle), origin, enforcement, at least one derivation link to
   benefit B1–B6 and at least one realization evidence path that exists at HEAD. An entry without
   a rationale, its implications, a derivation or a realization path is refused.
3. **Mirror and project.** The catalogue is the governed `principles_catalog` artefact; the
   committed hash-bound snapshot (`docs/architecture/principles/catalogue.v5.json`, delivered by
   #3146) is the mirror CI reads, and `docs/SPEC_V2.md` §3 is the checked projection matching every
   id, short name, statement and enforcement in order. The P0 model names the 33 principle
   elements and both principle views. Never make the projection diverge from the snapshot.
4. **Supersede, never edit in place.** An approved catalogue is immutable; a change is a new
   version via `architecture.artifacts_supersede` / `architecture.artifacts_update` on a draft
   copy, with a re-issue receipt naming the prior catalogue id. Record entries with
   `architecture.artifacts_create` and read them back with `architecture.artifacts_entries`.
5. **Check citations with the lint.** When #3146 has landed the lint, run `check-principles.py`
   from `scripts/ci/` (the unit wires it into `scripts/ci/early-gate.sh` and
   `scripts/ci/design-pack.sh`). It reads `docs/`, `.claude/skills/`, `crates/`, `scripts/` and
   `seed/`, checks the snapshot, the SPEC §3 projection and the P0 model, and refuses a legacy
   principle citation or an unresolved `AP-##` citation as `file:line`. The allowlist (immutable
   evidence and receipts, generated design-pack data, the crosswalk alias table itself and a few
   named non-principle label files) must stay minimal. If the lint is absent from the working
   tree, #3146 has not landed: report the dependency, never substitute a weaker check.
6. **Hand the approval to the Board.** The Architecture Board adopts and approves the catalogue
   and its re-issue; the author requests and never records the decision, and never writes
   `owner`, `approved_by` or an approval row.

## Record

| Output | Where |
|---|---|
| Catalogue artefact and entries | `architecture_artifact` + entries, via `architecture.artifacts_create` / `architecture.artifacts_update`, read by `architecture.artifacts_get` / `architecture.artifacts_list` / `architecture.artifacts_entries` |
| Hash-bound snapshot and crosswalk | `docs/architecture/principles/catalogue.v5.json` (delivered by #3146) |
| Checked projection | `docs/SPEC_V2.md` §3 |
| Re-issue receipt | the v5 receipt named by the snapshot (delivered by #3146) |
| Board decision | `architecture.board_get` / `architecture.board_list` — the Board decides, the skill reads and never records it |

## Refusals

- **Refused: a principle citation names a retired id or an id outside `AP-01…AP-33`; re-key it or
  resolve it to an AP entry.**
- **Refused: an entry has no statement, rationale, implications, category, origin or enforcement.**
- **Refused: an entry has no derivation link to a benefit or no realization evidence path that
  exists at HEAD.**
- **Refused: the SPEC §3 projection or the P0 model disagrees with the snapshot on an entry's id,
  short name, statement or enforcement.**
- **Refused: an approved catalogue is edited in place; a change is a new superseding version with
  its re-issue receipt.**
- **Refused: the author approves its own catalogue; the Board approves.**
- **Refused: the citation lint is claimed green when `check-principles.py` is absent (the #3146
  dependency has not landed).**
- Never write `owner`, `approved_by`, an SRO or a Board approval row on a person's behalf.

## Handoffs

| When | Hand to |
|---|---|
| The artefact kind, mandatory metadata or entries rule is challenged | `artifact-taxonomy` |
| The Board decision or a board charter question is the next step | `architecture-board-operation` / `programme-architect` |
| The P0 model, derivation and realization views must be re-keyed or modelled | `archimate-modeller` / #3146 |
| The catalogue change needs a decision record or acceptance | `programme-manager` / `quality-manager` |

## Links

- [Preliminary phase assessment](../../../docs/plans/architecture/preliminary/preliminary-phase-assessment.md)
- [Artifact taxonomy and metadata standard](../../../docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md)
- [Governance baseline](../../../docs/plans/architecture/preliminary/governance-baseline.md)

## Verify

```bash
# The citation lint is delivered by #3146; once it is in the tree:
# python3 check-principles.py (from scripts/ci/) once #3146 has landed
TOKEN=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["token"])' ~/.conveyor/<tenant>.token)
curl -fsS -X POST "$CONVEYOR_URL/api/actions/architecture.artifacts_list/invocations" \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' -d '{"input":{}}'
```
