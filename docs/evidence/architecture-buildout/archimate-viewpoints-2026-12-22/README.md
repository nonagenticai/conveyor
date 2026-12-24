# ArchiMate 3.2 standard viewpoint catalogue — registry snapshot and report (2026-12-22)

Status: **PASS — 25 standard viewpoints snapshotted and catalogued** (ruleset
`archimate-3.2/archi-5.10.0`; all 25 registry viewpoints carry `allowed_relationships: []`; 0
edges invented for standard viewpoints; 25 allowed-concept lists checked against the 61-kind
profile). Offline-replayable evidence package for the owner decision 2026-12-22 completing the
ArchiMate 3.2 standard viewpoint catalogue for the modelling skills. This package does not edit
peer-owned files; the main thread owns the package rebuild after `05-model/VIEWPOINTS.md` changed.

## Addendum — 2026-12-23: 25 mapped, 0 GAP, spec-grounded edge rows

Status: **PASS (addendum) — all 25 standard viewpoints mapped to seeded conveyor diagram keys, 0 GAP.**
The 13 standard viewpoints recorded as explicit GAP in the 2026-12-22 report are now mapped to their
newly seeded diagram keys, seeded as `artifact_type` diagram rows by migration 0277
(`migrations/0277_architecture_standard_diagram_types.sql`) and `seed_standard_tx` in
`crates/store/src/architecture.rs`: `organization`, `business_process_cooperation`, `product`,
`application_cooperation`, `application_structure`, `application_usage`, `service_realization`,
`physical`, `requirements_realization`, `strategy`, `outcome_realization`, `resource`, `layered`.
The 12 earlier mappings are unchanged; 25 of 25 standard viewpoints now name a seeded key and 0
remain GAP.

**Edge rows authored (owner decision 2026-12-23: "Also author spec edge rows").** The registry
snapshot limitation is unchanged: all 25 registry viewpoints carry `allowed_relationships: []`, so
`registry-viewpoints.json` still records no per-viewpoint edge list. The 13 newly mapped rows now
carry authored edge cells in `.claude/skills/archimate-modeller/SKILL.md` grounded in the
**ArchiMate 3.2 specification** viewpoint descriptions (Appendix C C.1.1–C.1.12, C.2.3, C.3.1,
C.3.4, C.3.5) and the specification relationship definitions (§5.1 assignment/realization, §5.2
serving/influence, §5.3 triggering/flow, §7.4–§7.6 strategy examples, §8.2–§8.5 business layer,
§9.2–§9.4 application layer, §10.6–§10.8 physical layer, §11 cross-layer alignment). The rows are a
spec-grounded subset, not a claim to an exhaustive per-viewpoint relationship table; every authored
edge is legal under the 61 × 11 × 61 profile matrix (`relationship_allowed`). The 12 earlier mapped
rows keep `allowed_relationships: [] — edge kinds governed by the profile matrix` and reuse their
mapped keys' authored edge rows (or the profile-matrix rule when they carry no edge row).

| Standard viewpoint id | Seeded diagram key | Spec grounding (ArchiMate 3.2) |
|---|---|---|
| `organization` | `organization` | Appendix C.1.1 (Table 23); §8.2.1–8.2.4 |
| `business_process_cooperation` | `business_process_cooperation` | Appendix C.1.10 (Table 32); §8.3.1–8.3.5; §11.1 |
| `product` | `product` | Appendix C.1.7 (Table 29); §8.5.1 (Figure 68); §11.1 |
| `application_cooperation` | `application_cooperation` | Appendix C.1.11 (Table 33); §9.2–§9.4 |
| `application_structure` | `application_structure` | Appendix C.1.2 (Table 24); §9.2, §9.4 |
| `application_usage` | `application_usage` | Appendix C.1.8 (Table 30); §8.3, §9.3, §11.1 |
| `service_realization` | `service_realization` | Appendix C.1.12 (Table 34); §8.3.5, §11.1 |
| `physical` | `physical` | Appendix C.1.6 (Table 28); §10.6–§10.8 |
| `requirements_realization` | `requirements_realization` | Appendix C.2.3 (Table 38); §5.1.4; §7.6 |
| `strategy` | `strategy` | Appendix C.3.1 (Table 40); §7.4–§7.6 |
| `outcome_realization` | `outcome_realization` | Appendix C.3.4 (Table 43); §7.4, §7.6 |
| `resource` | `resource` | Appendix C.3.5 (Table 44); §7.4 |
| `layered` | `layered` | Appendix C.1.5 (Table 27) — all core elements and relationships permitted |

**Verification (2026-12-23).** `scripts/ci/tests/archimate_viewpoints.sh` now asserts 25 mapped / 0
GAP, requires all 13 new keys to be seeded diagram rows in `seed_standard_tx`, replays every
authored edge cell against the profile matrix, and rejects a tampered illegal standard-catalogue
edge (`business_role -[assignment]-> business_actor`) fail-closed. `crates/domain/tests/profile_viewpoints.rs`
asserts the exact key mapping for all 25 rows, requires authored `-[...]->` edges for the 13 rows,
and adds `a_tampered_standard_viewpoint_edge_is_caught`. The original 2026-12-22 sections below are
kept as the historical record; their `13 GAP`/no-edge statements are superseded by this addendum.

## 1. Purpose

The local read-only ArchiMate 3.2 registry source
`requirements_management/src/data/archimate/3.2/registry.json` defines 25 standard viewpoints
(`viewpoints`, each with `id`, `name`, `allowed_concepts` and `allowed_relationships`). This
package snapshots those 25 viewpoints verbatim (plus the registry provenance) into the repository
and reports how the authored `archimate-modeller` skill catalogue uses them under the 61-kind
profile matrix in `crates/domain/src/profile/archimate.rs` (`relationship_allowed`).

## 2. Sources and provenance

| Item | Value |
|---|---|
| Registry source (read-only, outside worktree) | `requirements_management/src/data/archimate/3.2/registry.json` (sibling repository checkout on the build host; not part of this repository) |
| Registry source sha256 | `8f4494b06d92ce480442bff506d8e08ecbe2a71bc62325cef350c12f758f0499` |
| Registry source size | 329,799 bytes |
| `ruleset_id` | `archimate-3.2/archi-5.10.0` |
| `language` / `language_version` | `archimate` / `3.2` |
| Upstream reference | tool `Archi`, version `5.10.0`, tag `release_5.10.0`, commit `f757b06d5f75b5565786bb0679c75450cc3a577f` |
| Fetch date | `2026-12-22` (local file read; no network fetch attempted or required) |
| Snapshot file | `docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22/registry-viewpoints.json` |
| Snapshot sha256 | `4009347a328b4f43234ff70727780ce9fe68e6042ae3a2234da3ac204dc0e415` |
| Snapshot size | 16,108 bytes |
| Snapshot encoding | UTF-8, `json.dumps(..., indent=2)` plus trailing newline; top-level keys in fixed order `ruleset_id`, `language`, `language_version`, `license_notice`, `reference`, `source`, `source_sha256`, `source_size`, `fetch_date`, `counts`, `viewpoints`. Each of the 25 `viewpoints` entries is copied verbatim from the registry (`id`, `name`, `allowed_concepts`, `allowed_relationships`, original key order). |

`license_notice` travels verbatim in the snapshot and matches the registry matrix snapshot
(`archimate-matrix-crosscheck-2026-12-22/registry-matrix.json`):

```
Copyright (c) 2013-2026 Phillip Beauvoir, Jean-Baptiste Sarrodie, The Open Group

Permission is hereby granted, free of charge, to any person
obtaining a copy of this software and associated documentation
files (the "Software"), to deal in the Software without
restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.
```

## 3. Method

1. Hashed the local `registry.json` with `shasum -a 256` (exit 0) and read it with Python's
   `json` module. Confirmed 61 concepts, 11 relationship types and 25 viewpoints; every viewpoint
   has `allowed_relationships: []`; the union of all `allowed_concepts` is exactly the 61
   registry concept types.
2. Copied the 25 registry viewpoint objects verbatim into `registry-viewpoints.json` with
   `ruleset_id`, `language`, `language_version`, `license_notice`, `reference`, `source`,
   `source_sha256`, `source_size`, `fetch_date`, `counts`.
3. Authored the standard viewpoint catalogue in
   `.claude/skills/archimate-modeller/SKILL.md` (`### Viewpoints — standard catalogue (25
   ArchiMate 3.2 registry viewpoints)`): one row per standard viewpoint id/name with the
   registry's `allowed_concepts` and a mapping to an existing seeded conveyor diagram key or an
   explicit `GAP`. Because every registry viewpoint's `allowed_relationships` is `[]`, no edge
   kind was invented for a standard viewpoint; each edge cell states the evidenced rule
   (`allowed_relationships: [] — edge kinds governed by the profile matrix`). Existing authored
   diagram-key edge rows remain concrete and matrix-checked (37 `source -[kind]-> target` edge
   segments across 10 authored edge rows; the `project_context_diagram` row stays prose guidance).
4. Extended `crates/domain/tests/profile_viewpoints.rs` with
   `standard_viewpoint_catalogue_is_complete_and_matrix_legal`, which parses the skill table,
   requires all 25 registry ids/names, checks every allowed concept is one of the 61
   `ELEMENT_KINDS`, and checks any authored edge cell through the existing `endpoint_problems` /
   `relationship_allowed` helper (or requires the profile-matrix rule when no edge is present).
5. Added the offline harness `scripts/ci/tests/archimate_viewpoints.sh` (`ARCHVP.1`, `ARCHVP.2`,
   `ARCHVP.3`). `ARCHVP.2` parses `crates/domain/src/profile/archimate.rs` (`ELEMENT_KINDS`,
   `RELATIONSHIP_KINDS`, `MATRIX_TARGETS`, `RELATIONSHIP_MATRIX`) and replays every `-[kind]->`
   edge cell in every `### Viewpoints` table of the modelling skills against the matrix; it
   fails closed on three temp-file tampered copies (unknown edge kind, illegal matrix edge,
   unknown allowed concept).
6. Recorded the catalogue counts, source snapshot and link to the skill section in
   `docs/conveyor-strategy-architecture-2026-12-19/05-model/VIEWPOINTS.md` §(i), with the
   `@verify=ARCHVP.1..3` Gherkin tag home.

## 4. Counts and mismatch table

| Measure | Registry source | Snapshot | Skill catalogue | Result |
|---|---:|---:|---:|---|
| Standard viewpoints | 25 | 25 | 25 rows | PASS |
| Viewpoints with non-empty `allowed_relationships` | 0 | 0 | 0 (rule stated) | PASS |
| Union of allowed concepts | 61 | 61 | 61 distinct profile kinds | PASS |
| Allowed concepts not in the 61-kind profile | 0 | — | 0 | PASS |
| Invented standard-viewpoint edge kinds | — | — | 0 | PASS |
| Authored viewpoint-table edge rows / edge segments | — | — | 11 rows (10 edge rows, 37 segments; 1 prose row) | PASS |
| Illegal edge segments under the 61 × 11 × 61 matrix | — | — | 0 | PASS |
| Standard viewpoints mapped to seeded diagram keys | — | — | 10 | PASS |
| Standard viewpoints mapped to seeded non-diagram keys (matrix/catalog; annotated in the skill) | — | — | 2 | PASS |
| Standard viewpoints recorded as explicit GAP | — | — | 13 | PASS |
| Negative fixtures rejected (unknown kind / illegal edge / unknown concept) | — | — | 3 of 3 | PASS |

### Standard viewpoint mapping summary

- **Mapped (12):** `implementation_deployment` → `environments_locations`; `technology` →
  `platform_decomposition`, `software_distribution`; `technology_usage` → `processing`;
  `information_structure` → `conceptual_data`, `logical_data`, `data_dissemination`;
  `stakeholder` → `stakeholder_map` (seeded matrix at a/psa, not a diagram); `goal_realization`
  → `driver_goal_objective` (seeded catalog at a/psa, not a diagram); `motivation`
  → `principle_derivation`, `principle_realization`; `capability` → `business_capability_map`;
  `value_stream` → `value_stream_stages`, `value_stream_map` (not seeded — no `artifact_type`
  row); `project` → `project_context_diagram`; `migration` → `application_migration`;
  `implementation_migration` → `application_migration`, `process_application_realization`.
- **Explicit GAP (13):** `organization`, `business_process_cooperation`, `product`,
  `application_cooperation`, `application_structure`, `application_usage`,
  `service_realization`, `physical`, `requirements_realization`, `strategy`,
  `outcome_realization`, `resource`, `layered`. Where a nearest seeded key exists it is named
  in the skill row without claiming an exact standard mapping (e.g. `application_cooperation`'s
  existing `application_communication` key maps to "Application Communication", not a registry
  id; `outcome_realization`'s nearest key `benefits_diagram` maps to "Benefits").
- Existing authored viewpoint rows (`business_capability_map`, `benefits_diagram`,
  `principle_derivation`, `principle_realization`, `project_context_diagram`,
  `platform_decomposition`, `processing`, `environments_locations` — seeded diagram keys — plus
  `stakeholder_map` [seeded matrix, not a diagram], `driver_goal_objective` [seeded catalog, not
  a diagram] and the unseeded `value_stream_map`) remain documented with their pinned edge
  tables, with an explicit annotation line under the strategy-architect table for the three
  non-diagram keys. The
  `principle_realization` cell keeps `requirement -[realization]-> principle` and the direct
  realizing-element note moved to the sentence below the table so the cell parses cleanly.

### Limitations and GAPs

- **No per-viewpoint edge semantics from the registry.** All 25 viewpoints in the local registry
  have `allowed_relationships: []`. Per the owner decision, edge kinds were not invented; the
  catalogue lists only the registry's `allowed_concepts` and states that edge kinds are governed
  by the profile matrix (`relationship_allowed`). Any concrete standard-viewpoint edge set is
  therefore **not** claimed and stays GAP.
- **No exact seeded key for 13 standard viewpoints.** These rows record `GAP` instead of
  inventing a diagram key or edge set.
- **No network check.** The snapshot was taken from the local read-only
  `requirements_management/src/data/archimate/3.2/registry.json`; no network request was made or
  attempted, and the local copy was not compared with the live Open Group / Archi upstream. The
  upstream file hashes in `reference.files` were not re-verified offline. A difference between
  the local copy and live upstream would not be detected here.
- **No Rust compile/run locally.** `ARCHVP.2` replays the profile matrix in Python; the Rust
  test `standard_viewpoint_catalogue_is_complete_and_matrix_legal` is checked by source shape
  and rustfmt in this workspace, while GitHub-hosted preflight owns the compile/test verdict.
- **Package rebuild and peer-owned drift.** `05-model/VIEWPOINTS.md` changed (section (i)), so
  `MANIFEST.sha256` needs `build_package.py` from the main thread; `05-model/STRATEGY-ARTEFACTS.md`
  (another agent) and `docs/design/architecture/data-entities.json` (another agent) also drift
  in the shared tree and are not touched here. No generated package files were edited.

## 5. Commands run and results (2026-12-22, worktree `lane/architecture-buildout`)

| Command | Exit code | Result |
|---|---:|---|
| `bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.1` | 0 | `ok: ARCHVP.1 archimate viewpoints scenario passed` |
| `bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.2` | 0 | `ok: ARCHVP.2 archimate viewpoints scenario passed` (37 authored edge segments + 3 tampered fixtures rejected) |
| `bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.3` | 0 | `ok: ARCHVP.3 archimate viewpoints scenario passed` |
| `bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.1`–`4` | 0 | all four scenarios passed |
| `bash scripts/ci/tests/archimate_matrix_crosscheck.sh ARCHMTX.1`–`2` | 0 | both scenarios passed |
| `python3 -I scripts/ci/check-modelling-skills.py --all` | 0 | skills, actions, integration and 24-key seed coverage passed |
| `python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_model.py` | 0 | model checks passed |
| `python3 docs/conveyor-strategy-architecture-2026-12-19/check_package.py` | 1 | links/anchors and mermaid checks passed (no link errors); manifest is stale for edited `05-model/VIEWPOINTS.md` and peer-owned `05-model/STRATEGY-ARTEFACTS.md`, and peer-owned `ADM-PHASE-ARTEFACTS.json` sees `docs/design/architecture/data-entities.json` drift (26 errors) — main thread owns `build_package.py` |
| `bash scripts/ci/early-gate.sh` | 0 | shell/python syntax and offline fixtures OK |
| `git diff --check` | 0 | clean |
| `rustfmt --edition 2024 --check crates/domain/tests/profile_viewpoints.rs` | 0 | formatted |

## 6. Files in this package

- `docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22/README.md` — this report.
- `docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22/registry-viewpoints.json` — 25 viewpoints verbatim with registry provenance (`ruleset_id`, `license_notice`, source sha256, fetch date); sha256 `4009347a…`.
- `.claude/skills/archimate-modeller/SKILL.md` — `### Viewpoints` and `### Viewpoints — standard catalogue` (25 viewpoints).
- `.claude/skills/strategy-architect/SKILL.md` — aligned viewpoint authority row.
- `crates/domain/tests/profile_viewpoints.rs` — `standard_viewpoint_catalogue_is_complete_and_matrix_legal`.
- `scripts/ci/tests/archimate_viewpoints.sh` — harness scenarios `ARCHVP.1`–`ARCHVP.3`.
- `docs/conveyor-strategy-architecture-2026-12-19/05-model/VIEWPOINTS.md` — §(i) standard viewpoint catalogue and `@verify=ARCHVP.1..3` Gherkin block.
