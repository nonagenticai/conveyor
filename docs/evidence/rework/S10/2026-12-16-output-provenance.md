# S10 — published output provenance measured (2026-12-16)

Unit #2875, P2. Measured against the installed published data pack
`refs/heads/design-pack-data` at `e399b0e908221b11c44ce4db6040e431d34720c8`
(snapshot `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, generated
`2026-12-16T14:38:59.448137+00:00`, manifest `docs/design/data/manifest.json`) after
`bash scripts/ci/install-design-pack-data.sh refs/heads/design-pack-data`.

## Commands and measured result

- `node docs/design/scripts/check-outputs.cjs` → exit 0: `check-outputs: 2167 page(s) and
  the index agree`.
- `node docs/design/scripts/check-outputs.cjs --self-test` → exit 0:
  `check-outputs: self-test 12/12 refusals and acceptances`.
- S10 row scan over `docs/design/docs/outputs.js` (34 published outputs for project
  `01a1d039-0d2d-787e-853e-fef542ec8815`):
  - **gate**: 34 of 34 carry a non-empty `provenance.gate` and the page's
    `data-provenance-gate` matches the index; no page renders `Gate unrecorded`.
  - **owner**: 34 of 34 carry owner `georgiedekker` (no test account).
  - **body**: 0 placeholder (`TODO`/`TBD`/`FIXME`/`PLACEHOLDER`/`COMING SOON`) pages and 0
    thin (<120 visible characters, excluding the two rendered-SVG figures) pages. The 2
    thin/TODO outputs recorded by the programme audit are not present in the current pack.
  - **retrospective**: 12 of 34 titles still name retrospective authoring (the tranche-6
    rework bulk set); their bodies are real prose, not placeholders, and re-authoring them
    is not part of this acceptance unit.
  - **commit**: **34 of 34 have `provenance.commit = null`** and every page renders
    `data-provenance-commit="unrecorded"` (`Rendered from: unrecorded`).

## Remaining P2 gap — shared pack render (outside this unit's scope)

`provenance.commit` is written by the pack renderer (`crates/pack/src/outputs.rs` reads
`CONVEYOR_GIT_SHA`); the deployed publisher that built this data ref produced no commit, so
the shared render writes null/unrecorded on every project's outputs, not only S10's. The
shared fix is unit #2918 on `origin/issue/2918-output-provenance` (`crates/pack/src/outputs.rs`,
`crates/pack/src/snapshot.rs`, `crates/pack/src/live.rs`,
`docs/design/scripts/check-outputs.cjs --require-provenance`), which records the snapshot's
resolved `git_sha` as the commit and adds the strict provenance gate. Until that fix is
merged, deployed and the data ref republished, the strict P2 clause (recorded gate **and**
commit) stays red on S10's 34 outputs; no S10-side file can repair it, and this unit does
not edit shared pack code, the publisher, or `docs/design/data/*`.

In-scope P2 state: **partial** — gate, owner, body, placeholder and thin checks pass;
recorded commit (34 of 34 missing, shared render) and retrospective re-authoring remain.
