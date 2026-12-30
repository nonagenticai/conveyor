#!/usr/bin/env bash
# conveyor — acceptance proof harness of project 2013-THE-RESEARCHER-TOOL-SCHEMAS (#4583).
#
# The project delivered #2013 through PR #2288: the researcher's seven tool schemas are the
# registered actions' own closed input schemas. One row per [[scenario]] of
# acceptance/programme/2013-THE-RESEARCHER-TOOL-SCHEMAS.toml.
#
# What an `ok` line here means, and what it does not. Each row asserts that the named Rust test
# is defined and not #[ignore]d, and reads the source invariant the scenario rests on. It does
# NOT run the Rust test: no compile, no network, no database. The tests execute in preflight.yml
# and ci-public; a CI-evidence pin at a merge SHA is the record of that execution.
#
# @verify=TOOLSCHEMA.1 every researcher tool carries its registered action's input schema
# @verify=TOOLSCHEMA.2 the seven schemas are closed objects
# @verify=TOOLSCHEMA.3 a tool name outside the seven is refused before dispatch
# @verify=TOOLSCHEMA.4 the actions deserialize the same shared input structs
# BOARDREPAIR.1 a charter replay on a derived uppercase key heals the missing board (its @verify tag
#   is on the Rust test, because a changed scenario binds exactly one tagged test)
#
# Usage: bash scripts/ci/tests/researcher_tool_schemas_acceptance_proof.sh [<scenario-id>]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1 ${2:-}"; }
bad() { echo "FAIL: $1 ${2:-}"; fail=1; }

EVIDENCE_TEST="crates/actions/tests/blog_evidence.rs"
CHARTER_TEST="crates/actions/tests/development_project.rs"

# id|test file|test fn|source invariant|description
ROWS=(
  "TOOLSCHEMA.1|$EVIDENCE_TEST|researcher_tool_schemas_are_the_registered_input_schemas|projected|every researcher tool carries its registered action's input schema"
  "TOOLSCHEMA.2|$EVIDENCE_TEST|researcher_tool_schemas_are_the_registered_input_schemas|closed|the seven schemas are closed objects"
  "TOOLSCHEMA.3|$EVIDENCE_TEST|executor_refuses_a_tool_outside_the_research_surface|gated|a tool name outside the seven is refused before dispatch"
  "TOOLSCHEMA.4|$EVIDENCE_TEST|researcher_tool_schemas_are_the_registered_input_schemas|shared|the actions deserialize the same shared input structs"
  "BOARDREPAIR.1|$CHARTER_TEST|charter_replay_repairs_a_missing_board_for_a_derived_uppercase_key|replayed|a charter replay on a derived uppercase key heals the missing board"
)

not_ignored() { # <file> <fn-name>: exit 0 when the test is not #[ignore]d
  python3 -I - "$1" "$2" <<'PY'
import importlib.util, sys
from pathlib import Path
path, name = sys.argv[1], sys.argv[2]
script = Path("scripts/ci/gate_evidence.py").resolve()
spec = importlib.util.spec_from_file_location("gate_evidence", script)
module = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(module)
source = Path(path).read_text(encoding="utf-8")
if module.rust_test_ignored(source, name):
    raise SystemExit(1)
PY
}

source_invariant() { # <invariant>: exit 0 when the committed source holds it
  python3 -I - "$1" <<'PY'
import re, sys
from pathlib import Path

invariant = sys.argv[1]
workflow = Path("crates/workflow/src/blog_research.rs").read_text(encoding="utf-8")
domain = Path("crates/domain/src/research_evidence.rs").read_text(encoding="utf-8")
actions = Path("crates/actions/src/integrations/research_evidence.rs").read_text(encoding="utf-8")


def need(condition, message):
    if not condition:
        raise SystemExit(message)


surface = re.search(r"pub const RESEARCH_TOOLS: \[&str; 7\] = \[(.*?)\];", workflow, re.S)
need(surface, "RESEARCH_TOOLS is not a seven-name array")
names = re.findall(r'"([^"]+)"', surface.group(1))
need(len(set(names)) == 7, f"RESEARCH_TOOLS names {len(set(names))} distinct tools, not 7")
body = workflow.split("fn tool_parameters(", 1)[1].split("\nfn ", 1)[0]
arms = dict(re.findall(r'"([^"]+)" => schemars::schema_for!\((\w+)\)', body))

if invariant == "projected":
    need(set(arms) == set(names), f"schema_for! arms {sorted(arms)} are not the surface {sorted(names)}")
elif invariant == "closed":
    for struct in arms.values():
        found = re.search(rf"((?:#\[[^\n]*\]\n)+)pub struct {struct}\b", domain)
        need(found, f"{struct} is not defined in conveyor-domain")
        need("deny_unknown_fields" in found.group(1), f"{struct} accepts unknown fields")
elif invariant == "gated":
    agent = Path("crates/actions/src/workflow/agent.rs").read_text(encoding="utf-8")
    need(len(re.findall(r"\btool_permitted\(", agent)) >= 2, "tool_permitted has no caller in the executor")
elif invariant == "shared":
    need(set(arms) == set(names), "the projection does not cover the surface")
    for struct in arms.values():
        need(not re.search(rf"\bstruct {struct}\b", actions), f"the actions crate redefines {struct}")
        need(re.search(rf"\binput: {struct}\b", actions), f"no research action takes {struct}")
elif invariant == "replayed":
    charter = Path("crates/actions/src/development.rs").read_text(encoding="utf-8")
    block = charter.split("let key = match input.key.as_deref() {", 1)[1]
    read, parse = block.find("get_project_by_key_tx"), block.find("Code::parse")
    need(0 <= read < parse, "the charter parses the key before it looks the project up")
else:
    raise SystemExit(f"unknown invariant {invariant}")
PY
}

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id file fn invariant desc <<<"$row"
  if [ -n "$only" ] && [ "$only" != "$id" ]; then
    continue
  fi
  matched=1
  if ! grep -Eq "(async )?fn ${fn}\(" "$file"; then
    bad "$id" "$file does not define $fn"
  elif ! not_ignored "$file" "$fn"; then
    bad "$id" "$file::$fn is #[ignore]d (an ignored test proves nothing)"
  elif ! why="$(source_invariant "$invariant" 2>&1)"; then
    bad "$id" "$invariant: $why"
  else
    ok "$id" "$desc — $file::$fn is defined and un-ignored; source invariant '$invariant' holds"
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "researcher_tool_schemas_acceptance_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "researcher_tool_schemas_acceptance_proof: FAILED" >&2
  exit 1
fi
echo "researcher_tool_schemas_acceptance_proof: ${only:-all ${#ROWS[@]} scenarios} ok"
