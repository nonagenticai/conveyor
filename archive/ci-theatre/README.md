# CI theatre archive

Files removed from the active tree under owner direction and kept here for the record, with
their original repository-relative paths preserved.

## Studio mock UI removal — 2026-12-28 (#4366)

Archived under the owner-approved CI-theatre cut plan (2026-12-28, Phase 2: remove studio, keep
the data path):

- `docs/design/*` studio mock bundles (HTML/CSS/JS), `STUDIO-SPEC.md`, `legacy/`, and the
  tracked rendered `docs/design/docs/**` HTML pages;
- `docs/design/scripts/` — the 12 Playwright/browser SURFACES `check-*.cjs` checkers,
  `check-live-palette.cjs`, `control-fixture.cjs`, `p32-refusal.{cjs,test.js}`, the
  studio-only catalogue builders `build-coding-catalogue.py` / `build-job-catalogue.py`, and
  the rendered-docs generator `build-docs.py` + `doc-template.html`;
- `scripts/ci/tests/` — the studio-mock acceptance harnesses and fixtures that asserted the
  removed UI files.

The app data path (`/design/data/*`, standards pages, coverage/standards generation, Dockerfile
data copies, `studio.css`, `scope.js`, `architecture/`, `assets/`, `docs.css`) and the 11
DATA/PRECHECK `check-*.cjs` checkers stay active.
