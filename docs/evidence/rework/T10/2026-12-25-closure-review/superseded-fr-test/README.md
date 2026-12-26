# Superseded first attempt — FR Test operator identity (2026-12-25)

The first 2026-12-25 compose of the superseding T10 closure review ran
`scripts/programme-record.py` without `--actor-id`, so the admin CLI operator identity `FR Test`
was recorded as `created_by`; a test identity must not own a published output
(`scripts/verify-claims.py::classify_output_gate`; 2026-12-16 PI plan publication precedent).

The document `01a2aca5-cea0-7063-bdc5-429133672982` was published once and then unpublished
(`closure-review-unpublish.out`: `publishable: false`, `published_at: null`); the same body was
re-composed, gated and published as `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` —
document `01a2acae-17ca-741d-b85c-4dfb44eeee5e` (`../documents-get.json`, `../compose.out`,
`../publish.out`). These files are the unedited first-attempt inputs, outputs and unpublish
read-back.
