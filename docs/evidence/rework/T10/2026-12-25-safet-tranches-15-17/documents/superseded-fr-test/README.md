# Superseded first attempt — FR Test operator identity (2026-12-25)

The first 2026-12-25 compose/publish run for the five PI documents used
`scripts/programme-record.py` without `--actor-id`, so the admin CLI operator identity
`FR Test` was recorded as `created_by` (the pack's output provenance author would be the test
identity, refused by `scripts/verify-claims.py::classify_output_gate` and
`scripts/ci/tests/claims_open_owner.sh`). The 2026-12-16 PI plan publication had already recorded
the rule: a test identity must not own a published output.

The five documents were unpublished (`documents.publish` `publish: false`; an unpublish needs no
new decision — `crates/actions/src/documents/revisions.rs`), and the same bodies were re-composed,
gated and published as `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` with
`--actor-id`. The final documents and read-backs sit one directory up.

| Superseded (FR Test) | Unpublished | Final (georgiedekker) |
|---|---|---|
| `01a2aca3-62fc-70cc-904d-50bf4415d7fc` pi-plan tranche-16 | `pi-plan-tranche-16-unpublish.out` | `01a2acac-4b83-769e-9b29-365067d39f48` |
| `01a2aca3-747b-71bf-9f4f-061fb22619e8` pi-plan tranche-17 | `pi-plan-tranche-17-unpublish.out` | `01a2acac-59b4-73db-8b23-74eee9701cd1` |
| `01a2aca3-87a2-75e8-a711-ec6d48b5002a` pi-objectives tranche-15 | `pi-objectives-tranche-15-unpublish.out` | `01a2acac-6833-7222-b52f-6f1222300147` |
| `01a2aca3-95d7-76f8-a81c-1ffafa409a43` pi-objectives tranche-16 | `pi-objectives-tranche-16-unpublish.out` | `01a2acac-7637-761a-9ea3-5f2e2ba42835` |
| `01a2aca3-a75e-71ff-81f0-f00791caa26b` pi-objectives tranche-17 | `pi-objectives-tranche-17-unpublish.out` | `01a2acac-8531-7177-a018-3f6fe98ae86b` |

The unpublish read-backs show `publishable: false`, `published_at: null`. These files are the
unedited first-attempt inputs and outputs.
