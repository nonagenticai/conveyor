# M2 — the UML/BPMN determination and the model-backed solution concept

Unit: conveyor#2104 (lane `issue/2104-m2-content-design`, worktree `.worktrees/issue-2104`).
Measured 2026-12-10 against the design pack from `refs/heads/design-pack-live`
(`docs/design/data/{architecture,programme}.json`) and the live record through the operator path.

## 1. The determination (the authoritative record)

The determination lives in `docs/architecture/m2/manifest.json` under `notation`; that is the
block `scripts/model-artefacts.py --coverage` reads (`authored_state`). It is not a comment or a
prose note.

- **UML — not required.** The design names a content workspace and its flows — a `project_type`
  selects a process, a run materialises its steps, and client surfaces present the runs and
  documents — not an actor-goal use-case set. The approved phase-a keys are a solution concept, a
  stakeholder matrix and two catalogs; no `business_use_case` or `application_use_case` is named,
  and none is owed. Sources: `docs/plans/merqi/M2/architecture-design.md` § 2 and § 6;
  `docs/plans/merqi/M2/client-surface-map.md` § 2.
- **BPMN — not required.** The content run lifecycle (`project` → `process_runs.start` → the
  ordered steps → a judged inspection → `finish`) is the fabric's own application state machine
  over the run ledger, not a role-executed business process whose decision changes the subject's
  state. The orchestration is an automated pipeline executed by the one worker path, and no
  approved `process_flow` is named or owed. Sources:
  `docs/plans/merqi/M2/orchestration-design.md` § 2 and § 3; `docs/plans/merqi/M2/architecture-design.md` § 5.

Both blocks carry `required: false`, `keys: []`, a cited reason and its sources, so
`--check --project M2` is green.

## 2. The model-backed artefact

- Handmade predecessor (superseded): `01a26171-e22d-7834-bed3-0771084f82e0` — approved, carried
  `meta.model_key`/`meta.viewpoint` but no model identity.
- Live head: **`01a26186-9685-7403-97a9-3204ba512eae`**, status **approved**, version 3,
  `supersedes_id = 01a26171-e22d-7834-bed3-0771084f82e0`.
- Model: **`01a26185-6a85-7c25-a82d-615ec6c79e4d`**; view: `01a26185-f7f5-74ba-ad69-6310de938cfc`.
- Graph hash: **`1e954435d6489dda1bcaaab8b80901c2a1f8b117ab9bcbd492189a54e77fd32b`**.
- Render: `dc42d355d40716d4892ca44bafbac0abea1b2f6c18f4bb87901567f7e0337ea0`
  (`conveyor-render/2`), document `01a26186-8a18-70c6-913b-a4b1c0a5dd78`, published.
- Authoring source hash: `58dceaa4ee12a5cba8e02a3cd1c07cdfd4fb3679e46d99f79f7c8377cefd6eeb`.
- Content: the 16 live entries E1–E16 (never invented), 28 relationships drawn from each entry's
  `connects_to`, 16 placed objects — `verify` asserts entries == drawn objects.

## 3. The link re-point

`architecture.artifacts_supersede` copies an artefact's entries but **not** its link edges. The
handmade row carried the derivation edge `01a26172-56f6-7899-81c3-7ee3c196a79a` from the
requirements catalog; after the supersede the new head had no derivation/realization edge, and
`--verify` refuses that (`no derivation or realization link touches this artefact`). The same edge
was re-pointed at the head with `architecture.artifacts_link`:

- `01a26171-d450-7f9e-8a48-b726640d38c4` (`requirements_catalog`)
  -`derivation`-> `01a26186-9685-7403-97a9-3204ba512eae` (edge `01a26186-f09a-7956-b279-998bdd9a1968`).

The write is evidenced in
`docs/evidence/asset-authoring/m2/20261210T195421Z/link-derivation-requirements-catalog-to-solution-concept.md`.

**Residual (not fixed: outside this unit's allowed paths):** a future source change that supersedes
the head again will drop the edge again. The harness could copy links the way it copies entries;
that change belongs to `scripts/model-artefacts.py` and a separate unit.

## 4. Measured gates

| Gate | Before (as reported) | After |
|---|---|---|
| `--coverage --complete` | `M2: no recorded UML/BPMN determination`; `M2: solution_concept is neither backed nor authored+evidenced` | **EXIT 0** — `148 typed rows satisfied; 0 null-type and 0 project-less; 54 determinations` |
| `--coverage --check` | — | **EXIT 0** — the register matches the record (148 typed, 145 backed) |
| `--check --project M2` | — | **EXIT 0** — `check M2: ok` |
| `--verify --project M2` | — | **EXIT 0** — `OK solution_concept` / `verify M2: ok` |

`completion-after.txt` is the `--coverage --complete` output. The pack snapshot still carries the
handmade row (`design-pack-live` at this measurement); the offline finish line is satisfied by the
authored source plus this evidence directory, and the live publish will pick up the new head.
