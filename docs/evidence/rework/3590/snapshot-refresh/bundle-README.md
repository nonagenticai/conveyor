# #3590 wave-2 snapshot refresh evidence

Fresh design-pack-data bundle (data + docs) built read-only from the live primary with the
sanctioned `docs/design/scripts/publish-data.sh --data-only` path at current `origin/main`
(`266bb7ac392a68036c5d448cc03b604bf4a7c1c3`).

- Bundle commit: `4a205e3633cd04ed4fc63a79fd34c974c79fcebe` (object created locally at build time; subsequently staged on `refs/heads/design-pack-data` for the publisher)
- Binary: `cargo-guard.py build --locked --bin conveyor` in a detached `origin/main` worktree;
  sha256 `88693edb297e31cfab28feaece88ec938fafcf7c1448d32a2bbc6b2aae2c86c1`; built_at
  `2026-12-24T13:01:09Z`
- Snapshot manifest: `c850bd2b86dc515cbe8b9f6d1d0075cfb8e4b64c7b43c1ac1daee1dde4c0ef98`
  (472,695 bytes), `generated_at` `2026-12-24T09:27:52.722495+00:00`, `git_sha`
  `266bb7ac392a68036c5d448cc03b604bf4a7c1c3`, migration `271` (`tool row timeout backfill rls`)
- Counts: 2,219 outputs; 2,220 docs pages (`output-*.html` + `outputs.js`); 82 programme
  projects; 315 governed assets; manifest lists 2,240 files (20 data + 2,220 docs); the bundle
  directory has 2,241 files including `manifest.json`.

## Files

- `build.log` — verbatim `publish-data.sh --data-only` output (no secrets)
- `bundle.txt` — the bundle commit sha (one line)
- `manifest.json` — machine-readable summary (`design-pack-snapshot-refresh/v1`)
- `bundle-manifest.json` — the bundle's `docs/design/data/manifest.json` as built

## Reproduce

```sh
git fetch origin
git worktree add --detach /private/tmp/3590-main origin/main
(cd /private/tmp/3590-main && ~/.claude/scripts/cargo-guard.py build --locked --bin conveyor)
cp <repo>/target/claude/debug/conveyor /private/tmp/3590-bin/conveyor

# Read-only database URL for the live primary through a local tunnel, plus APP_KEY etc.,
# in a 0600 env file; then from /private/tmp/3590-main:
CONVEYOR_BIN=/private/tmp/3590-bin/conveyor \
SNAPSHOT_DATABASE_URL="$SNAPSHOT_DATABASE_URL" \
BUNDLE_DIR=/private/tmp/3590-bundle \
TENANT=nonagentic \
  docs/design/scripts/publish-data.sh --data-only
```

The script prints the bundle commit and the staging-ref push / publisher dispatch commands. At build
time no ref was pushed and no workflow was dispatched; the lead then pushed this bundle commit
to `refs/heads/design-pack-data` (publisher input), and after merge `design-pack-publish` installs
it and tags the merge commit.
