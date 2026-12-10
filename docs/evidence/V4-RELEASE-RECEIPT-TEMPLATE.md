# V4 release receipt — template

Copy this file to `docs/evidence/release-<sha>.md` **only once the release path has deployed that
revision** and each probe has been re-run there (issue #2115; V4 in
`docs/evidence/2026-11-10-plan-audit.md` §V4). A merge, a green CI run and an earlier receipt are
not deployment evidence. An unfilled template is refused by the checker by design.

The checker is `bash scripts/ci/tests/release_receipts.sh` (REL.2). It reads exactly the fields
below; prose may change, a field line may not.

1. **One deployed revision.** Exactly one line carrying `deployed_revision` — the earlier
   receipt's `CONVEYOR_GIT_SHA` field name is accepted as an alias — with one 12- or
   40-character hex sha. Two distinct revisions on such lines are refused. The expected revision
   comes from `CONVEYOR_GIT_SHA` or `--revision`; comparison is by 12-character prefix.
2. **Eight probe receipts.** One line per id below, literally `probe:<id>`, carrying a
   `receipt:` value that is not a placeholder (empty, `TBD`, `TODO`, `PENDING` and `<...>` are
   refused). The value is everything after the last `receipt:` on that line, so put it last.
3. **Rollback duration.** `duration_min: <integer>` somewhere in the receipt; more than 15 is
   refused. Put it on the `probe:rollback-drill` line.

The identity table and the executed-test-counts table are required by V4 but are not parsed by
the checker.

## Release identity

| Field | Value |
|---|---|
| `deployed_revision` | `<12- or 40-character sha>` |
| Image digest | `<ghcr.io/nonagenticai/conveyor@sha256:… that the deployed pod runs>` |
| Toolchain | `<rust-toolchain.toml version — must equal the Dockerfile ARG RUST_TOOLCHAIN>` |
| CI run at that revision | `<run id> — conclusion` |
| Deployed pods / started | `<pod names / timestamps / ready counts>` |
| Public base | `https://conveyor.nonagentic.ai` |

## Executed test counts — the revision's own main run

| Command | Count |
|---|---|
| `cargo nextest run` | `<tests run / passed>` |
| `cargo test --doc` | `<passed>` |
| served-spec lock check | `<result>` |

## Probe receipts — all eight required

Each row needs its `probe:<id>` token and a real `receipt:` value (a path, run id or transcript
in this repository or the CI run). `result:` records PASS/FAIL; a FAIL row still leaves the
receipt incomplete for go-live.

- [ ] `probe:live-native-acceptance` — result: `<PASS|FAIL>` — receipt: `<native acceptance run id / transcript for fresh tenant → approval → resume → terminal, cancel, restart>`
- [ ] `probe:health-auth` — result: `<PASS|FAIL>` — receipt: `<transcripts for /health, /health/ready and the auth probes>`
- [ ] `probe:andon` — result: `<PASS|FAIL>` — receipt: `<andon action probe receipts>`
- [ ] `probe:coexistence` — result: `<PASS|FAIL>` — receipt: `<distinct identities, routes, registrations and data ownership verified; no old-service deletion gate>`
- [ ] `probe:rollback-drill` — result: `<PASS|FAIL>` — duration_min: `<integer, at most 15>` — receipt: `<rollback drill transcript and measured duration>`
- [ ] `probe:search-eval` — result: `<PASS|FAIL>` — receipt: `<the ignored search_eval run receipt>`
- [ ] `probe:per-revision-self-test` — result: `<PASS|FAIL>` — receipt: `<acceptance self-test receipt at this revision; the workflow is not a merge gate>`
- [ ] `probe:agent-app-importer` — result: `<PASS|FAIL>` — receipt: `<deployed agent-app task and agent importer check (S14's gate)>`

## Check the receipt

```bash
bash scripts/ci/tests/release_receipts.sh --self-test
CONVEYOR_GIT_SHA=<deployed sha> bash scripts/ci/tests/release_receipts.sh
# or: bash scripts/ci/tests/release_receipts.sh --revision <deployed sha> docs/evidence/release-<sha>.md
```

The default target is the newest `docs/evidence/release-*.md`. The precedent
`docs/evidence/release-a58a34898f8f.md` predates the eight-probe rule and is refused by it; it is
not rewritten to pass.
