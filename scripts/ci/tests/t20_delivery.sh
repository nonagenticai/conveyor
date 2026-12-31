#!/usr/bin/env bash
# Fixture for unit #1775: the T20 delivery pack, read from the tree, never from the live record.
#
#   T20-PACK.1      the fourteen plan documents, the 18-row artefact register and its pointers
#   T20-SEED.1      seed/programme.json's T20 at tranche 5; the tranche rows' projects name the
#                   projects they cover; both seed files parse
#   T20-PORTFOLIO.1 the design's portfolio scope kind, portfolio-root resolution and the
#                   "design only — no migration" statement
#   T20-A5.1        the governance-chain driver profile: it compiles, imports without a live
#                   call, and carries the seven REQUIRED_TYPES artefacts, entries and links
#
# No network, no docker, no live reads.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $1"; }
bad() { fail=$((fail + 1)); echo "FAIL: $1"; }

PACK=docs/plans/T20

# ── T20-PACK.1: the pack is exactly the fourteen expected documents ────────────────────────
# @verify=T20-PACK.1
expected="artifact-register
architecture-design
bdd-pack
closure-review
compliance-review
delivery-contract
evidence
inception-analysis
msp-profile
project-brief
project-wbs-baseline-registers
safe-epic
self-development-arming-decisions
statement-of-architecture-work"
actual="$(
  for f in "$PACK"/*.md; do
    [ -e "$f" ] || continue
    basename "$f" .md
  done | sort
)"
want="$(printf '%s\n' "$expected" | sort)"
count="$(printf '%s\n' "$actual" | grep -c . || true)"
[ "$count" -eq 14 ] \
  && ok "the T20 pack carries fourteen .md files" \
  || bad "the T20 pack must carry fourteen .md files (found $count)"
if [ "$actual" = "$want" ]; then
  ok "the T20 pack files are exactly the fourteen expected documents"
else
  bad "the T20 pack file set differs from the expected fourteen"
  printf 'expected:\n%s\nactual:\n%s\n' "$want" "$actual"
fi

register="$PACK/artifact-register.md"
missing_rows=""
for n in {0..17}; do
  grep -qE "^\| T20-A${n} \|" "$register" || missing_rows="$missing_rows T20-A$n"
done
rows="$(grep -cE '^\| T20-A[0-9]+ \|' "$register" || true)"
[ -z "$missing_rows" ] \
  && ok "the register lists rows T20-A0 through T20-A17" \
  || bad "the register is missing rows:$missing_rows"
[ "$rows" -eq 18 ] \
  && ok "the register carries 18 artefact rows" \
  || bad "the register must carry 18 artefact rows (found $rows)"

pointers="$(grep -oE 'docs/plans/T20/[A-Za-z0-9._-]+\.md' "$register" | sort -u || true)"
if [ -z "$pointers" ]; then
  bad "the register must cite docs/plans/T20/*.md pointers"
else
  unresolved=""
  for p in $pointers; do
    [ -f "$p" ] || unresolved="$unresolved $p"
  done
  [ -z "$unresolved" ] \
    && ok "every docs/plans/T20/*.md pointer in the register resolves" \
    || bad "register pointers that do not resolve:$unresolved"
fi

# ── T20-SEED.1: the seed agreement ─────────────────────────────────────────────────────────
# @verify=T20-SEED.1
if seed_out=$(python3 - <<'PY'
import json
import pathlib
import sys

failed = False


def ok(msg):
    print(f"ok: {msg}")


def bad(msg):
    global failed
    failed = True
    print(f"FAIL: {msg}")


try:
    programme = json.loads(pathlib.Path("seed/programme.json").read_text(encoding="utf-8"))
    ok("seed/programme.json parses as JSON")
except Exception as exc:  # noqa: BLE001 - the fixture must report, not crash
    programme = None
    bad(f"seed/programme.json does not parse: {exc}")

if programme is not None:
    t20 = next((p for p in programme.get("projects", []) if p.get("key") == "T20"), None)
    if t20 is None:
        bad("seed/programme.json has no T20 project")
    else:
        tranche = (t20.get("meta") or {}).get("tranche")
        if tranche == 5:
            ok("seed/programme.json's T20 carries meta.tranche == 5")
        else:
            bad(f"seed/programme.json's T20 meta.tranche is {tranche!r}, not 5")

try:
    definition = json.loads(
        pathlib.Path("seed/programme-definition.json").read_text(encoding="utf-8")
    )
    ok("seed/programme-definition.json parses as JSON")
except Exception as exc:  # noqa: BLE001 - the fixture must report, not crash
    definition = None
    bad(f"seed/programme-definition.json does not parse: {exc}")

if definition is not None:
    tranche = next(
        (t for t in definition.get("tranches", []) if t.get("number") == 5), None
    )
    if tranche is None:
        bad("seed/programme-definition.json has no tranche 5")
    else:
        projects = tranche.get("projects") or []
        missing = [name for name in ("T20",) if name not in projects]
        if missing:
            bad(f"tranche 5's projects do not name: {', '.join(missing)}")
        else:
            ok("tranche 5's projects name T20")
    tranche10 = next(
        (t for t in definition.get("tranches", []) if t.get("number") == 10), None
    )
    if tranche10 is None:
        bad("seed/programme-definition.json has no tranche 10")
    else:
        projects10 = tranche10.get("projects") or []
        missing = [name for name in ("S12", "T5") if name not in projects10]
        if missing:
            bad(f"tranche 10's projects do not name: {', '.join(missing)}")
        else:
            ok("tranche 10's projects name S12 and T5")

sys.exit(1 if failed else 0)
PY
); then
  seed_rc=0
else
  seed_rc=$?
fi
printf '%s\n' "$seed_out"
pass=$((pass + $(printf '%s\n' "$seed_out" | grep -c '^ok: ' || true)))
seed_fails="$(printf '%s\n' "$seed_out" | grep -c '^FAIL: ' || true)"
fail=$((fail + seed_fails))
if [ "$seed_rc" -ne 0 ] && [ "$seed_fails" -eq 0 ]; then
  bad "the seed JSON assertions crashed before reporting"
fi

# ── T20-PORTFOLIO.1: the portfolio scope kind, the root resolution, the design-only note ───
# @verify=T20-PORTFOLIO.1
design="$PACK/architecture-design.md"
grep -qF '`portfolio` joins the `scope_kind` vocabulary' "$design" \
  && ok "the design adds portfolio to the scope_kind vocabulary" \
  || bad "the design must add portfolio to the scope_kind vocabulary"
grep -qF 'portfolio-root resolution' "$design" \
  && ok "the design carries the portfolio-root resolution" \
  || bad "the design must carry the portfolio-root resolution"
grep -qE 'design only.*no migration' "$design" \
  && ok "the design states portfolio is design only with no migration" \
  || bad "the design must state portfolio is design only with no migration"

# ── T20-A5.1: the governance-chain driver profile ──────────────────────────────────────────
# @verify=T20-A5.1
PYCACHE="$(mktemp -d "${TMPDIR:-/tmp}/t20-delivery.XXXXXX")"
trap 'rm -rf "$PYCACHE"' EXIT

if PYTHONPYCACHEPREFIX="$PYCACHE" python3 -m py_compile scripts/governance-chain.py; then
  ok "scripts/governance-chain.py compiles"
else
  bad "scripts/governance-chain.py must compile (py_compile)"
fi

if profile_out=$(PYTHONPYCACHEPREFIX="$PYCACHE" python3 - <<'PY'
import importlib.util
import sys

spec = importlib.util.spec_from_file_location(
    "governance_chain_t20", "scripts/governance-chain.py"
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

failed = False


def ok(msg):
    print(f"ok: {msg}")


def bad(msg):
    global failed
    failed = True
    print(f"FAIL: {msg}")


required = list(module.REQUIRED_TYPES)
profile = module.PROFILES.get("T20")
if profile is None:
    bad("PROFILES has no T20 entry")
    sys.exit(1)

if len(required) == 7:
    ok("REQUIRED_TYPES names the seven artefact types")
else:
    bad(f"REQUIRED_TYPES names {len(required)} types, not seven")

artefacts = profile["artefacts"]
keys = set(artefacts)
if keys == set(required):
    ok("PROFILES['T20'] carries exactly the REQUIRED_TYPES artefacts")
else:
    bad(
        "PROFILES['T20'] artefact keys differ: missing "
        f"{sorted(set(required) - keys)}, extra {sorted(keys - set(required))}"
    )

empty = sorted(key for key, artefact in artefacts.items() if not artefact.get("entries"))
if empty:
    bad(f"artefacts with no entries: {', '.join(empty)}")
else:
    ok("every T20 artefact carries entries")

links = profile["links"]
if len(links) != 7:
    bad(f"PROFILES['T20'] has {len(links)} links, not seven")
else:
    dangling = [
        (source, target, kind)
        for source, target, kind in links
        if source not in keys or target not in keys
    ]
    if dangling:
        bad(f"links with non-artefact endpoints: {dangling}")
    else:
        ok("the seven T20 links have artefact-key endpoints")

sys.exit(1 if failed else 0)
PY
); then
  profile_rc=0
else
  profile_rc=$?
fi
printf '%s\n' "$profile_out"
pass=$((pass + $(printf '%s\n' "$profile_out" | grep -c '^ok: ' || true)))
profile_fails="$(printf '%s\n' "$profile_out" | grep -c '^FAIL: ' || true)"
fail=$((fail + profile_fails))
if [ "$profile_rc" -ne 0 ] && [ "$profile_fails" -eq 0 ]; then
  bad "the governance-chain profile assertions crashed before reporting"
fi

# @verify=T20-A5.2
# The live read-back path the delivery records against the record: the CLI carries --check and
# every apply ends by running it. The live execution itself is recorded on the unit issue.
if grep -q 'group.add_argument("--check"' scripts/governance-chain.py \
   && grep -q 'return check()' scripts/governance-chain.py; then
  ok "the governance chain wires the --check read-back and every apply ends with it"
else
  bad "the governance chain must wire --check and end apply() with it"
fi

echo "t20_delivery: passed=$pass failed=$fail"
exit "$fail"
