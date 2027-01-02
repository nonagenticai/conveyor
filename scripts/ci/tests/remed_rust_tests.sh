#!/usr/bin/env bash
# The Rust tests that acceptance/programme/REMED.toml names exist, are not ignored and carry the tag
# of their scenario. This is not their proof: they run on GitHub, and scenario_attest_main.py reads
# the results there.
#
# Usage: bash scripts/ci/tests/remed_rust_tests.sh [<scenario-id>]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1
python3 -I - "${1:-}" <<'PY'
import importlib.util
import re
import sys
import tomllib
from pathlib import Path

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("gate_evidence", "scripts/ci/gate_evidence.py")
gate_evidence = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate_evidence)

only, seen, failed = sys.argv[1], 0, False
rows = tomllib.loads(Path("acceptance/programme/REMED.toml").read_text(encoding="utf-8"))["scenario"]
for row in rows:
    path, _, name = row.get("test", "").partition("::")
    if not path.endswith(".rs") or only not in ("", row["id"]):
        continue
    seen += 1
    source = Path(path).read_text(encoding="utf-8") if Path(path).is_file() else ""
    above = re.search(rf"((?:^\s*(?://|#\[).*\n)+)\s*(?:async )?fn {re.escape(name)}\(", source, re.M)
    if not above:
        why = "is not defined"
    elif gate_evidence.rust_test_ignored(source, name):
        why = "is ignored"
    elif not re.search(rf"@verify={re.escape(row['id'])}(?![\w.-])", above[1]):
        why = f"does not carry @verify={row['id']}"
    else:
        print(f"ok: {row['id']} {path}::{name} is defined, tagged and not ignored")
        continue
    failed = True
    print(f"FAIL: {row['id']} {path}::{name} {why}")
if not seen:
    print(f"remed_rust_tests: no Rust scenario {only!r}", file=sys.stderr)
    sys.exit(2)
sys.exit(1 if failed else 0)
PY
