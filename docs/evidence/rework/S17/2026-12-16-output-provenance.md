# S17 — published output provenance audit (2026-12-16)

Unit #2882, P2. Measured against the fresh snapshot bundle installed from
`refs/heads/design-pack-data` (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
2026-12-16T14:38:59.448137+00:00, 19 data files and 2,168 docs pages verified against
`docs/design/data/manifest.json`).

## Measured

- The index `docs/design/docs/outputs.js` carries **34** outputs for project S17
  (`01a1d039-0d30-794f-bd53-c72986b18e60`), including two `closure-review` outputs.
- Every one of the 34 carries a recorded `provenance.gate` id (34/34), `owner = georgiedekker`,
  `status = active`, `version = 1`, and a document `hash`. No page renders `Gate unrecorded`.
- Every one of the 34 carries `provenance.commit = null`; the rendered pages carry
  `data-provenance-commit="unrecorded"` and render "Rendered from unrecorded". This is the
  shared output-provenance gap: the commit-provenance mechanism (#2918, commit `848d2c7fea`)
  is not on this batch branch and the published data ref has not been republished with commit
  values.
- No S17 page contains a placeholder token (`TODO`, `TBD`, `FIXME`, `PLACEHOLDER`,
  `COMING SOON`) and none is thin: the smallest prose body is 2,333 characters; the two
  545/559-character pages are rendered-SVG figure pages.
- Seven of the 34 outputs carry a "retrospective" title (five 2026-11-27 rework documents, the
  2026-11-29 project brief and the issue #1485 dossier). Their bodies are substantive authored
  documents (2,333–9,582 characters), not placeholders; they record the tranche-5 retrospective
  rework and are not by themselves a P2 failure beyond the commit gap.
- `node docs/design/scripts/check-outputs.cjs` exits 0: `2167 page(s) and the index agree`.
  On this branch the script predates #2918's `--require-provenance` strict mode.

## Verdict

P2 is **not yet passing** solely because `provenance.commit` is unrecorded on all 34 outputs;
gate, owner and body content are sound. The fix belongs to the shared output-provenance
mechanism (#2918 / batch branch) and the data-ref republish; this unit does not edit shared
pack, script or data files.
