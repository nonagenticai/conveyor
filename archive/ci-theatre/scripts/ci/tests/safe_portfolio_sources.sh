#!/usr/bin/env bash
# conveyor#1781 — the safe-portfolio outputs derive from the live record, not proxies.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=SPF.1  the standard's "Value streams" and "Strategic themes" carry the DB-backed
#                  pointers (/value_streams, /value_stream_budgets, /strategic_themes) and not
#                  the retired proxies (/benefit_links, /benefit_profiles)
#   @verify=SPF.2  every declared pointer resolves in the materialised pack, and every
#                  non-optional pointer carries rows (REQUIRE_PACK=1; design-pack.sh --data
#                  materialises refs/heads/design-pack-live before running this test)
#
# Usage: bash scripts/ci/tests/safe_portfolio_sources.sh
#        REQUIRE_PACK=1 bash scripts/ci/tests/safe_portfolio_sources.sh   (under design-pack --data)
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

python3 -I - <<'PY'
import json
from pathlib import Path

standard = json.loads(Path("seed/output-standard.json").read_text())
sources = standard["templates"]["safe-portfolio"]["sources"]


def pointers(output):
    return [entry.get("pointer") for entry in sources.get(output, [])]


value_streams = pointers("Value streams")
strategic_themes = pointers("Strategic themes")

assert "/value_streams" in value_streams, value_streams
assert "/value_stream_budgets" in value_streams, value_streams
assert "/benefit_links" not in value_streams, value_streams
assert "/strategic_themes" in strategic_themes, strategic_themes
assert "/benefit_profiles" not in strategic_themes, strategic_themes
print("safe-portfolio sources: the live record's pointers only (SPF.1)")
PY

if [ "${REQUIRE_PACK:-0}" = 1 ]; then
  [ -f docs/design/data/msp.json ] || {
    echo "safe_portfolio_sources: docs/design/data/msp.json is absent — run design-pack.sh --data" >&2
    exit 1
  }
  python3 -I - <<'PY'
import json
from pathlib import Path

standard = json.loads(Path("seed/output-standard.json").read_text())
pack = json.loads(Path("docs/design/data/msp.json").read_text())
sources = standard["templates"]["safe-portfolio"]["sources"]


def resolve(document, pointer):
    value = document
    for part in pointer.strip("/").split("/"):
        if not isinstance(value, dict) or part not in value:
            return None
        value = value[part]
    return value


for output in ("Value streams", "Strategic themes"):
    for entry in sources.get(output, []):
        pointer = entry.get("pointer")
        value = resolve(pack, pointer)
        assert value is not None, f"{output}: {pointer} is absent from the pack"
        if not entry.get("optional"):
            assert isinstance(value, list) and value, f"{output}: {pointer} is empty"
print("safe-portfolio sources: every pointer resolves in the pack (SPF.2)")
PY
fi
