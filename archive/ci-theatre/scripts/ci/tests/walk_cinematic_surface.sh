#!/usr/bin/env bash
# conveyor#3046 — the walk-game cinematic rework surface at HEAD.
#
# Offline acceptance harness for the five @verify scenarios of issue #3046:
#
# @verify=WC.1 the new world, model, shell and building modules are wired into the crate:
#              every `mod` declaration resolves and every source file is reachable from lib.rs
# @verify=WC.2 main's wave-8 catalogue survives the rebase: wave8_catalog.rs is byte-identical
#              to origin/main's blob and declared in tests/all.rs
# @verify=WC.3 the directory surface has an executable e2e: directory.world.spec.ts carries real
#              cases, is matched by the Playwright interaction project and the bevy workflow
#              triggers on the crate
# @verify=WC.4 the walk coverage census and route grounding gates exit 0
# @verify=WC.5 the reference-gaps note resolves every module link, keeps the named open gaps and
#              carries the rework sections with their modules
#
# The live compile verdict (preflight.yml) and the executed directory e2e run id are recorded on
# the issue/PR; this harness proves the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/walk_cinematic_surface.sh [WC.1|WC.2|WC.3|WC.4|WC.5]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(WC.1 WC.2 WC.3 WC.4 WC.5)
fi
for id in "${ids[@]}"; do
  case "$id" in
    WC.1|WC.2|WC.3|WC.4|WC.5) ;;
    *) echo "usage: $0 [WC.1|WC.2|WC.3|WC.4|WC.5]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want WC.1; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, re, sys

root = pathlib.Path("crates/walk-game/src")
mod_re = re.compile(
    r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;", re.M
)
expected = [
    "world/activity.rs", "world/activity/discovery.rs", "world/activity/result.rs",
    "world/activity/ledger.rs", "world/contact.rs", "world/monitor.rs", "world/pulse.rs",
    "world/reticle.rs", "world/toolbox.rs", "world/trail.rs", "world/clean_view.rs",
    "world/notebook.rs", "world/character/features.rs", "world/character/hair.rs",
    "world/character/wardrobe.rs",
    "model/activity.rs", "model/camera.rs", "model/character_motion.rs",
    "model/character_motion/attention.rs", "model/character_motion/face.rs",
    "model/character_motion/hair.rs", "model/journey.rs", "model/round.rs",
    "model/routine.rs", "model/locomotion/feet.rs", "model/observations.rs",
    "building/materials/signs.rs", "building/scene/stairs.rs", "building/scene/furniture.rs",
    "building/scene/bounce.rs", "building/workstations.rs", "shell/directory/people.rs",
]
missing_expected = [p for p in expected if not (root / p).is_file()]
visited = set()
missing_mods = []

def visit(path: pathlib.Path) -> None:
    if path in visited:
        return
    visited.add(path)
    text = path.read_text(errors="replace")
    for name in mod_re.findall(text):
        base = path.parent if path.name in ("mod.rs", "lib.rs") else path.parent / path.stem
        cand = base / (name + ".rs")
        if not cand.is_file():
            cand = base / name / "mod.rs"
        if not cand.is_file():
            missing_mods.append(f"{path}: mod {name}")
            continue
        visit(cand)

visit(root / "lib.rs")
all_rs = {p for p in root.rglob("*.rs")}
orphans = sorted(str(p) for p in all_rs - visited)
problems = []
if missing_expected:
    problems.append("new modules absent: " + ", ".join(missing_expected))
if missing_mods:
    problems.append("unresolved mod declarations: " + "; ".join(missing_mods[:8]))
if orphans:
    problems.append("source files unreachable from lib.rs: " + ", ".join(orphans[:8]))
if problems:
    print("; ".join(problems))
    sys.exit(1)
print(f"{len(expected)} rework modules wired; {len(visited)} source files reachable from lib.rs")
PY
)"; then
    ok "WC.1 the cinematic modules are wired and reachable: $out"
  else
    bad "WC.1 the cinematic module tree does not resolve: $out"
  fi
fi

if want WC.2; then
  path=crates/walk-game/tests/wave8_catalog.rs
  if [ ! -f "$path" ]; then
    bad "WC.2 $path is missing at HEAD"
  elif ! grep -q 'mod wave8_catalog;' crates/walk-game/tests/all.rs; then
    bad "WC.2 tests/all.rs does not declare wave8_catalog"
  elif head_blob="$(git rev-parse "HEAD:$path" 2>/dev/null)" \
    && main_blob="$(git rev-parse "origin/main:$path" 2>/dev/null)" \
    && [ "$head_blob" = "$main_blob" ]; then
    ok "WC.2 $path is identical to origin/main ($head_blob) and declared in tests/all.rs"
  elif main_blob="$(git rev-parse "origin/main:$path" 2>/dev/null)" && [ -n "$main_blob" ]; then
    bad "WC.2 $path differs from origin/main's blob"
  else
    bad "WC.2 cannot compare $path with origin/main (origin/main missing?)"
  fi
fi

if want WC.3; then
  spec=crates/walk-game/e2e/directory.world.spec.ts
  cfg=crates/walk-game/e2e/playwright.config.ts
  wf=.github/workflows/bevy.yml
  if [ ! -f "$spec" ]; then
    bad "WC.3 $spec is missing at HEAD"
  elif grep -Eq 'test\.(skip|only)\(' "$spec"; then
    bad "WC.3 $spec contains a skipped or exclusive test"
  elif [ "$(grep -c '^[[:space:]]*test(' "$spec")" -lt 5 ]; then
    bad "WC.3 $spec carries fewer than five executable test cases"
  elif ! grep -q 'INTERACTION = /(world|' "$cfg"; then
    bad "WC.3 $cfg does not match *.world.spec.ts in the interaction project"
  elif ! grep -Eq '^[[:space:]]*- "crates/walk-game/\*\*"' "$wf"; then
    bad "WC.3 $wf does not trigger on crates/walk-game/**"
  elif ! grep -q 'npm run e2e' "$wf"; then
    bad "WC.3 $wf does not run the e2e suite"
  else
    ok "WC.3 $spec has $(grep -c '^[[:space:]]*test(' "$spec") cases, runs in the interaction project and triggers the bevy e2e suite"
  fi
fi

if want WC.4; then
  if out="$(python3 scripts/build-walk-coverage.py --check --game 2>&1)"; then
    ok "WC.4 build-walk-coverage.py --check --game exited 0 ($(printf '%s' "$out" | tail -1))"
  else
    bad "WC.4 build-walk-coverage.py --check --game failed: $(printf '%s' "$out" | tail -3 | tr '\n' ' ')"
  fi
  if out="$(python3 -I scripts/ci/walk-grounding-check.py --routes --record docs/evidence/walk-census.json 2>&1)"; then
    ok "WC.4 walk-grounding-check.py --routes exited 0 ($(printf '%s' "$out" | tail -1))"
  else
    bad "WC.4 walk-grounding-check.py --routes failed: $(printf '%s' "$out" | tail -3 | tr '\n' ' ')"
  fi
fi

if want WC.5; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, re, sys

doc = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md")
if not doc.is_file():
    print("missing " + str(doc))
    sys.exit(1)
text = doc.read_text(encoding="utf-8")
links = re.findall(r"\]\(([^)#]+)\)", text)
missing = []
code_links = 0
for link in links:
    if link.startswith("http://") or link.startswith("https://"):
        continue
    target = (doc.parent / link).resolve()
    if not target.exists():
        missing.append(link)
    if any(token in link for token in ("crates/", "scripts/", "web/")):
        code_links += 1
open_gaps = ["Dedicated Kata lift", "Player presence and shared view", "Company finder and operator index"]
absent_open = [gap for gap in open_gaps if gap not in text]
rework_sections = len(re.findall(r"^## .*· 2026-12-(?:18|20|21)", text, re.M))
still_open = text.count("Still open")
problems = []
if missing:
    problems.append("unresolved links: " + ", ".join(missing[:8]))
if absent_open:
    problems.append("named open gaps missing: " + ", ".join(absent_open))
if code_links < 40:
    problems.append(f"only {code_links} module links resolve (expected the rework modules)")
if rework_sections < 10:
    problems.append(f"only {rework_sections} dated rework sections")
if still_open < 1:
    problems.append("no 'Still open' note remains for the unclosed gaps")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print(f"{len(links)} links resolve ({code_links} module links); {rework_sections} rework sections; {still_open} open-gap notes")
PY
)"; then
    ok "WC.5 the reference-gaps note is reconciled: $out"
  else
    bad "WC.5 the reference-gaps note is not reconciled: $out"
  fi
fi

exit "$fail"
