#!/usr/bin/env bash
# Regenerate the pre-rendered Mermaid SVG pairs used by the System architecture page.
# The generated files are committed; running this script is only needed after editing a .mmd.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v mmdc >/dev/null 2>&1 || {
  echo "mmdc (mermaid-cli) is required to regenerate diagrams; the committed SVGs are the runtime assets." >&2
  exit 1
}
if [ -z "${PUPPETEER_EXECUTABLE_PATH:-}" ]; then
  for candidate in "${CHROME_BIN:-}" "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"; do
    if [ -n "$candidate" ] && [ -x "$candidate" ]; then
      export PUPPETEER_EXECUTABLE_PATH="$candidate"
      break
    fi
  done
fi
for src in architecture/diagrams/*.mmd; do
  base="${src%.mmd}"
  mmdc -i "$src" -o "${base}.light.svg" -c architecture/mermaid-light.json -b transparent -w 1600 -q
  mmdc -i "$src" -o "${base}.dark.svg" -c architecture/mermaid-dark.json -b transparent -w 1600 -q
  # STUD.3 (conveyor#3344): stamp both renders with the source digest, and record the source
  # digest plus both rendered SVG digests beside the renders so DATA-DIA.1 can tell a stale or
  # hand-edited render from a fresh one.
  python3 -I - "$src" "${base}.light.svg" "${base}.dark.svg" "${base}.source.sha256" <<'PY'
import hashlib
import pathlib
import re
import sys

source, light, dark, sidecar = (pathlib.Path(p) for p in sys.argv[1:5])
source_sha = hashlib.sha256(source.read_bytes()).hexdigest()
marker = f"<!-- conveyor-architecture-diagram source-sha256={source_sha} -->"
marker_re = re.compile(r"<!-- conveyor-architecture-diagram source-sha256=[0-9a-f]{64} -->")
svg_open = re.compile(r'<svg\b(?:[^>"\']|"[^"]*"|\'[^\']*\')*>')
for svg in (light, dark):
    text = svg.read_text(encoding="utf-8")
    text = marker_re.sub("", text)
    match = svg_open.search(text)
    if match is None:
        raise SystemExit(f"{svg}: rendered SVG has no <svg> root tag")
    text = text[: match.end()] + marker + text[match.end() :]
    svg.write_text(text, encoding="utf-8")
lines = [f"source_sha256 {source_sha}"]
for theme, svg in (("light", light), ("dark", dark)):
    digest = hashlib.sha256(svg.read_bytes()).hexdigest()
    lines.append(f"{theme}_sha256 {digest}")
sidecar.write_text("\n".join(lines) + "\n", encoding="utf-8")
PY
  # Also record the source digest per theme (DATA-DIA.1's per-SVG digest record).
  digest="$(python3 - "$src" <<'PY'
import hashlib, pathlib, sys
print(hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest())
PY
)"
  printf '%s\n' "$digest" > "${base}.light.svg.sha256"
  printf '%s\n' "$digest" > "${base}.dark.svg.sha256"
done
echo "rendered $(ls architecture/diagrams/*.light.svg | wc -l | tr -d ' ') diagram(s) in light and dark"
