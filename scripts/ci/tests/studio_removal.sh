#!/usr/bin/env bash
# conveyor#4366 — the studio mock UI removal acceptance harness.
#
# Usage: bash scripts/ci/tests/studio_removal.sh <studio.1|studio.2|studio.3|studio.4>
# Prints one `ok: <id>` line and exits 0 on pass; prints `FAIL: <id>` and exits non-zero.
# Offline from the repository root (studio.4 optionally curls STUDIO_BASE_URL).
# Delivery-contract @verify binding (pr_contract reads these literal ids):
# @verify=studio.1
# @verify=studio.2
# @verify=studio.3
# @verify=studio.4
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT" || exit 2
ARCHIVE_ROOT="archive/ci-theatre"

ID="${1:-}"
case "$ID" in
  studio.1|studio.2|studio.3|studio.4) ;;
  *)
    echo "usage: bash scripts/ci/tests/studio_removal.sh studio.1|studio.2|studio.3|studio.4" >&2
    exit 2
    ;;
esac

fail() {
  echo "FAIL: $ID $*"
  exit 1
}

DELETED_ROOT=(
  studio.html studio.js v2.js delivery.js portfolio.js learning.js architecture.js enterprise.js
  game.html game.js coding-catalogue.js job-catalogue.js console.js console.css control.js docs.js
  diagram-view.js diagram-view.css roadmap.js proofs.js programme-truth.js v2.css delivery.css
  learning.css enterprise.css architecture.css STUDIO-SPEC.md
)
DELETED_SCRIPTS=(
  check-game-surfaces.cjs check-console.cjs check-v2.cjs check-v2-delivery.cjs
  check-v2-portfolio.cjs check-v2-revisions.cjs check-v2-progress.cjs check-studio.cjs
  check-learning.cjs check-workbench.cjs check-architecture.cjs check-portfolio.cjs
  check-live-palette.cjs control-fixture.cjs p32-refusal.cjs p32-refusal.test.js
  build-coding-catalogue.py build-job-catalogue.py build-docs.py doc-template.html
)
DELETED_NAMES=(
  "${DELETED_ROOT[@]}" "${DELETED_SCRIPTS[@]}"
  UI-SPEC.md web-ui-proposal.html web-ui.html workspace.css workspace.js
)

studio1() {
  local p
  for p in "${DELETED_ROOT[@]}"; do
    if [ -e "docs/design/$p" ]; then fail "deleted studio bundle still present: docs/design/$p"; fi
    if [ ! -e "$ARCHIVE_ROOT/docs/design/$p" ]; then fail "archived studio bundle absent: $ARCHIVE_ROOT/docs/design/$p"; fi
  done
  for p in "${DELETED_SCRIPTS[@]}"; do
    if [ -e "docs/design/scripts/$p" ]; then fail "deleted studio script still present: docs/design/scripts/$p"; fi
    if [ ! -e "$ARCHIVE_ROOT/docs/design/scripts/$p" ]; then fail "archived studio script absent: $ARCHIVE_ROOT/docs/design/scripts/$p"; fi
  done
  if [ -e docs/design/legacy ]; then
    fail "deleted studio asset still present: docs/design/legacy"
  fi
  if [ ! -e "$ARCHIVE_ROOT/docs/design/legacy" ]; then
    fail "archived studio asset absent: $ARCHIVE_ROOT/docs/design/legacy"
  fi
  # docs/design/docs is a gitignored build output that the pinned design-pack snapshot
  # re-materialises (its manifest still lists the pre-cut rendered pages). The four pages were
  # tracked in the index before the cut, so assert their removal from the tracked tree, not the
  # filesystem, and that their archive copies exist.
  for p in docs/design/docs/evidence/2026-11-28-p31-yield.html \
    docs/design/docs/evidence/S18-loop-0096cc0da.html \
    docs/design/docs/evidence/walk-ui0.html \
    docs/design/docs/plans/inception/GEMBA-WALK/13-change-request-004-fui0-transfer-ceilings.html; do
    if git ls-files --error-unmatch "$p" >/dev/null 2>&1; then
      fail "deleted studio asset is still tracked: $p"
    fi
    if [ ! -e "$ARCHIVE_ROOT/$p" ]; then fail "archived studio asset absent: $ARCHIVE_ROOT/$p"; fi
  done
  [ -s "$ARCHIVE_ROOT/README.md" ] || fail "archive README is missing: $ARCHIVE_ROOT/README.md"

  # The 11 kept DATA/PRECHECK checkers remain and none of the 12 SURFACES checkers does.
  local kept
  kept="$(find docs/design/scripts -maxdepth 1 -name 'check-*.cjs' -print 2>/dev/null | sort | wc -l | tr -d ' ')"
  [ "$kept" = "11" ] || fail "expected 11 kept check-*.cjs under docs/design/scripts, found $kept"

  # design-surfaces / surfaces_needed / SURFACES are gone.
  if grep -qE 'design-surfaces|surfaces_needed' .github/workflows/ci-public.yml; then
    fail "ci-public.yml still names design-surfaces or surfaces_needed"
  fi
  if grep -qE '^  design-surfaces:' .github/workflows/ci-public.yml; then
    fail "ci-public.yml still defines the design-surfaces job"
  fi
  if grep -qE 'surfaces_needed' scripts/ci/classify_paths.py; then
    fail "classify_paths.py still emits surfaces_needed"
  fi
  if grep -qE '"surfaces"|SURFACES' scripts/ci/classify_paths.py; then
    fail "classify_paths.py still carries the surfaces kind"
  fi
  if grep -qE 'SURFACES=|--surfaces' scripts/ci/design-pack.sh; then
    fail "design-pack.sh still carries SURFACES or --surfaces"
  fi

  # No workflow, executable script or CI test under .github/workflows or scripts names a deleted
  # studio file or one of the 12 surface checkers (historical scripts/claims/logs excluded).
  local pattern hits
  pattern="$(printf '%s|' "${DELETED_NAMES[@]}" | sed 's/\./\\./g; s/|$//')"
  hits="$(git grep -n -E -w "$pattern" -- .github/workflows scripts ':!scripts/claims/logs' ':!scripts/ci/tests/studio_removal.sh' 2>/dev/null || true)"
  if [ -n "$hits" ]; then
    printf '%s\n' "$hits" | head -20 >&2
    fail "a workflow, script or CI test names a deleted studio file or surface checker"
  fi
  hits="$(git grep -n -E "archive/ci-theatre/(docs/design|scripts/ci/tests)" -- .github/workflows scripts ':!scripts/claims/logs' ':!scripts/ci/tests/studio_removal.sh' 2>/dev/null || true)"
  if [ -n "$hits" ]; then
    printf '%s\n' "$hits" | head -20 >&2
    fail "a workflow, script or CI test references the archived studio files"
  fi

  echo "ok: studio.1"
}

studio2() {
  local p
  for p in \
    docs/design/data/actions.json \
    scripts/publish-record.py \
    scripts/generate-standards.py \
    scripts/build-studio-css.py \
    scripts/build-scope-json.cjs \
    scripts/build-coverage.py \
    scripts/build-v2-coverage.py \
    scripts/check-data-architecture.py \
    docs/design/scripts/publish-standards.sh \
    docs/design/scripts/publish-data.sh \
    docs/design/scripts/repin-manifest.py \
    docs/design/scripts/claim-screens.cjs \
    docs/design/scripts/build-architecture-diagrams.sh \
    docs/design/studio.css \
    docs/design/scope.js \
    docs/design/docs.css \
    docs/design/architecture/data-architecture.md \
    docs/design/architecture/data-entities.json \
    docs/design/architecture/diagrams/er-canonical.mmd; do
    [ -e "$p" ] || fail "kept data-path file is absent: $p"
  done
  [ -d docs/design/architecture ] || fail "docs/design/architecture/ is absent"
  [ -d docs/design/assets ] || fail "docs/design/assets/ is absent"

  # Dockerfile copies the data path and standards pages, not the studio pages.
  grep -qF 'docs/design/data/. /out/site/design/data/' Dockerfile || fail "Dockerfile does not copy docs/design/data"
  grep -qF 'docs/design/docs/standards' Dockerfile || fail "Dockerfile does not copy docs/design/docs/standards"
  grep -qF 'COPY docs/design/data /srv/repo/docs/design/data' Dockerfile || fail "Dockerfile lost the runtime data copy"
  if grep -qE 'cp[[:space:]].*docs/design/\*\.(html|css|js)|studio\.html|design/index\.html' Dockerfile; then
    fail "Dockerfile still copies studio pages or writes studio.html as index.html"
  fi

  # The served /design routes stay in the server.
  grep -qF 'is_design_subtree' crates/api/src/web.rs || fail "crates/api/src/web.rs lost the /design subtree serving"
  grep -qF 'live_design' crates/api/src/web.rs || fail "crates/api/src/web.rs lost the live design root"
  local route
  for route in \
    '/design/data/snapshot.js' '/design/data/programme.json' '/design/data/programme.csv' \
    '/design/data/issues.json' '/design/data/standards.json' '/design/data/standards.js' \
    '/design/docs/outputs.js' '/design/docs/output-' '/design/docs/standards/'; do
    grep -qF "\"$route" crates/api/src/design.rs || fail "crates/api/src/design.rs lost the route $route"
  done

  python3 scripts/build-studio-css.py --check >/dev/null || fail "scripts/build-studio-css.py --check failed"

  if grep -qE 'v2\.js' scripts/build-coverage.py scripts/build-v2-coverage.py; then
    fail "the coverage generators still read or cite v2.js"
  fi
  grep -qF 'apps/web/src/app.rs' scripts/build-coverage.py || fail "build-coverage.py does not read the app shell actions"
  grep -qF 'actions.json' scripts/build-coverage.py || fail "build-coverage.py does not read the action registry"

  echo "ok: studio.2"
}

studio3() {
  local pattern hits
  # Deleted studio root pages/scripts named anywhere in crates/ or apps/ (broad distinctive names).
  pattern='studio\.html|v2\.js|delivery\.js|delivery\.css|learning\.css|enterprise\.js|enterprise\.css|game\.html|game\.js|coding-catalogue\.js|job-catalogue\.js|console\.js|console\.css|control\.js|docs\.js|diagram-view\.js|diagram-view\.css|roadmap\.js|programme-truth\.js|v2\.css|architecture\.css|STUDIO-SPEC\.md|check-game-surfaces\.cjs|check-console\.cjs|check-v2\.cjs|check-v2-delivery\.cjs|check-v2-portfolio\.cjs|check-v2-revisions\.cjs|check-v2-progress\.cjs|check-studio\.cjs|check-learning\.cjs|check-workbench\.cjs|check-architecture\.cjs|check-portfolio\.cjs|check-live-palette\.cjs|control-fixture\.cjs|p32-refusal\.cjs|p32-refusal\.test\.js|build-coding-catalogue\.py|build-job-catalogue\.py|build-docs\.py|doc-template\.html'
  hits="$(git grep -n -E -w "$pattern" -- crates apps ':!apps/walk/src/destinations/studio.js' 2>/dev/null || true)"
  hits="$hits$(git grep -n -E 'archive/ci-theatre/' -- crates apps Dockerfile 2>/dev/null || true)"
  # studio.js is a kept walk destination; a reference to the deleted docs/design style is a path.
  if [ -n "$hits" ]; then
    printf '%s\n' "$hits" | head -20 >&2
    fail "crates/ or apps/ names a deleted studio page or check script"
  fi
  hits="$(git grep -n -E 'docs/design/(studio\.(html|js)|game\.(html|js)|portfolio\.js|learning\.js|architecture\.js|proofs\.js|legacy/|docs/evidence/[^"'\'' ]+\.html|docs/plans/[^"'\'' ]+\.html)|/design/(studio\.html|game\.html|v2\.js|delivery\.js|console\.js|control\.js|proofs\.js|roadmap\.js|learning\.js|portfolio\.js|architecture\.js|docs\.js)' -- crates apps 2>/dev/null || true)"
  if [ -n "$hits" ]; then
    printf '%s\n' "$hits" | head -20 >&2
    fail "crates/ or apps/ points at a deleted design page path"
  fi

  # Capability-scope assessment links point at kept Markdown sources, not deleted rendered pages.
  python3 -I - <<'PY' || exit 1
import json
import pathlib
import re

root = pathlib.Path(".")
scope_js = (root / "docs/design/scope.js").read_text(encoding="utf-8")
scope_json = json.loads((root / "apps/web/public/scope.json").read_text(encoding="utf-8"))
rows = scope_json.get("assessments") or []
if not rows:
    raise SystemExit("scope.json carries no assessments")
for name, _what, href in rows:
    if not isinstance(href, str) or not href.startswith("https://github.com/nonagenticai/conveyor/blob/main/docs/plans/architecture/"):
        raise SystemExit(f"assessment {name!r} points at a non-kept target: {href!r}")
    if href.endswith(".html") or "studio.html" in href:
        raise SystemExit(f"assessment {name!r} points at a deleted rendered page: {href!r}")
    rel = href.split("/blob/main/", 1)[1]
    if not (root / rel).is_file():
        raise SystemExit(f"assessment {name!r} target is missing: {rel}")
if re.search(r"docs/plans/architecture/[a-z-]+\.html", scope_js):
    raise SystemExit("scope.js still points at rendered docs pages")
PY

  # generate-standards no longer links studio.html and its self-test stays green.
  if grep -qF 'studio.html' scripts/generate-standards.py; then
    fail "scripts/generate-standards.py still links studio.html"
  fi
  python3 scripts/generate-standards.py --self-test >/dev/null 2>&1 ||
    fail "scripts/generate-standards.py --self-test failed"

  # Validation screen and its e2e fixture no longer name v2.js.
  if grep -qF 'v2.js' apps/web/src/screens/validation.rs apps/web/e2e/validation.spec.ts; then
    fail "validation screen or its e2e fixture still names v2.js"
  fi

  echo "ok: studio.3"
}

studio4() {
  # Static route audit.
  local route
  if [ ! -f apps/web/src/app.rs ]; then fail "apps/web/src/app.rs is absent"; fi
  for route in '/portfolio' '/projects/:project_id' '/proofs' '/validation'; do
    grep -qF "path!(\"$route\")" apps/web/src/app.rs || fail "apps/web/src/app.rs lost the route $route"
  done
  if [ ! -f crates/api/src/design.rs ]; then fail "crates/api/src/design.rs is absent"; fi
  for route in \
    '/design/data/snapshot.js' '/design/data/programme.json' '/design/data/programme.csv' \
    '/design/data/issues.json' '/design/data/standards.json' '/design/data/standards.js' \
    '/design/docs/outputs.js' '/design/docs/output-' '/design/docs/standards/'; do
    grep -qF "\"$route" crates/api/src/design.rs || fail "crates/api/src/design.rs lost the route $route"
  done
  grep -qF 'docs/design/data/. /out/site/design/data/' Dockerfile || fail "Dockerfile does not copy the data tree"
  grep -qF 'docs/design/data /srv/repo/docs/design/data' Dockerfile || fail "Dockerfile does not copy the runtime data tree"

  if [ -n "${STUDIO_BASE_URL:-}" ]; then
    local base="${STUDIO_BASE_URL%/}" tmp
    tmp="$(mktemp -d "${TMPDIR:-/tmp}/studio-removal.XXXXXX")"
    trap 'rm -rf "$tmp"' RETURN
    local spec path expected_type
    for spec in \
      "/design/data/coverage.json json json" \
      "/design/docs/standards/index.html html html" \
      "/portfolio html html" \
      "/proofs html html" \
      "/validation html html"; do
      # shellcheck disable=SC2086
      set -- $spec
      path="$1"; expected_type="$2"
      status="$(curl -sS --max-time 30 -o "$tmp/body" -w '%{http_code} %{content_type}' "${base}${path}" || true)"
      code="${status%% *}"
      ctype="${status#* }"
      [ "$code" = "200" ] || fail "GET ${path} answered ${code:-no response}"
      case "$expected_type" in
        json)
          cp "$tmp/body" "$tmp/body.json"
          python3 -I -m json.tool "$tmp/body.json" >/dev/null 2>&1 || fail "GET ${path} is not JSON"
          case "$ctype" in *application/json*) ;; *) fail "GET ${path} content-type is '${ctype}', not JSON" ;; esac
          ;;
        html)
          grep -qi '<html\|<!doctype html' "$tmp/body" || fail "GET ${path} is not HTML"
          ;;
      esac
    done
  fi

  echo "ok: studio.4"
}

case "$ID" in
  studio.1) studio1 ;;
  studio.2) studio2 ;;
  studio.3) studio3 ;;
  studio.4) studio4 ;;
esac
