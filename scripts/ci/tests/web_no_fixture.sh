#!/usr/bin/env bash
# web_no_fixture.sh — UI.6: no production screen renders a static fixture (#2115).
#
# CONVENTION (one definition, used here and in the screens): a fixture is a static body a
# screen could render instead of the API's answer. It is refused wherever it is declared
# under apps/web/src, for every destination — this check knows no particular screen.
#
# A source line is a fixture when, outside a test-only module, it is:
#   - a `const` or `static` whose identifier carries FIXTURE (any case), e.g.
#       const PORTFOLIO_FIXTURE: &[Row] = &[...];
#   - or a declaration marked with the deliberate-static comment `// FIXTURE: …`.
# Fixtures live in the Playwright tree (apps/web/e2e/**, whose fixture helpers the specs
# import) and in `#[cfg(test)]` modules; neither is scanned. Fixtures for tests belong
# there, never in a screen module.
#
# Exits non-zero naming the file (and the destination route when it is a screen) and the
# fixture line. Self-tests prove a fixture is refused in two different destinations, that
# the e2e tree and a #[cfg(test)] module are exempt, and that a clean screen passes.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WEB_SRC="${WEB_SRC:-apps/web/src}"

# One awk pass per run: skip #[cfg(test)] modules, then report fixture declarations.
# FNR is the source line in the file; the pending/in_test state resets at every file.
AWK_PROGRAM='
FNR == 1 { pending = 0; in_test = 0; depth = 0 }
/^[[:space:]]*#\[cfg\(test\)\]/ { pending = 1; next }
pending == 1 {
  if ($0 ~ /^[[:space:]]*mod[[:space:]]+[A-Za-z0-9_]+[[:space:]]*\{/) {
    depth = gsub(/\{/, ""); in_test = 1
  }
  pending = 0; next
}
in_test == 1 {
  depth += gsub(/\{/, "") - gsub(/\}/, "")
  if (depth <= 0) in_test = 0
  next
}
tolower($0) ~ /(const|static)[[:space:]]+[a-z0-9_]*fixture[a-z0-9_]*/ { print FILENAME ":" FNR ": " $0; next }
/^[[:space:]]*\/\/[[:space:]]*FIXTURE:/ { print FILENAME ":" FNR ": " $0 }
'

scan_root() { # $1 = directory to scan; prints `file:line: source` per fixture
  find "$1" -type f -name '*.rs' -exec awk "$AWK_PROGRAM" {} +
}

report_line() { # $1 = `file:line: source` -> FAIL naming the file and destination route
  local file="${1%%:*}" route="" name
  case "$file" in
    */screens/*.rs)
      name="${file##*/}"
      route=" (destination /${name%.rs})" ;;
  esac
  echo "FAIL: ${1}${route} — a production screen must render the API's answer; fixtures belong in apps/web/e2e"
}

self_test() {
  local tmp hits status=0
  tmp="$(mktemp -d)"
  mkdir -p "$tmp/good/src" "$tmp/bad/src/screens" "$tmp/tested/src" \
           "$tmp/marked/src" "$tmp/exempt/apps/web/src" "$tmp/exempt/apps/web/e2e"

  cat > "$tmp/good/src/panel.rs" <<'RS'
const ROWS_PER_PAGE: usize = 20;
pub fn view() -> &'static str { "Search…" }
RS
  cat > "$tmp/bad/src/screens/portfolio.rs" <<'RS'
const PORTFOLIO_FIXTURE: &[(&str, u32)] = &[("one", 1)];
RS
  cat > "$tmp/bad/src/screens/tools.rs" <<'RS'
static TOOLS_FIXTURE: &[&str] = &["probe"];
RS
  cat > "$tmp/tested/src/panel.rs" <<'RS'
pub fn view() {}
#[cfg(test)]
mod tests {
    const FIXTURE_ROWS: &[u8] = &[1, 2];
    #[test]
    fn renders() { let _ = FIXTURE_ROWS; }
}
RS
  cat > "$tmp/marked/src/panel.rs" <<'RS'
// FIXTURE: the empty-state screenshot copy, until the read lands
const ROWS: u8 = 0;
RS
  cat > "$tmp/exempt/apps/web/src/panel.rs" <<'RS'
pub fn view() {}
RS
  cat > "$tmp/exempt/apps/web/e2e/fixture.ts" <<'TS'
export const FIXTURE_ROWS = [{ id: 1 }];
TS

  hits="$(scan_root "$tmp/good/src")"
  [ -z "$hits" ] || { echo "FAIL: self-test — a clean screen was refused: $hits"; status=1; }

  hits="$(scan_root "$tmp/bad/src")"
  printf '%s\n' "$hits" | grep -qF "bad/src/screens/portfolio.rs" || { echo "FAIL: self-test — the portfolio fixture was not named"; status=1; }
  printf '%s\n' "$hits" | grep -qF "PORTFOLIO_FIXTURE" || { echo "FAIL: self-test — the portfolio fixture identifier was not named"; status=1; }
  printf '%s\n' "$hits" | grep -qF "bad/src/screens/tools.rs" || { echo "FAIL: self-test — the tools fixture (a second destination) was not named"; status=1; }

  hits="$(scan_root "$tmp/tested/src")"
  [ -z "$hits" ] || { echo "FAIL: self-test — a #[cfg(test)] fixture was refused: $hits"; status=1; }

  hits="$(scan_root "$tmp/marked/src")"
  printf '%s\n' "$hits" | grep -qF "marked/src/panel.rs" || { echo "FAIL: self-test — a // FIXTURE: marker was not named"; status=1; }

  hits="$(scan_root "$tmp/exempt/apps/web/src")"
  [ -z "$hits" ] || { echo "FAIL: self-test — an e2e-only tree was refused: $hits"; status=1; }

  rm -rf "$tmp"
  return "$status"
}

if ! self_test; then
  echo "web_no_fixture: self-test failed — the gate cannot be trusted" >&2
  exit 1
fi

hits="$(scan_root "$WEB_SRC")"
if [ -n "$hits" ]; then
  while IFS= read -r line; do
    [ -n "$line" ] && report_line "$line"
  done <<< "$hits"
  echo "web_no_fixture: FAILED — a fixture is rendered from production source" >&2
  exit 1
fi
echo "web_no_fixture: ok — no fixture declared under $WEB_SRC; every screen reads the API"
