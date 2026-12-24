# TOGAF chart core-vs-extension extent on `artifact_type` — WP-EXTENT (2026-12-22)

Status: **local — pending** (preflight compile and runtime tests are pending; the live migration
and live read are pending — this package is **live-pending**). Migration 0263, the store/actions
change, the Rust tests and the static harness are local only. No database was touched, no live
`architecture.profile_get` read is claimed, and this note writes no owner or approval row.

## 1. BDD delivery item

**User story.** As a programme architect, I want each seeded diagram `artifact_type` row to
record whether the committed TOGAF artifact reference chart places it among core diagrams or
extension diagrams, so that the chart's core-vs-extension distinction is queryable instead of
being a recorded gap in the artefact standard.

```gherkin
@verify=EXTENT.1
Scenario: the schema records a diagram's chart extent honestly
  Given migration 0263 adds the nullable chart_extent column and its check to artifact_type
  When a non-diagram row or an unknown value is written under the backfilled column
  Then the database refuses it with artifact_type_chart_extent_check
  And the backfill runs under NO FORCE RLS and restores FORCE

@verify=EXTENT.2
Scenario: the seeded standard, action read and tests carry the recorded extent
  Given the 64-row standard seed
  When architecture.profile_get reads the tenant's standard
  Then the 13 core diagrams carry "core", the 6 extension diagrams carry "extension",
    the 20 diagrams the chart does not classify stay NULL, and non-diagrams stay NULL
  And architecture.types_create refuses an extent on a non-diagram or an unknown value

@verify=EXTENT.3
Scenario: the evidence note is honest about its recorded sources and pending live state
  Given the committed taxonomy document and Slide 58 chart summary
  When the evidence note is read
  Then it quotes the recorded taxonomy, names migration 0263, keeps the live parts live-pending,
    and adds no approval or owner row
```

**Definition of Ready (INVEST).** Independent: one migration plus the artifact_type seed/read and
this note; no peer-owned doc is edited. Negotiable: the column shape and validation placement
are settled at delivery; the extent values are fixed by the recorded chart. Valuable: closes the
named gap in `artifact-taxonomy-and-metadata.md` §1 "Chart groups". Estimable: files and
commands are named below. Small: one unit, one migration, one static harness. Testable: every
scenario carries a `@verify` id and a `Verify:` command below.

### Definition of Done

| Scenario | Evidence at completion | Verify: | Status |
|---|---|---|---|
| EXTENT.1 | migration 0263 shape, CHECK and RLS-safe backfill; tamper fixtures refused | `bash scripts/ci/tests/arch_artifact_type_extent.sh EXTENT.1` | static harness exit 0 (9 negative fixtures refused); runtime migration pending preflight/live |
| EXTENT.2 | seed rows, store/action read, types_create refusal and Rust tests wired | `bash scripts/ci/tests/arch_artifact_type_extent.sh EXTENT.2` then `cargo-guard.py test -p conveyor-actions --test architecture_artifact_type` | static harness exit 0 (10 negative fixtures refused); Rust test runtime pending preflight |
| EXTENT.3 | this note, quoted taxonomy and exact peer-doc lines | `bash scripts/ci/tests/arch_artifact_type_extent.sh EXTENT.3` | static harness exit 0 (8 negative fixtures refused); live-pending |

## 2. Recorded gap and source quotes (read-only sources)

The gap is recorded in `docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md`
§1 "Chart groups", lines 95–99:

> **Chart groups.** The TOGAF chart's four groups are **catalogues**, **matrices**, **core
> diagrams** and **extension diagrams**. The conveyor standard records the first three as the
> `artifact_kind` column and carries the mandatory-per-phase flag; the chart's
> core/extension distinction is not a separate column today (the phase-mandatory set is the
> standard's `mandatory` filter) — recorded as a gap, not invented.

The committed chart itself is an image, not text runs, in
`docs/conveyor-strategy-architecture-2026-12-19/04-originals/TOGAF-ADM-Non-Agentic-English-Reviewed.pptx`
(Slide 58, `ppt/media/image.png`, 1024x663, © The Open Group). The committed transcript summary
in `docs/conveyor-strategy-architecture-2026-12-19/03-sources/01-deck-togaf-adm-non-agentic.md`
(Slide 58) states:

> **Visual content (image, not text runs).** `ppt/media/image.png` (1024x663) is the Open Group
> **TOGAF artifact reference** chart: catalogs, matrices, core diagrams and extension diagrams
> by ADM phase/domain.

The summary table groups each phase/domain's diagrams with core first, extension after the
semicolon, for example Business Architecture: "Business Footprint, Business Service/Information,
Functional Decomposition, Product Lifecycle, Business Model, Business Capability Map, Value
Stream Map, Organization maps; Goal/Objective/Service, Business Use-Case, Organization
Decomposition, Process Flow, Event diagrams". The Slide 58 image itself has explicit **Core
Diagrams** and **Extension Diagrams** boxes per column; the extent mapping below is read from
those boxes (the image was extracted read-only to a temporary directory outside the repository
and not written into it). No taxonomy was invented beyond this recorded source.

## 3. Column design and rationale

Migration `migrations/0263_artifact_type_chart_extent.sql` adds:

```sql
ALTER TABLE artifact_type
    ADD COLUMN IF NOT EXISTS chart_extent text
        CONSTRAINT artifact_type_chart_extent_check CHECK (
            chart_extent IS NULL
            OR (artifact_kind = 'diagram' AND chart_extent IN ('core', 'extension'))
        );
```

- **Nullable, not `NOT NULL DEFAULT 'core'`.** The chart's four groups are catalogues, matrices,
  core diagrams and extension diagrams: catalogues and matrices are their own groups and do not
  carry a core/extension extent, so their value is NULL. Five seeded diagram keys are not placed
  in either group by the committed chart; guessing their extent would invent a classification,
  so they also stay NULL (unmeasured). Twenty such keys exist in the 64-row standard: the 5 above from the 2026-12-22 47-row seed and the 15 diagram rows migration 0280 added on 2026-12-23 (2 UML diagram types + 13 ArchiMate 3.2 viewpoint diagrams). The CHECK refuses any extent on a non-diagram kind and
  refuses any value outside `core` / `extension`.
- **Expand-only and RLS-safe backfill.** One nullable column plus a CHECK every existing row
  satisfies (all existing rows are NULL before the backfill); no table/column is dropped or
  renamed. The UPDATE mapping runs with `ALTER TABLE artifact_type NO FORCE ROW LEVEL
  SECURITY;` and restores `FORCE ROW LEVEL SECURITY` afterwards (the 0102/0117/0263 pattern);
  the statement is idempotent (`ADD COLUMN IF NOT EXISTS`, `WHERE t.chart_extent IS NULL`).

## 4. Grounded backfill mapping

**Core diagrams — 13 seeded keys** (Slide 58 "Core Diagrams" boxes):
`solution_concept`, `project_context_diagram`, `benefits_diagram`, `business_footprint`,
`functional_decomposition`, `business_capability_map`, `conceptual_data`, `logical_data`,
`data_dissemination`, `application_communication`, `application_use_case`,
`platform_decomposition`, `environments_locations`.

**Extension diagrams — 6 seeded keys** (Slide 58 "Extension Diagrams" boxes):
`business_use_case`, `process_flow`, `process_application_realization`,
`application_migration`, `software_distribution`, `processing`.

**Unmeasured diagrams — 20 seeded keys (NULL):**

| key | why it stays NULL |
|---|---|
| `principle_derivation`, `principle_realization` | conveyor principle diagrams; Slide 58's Preliminary column carries no diagram |
| `class_diagram`, `sequence_diagram` | UML diagram families; not named in the TOGAF artifact reference chart |
| `value_stream_stages` | seeded as a diagram, but the chart names "Value Stream Stages Catalog" (a catalogue) and "Value Stream Map" (a core diagram); no chart diagram has this name, so it is not guessed |
| `component_diagram`, `package_diagram` | UML diagram families added by migration 0280 (2026-12-23); not named in the TOGAF artifact reference chart |
| `organization`, `business_process_cooperation`, `product`, `application_cooperation`, `application_structure`, `application_usage`, `service_realization`, `physical`, `requirements_realization`, `strategy`, `outcome_realization`, `resource`, `layered` | ArchiMate 3.2 standard viewpoint diagrams added by migration 0280 (2026-12-23); the TOGAF artifact reference chart does not name them, so no extent is invented |

**Non-diagrams — 25 seeded keys (NULL):** all `catalog`, `principles_catalog` and `matrix` rows
(including `system_technology_matrix`, which is also absent from the chart, the conveyor
process artefacts `implementation_migration_plan`, `compliance_review`,
`architecture_change_request`, `architecture_requirement`, and the two Preliminary catalogs
`terminology_register` and `project_plan` added by migration 0280 on 2026-12-23).

Total 64 seeded rows: 13 core + 6 extension + 45 NULL (20 unmeasured diagrams + 25 non-diagrams).

**Update 2026-12-23.** Migration `0280_architecture_standard_diagram_types.sql` added 17 standard
`artifact_type` rows — 2 UML diagram types (`component_diagram`, `package_diagram`), 13 ArchiMate
3.2 viewpoint diagrams and 2 Preliminary catalogs (`terminology_register`, `project_plan`) — all
carrying `chart_extent` NULL (the committed TOGAF chart does not classify them; none is invented).
The counts above are the 64-row standard.

## 5. Code, tests and harness

- `migrations/0263_artifact_type_chart_extent.sql` — column, named CHECK, comment, RLS-safe
  idempotent backfill.
- `crates/store/src/artifact_type_extent.rs` — `CHART_EXTENTS` and `validate_chart_extent`
  (diagram-only, `core` / `extension` only, `None` always allowed). Requires the main thread to
  add `pub mod artifact_type_extent;` to `crates/store/src/lib.rs`.
- `crates/store/src/architecture.rs` — `ArtifactTypeRecord.chart_extent`, `TYPE_COLUMNS`,
  `seed_standard_tx` (all 64 rows now carry the seventh `Option<&str>` extent), `NewArtifactType`
  and `create_type_tx` validation/insert.
- `crates/actions/src/architecture.rs` — `ArtifactTypeOut.chart_extent` exposed by
  `architecture.profile_get` and `architecture.types_create`; `TypeCreateIn.chart_extent`
  validated and refused as 422 `chart_extent` / `invalid_value`.
- `crates/actions/tests/architecture_artifact_type.rs` — the new extent tests live in this
  existing wired file (no edit to generated `crates/actions/tests/all.rs`).
- `scripts/ci/tests/arch_artifact_type_extent.sh` — `EXTENT.1`, `EXTENT.2`, `EXTENT.3` static
  scenarios with in-memory negative fixtures.

## 6. Peer-owned doc lines to update to close the recorded gap

`docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md` was **not edited** (peer
owned). The peer can update:

- **Lines 23–31** — add `migrations/0263_artifact_type_chart_extent.sql` to the seed migrations
  and `chart_extent` to the row fields ("Each row carries `key`, `name`, `artifact_kind`,
  `phase_code`, `plateau`, `mandatory`, `position`" at lines 30–31).
- **Lines 95–99** — the "Chart groups." paragraph: the core/extension distinction is now the
  nullable `artifact_type.chart_extent` column (`core` | `extension`, diagrams only, NULL for
  catalogues/matrices and unclassified diagrams) enforced by `artifact_type_chart_extent_check`
  (migration 0263); clear "recorded as a gap" for this distinction.
- **Line 125** (Common metadata table `Kind` row) — add a `Chart extent` row naming
  `artifact_type.chart_extent` (CHECK diagram-only `core` | `extension`, NULL allowed for
  non-diagrams and unclassified diagrams) and `validate_chart_extent`.
- **Lines 147–148** — the proof tests sentence: `architecture_artifact_type.rs` now also carries
  `the_standard_records_the_togaf_chart_extent`, `types_create_validates_the_chart_extent` and
  `the_database_refuses_an_invalid_chart_extent`.
- **Lines 159–165** (§4 recorded gaps) — optionally note that the chart core/extension gap
  recorded at lines 95–99 is closed locally by WP-EXTENT (live migration/read still pending).

## 7. Pending and not claimed

- **Pending preflight / runtime:** no local compiling cargo run was performed. The Rust tests in
  `architecture_artifact_type.rs` and the migration embedding (`crates/store/src/migrate.rs`
  ledger) await the main thread's wiring and GitHub-hosted preflight.
- **Pending live:** migration 0263 has not been applied live and no live `profile_get` / extent
  read was run; those stay live-pending under the ops/migration gate.
- **Not claimed:** no new `artifact_type` row, no change to `mandatory` flags or ADM profiles, no
  taxonomy beyond the committed Slide 58 chart and the adopted taxonomy document.
- **Main-thread wiring pending:** `crates/store/src/lib.rs` needs `pub mod artifact_type_extent;`,
  `crates/store/src/migrate.rs` needs the 0263 ledger row, and
  `docs/design/architecture/data-entities.json` needs the `artifact_type.chart_extent` column
  metadata (derived type `text`, nullable, constraint `artifact_type_chart_extent_check`).
- **Static checks (local, executed):** `bash scripts/ci/tests/arch_artifact_type_extent.sh` runs
  all three scenarios with exit 0 (`EXTENT.1` 9, `EXTENT.2` 10, `EXTENT.3` 8 negative fixtures
  refused); `rustfmt --edition 2024 --check` on the touched Rust files exits 0;
  `bash scripts/ci/early-gate.sh` exits 0; `git diff --check` exits 0.
