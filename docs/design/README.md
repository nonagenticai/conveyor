# Web UI design data path

The design pack is the data and static assets the running app serves under `/design`. The studio
mock UI (its HTML/CSS/JS bundles and Playwright surface checkers) was removed; the data path the
app and standards pages read stays.

**The pack's generated half is a build output (#1215).** A fresh checkout carries source only.
Before serving the pack or running the design-pack gate, run `bash scripts/ci/build-design-pack.sh`:
it materialises the published ref `refs/heads/design-pack-live`, installs the database-derived
bundle and regenerates the source-derived data (coverage, standards record, manifest). The gate,
the image build and the publish workflow run it for you; the files it writes are gitignored, so a
branch never carries them.

## What lives here

| Path | Role |
|---|---|
| `data/actions.json` | the compiled action-registry dump (tracked input) |
| `data/issues.json` | the committed fallback for the issue registry; served live at `/design/data/issues.json` |
| `data/*` (build output) | snapshot data written by `publish-data.sh` / installed from the pinned design-pack bundle: `snapshot.js`, `programme.json`, `msp.json`, `architecture.json`, `standards.json`, `coverage.json`, `manifest.json`, … |
| `docs/standards/` (build output) | one standards artefact page per row in `standards.json` |
| `docs/outputs.js`, `docs/output-*.html` (build output) | the published output index and pages |
| `docs/control.json` (build output) | the build-control snapshot read by the app's Validation screen |
| `studio.css` | the design token/component stylesheet; `scripts/build-studio-css.py` derives `apps/web/public/studio.css` from it (`--check` gates drift) |
| `scope.js` | the authored capability-envelope record; `scripts/build-scope-json.cjs` derives `apps/web/public/scope.json` |
| `docs.css` | the stylesheet the standards/output pages reference |
| `assets/` | fonts, CSS, SVG and the OG cover image the pages reference |
| `architecture/` | the data-architecture catalogue (`data-*.json`, `data-architecture.md`) and the 30 Mermaid diagram sources with their light/dark SVG renders and sha256 sidecars |
| `scripts/` | the kept generators and checkers: `publish-standards.sh`, `publish-data.sh`, `repin-manifest.py`, `claim-screens.cjs`, `build-architecture-diagrams.sh`, and the DATA/PRECHECK `check-*.cjs` gates |

## Served routes

The app serves the `/design` subtree from the image root and the live-pack root
(`crates/api/src/web.rs`), with the live data routes in `crates/api/src/design.rs`:

- `/design/data/snapshot.js`, `/design/data/programme.json`, `/design/data/programme.csv`,
  `/design/data/issues.json`, `/design/data/standards.json`, `/design/data/standards.js`
- `/design/docs/outputs.js`, `/design/docs/output-<uuid>.html`,
  `/design/docs/standards/<id>.html`, `/design/docs/attachment-<uuid>`

The issue registry is served live by the app (`crates/api/src/issues.rs`, a 30 s cache) from the
public tenant's registered repository — the explicit `CONVEYOR_PUBLIC_REPOSITORY` binding when
the tenant has several repositories, otherwise the single/default binding. An ambiguous binding is
surfaced as a payload `warning` (`issue-registry-repository-ambiguous`) and the fallback is marked
stale; it is never silently guessed. The committed `data/issues.json` is the **build-time
fallback**: the app reads it from the git-synced design-pack root (`CONVEYOR_DESIGN_PACK_ROOT`,
`/pack/current/docs`) first and then the image root (`CONVEYOR_WEB_ROOT`, `/srv/site`). The
`issue-registry` workflow (`.github/workflows/issue-registry.yml`) refreshes that fallback on a
schedule, on every push to main and on issue changes, landing the result through one auto-merged
refresh pull request (#3041); `scripts/fetch-issues.sh` remains runnable by hand to reproduce a
refresh.

## Generators and gates

- `scripts/build-coverage.py` derives `docs/design/data/coverage.json` from the seed, migrations,
  actions registry, issue registry and the claim ledger; `docs/design/scripts/check-coverage.cjs`
  validates it.
- `scripts/build-v2-coverage.py` measures the SPEC_V2 destinations against the app's routes and
  Playwright specs and writes `docs/evidence/v2-coverage.{json,md}`.
- `scripts/generate-standards.py` and `docs/design/scripts/publish-standards.sh` build the
  standards record and its pages.
- `scripts/check-data-architecture.py` validates the data-architecture catalogue and the canonical
  ERD; `scripts/check-architecture-diagram-renders.py` validates the diagram renders.
- `scripts/check-standards-served.py` holds the standards record and its served pages to one set.
- `scripts/ci/design-pack.sh` is the one CI/local command list (`--data`, `--precheck`).

The operator UI is the app in `apps/web`; SPEC_V2 §10.5 is its normative specification and
`docs/plans/T18-real-v2-ui.md` is the delivery plan. A design-page record is evidence of intent,
never of implementation; the V2 coverage record (`docs/evidence/v2-coverage.json`) measures the
app's routes and specs.

A separate client is specified here: [GEMBA-WALK-SPEC.md](GEMBA-WALK-SPEC.md) specifies the Gemba
Walk at `https://game.nonagentic.ai/` (ADR 0021/0024, D67/D68), and
[GEMBA-WALK-ECS.md](GEMBA-WALK-ECS.md) its `bevy_ecs` world layer in `crates/walk-world`. Its
inception set is [`docs/plans/inception/GEMBA-WALK/`](../plans/inception/GEMBA-WALK/README.md).
