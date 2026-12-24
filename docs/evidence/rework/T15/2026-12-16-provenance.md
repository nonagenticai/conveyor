# T15 — output and closure provenance (measured 2026-12-16)

Unit #2895, P2. Measured against the installed design-pack data snapshot
`refs/heads/design-pack-data` (`e399b0e908221b11c44ce4db6040e431d34720c8`,
`outputs.js` `generated_at` 2026-12-16T14:38:59Z).

## Measured state — 36 T15 outputs

- `gate`: 36 of 36 outputs carry a recorded gate id (`provenance.gate`).
- `commit`: 0 of 36 outputs carry a recorded commit — `provenance.commit` is `null` for
  every T15 output and all 36 rendered pages carry `data-provenance-commit="unrecorded"` /
  `Rendered from unrecorded`.
- `owner`: 36 of 36 carry `georgiedekker`; no test account.
- `retrospective`: 11 of 36 outputs are retrospective bulk authoring
  (`retrospective` in the title, the tranche-12 rework #526).
- `placeholder` / thin body: 0 of 36 (0 placeholder, 0 thin; 2 rendered-SVG figure pages
  excluded from the thin-body rule by construction).
- `Gate unrecorded`: 0 of 36 pages render the literal string; the page provenance block
  renders the gate id and `Rendered from unrecorded`.

`node docs/design/scripts/check-outputs.cjs` exits 0: the page(s) and the index agree (it
does not yet require recorded gate + commit provenance on this branch). The shared
mechanism that records `provenance.commit` from the snapshot manifest and enforces gate +
commit provenance in `check-outputs.cjs` is delivered by #2918
(`origin/issue/2918-output-provenance`) and is outside this unit's file-disjoint scope
(shared pack files, `docs/design/data/*` and outputs are not edited here).

## Honest P2 verdict

**FAIL (gap recorded, not passed):** every T15 output lacks a recorded commit provenance
(36/36) and 11/36 are retrospective bulk-authored outputs. P2 passes only when every output
carries a recorded gate and commit and no closure evidence relies on retrospective bulk
authoring. The live project row is reopened to `active` with this gap recorded (see
`2026-12-16-status-reopen.md`).
