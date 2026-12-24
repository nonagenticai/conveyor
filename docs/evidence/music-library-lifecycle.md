# The tenant music library's whole lifecycle — unit #2434 evidence

Branch `issue/2434-music-library`; claim baseline `origin/main@08a4d91c1a` (measured 2026-12-14),
merged through `origin/main@cd8a5c8fe4` (2026-12-15, including wave 7 `#2395`, conversations
`#2572` and `#2649`). Behaviour source:
`w2v_orchestrator@7826376` `src/api/routes/tenancy/music.py`,
`src/api/schemas/tenant_music.py` and `src/services/tenant_sound_library.py`. Scenario ids
`MUS.P1.1`–`MUS.P3.3` in the unit issue.

## The gap, measured

At the claim head the music family was `music.register|list|attach` only: a track had to be
pre-stored as a document and registered by id (no byte intake, container sniff, duration, size
cap, category or slug), there was no way to change a track under a fresh attestation, no way to
retire one, and no way to audition its bytes. `music.list` returned `{tracks}` with no category,
description or limits, and `migrations/0155_music_track.sql` had none of those columns.

## The change

- **`migrations/0213_music_library_lifecycle.sql`** (forward-only, expand-only; renumbered from
  0181 over #2416's `0181_narration.sql` at the 2026-12-14 merge, from 0182 over main's
  `0182_schedule_identity.sql`–`0185_tool_retirement.sql` and from 0186 over main's
  `0186_conversation_external.sql` at the 2026-12-15 merges) adds to
  `music_track`: `sound_id`, `category` (default `music`, CHECK in the four w2v categories),
  `description` (≤500), `content_type`, `format`, `duration_s`, `byte_len`,
  `rights_attested_by`, `updated_at`, `retired_at`; a unique `(tenant_id, sound_id)` index (NULL
  admits the prior release's inserts); and a backfill of the legacy rows from their document's
  meta (sound id `tenant_<row id hex>`, content type, byte length, attestor = registrant). The
  backfill lifts FORCE RLS for the statement and restores it (the 0042/0118 pattern). The
  `music_attachment` row and its snapshot semantics are untouched.
- **`crates/store/src/music.rs`** — the row/new-track structs carry the new columns; the list and
  get reads are live-only (`retired_at IS NULL`); the attachment join still resolves a retired
  track (the run's pinned claim keeps rendering); new `music_track_sound_id_taken_tx`,
  `music_track_update_tx` and `music_track_retire_tx`.
- **`crates/actions/src/music.rs`** — four new actions on the existing family:
  - `music.upload` (write, 201): validates title/category/description/attestation, base64-decodes
    the bytes, enforces the 10 MiB cap, **sniffs** mp3/wav/ogg/flac from the magic bytes
    (`sniff_audio_format`, the w2v rule), measures the duration with pure-Rust parsers
    (WAV RIFF/fmt/data, FLAC STREAMINFO, Ogg Vorbis/Opus granule, MPEG frame walk), stores the
    document through the one `create_from_bytes` path and creates the track with
    `rights_attested_by = caller`. Refusals are typed on their field and write nothing
    (`attestation`, `category`, `description`, `title`, `slug`, `content_base64`
    `unsupported_audio`/`undecodable_audio`/`too_large`); a taken `sound_id` (including a retired
    row's) is a 409.
  - `music.update`: changes category/description/attestation, requires a fresh non-empty
    attestation, records the caller as `rights_attested_by`, leaves the run's snapshot intact.
  - `music.delete`: soft-retires the track (`retired_at`); `music.list` stops offering it at
    once; an existing attachment's join still resolves the row and its snapshot; a foreign id
    reads exactly as a missing id (404 `not_found`).
  - `music.content` (read): tenant-gated audition of a live track's bytes, base64 with the
    sniffed content type and an optional HTTP-style `range` (`bytes=start-end`, `bytes=start-`,
    `bytes=-suffix`); an out-of-range ask is a 416; foreign and missing ids are the same 404.
  - `music.list` now carries `limits` (`max_bytes`, `max_description_length`, the four
    categories, the four containers with extension/content type, `max_duration_s: null`); every
    track carries one category and a `tenant_`-prefixed `sound_id` (a tenant id can never shadow
    a built-in catalogue id). `music.register` fills the new columns (category `music`, a
    `tenant_` sound id, the document's content type/byte length) and `music.attach` refuses a
    retired track for a new pick.
- **`crates/actions/src/documents/{mod,actions}.rs`** — `audio/ogg` and `audio/flac` join the
  document allowlist with their magic-byte checks (`OggS`, `fLaC`), so the sniffed containers can
  be stored through the one document path.
- **`crates/actions/tests/music_library.rs`** — nine new tests, one per scenario, each tagged
  with its `@verify=MUS.*` id; real container fixtures for all four formats.
- **Mirrors** — `registry` EXPECTED 957 (910 internal + 47 external) and the API count, the
  parity samples, `docs/design/data/actions.json` (all by
  `scripts/check-registry-invariants.py --root . --write`), `served-spec.lock.json`
  (regenerated from the merged binary built on m1, 991 operations, verified by its openapi
  containing `music.upload|update|delete|content` and `conversations.import_turns|upsert`),
  `docs/evidence/claims.json` (four music rows: the three writes bound in
  `scripts/claims/write-bindings.json`, `music.content` in
  `scripts/claims/action-residuals.json` class `intake`; 3377 observations),
  `docs/evidence/walk-census.json` + `apps/walk/data/world.json` (re-frozen 957 actions), and
  four `plan` rows in `docs/evidence/walk-exemptions.json` (web-first: the Studio Music pane;
  the walk renders no media station yet).
- **`crates/store/src/migrate.rs`** — the embedded-migration ledger carries `(181, "narration")`
  and the merged main entries `(182, "schedule identity")`, `(183, "project dependency
  backfill")`, `(184, "worker heartbeat")`, `(185, "tool retirement")`, `(186, "conversation
  external")` and `(187, "music library lifecycle")` (renumbered from 0181 and 0186 at the
  2026-12-14/15 merges, header updated).

## Acceptance routes (scenario attestation)

The issue body's `Verify:` lines carry one `path::test` target per scenario, inside the
scenario:

- `MUS.P1.1` → `crates/actions/tests/music_library.rs::upload_attested_track`
- `MUS.P1.2` → `crates/actions/tests/music_library.rs::upload_without_attestation_refused`
- `MUS.P1.3` → `crates/actions/tests/music_library.rs::upload_bad_audio_refused`
- `MUS.P2.1` → `crates/actions/tests/music_library.rs::update_attested_change`
- `MUS.P2.2` → `crates/actions/tests/music_library.rs::update_without_attestation_refused`
- `MUS.P2.3` → `crates/actions/tests/music_library.rs::delete_retires_track_keeps_attach`
- `MUS.P3.1` → `crates/actions/tests/music_library.rs::content_audition_tenant_gated`
- `MUS.P3.2` → `crates/actions/tests/music_library.rs::list_categories_and_limits`
- `MUS.P3.3` → `crates/actions/tests/music_library.rs::manifest_committed_writes_only`

## Verification

Measured at the merged head `5f7223faf7` (the lock is regenerated from the merged binary built
from that tree on m1, 991 operations; the evidence commit follows):

- `python3 scripts/check-registry-invariants.py --repo . --quiet` — 957 actions consistent
  across EXPECTED, the API count, the parity samples and the actions dump.
- `python3 scripts/check-migration-ledger.py --check` — 184 migrations match the ledger.
- `python3 -I scripts/claims/action-residuals.py --check` — 193 named, exact and complete.
- `python3 scripts/verify-claims.py --writes --bindings scripts/claims/write-bindings.json` —
  511 writes (write 455, destructive 41, spend 15), bound 478, residual 33, unbound 0, every
  target resolves; `python3 -I scripts/claims/generate-write-bindings.py --check` — 474
  bindings and 35 residuals reproduce from the test tree; `python3 -I scripts/verify-claims.py
  --check` — 3377 observations with 0 awaiting intake; `python3 -I
  scripts/ci/tests/test_verify_claims.py` — 46 tests OK.
- `python3 scripts/build-walk-coverage.py --check --game` — routes 71, actions 957, gaps 0;
  `python3 -I scripts/ci/walk-grounding-check.py --routes --record
  docs/evidence/walk-census.json` — 71 routes grounded.
- `bash scripts/ci/served-spec-lock.sh --binary <m1 build> --lock /tmp/lock-2434.json --write`
  — 991 operations (music family 7, conversations 2).
- Earlier green preflight at `fe18e9b1d1` (run `49480954527`, fmt + clippy `--all-targets -D
  warnings`), `bfb65740f6` (`49465176768`) and `50d39572eb` (`49478794361`); the `conveyor-actions`
  `music_library` suite carries 15 tests (6 existing + 9 new), one per scenario, run by the
  local gate and the PR's CI at the head.

| Scenario | Result |
|---|---|
| MUS.P1.1 | PASS — attested upload registers a categorized track; all four containers sniffed and measured |
| MUS.P1.2 | PASS — empty attestation refused on the field, no document or track written |
| MUS.P1.3 | PASS — non-audio and over-cap bytes refused naming `content_base64`, no row/document |
| MUS.P2.1 | PASS — attested category/description/claim change; run's attachment snapshot unchanged |
| MUS.P2.2 | PASS — change without an attestation refused on the field; category and claim unchanged |
| MUS.P2.3 | PASS — retire removes the track from the list while the attach still resolves; foreign delete = missing |
| MUS.P3.1 | PASS — whole and ranged bytes served for the tenant; foreign id = missing id |
| MUS.P3.2 | PASS — four categories, limits with size cap, description cap, containers; one category per track |
| MUS.P3.3 | PASS — manifest shows committed writes only; every catalogue id is `tenant_`-prefixed |

## Known boundaries (recorded, not hidden)

- **Rights are tenant-declared, never verified.** The row stores the claim text and its author;
  the platform never judges it (`migrations/0155_music_track.sql` posture unchanged).
- **The cap is 10 MiB, not w2v's 50 MiB default.** `music.upload` stores through the one
  document path, whose upload cap is `documents::MAX_UPLOAD_BYTES` = 10 MiB; the manifest's
  `limits.max_bytes` names that enforced figure rather than a value the server would refuse.
  A larger cap is a document-path policy change (its own unit).
- **`music.register` measures no duration.** It is the legacy attach-only entry over an
  already-stored document and keeps accepting a 44-byte header-only WAV (the existing
  `documents.create` test fixture) with `duration_s: 0.0`; the new `music.upload` path is the
  measured one. Legacy rows backfilled by 0187 also keep `duration_s: 0` (no invented figure)
  and any document-derived content type/byte length the document's meta carried.
- **A retired row is kept, not purged.** w2v purges retired rows when no run is active; conveyor
  keeps the row so an attachment pinned to it keeps resolving, and `music.list` filters it out.
  A storage-purge policy is its own unit.
- **`music.content` returns base64 inside the action envelope.** It follows `documents.download`
  (the action registry returns JSON); an HTTP byte-streaming route for the studio audio element
  is a transport concern outside this unit.
- **No w2v tenant rows were migrated and no dual-write exists.** The former w2v application
  keeps its data; conveyor's library starts from its own rows.
- **Re-categorising pins no old category.** w2v keeps a re-categorised track's previous
  category in `pinned_categories` while a run is active; conveyor's `music.update` changes the
  category at once and the attachment snapshot (claim and attestation, not category) is
  unchanged. The issue's P2 scenario requires only that the snapshot stays intact.

## Independent verdict

A fresh `validator-deep` pass at `a155070df1` confirmed the migration, action contracts, tests,
mirrors and scope and returned NO on this file's stale counts alone; the counts were corrected
in the merge commits. The final fresh pass on the head records its verdict in the PR's audit
trail.

## Non-compiling local gates

`cargo fmt --all -- --check` 0 · `cargo metadata --locked` 0 ·
`python3 scripts/check-registry-invariants.py --root . --check` 0 ·
`python3 scripts/check-migration-ledger.py --check` 0 ·
`python3 -I scripts/claims/action-residuals.py --check` 0 ·
`python3 scripts/verify-claims.py --check` 0 (3377 observations) ·
`python3 scripts/verify-claims.py --writes --bindings scripts/claims/write-bindings.json` 0 ·
`python3 -I scripts/claims/generate-write-bindings.py --check` 0 (474 bindings) ·
`python3 scripts/build-walk-coverage.py --check --game` 0 (957 actions) · `git diff --check` 0.
