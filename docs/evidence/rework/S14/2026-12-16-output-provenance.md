# S14 — published output provenance audit (2026-12-16)

Unit #2879, P2. Measured against the fresh snapshot bundle installed from
`refs/heads/design-pack-data` (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
`2026-12-16T14:38:59.448137+00:00`, 19 data files and 2,168 docs pages verified against
`docs/design/data/manifest.json`).

## Measured

- The index `docs/design/docs/outputs.js` carries **35** outputs for project S14
  (`01a1d039-0d2f-75f2-a1fb-aa95893aa206`), including two `closure-review` outputs.
- Every one of the 35 carries a recorded `provenance.gate` id (35/35), `owner = georgiedekker`,
  `status = active`, `version = 1`, and a document `hash`. No page renders `Gate unrecorded`.
- Every one of the 35 carries `provenance.commit = null`; the rendered pages carry
  `data-provenance-commit="unrecorded"` and render "Rendered from unrecorded". This is the
  shared output-provenance gap: the commit-provenance mechanism (#2918) is not on this batch
  branch and the published data ref has not been republished with commit values.
- No S14 page contains a placeholder token (`TODO`, `TBD`, `FIXME`, `PLACEHOLDER`,
  `COMING SOON`) and none is a thin prose body: the smallest prose body is 1,424 characters;
  the two 584/598-character pages are rendered-SVG figure pages
  ("S14 — Solution concept — rendered svg", "S14 — Business capability map — rendered svg").
- Twelve of the 35 outputs carry a "retrospective" title (the 2026-11-28/30 authored
  SoAW/project-brief/artefact outputs and the 2026-11-22 owner residual decision). Their bodies
  are substantive authored documents, not placeholders; they record the tranche-11
  retrospective rework and are not by themselves a P2 failure beyond the commit gap.
- `node docs/design/scripts/check-outputs.cjs` exits 0: `check-outputs: 2167 page(s) and the
  index agree`. On this branch the script predates #2918's `--require-provenance` strict mode.

## Verdict

P2 is **not yet passing** solely because `provenance.commit` is unrecorded on all 35 outputs;
gate, owner and body content are sound. The fix belongs to the shared output-provenance
mechanism (#2918 / batch branch) and the data-ref republish; this unit does not edit shared
pack, script or data files.
