# S19 — output and closure provenance (measured 2026-12-16)

Unit #2884, P2. (P1 measured the manifest red on `S19-review` independently — see
`2026-12-16-status-reopen.md`.) Measured against the installed design-pack data snapshot
`refs/heads/design-pack-data` (`e399b0e908221b11c44ce4db6040e431d34720c8`,
`outputs.js` `generated_at` 2026-12-16T14:38:59Z).

## Measured state — 35 S19 outputs

- `gate`: 35 of 35 outputs carry a recorded gate id (`provenance.gate`).
- `commit`: 0 of 35 outputs carry a recorded commit — `provenance.commit` is `null`
  for every S19 output, and all 35 rendered pages carry
  `data-provenance-commit="unrecorded"` / `Rendered from unrecorded`.
- `owner`: 35 of 35 carry `georgiedekker`; no test account.
- `retrospective`: 10 of 35 outputs are retrospective bulk authoring
  (`retrospective` in the title, the tranche-8 rework).
- `placeholder` / thin body: 0 of 35 (0 thin; 2 rendered-SVG figure pages excluded
  from the thin-body rule by construction). The lowercase noun "placeholder" appears
  once in `project-registers` prose (a risk "hidden behind a placeholder"), which is
  narrative, not a placeholder marker; no page carries a TODO/TBD/FIXME/PLACEHOLDER
  marker.
- `Gate unrecorded`: 0 of 35 pages render the literal string; the page provenance
  block renders the gate id and `Rendered from unrecorded`.

`node docs/design/scripts/check-outputs.cjs` exits 0: 2167 page(s) and the index
agree, and its `--self-test` passes. The shared `check-outputs.cjs` on this branch does
not yet require recorded gate + commit provenance and the live outputs carry no commit;
that mechanism is delivered by the shared design-pack provenance unit (#2918,
branch `origin/issue/2918-output-provenance`) and is outside this unit's
file-disjoint scope (shared pack files, `docs/design/data/*`, and outputs are
not edited here).

## Honest P2 verdict

**FAIL (gap recorded, not passed):** every S19 output lacks a recorded commit
provenance (35/35) and 10/35 are retrospective bulk-authored outputs. P2 passes
only when every output carries a recorded gate and commit and no closure
evidence relies on retrospective bulk authoring. The live project row is
reopened to `active` with this gap recorded (see
`2026-12-16-status-reopen.md`).
