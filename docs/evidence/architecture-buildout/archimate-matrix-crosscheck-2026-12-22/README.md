# ArchiMate 3.2 relationship-legality matrix — independent cross-check (2026-12-22)

Status: **PASS — 0 mismatches** (61 concepts, 11 relationship kinds, 671 rows, 11,443 allowed
triples; 0 missing in Rust, 0 extra in Rust). Offline-replayable evidence package for the recorded
debt item "independent cross-check of the 11,443-triple matrix transcription against the external
registry" (`TOGAF-ARCHIMATE-GAP-INVENTORY.md` §5 item 3 / `STATE` debt). This package does not edit
`TOGAF-ARCHIMATE-GAP-INVENTORY.md`, `STATE.md` or any Rust source; the main thread owns those.

## 1. Purpose

The profile at `crates/domain/src/profile/archimate.rs` transcribes the ArchiMate 3.2
relationship-legality matrix from the local read-only registry source
`requirements_management/src/data/archimate/3.2/registry.json` (ruleset
`archimate-3.2/archi-5.10.0`) into `MATRIX_TARGETS` (61 target kinds) and
`RELATIONSHIP_MATRIX` (671 `(source_kind, relationship_kind, target_bitset)` rows) behind
`relationship_allowed()`. This package independently re-parses both representations, compares the
full sets of allowed `(source_kind, relationship_kind, target_kind)` triples in both directions,
and commits a compact deterministic registry snapshot plus an offline replay checker and harness
scenarios so a future change can re-prove the comparison without the external source file.

## 2. Sources and provenance

| Item | Value |
|---|---|
| Registry source (read-only, outside worktree) | `requirements_management/src/data/archimate/3.2/registry.json` (sibling repository checkout on the build host; not part of this repository) |
| Registry source sha256 | `8f4494b06d92ce480442bff506d8e08ecbe2a71bc62325cef350c12f758f0499` |
| Registry source size | 329,799 bytes |
| `ruleset_id` | `archimate-3.2/archi-5.10.0` |
| `language` / `language_version` | `archimate` / `3.2` |
| Upstream reference | tool `Archi`, version `5.10.0`, tag `release_5.10.0`, commit `f757b06d5f75b5565786bb0679c75450cc3a577f` |
| Upstream file hashes in `reference.files` | `ArchimateModelUtils.java` `fe5201aa3f0cf3b58523282fae19b8da18f85d7fd5901ef5d0cdcd72d0320217`; `LICENSE.txt` `428f4272e912bbc3809052990c5ba1089b06382dab6e6d6a71670789bfc9bcff`; `relationships-keys.xml` `19d86924efc3364d26c162fe4e6643f37fd9493a0effc80ce5e2aa648fb6803e`; `relationships.xml` `82cc8d11b174f3edf700fc8d6e3e061d4d9d8e65e5ec0f3c323d94f98a2681e7`; `viewpoints.xml` `a101699683fe7a92e4f62d6a389712a92fe2792fe36cb2a0614815aca21211c8` |
| Snapshot file | `docs/evidence/architecture-buildout/archimate-matrix-crosscheck-2026-12-22/registry-matrix.json` |
| Snapshot sha256 | `22674c1f11ce8d1566c0ea09c063085073312d0ceee2d24eed419eba2cdd8e12` |
| Snapshot size | 300,338 bytes |
| Snapshot encoding | `concepts` (61 names in registry order) and `relationship_types` (11 names in registry order); `matrix` maps `"<source>|<relationship>"` to the ordered list of allowed target kinds (concept order); only rows with at least one legal target appear; rows follow concept order then relationship-kind order; top-level keys in the fixed order shown in the file, indented 2 spaces, UTF-8, trailing newline. Only the 61 concept nodes and 11 relationship kinds are encoded; the registry's `relationship` row/column is excluded (matching the Rust profile, whose `model_relationship` endpoints are elements only). |

The snapshot was generated directly from `registry.json` with Python's `json` module and carries
`ruleset_id`, `reference`, `license_notice` (verbatim), `concepts`, `relationship_types`, `matrix`
and counts. `license_notice` travels verbatim in the snapshot:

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

1. Hashed the local `registry.json` (`sha256`, bytes) and inspected its structure: `concepts` (61),
   `relationship_types` (11), `matrix` (62 source keys = 61 concepts + `relationship`), each row
   mapping target names (61 concepts + `relationship`) to lists of relationship names. Excluding
   the `relationship` node, the registry yields 671 `(source, relationship)` rows and 11,443
   allowed triples over the 61 × 11 × 61 element grid.
2. Parsed `crates/domain/src/profile/archimate.rs` with a robust literal parser
   (`scripts/ci/check-archimate-matrix.py`): `ELEMENT_KINDS` items (61),
   `RELATIONSHIP_KINDS` items (11, each with `RelationshipRule::Matrix`), `MATRIX_TARGETS`
   strings (61), and every non-comment line of `RELATIONSHIP_MATRIX` as
   `("source", "relationship", 0x…|decimal)`; rejects unparseable lines, duplicate rows, duplicate
   kinds and bits above `MATRIX_TARGETS`. Decodes each mask into target triples.
3. Compared concept names and order, relationship names and order, row sets, and the full triple
   sets in both directions (snapshot \ Rust and Rust \ snapshot); re-implemented
   `relationship_allowed` from the parsed Rust matrix and compared it with the snapshot at every
   cell of the 61 × 11 × 61 grid (40,931 cells); checked that `relationship_allowed`'s Rust body
   resolves the target bit via `MATRIX_TARGETS` and scans `RELATIONSHIP_MATRIX` testing
   `(mask >> bit) & 1 == 1`.
4. Committed the compact snapshot and wrote the offline replay checker
   `scripts/ci/check-archimate-matrix.py` and harness `scripts/ci/tests/archimate_matrix_crosscheck.sh`
   (`ARCHMTX.1`, `ARCHMTX.2`). The replay reads only the committed snapshot and source; no
   network, clock, database or cargo compile.

## 4. Counts and mismatch table

| Measure | Expected | Registry source | Snapshot | Rust `archimate.rs` | Result |
|---|---:|---:|---:|---:|---|
| Concepts / element kinds | 61 | 61 | 61 | 61 (`ELEMENT_KINDS`; `MATRIX_TARGETS` 61) | PASS |
| Relationship kinds | 11 | 11 | 11 | 11 (`RELATIONSHIP_KINDS`, all `RelationshipRule::Matrix`) | PASS |
| Matrix rows with >=1 target | 671 | 671 | 671 | 671 (0 duplicate rows) | PASS |
| Allowed triples over 61 × 11 × 61 grid | 11,443 | 11,443 | 11,443 | 11,443 | PASS |
| Triples missing in Rust | 0 | — | — | — | **0** |
| Triples extra in Rust | 0 | — | — | — | **0** |
| Matrix row-set differences | 0 | — | — | — | **0** |
| Re-implemented predicate vs snapshot (40,931 cells) | 0 | — | — | — | **0** |
| Duplicate rows / bits above bit 60 | 0 | — | — | — | **0** |

Mismatch table: **no mismatches were found** (all cell counts are 0); no edits to `archimate.rs`
were needed or made.

### Name/order comparison (informational, not a legality mismatch)

- **Concept names**: identical 61-name set in registry, snapshot and `ELEMENT_KINDS`.
  `ELEMENT_KINDS` is ordered by layer (Business 13, Application 9, Technology 13, Physical 4,
  Strategy 4, Motivation 10, Implementation 5, Composite 3), so its order differs from the
  registry's concept order (which starts `resource, capability, value_stream,
  course_of_action, …`). `MATRIX_TARGETS` matches the registry concept names **and order**
  exactly (61/61 at index level).
- **Relationship names**: identical 11-name set in registry, snapshot and `RELATIONSHIP_KINDS`.
  The order differs: `archimate.rs` lists `composition, aggregation, assignment, realization,
  serving, access, influence, triggering, flow, specialization, association`; the registry lists
  `access, composition, flow, aggregation, assignment, influence, association, realization,
  specialization, triggering, serving`. Legality is keyed by name and the triple sets are equal
  (11,443/11,443), so the order difference does not change any allowed or refused triple.
- The replay checker asserts name-set equality for `ELEMENT_KINDS` / `RELATIONSHIP_KINDS` and
  exact name+order equality for `MATRIX_TARGETS`; the order differences above are recorded, not
  treated as failures.

## 5. External fetch attempt (one attempt only)

One optional attempt was made to fetch an external Archi relationship source over the network
(`curl -sS -L --max-time 15 -o /tmp/archi-rel-probe-<pid>.xml -w 'http_code=%{http_code} size=%{size_download} url=%{url_effective}\n'`):

| Field | Value |
|---|---|
| URL attempted | `https://raw.githubusercontent.com/archimatetool/archi/release_5.10.0/com.archimatetool.model/src/com.archimatetool/model/relationships.xml` |
| Result | **HTTP 404** (network reachable; the guessed path does not exist in the upstream tree) |
| curl exit code | 0 |
| Response size | 14 bytes (`404: Not Found`) |
| Response sha256 | `d5558cd419c8d46bdc958064cb97f963d1ea793866414c025906ec15033512ed` (hash of the 404 body, not of `relationships.xml`) |

No retry was made (one-attempt limit); no file was downloaded into the repository and no large
file was fetched. Consequently the upstream `relationships.xml` was **not** independently fetched
or compared in this package.

## 6. Limitations — what this proves and does not prove

- **Proves**: the committed snapshot, derived directly from the local
  `requirements_management/src/data/archimate/3.2/registry.json` (`archimate-3.2/archi-5.10.0`,
  sha256 `8f4494b0…`), and the transcribed `RELATIONSHIP_MATRIX` / `MATRIX_TARGETS` in
  `crates/domain/src/profile/archimate.rs` agree on all 671 rows, all 61 concepts, all 11
  relationships and all 11,443 allowed triples (0 missing, 0 extra), and that the snapshot carries
  the registry's verbatim license notice. This can be replayed offline without the external
  source file.
- **Does not prove**: that the local `registry.json` copy itself matches the live Open Group /
  Archi upstream. The source is the local copy, not the live registry page; the upstream file
  hashes in `reference.files` were not re-verified offline, and the single external fetch attempt
  returned 404. A transcription error present identically in the local registry and in the
  snapshot would not be detected here; snapshot and Rust were compared via separate parsers, so
  a Rust-only transcription defect is caught.
- **Scope**: only the 61 concept elements and 11 relationship kinds are covered; the registry's
  `relationship` row/column (relationships on relationships) is intentionally out of scope,
  matching the Rust profile's element-only endpoints. The checker verifies the matrix dispatch
  source of `relationship_allowed` and its decoded predicate at every grid cell; it does not
  compile or execute Rust (Rust tests/preflight own the runtime/validator wiring).

## 7. Commands run and results (2026-12-22, worktree `lane/architecture-buildout` on the tree at `b6d109b07c`; these evidence files were committed in `4e7f26ad97`, whose parent is `b6d109b07c`)

| Command | Exit code | Result |
|---|---:|---|
| `python3 -I scripts/ci/check-archimate-matrix.py` | 0 | `ok: archimate-matrix concepts=61 relationships=11 rows=671 allowed_triples=11443 mismatches=0 ruleset=archimate-3.2/archi-5.10.0` |
| `python3 -I scripts/ci/check-archimate-matrix.py --self-test` | 0 | baseline passes; removed-triple and added-triple temp snapshot fixtures rejected with rc=1 (`ok: self-test archimate matrix checker is not vacuous`) |
| `bash scripts/ci/tests/archimate_matrix_crosscheck.sh ARCHMTX.1` | 0 | `ok: ARCHMTX.1 archimate matrix crosscheck scenario passed` |
| `bash scripts/ci/tests/archimate_matrix_crosscheck.sh ARCHMTX.2` | 0 | `ok: ARCHMTX.2 archimate matrix crosscheck scenario passed` (removed and added triple fixtures both fail the checker with exit 1) |
| `bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.2` | 0 | `ok: ARCHPROF.2 archimate profile full scenario passed` (untouched) |
| `bash scripts/ci/early-gate.sh` | 0 | `ok: shell syntax (37 scripts)`, `ok: python syntax (184 files)`, `ok: workflow lint (22 workflows)`, all fixtures OK, `early-gate: OK` |
| `git diff --check` | 0 | clean (no whitespace errors; untracked new files are outside the index — `bash -n scripts/ci/tests/archimate_matrix_crosscheck.sh` also passed) |

Captured command output is in `verification-results.txt` in this directory. `python3 -I` (isolated
mode) was used throughout; the checker and harness use only the Python standard library and make
no network calls.

## 8. Files in this package

- `docs/evidence/architecture-buildout/archimate-matrix-crosscheck-2026-12-22/README.md` — this report.
- `docs/evidence/architecture-buildout/archimate-matrix-crosscheck-2026-12-22/registry-matrix.json` — committed compact snapshot (license notice verbatim; sha256 `22674c1f…`).
- `docs/evidence/architecture-buildout/archimate-matrix-crosscheck-2026-12-22/verification-results.txt` — exact commands, captured outputs and exit codes.
- `scripts/ci/check-archimate-matrix.py` — offline replay checker (`--snapshot`, `--rs`, `--self-test`).
- `scripts/ci/tests/archimate_matrix_crosscheck.sh` — harness scenarios `ARCHMTX.1` (positive) and `ARCHMTX.2` (negative fixtures).
