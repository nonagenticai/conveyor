#!/usr/bin/env bash
# conveyor#2787 — C2 project registration acceptance harness.
#
# One labelled scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/c2_registration.sh
# Reads only committed files with python3/git/bash; no network, gh, node or cargo.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

pass=0
fail=0

# @verify=C2REG.1
check_C2REG.1() {
  python3 -I - <<'PY'
import json, pathlib, sys
s = json.loads(pathlib.Path("seed/programme.json").read_text())
d = json.loads(pathlib.Path("seed/programme-definition.json").read_text())
assert isinstance(s["projects"], list) and len(s["projects"]) == 75
assert isinstance(d["projects"], dict) and len(d["projects"]) == 75
pk = {p["key"] for p in s["projects"]}
assert pk == set(d["projects"]), (pk ^ set(d["projects"]))
c2 = next((p for p in s["projects"] if p.get("key") == "C2"), None)
assert c2 is not None
m = c2["meta"]
assert m["track"] == "maturity"
assert m["tranche"] == 15
assert m["plan"] == "docs/plans/maturity/C2-data-governance-and-management.md"
assert m["issues"] == [2781, 2782, 2783, 2784, 2796]
assert c2["programme_stage"] == "capability"
assert c2["status"] == "active"
assert d["projects"]["C2"] == {"adm_phase": "G", "programme_stage": "capability"}
cov = pathlib.Path("scripts/build-coverage.py").read_text()
si = cov.index("SLICE_EVIDENCE")
ci = cov.index('"C2": {', si)
assert "docs/plans/maturity/C2-data-governance-and-management.md" in cov[ci:ci + 200]
t15 = [t for t in d["tranches"] if t.get("number") == 15]
assert len(t15) == 1 and "C2" in t15[0]["exit"]
PY
}

# @verify=C2REG.2
check_C2REG.2() {
  python3 -I - <<'PY'
import json, pathlib
claims = json.loads(pathlib.Path("docs/evidence/claims.json").read_text())
rows = claims["rows"] if isinstance(claims, dict) else claims
hits = [r for r in rows if isinstance(r, dict) and r.get("id") == "project:C2"]
assert len(hits) == 1, len(hits)
r = hits[0]
assert r.get("kind") == "project", r.get("kind")
# #3143: C2 carries an executable acceptance manifest and a measured receipt, so the row is
# receipt-derived (PROVEN or UNPROVEN naming its first failing check), never HONEST-EMPTY.
assert r.get("verdict") in {"PROVEN", "UNPROVEN"}, r.get("verdict")
assert "acceptance/programme/C2.toml" in str(r.get("probe") or ""), r.get("probe")
assert pathlib.Path("acceptance/programme/C2.toml").is_file()
assert pathlib.Path("docs/evidence/rework/C2.json").is_file()
assert r.get("claimed_status") in {"planned", "unproven"}, r.get("claimed_status")
programme_path = pathlib.Path("docs/design/data/programme.json")
if programme_path.is_file():
    programme = json.loads(programme_path.read_text())
    issue_registry = programme.get("issue_registry") if isinstance(programme, dict) else {}
    irows = issue_registry.get("issues") if isinstance(issue_registry, dict) else []
    by_num = {row.get("number"): row for row in irows if isinstance(row, dict)}
    for n in (2781, 2782, 2783, 2784, 2796):
        row = by_num.get(n)
        assert row is not None, n
        # the five C2 units have closed since registration; the refreshed registry records
        # their live state, so accept either state and keep the C2 label and readiness checks.
        assert row.get("state") in {"OPEN", "CLOSED"}, (n, row.get("state"))
        names = {l.get("name") for l in row.get("labels", []) if isinstance(l, dict)}
        assert "C2" in names, (n, names)
        assert "readiness" in row and row["readiness"] is not None, n
PY
}

# @verify=C2REG.3
check_C2REG.3() {
  python3 -I - <<'PY'
import hashlib, pathlib
p = pathlib.Path("docs/SPEC_V2.md")
raw = p.read_bytes()
lines = raw.decode("utf-8").splitlines()
assert any(l.startswith("| **C2** |") for l in lines)
assert any(l.startswith("| **D87** |") for l in lines)
assert any(l.startswith("### 15.1 V2 decisions (D28–D100") for l in lines)
digest = hashlib.sha256(raw).hexdigest()
src = pathlib.Path("crates/actions/src/proof/programme.rs").read_text()
assert f'pub const SPEC_V2_SHA256: &str = "{digest}";' in src, digest
PY
}

# @verify=C2REG.4
check_C2REG.4() {
  python3 -I - <<'PY'
import pathlib, re
files = [
    "docs/plans/maturity/C2-data-governance-and-management.md",
    "docs/plans/inception/C2/00-project-brief.md",
    "docs/plans/inception/C2/01-inception-analysis.md",
    "docs/plans/inception/C2/02-architecture-design.md",
]
for f in files:
    p = pathlib.Path(f)
    assert p.is_file() and p.stat().st_size > 0, f
plan = pathlib.Path(files[0]).read_text()
for h in ("# C2 — Data governance and management", "## 4. Deliverables",
          "## 9. Acceptance", "## 10. Programme artefacts and the application surface",
          "## 11. Not claimed"):
    assert h in plan, h
for token in ("C2-D5", "#2796", "ArchiMate", "UML", "BPMN", "BDD Gherkin"):
    assert token in plan, token
dos = pathlib.Path("docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md").read_text()
m = re.search(r"^## .*C2 — ", dos, re.M)
assert m is not None
after = dos[m.end():]
nxt = re.search(r"^## ", after, re.M)
sec = after[:nxt.start()] if nxt else after
assert "Dependencies (seed" in sec or dos.count("Dependencies (seed") >= 17
idx = pathlib.Path("docs/plans/00-INDEX.md").read_text()
assert "docs/plans/maturity/C2-data-governance-and-management.md" in idx
PY
}

# @verify=C2REG.5
check_C2REG.5() {
  python3 -I - <<'PY'
import pathlib, re
A = pathlib.Path("docs/plans/architecture")
scope = pathlib.Path("docs/design/scope.js").read_text()
assert '"C1", "C2"' in scope
cur = (A / "current-state.md").read_text()
assert "75 project rows" in cur
assert "82 project rows" in cur
assert any("Total" in l and re.search(r"(?<!\d)82(?!\d)", l) for l in cur.splitlines() if l.startswith("|"))
assert "67 of 82 rows active" in cur
assert "`closed` 49, `active` 21" in cur
assert "**37** rows with open units, **45** without" in cur
for row in ("| `built` | 16", "| `planned` | 14", "| `unproven` | 50", "| `standing` | 1", "| `archived` | 1"):
    assert row in cur, row
assert "37 of 82 project rows measure zero actions" in cur
assert "48 of 82 measure" in cur
for stale in ("72 project rows", "49 of 72 rows", "81 project rows", "66 of 81 rows"):
    assert stale not in cur, stale
assert "Data domain (as-is)" in cur
fut = (A / "future-state.md").read_text()
assert "G-04" in fut and "37/82" in fut and "48 zero actions" in fut and "50/82" in fut
for stale in ("30/72", "49/72", "36/81", "47 zero actions", "55/81"):
    assert stale not in fut, stale
assert "Gap closure matrix" in fut
assert len(re.findall(r"^\| \*\*G-", fut, re.M)) >= 13
plat = (A / "plateau-plan.md").read_text()
assert "the 5 projects" in plat
assert "75 project rows" in plat
assert "82 rows" in plat
assert any(l.startswith("| C2 | maturity | 15 |") for l in plat.splitlines())
assert "326 migration files" in plat
assert "444 action declarations" in plat
assert "37 zero-measured rows" in plat
assert "19 are `PROVEN`" in plat and "39 are `UNPROVEN`" in plat and "24 `NONE`" in plat
assert "Of 82 rows 50 are `unproven`, 14 `planned`, 1 `standing` and 1 `archived`" in plat
for stale in ("71 project rows", "72 rows", "66 of 72", "49 rows are", "the 4 projects",
              "81 rows", "36 zero-measured rows", "441 action declarations", "284 migration files"):
    assert stale not in plat, stale
sbt = (A / "state-by-tranche.md").read_text()
assert any(l.startswith("| C2 |") for l in sbt.splitlines())
assert "75 rows" in sbt
assert "23 rows" in sbt
assert len(re.findall(r"^### 3\.", sbt, re.M)) == 17
for stale in ("72 rows", "71 project rows", "19 rows", "Fifty-eight earlier rows", "S08/S10 are the only"):
    assert stale not in sbt, stale
cap = (A / "capability-model.md").read_text()
assert "T5, T11, S17–S21, C1, C2" in cap
assert len(re.findall(r"^\| \*\*C-", cap, re.M)) >= 17
pa = (A / "programme-architecture.md").read_text()
assert "T11, S17–S21, C1, C2" in pa
D = pathlib.Path("docs/design/architecture/diagrams")
expect = {
    "capability-envelope": ["Measurement and improvement C1, C2"],
    "programme-capability-map": ["C1 · C2"],
    "plateau-roadmap": ['P_C2["C2"]', "PT15 --> P_C2"],
    "future-state-transition": ["C2 data governance", "50/82"],
}
for key, needles in expect.items():
    mmd = (D / f"{key}.mmd").read_text()
    for n in needles:
        assert n in mmd, (key, n)
    for theme in ("light", "dark"):
        svg = D / f"{key}.{theme}.svg"
        assert svg.is_file() and svg.stat().st_size > 1000, str(svg)
js = pathlib.Path("docs/design/architecture.js").read_text()
a = js.index("const SOURCES = {")
b = js.index("const DIAGRAMS = {")
region = js[a:b]
for key in expect:
    m = re.search(r'"%s":\s*`([^`]*)`' % re.escape(key), region, re.S)
    assert m is not None, key
    mmd = (D / f"{key}.mmd").read_text()
    assert m.group(1).strip() == mmd.strip(), key
PY
}

# @verify=C2REG.6
check_C2REG.6() {
  python3 -I - <<'PY'
import pathlib
store_src = pathlib.Path("crates/store/src/seed_programme.rs").read_text()
assert "assert_eq!(definition.projects.len(), 75);" in store_src
store_test = pathlib.Path("crates/store/tests/seed_programme.rs").read_text()
assert '"the programme and its 75 projects"' in store_test
assert "assert_eq!(projects, 75);" in store_test
assert "counts.created, 76" in store_test
run_test = pathlib.Path("crates/store/tests/seed_runnability.rs").read_text()
assert 'first[0].1.created, 76, "the programme and its 75 projects"' in run_test
assert "first[0].1.boards_created, 74," in run_test
assert "assert_eq!(boards, 74);" in run_test
refresh = pathlib.Path("crates/actions/tests/programme_refresh.rs").read_text()
assert 'output(&body)["created"], 76' in refresh
assert 'output(&body)["boards_created"],\n        74,' in refresh
assert '75, "the tenant owns the seeded projects"' in refresh
assert 'output(&body)["skipped"], 76' in refresh
safe = pathlib.Path("crates/actions/tests/safe_levels.rs").read_text()
assert 'assert_eq!(linked, 75, "all 75 seeded projects carry a tranche");' in safe
for t in (store_src, store_test, run_test, refresh, safe):
    assert "the programme and its 71 projects" not in t
    assert "all 71 seeded projects" not in t
PY
}

# @verify=C2REG.7
check_C2REG.7() {
  python3 -I - <<'PY'
import json, pathlib, re
s = json.loads(pathlib.Path("seed/programme.json").read_text())
c2 = next(p for p in s["projects"] if p.get("key") == "C2")
nums = c2["meta"]["issues"]
assert nums == [2781, 2782, 2783, 2784, 2796], nums
programme_path = pathlib.Path("docs/design/data/programme.json")
if programme_path.is_file():
    programme = json.loads(programme_path.read_text())
    issue_registry = programme.get("issue_registry") if isinstance(programme, dict) else {}
    irows = issue_registry.get("issues") if isinstance(issue_registry, dict) else []
    by_num = {row.get("number"): row for row in irows if isinstance(row, dict)}
    for n in nums:
        row = by_num.get(n)
        assert row is not None, n
        names = {l.get("name") for l in row.get("labels", []) if isinstance(l, dict)}
        assert "C2" in names, (n, names)
dos = pathlib.Path("docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md").read_text()
m = re.search(r"^## .*C2 — ", dos, re.M)
assert m is not None
after = dos[m.end():]
nxt = re.search(r"^## ", after, re.M)
sec = after[:nxt.start()] if nxt else after
assert "#2781" in sec and "#2784" in sec and "#2796" in sec
PY
}

run() {
  local id="$1" name="$2" fn="$3"
  if "$fn" >/dev/null 2>&1; then
    pass=$((pass + 1))
    printf 'ok: %s %s\n' "$id" "$name"
  else
    fail=$((fail + 1))
    printf 'FAIL: %s %s\n' "$id" "$name"
  fi
}

run C2REG.1 "seed, definition and coverage agree on C2 and 75 projects" check_C2REG.1
run C2REG.2 "claims row and issue registry carry C2" check_C2REG.2
run C2REG.3 "SPEC_V2 rows, D100 heading and digest pin" check_C2REG.3
run C2REG.4 "plan, inception, dossier and index name C2" check_C2REG.4
run C2REG.5 "scope, architecture docs and diagrams include C2" check_C2REG.5
run C2REG.6 "Rust seed tests and actions tests use 75/76/74" check_C2REG.6
run C2REG.7 "the five C2 units are attached in seed, registry and dossier" check_C2REG.7

[ "$fail" -eq 0 ]
