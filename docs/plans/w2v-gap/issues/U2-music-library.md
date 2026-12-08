## Goal

After this lands, a tenant can manage a rights-attested music library inside conveyor, attach one
track to a run, and have the compiled video duck that bed under narration, so licensed music is a
first-class tenant capability instead of a hand-placed file.

## Plan / audit source

- `docs/plans/08-W2V-GAP-REGISTER.md` (to create), row **U2 — tenant music library + audio
  bed/ducking**.
- Session input `/tmp/w2v-gap-input.md` (measured 2026-12-07), § "Unowned units this artifact set
  must specify", U2, and § "Conveyor coverage" gap 4.
- `docs/plans/05-W2V-ABSORPTION.md` — the absorption frame this unit sits in.

## Programme

| Field | Value |
|---|---|
| Tranche | 15 |
| Brief | pending #1725 |
| ADM phase/plateau | — (no ADM phase change; UI + action additions only) |
| Benefits | enabling — no direct benefit: licensed audio supply unblocks the produce/publish work measured at the T15 review |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Spec | `docs/plans/03-DELIVERY.md` § "Issue content contract" | lane/studio-tools@62dd11e2 |
| Plan | `docs/plans/08-W2V-GAP-REGISTER.md` row U2 | to create |
| Plan | `/tmp/w2v-gap-input.md` § U2 (session input, measured 2026-12-07) | measured |
| Code | `apps/media/src/ffmpeg/compile.rs` — no music/audio-bed field at this baseline | lane/studio-tools@62dd11e2 |
| Code | `apps/media/contract/video_compiler_service/openapi.lock.json:731` request `music` | lane/studio-tools@62dd11e2 |
| Code | `apps/media/contract/video_compiler_service/openapi.lock.json:1832` `MusicBed` duck knobs | lane/studio-tools@62dd11e2 |
| Code | `apps/media/src/contract.rs` media action contract | lane/studio-tools@62dd11e2 |
| Code | `apps/web/src/status.rs` action-name list (no `media.music`) | lane/studio-tools@62dd11e2 |
| Code | `apps/web/src/screens/studio/shell.rs` action panes (no music pane) | lane/studio-tools@62dd11e2 |
| Registry | `actions.json`, `served-spec.lock.json`, `parity_http_mcp` and the design-pack index (the action-addition mirrors named by the DoD) | to edit |
| Issue | #1725 | open |
| Issue | #1749 | open |
| Issue | #1802 | open |
| Test | `apps/media/tests/music_library.rs` | to create |
| Test | `apps/media/src/ffmpeg/music.rs::tests` | to create |

## Baseline

- Code baseline: `origin/main@e76813ff05`, measured 2026-12-07; the lane-measured files are cited as `lane/studio-tools@62dd11e2915572eda48955234b52cdb76341f503`.
- Docs: `docs/plans/08-W2V-GAP-REGISTER.md` is to create; the session input `/tmp/w2v-gap-input.md`
  is not a tracked blob and is dated 2026-12-07.

## Current state (measured)

| Part | State | Evidence |
|---|---|---|
| P1 tenant music library CRUD with rights attestation | ABSENT | no `media.music` action in `apps/web/src/status.rs` and no music pane in `apps/web/src/screens/studio/shell.rs`; no library table under `apps/` |
| P2 attach a track to a run | ABSENT | no attach action; `apps/media/src/ffmpeg/compile.rs` carries no music/audio-bed field at this baseline |
| P3 ducking in compile | ABSENT (conveyor wiring) | the downstream schema already defines `music_bed` and duck knobs at `apps/media/contract/video_compiler_service/openapi.lock.json:731` and `:1832`; the conveyor action does not forward a bed or its attribution |

## User story

As a tenant producing a video, I want to register rights-attested music tracks, attach one to a run, and have it ducked under narration at compile, so that I can ship a licensed audio bed without leaving the tenant boundary or hand-editing media.

## Parts and acceptance criteria

### P1 — Tenant music library with rights attestation

`08-W2V-GAP-REGISTER.md` U2 · input § U2.
Requirement: tenant-scoped CRUD for music assets where creation requires a recorded rights
attestation, and cross-tenant access is impossible.

```gherkin
Feature: Tenant music library

  @verify=P1.1
  Scenario: A track is registered with a rights attestation
    Given a tenant operator with a music file and a signed rights attestation
    When the operator registers the track
    Then the library row records the asset, the attestation text and the acting user
    And the track is listed only for that tenant

  @verify=P1.2
  Scenario: Registration without an attestation is refused
    Given a tenant operator with a music file and no rights attestation
    When the operator registers the track
    Then the action returns a typed refusal naming the missing attestation
    And no library row is written
```

Verify: `apps/media/tests/music_library.rs::register_requires_attestation` (to create) — P1.1
Verify: `apps/media/tests/music_library.rs::cross_tenant_read_is_denied` (to create) — P1.2

### P2 — Attach a track to a run

`08-W2V-GAP-REGISTER.md` U2 · input § U2.
Requirement: attach exactly one library track to a run, recording provenance so the compile request
can carry the tenant's own attested asset.

```gherkin
Feature: Attach a music track to a run

  @verify=P2.1
  Scenario: An attested track is attached to a run
    Given a run in a tenant that owns an attested music track
    When the operator attaches that track to the run
    Then the run records the track id and the attestation that authorised it

  @verify=P2.2
  Scenario: A track from another tenant cannot be attached
    Given a track owned by a different tenant
    When the operator attaches it to this tenant's run
    Then the action returns a typed not-found refusal
    And the run's music setting is unchanged
```

Verify: `apps/media/tests/music_library.rs::attach_records_provenance` (to create) — P2.1
Verify: `apps/media/tests/music_library.rs::attach_cross_tenant_denied` (to create) — P2.2

### P3 — Audio bed and ducking in `media.compile_video`

`08-W2V-GAP-REGISTER.md` U2 · `apps/media/contract/video_compiler_service/openapi.lock.json:1832`.
Requirement: forward the attached bed to the compiler and expose the duck result, using the
downstream `MusicBed` schema rather than re-implementing audio DSP.

```gherkin
Feature: Ducked music bed in the compiled video

  @verify=P3.1
  Scenario: The attached bed is ducked under narration
    Given a run with an attached attested track and narration
    When media.compile_video compiles the video
    Then the compile request carries the bed and its duck settings
    And the measured bed level under narration is below its resting level

  @verify=P3.2
  Scenario: A run without music compiles unchanged
    Given a run with no attached track
    When media.compile_video compiles the video
    Then the compile request carries no music bed
    And the output matches the baseline compiler's output for that run
```

Verify: `apps/media/src/ffmpeg/music.rs::tests::bed_ducks_under_narration` (to create) — P3.1
Verify: `apps/media/src/ffmpeg/music.rs::tests::absent_bed_leaves_request_unchanged` (to create) — P3.2

## Dependencies

| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #1725 | supplies the governing brief (`pending #1725`) and the produce.* surface; no file overlap | open |
| related | #1749 | the multi-track editor owns timeline editing; this bed spans the whole video and touches no editor file | open |
| related | #1802 | authenticated browser recording is a separate capture unit; no shared file | open |
| related | #1804 | ducking levels are keyed to the narration/VO track that #1804 delivers; no shared file (the bed is applied in compile) | open |

## Definition of ready

- [ ] **Independent** — lands in a new music module, a migration, the media action contract and tests; the only cross-unit edges are `related` (#1725, #1749, #1802), so no file or ordering is shared.
- [ ] **Negotiable** — the outcome (attested library, attach, ducked bed) is fixed; attestation fields, storage location and the duck defaults are settled at delivery.
- [ ] **Valuable** — removes gap U2 in the W2V gap register: there is no tenant music action and the conveyor compile forwards no bed, so licensed music cannot ship.
- [ ] **Estimable** — baseline `lane/studio-tools@62dd11e2` (2026-12-07); files named: `apps/media/src/contract.rs`, `apps/web/src/status.rs`, `apps/web/src/screens/studio/shell.rs`, plus a music module, migration and tests to create.
- [ ] **Small** — one music capability in three sequenced parts and six scenarios; one new action family (`media.music`) plus compile-request fields.
- [ ] **Testable** — six scenarios `@verify=P1.1`–`P3.2`; each names a test at a `to create` path, and every part carries a `Verify:` line.
- [ ] Baseline named and the plan/audit source recorded (gap register to create; input dated).
- [ ] Every spec/plan/code/test reference resolves at its ref; every `#N` resolves open.
- [ ] Dependencies complete, typed and cited; no `Blocker:` line because nothing blocks start.
- [ ] One-PR scope; file-disjoint from the editor (#1749), recording (#1802) and produce.* (#1725) units.
- [ ] Scope corrections applied (no old-system shutdown/parity, no 348-flow retirement, no old-ledger import, no 218-item parity).

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `@verify=P1.1` | to fill | `apps/media/tests/music_library.rs::register_requires_attestation` |
| `@verify=P1.2` | to fill | `apps/media/tests/music_library.rs::cross_tenant_read_is_denied` |
| `@verify=P2.1` | to fill | `apps/media/tests/music_library.rs::attach_records_provenance` |
| `@verify=P2.2` | to fill | `apps/media/tests/music_library.rs::attach_cross_tenant_denied` |
| `@verify=P3.1` | to fill | `apps/media/src/ffmpeg/music.rs::tests::bed_ducks_under_narration` |
| `@verify=P3.2` | to fill | `apps/media/src/ffmpeg/music.rs::tests::absent_bed_leaves_request_unchanged` |

- [ ] Every scenario passes at the PR head; this table carries one row per scenario.
- [ ] Repo gate green at the exact head (`preflight.yml` compile/lint; the PR's `ci-public` final).
- [ ] Tests added per part; none skipped; the migration/ledger and `--check-lock` are handled.
- [ ] Action addition mirrors updated and run locally: `actions.json`, `served-spec.lock.json`,
      `parity_http_mcp`, the design-pack index — named in the acceptance before the PR.
- [ ] Live ducked-render recorded after deployment; every CARRIED-BY part re-checked on merged main.
- [ ] One PR `Closes #N` merged; issue closed; branch deleted.

## Out of scope

- The multi-track timeline editor (trim/split/ripple/undo) — owned by #1749.
- Authenticated browser recording — owned by #1802.
- Estate internals of produce.* and provider slots — #1725.
- Per-shot music restarts, general audio mixing beyond the bed, and YouTube publish.
- Old-system shutdown/parity, 348-flow retirement, old-ledger import, 218-item parity.

## Deployment prerequisite

Yes for the live ducked-render scenario (P3.1 against the deployed media service); construction and
unit tests are not blocked. Deployment evidence is recorded at close.

## Open questions

| # | Question | Owner | Default |
|---|---|---|---|
| 1 | What rights-attestation fields are mandatory (licence text, expiry, territory)? | product | attestation text plus acting user; no legal claim inferred |
| 2 | Where is the audio asset stored: per-tenant MinIO prefix or the document store? | delivery | per-tenant MinIO prefix |
| 3 | Are the downstream duck defaults adopted unchanged? | delivery | yes, `MusicBed` defaults from the compiler schema |

## Evidence at completion

| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| `@verify=P1.1` | `apps/media/tests/music_library.rs::register_requires_attestation` | to fill | to fill |
| `@verify=P1.2` | `apps/media/tests/music_library.rs::cross_tenant_read_is_denied` | to fill | to fill |
| `@verify=P2.1` | `apps/media/tests/music_library.rs::attach_records_provenance` | to fill | to fill |
| `@verify=P2.2` | `apps/media/tests/music_library.rs::attach_cross_tenant_denied` | to fill | to fill |
| `@verify=P3.1` | `apps/media/src/ffmpeg/music.rs::tests::bed_ducks_under_narration` | to fill | to fill |
| `@verify=P3.2` | `apps/media/src/ffmpeg/music.rs::tests::absent_bed_leaves_request_unchanged` | to fill | to fill |
