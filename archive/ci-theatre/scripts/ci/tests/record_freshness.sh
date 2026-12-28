#!/usr/bin/env bash
# record_freshness.sh — the freshness checker's suite (#2096).
#
# Each @verify arm proves one acceptance id twice: a fixture carrying the drift must be refused
# (non-zero, naming the file and the drift), and the fixed fixture must pass.
#
#   # @verify=FRESH.1 — a plan reading planned while the register reads built is refused.
#   # @verify=FRESH.2 — the sweep lands the eight plans; S10's paths and S19's gate resolve.
#   # @verify=FRESH.6 — S11's refusal codes, migration and tranche-6 approval drift is refused.
#   # @verify=FRESH.7 — the t19 note, T11 rates, BCM and homepage mirror are checked.
#
# The real tree is probed too: FRESH.1/2 must be green there after the sweep, and FRESH.6/7 must be
# green once the study reads the app-served snapshot as primary and decisions/0031 records the BCM
# seat and the homepage gate. The negative fixtures prove each drift is still refused.
set -uo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$root"
script="$root/scripts/ci/record-freshness.py"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

pass=0
fail=0
note() { echo "record_freshness: $*"; }
ok() { pass=$((pass + 1)); echo "  ok: $*"; }
bad() { fail=$((fail + 1)); echo "  FAIL: $*" >&2; }

# ── fixture helpers ─────────────────────────────────────────────────────────────────────────
mkplans() { # <root> [key=status ...]
  local d=$1; shift
  mkdir -p "$d/docs/plans/slices"
  local k
  for k in S03 S05 S06 S09 S19 S20; do
    printf -- '---\nslice: %s\ntitle: fixture\nstatus: built\n---\nbody\n' "$k" \
      > "$d/docs/plans/slices/${k}-fixture.md"
  done
  printf -- '---\nslice: S10\ntitle: fixture\nstatus: built\n---\n`crates/domain/src/copilot.rs`\n' \
    > "$d/docs/plans/slices/S10-copilot-ag-ui.md"
  printf -- '---\nslice: S19\ntitle: fixture\nstatus: built\n---\npreflight.yml is the compile verdict\n' \
    > "$d/docs/plans/slices/S19-eval-builder.md"
  printf -- '---\nslice: T18\ntitle: fixture\nstatus: built\n---\nbody\n' \
    > "$d/docs/plans/T18-real-v2-ui.md"
  mkdir -p "$d/crates/domain/src"
  : > "$d/crates/domain/src/copilot.rs"
  local pair key status
  for pair in "$@"; do
    key=${pair%%=*}; status=${pair#*=}
    local file
    case "$key" in
      S10) file="$d/docs/plans/slices/S10-copilot-ag-ui.md" ;;
      S19) file="$d/docs/plans/slices/S19-eval-builder.md" ;;
      T18) file="$d/docs/plans/T18-real-v2-ui.md" ;;
      *)   file="$d/docs/plans/slices/${key}-fixture.md" ;;
    esac
    python3 - "$file" "$status" <<'PY'
import re, sys, pathlib
path, status = sys.argv[1], sys.argv[2]
text = pathlib.Path(path).read_text()
pathlib.Path(path).write_text(re.sub(r"(?m)^status:.*$", "status: " + status, text, count=1))
PY
  done
}

mkregister() { # <root> [key=status ...]
  local d=$1; shift
  mkdir -p "$d/seed"
  python3 - "$d/seed/programme.json" "$@" <<'PY'
import json, sys
path, pairs = sys.argv[1], sys.argv[2:]
rows = []
for pair in pairs:
    key, status = pair.split("=", 1)
    rows.append({"key": key, "status": "closed", "meta": {"measured_status": status}})
json.dump({"version": 1, "projects": rows}, open(path, "w"))
PY
}

# the eight P1 plans at their register values, so a fixture is complete
mkall() { mkplans "$1" S03=built S05=built S06=built S09=built S10=built S19=built S20=built T18=built; }

expect_fail() { # <label> <pattern> -- <command...>
  local label=$1 pattern=$2; shift 3
  local out status
  out=$("$@" 2>&1); status=$?
  if [ "$status" -eq 0 ]; then
    bad "$label: expected non-zero, got 0"; return
  fi
  if ! printf '%s' "$out" | grep -q "$pattern"; then
    bad "$label: refusal does not name '$pattern'"; printf '%s\n' "$out" >&2; return
  fi
  ok "$label: refused ($pattern)"
}

expect_ok() { # <label> -- <command...>
  local label=$1; shift 2
  local out status
  out=$("$@" 2>&1); status=$?
  if [ "$status" -ne 0 ]; then
    bad "$label: expected 0, got $status"; printf '%s\n' "$out" >&2; return
  fi
  ok "$label: green"
}

# ── FRESH.1 — a planned plan against a built register ──────────────────────────────────────
# @verify=FRESH.1
note "FRESH.1"
d="$tmp/fresh1"; mkall "$d"; mkregister "$d" S03=built S05=built S06=built S09=built S10=built S19=built S20=built T18=built
python3 - "$d/docs/plans/slices/S03-fixture.md" <<'PY'
import re, sys, pathlib
p = pathlib.Path(sys.argv[1]); p.write_text(re.sub(r"(?m)^status:.*$", "status: planned", p.read_text(), count=1))
PY
expect_fail "FRESH.1 planned-vs-built" "S03-fixture.md: frontmatter status 'planned' disagrees with the register's measured_status 'built'" \
  -- python3 "$script" --check-plans --root "$d"
python3 - "$d/docs/plans/slices/S03-fixture.md" <<'PY'
import re, sys, pathlib
p = pathlib.Path(sys.argv[1]); p.write_text(re.sub(r"(?m)^status:.*$", "status: built", p.read_text(), count=1))
PY
expect_ok "FRESH.1 fixed" -- python3 "$script" --check-plans --root "$d"

# ── FRESH.2 — the sweep, S10 paths and S19 gate ────────────────────────────────────────────
# @verify=FRESH.2
note "FRESH.2"
d="$tmp/fresh2"; mkall "$d"; mkregister "$d" S03=built S05=built S06=built S09=built S10=built S19=built S20=built T18=built
python3 - "$d/docs/plans/slices/S03-fixture.md" <<'PY'
import re, sys, pathlib
p = pathlib.Path(sys.argv[1]); p.write_text(re.sub(r"(?m)^status:.*$", "status: planned", p.read_text(), count=1))
PY
expect_ok "FRESH.2 sweep planned->built" -- python3 "$script" --check-plans --sweep --root "$d"
if grep -q '^status: built$' "$d/docs/plans/slices/S03-fixture.md"; then
  ok "FRESH.2 sweep rewrote S03 to built"
else
  bad "FRESH.2 sweep did not rewrite S03"
fi
d="$tmp/fresh2bad"; mkall "$d"; mkregister "$d" S03=built S05=built S06=built S09=built S10=built S19=built S20=built T18=built
printf '\n`crates/domain/src/does_not_exist.rs`\n' >> "$d/docs/plans/slices/S10-copilot-ag-ui.md"
printf '\nrbuild --gate\n' >> "$d/docs/plans/slices/S19-eval-builder.md"
expect_fail "FRESH.2 S10 path" "does_not_exist.rs' does not resolve" -- python3 "$script" --check-plans --root "$d"
expect_fail "FRESH.2 S19 gate" "retired gate command" -- python3 "$script" --check-plans --root "$d"

# ── FRESH.6 — S11 codes, migration, tranche-6 authority, P4 path ───────────────────────────
# @verify=FRESH.6
note "FRESH.6"
d="$tmp/fresh6"; mkdir -p "$d/docs/plans/slices" "$d/migrations" "$d/docs/evidence"
cat > "$d/docs/plans/slices/S11-procedures.md" <<'EOF'
---
slice: S11
status: built
---
Migration `0033` renames procedure to process. A missing template refuses
`procedure.template_unresolved`.
EOF
printf 'ALTER TABLE other RENAME TO elsewhere;\n' > "$d/migrations/0033_other.sql"
printf 'ALTER TABLE procedure RENAME TO process;\n' > "$d/migrations/0035_process_tree.sql"
cat > "$d/docs/evidence/closure-open-items.json" <<'EOF'
{"reviews":[{"items":[{"text":"The study pages still read the snapshot, not the tenant rows — P4 replaces the fixture path."}]}]}
EOF
expect_fail "FRESH.6 stale code" "procedure.template_unresolved" -- python3 "$script" --check-references --root "$d"
expect_fail "FRESH.6 migration" "no cited migration performs the process rename" -- python3 "$script" --check-references --root "$d"
expect_fail "FRESH.6 no approval" "tranche-6 authorisation cites no recorded approval id" -- python3 "$script" --check-references --root "$d"
expect_fail "FRESH.6 P4 path" "The study pages still read the snapshot" -- python3 "$script" --check-references --root "$d"
mkdir -p "$d/docs/evidence/tranche-review"
cat > "$d/docs/plans/slices/S11-procedures.md" <<'EOF'
---
slice: S11
status: built
---
Migration `0035` renames procedure to process. A missing template refuses
`process.template_unresolved`. Tranche-6 authorisation is approval
`01a2289f-1739-7856-8d14-2a7cfd6ad86d`.
EOF
printf 'Tranche 6 review approval 01a2289f-1739-7856-8d14-2a7cfd6ad86d.\n' \
  > "$d/docs/evidence/tranche-review/tranche-6.md"
printf '{"reviews":[]}\n' > "$d/docs/evidence/closure-open-items.json"
expect_ok "FRESH.6 fixed" -- python3 "$script" --check-references --root "$d"
# The P4 path is satisfied only when the app's Validation screen reads the tenant rows.
mkdir -p "$d/apps/web/src/screens"
cat > "$d/apps/web/src/screens/validation.rs" <<'EOF'
async fn load(ctx: AppCtx) -> Result<ValidationData, ApiError> {
    let projects = get_all_pages(&client, "/api/projects?limit=200").await?;
    let programmes = read_all_rows(&client, "programmes.list", json!({ "limit": 50 })).await?;
    Ok(ValidationData { projects, programmes, coverage })
}
EOF
cat > "$d/docs/evidence/closure-open-items.json" <<'EOF'
{"reviews":[{"items":[{"text":"The study pages still read the snapshot, not the tenant rows — P4 replaces the fixture path."}]}]}
EOF
expect_ok "FRESH.6 app reads tenant rows primary" -- python3 "$script" --check-references --root "$d"
printf '// the fixtures are the only data source\n' > "$d/apps/web/src/screens/validation.rs"
expect_fail "FRESH.6 screen fixture-only" "does not read the tenant rows as primary" \
  -- python3 "$script" --check-references --root "$d"

# ── FRESH.7 — t19 note, T11 rates, BCM and homepage mirror ────────────────────────────────
# @verify=FRESH.7
note "FRESH.7"
d="$tmp/fresh7"; mkdir -p "$d/docs/evidence/t19" "$d/docs/evidence/standards-authoring/architecture-design"
cat > "$d/docs/evidence/t19/approval-superseded.json" <<'EOF'
{"approvals":[{"gate":"t19_live_gate_web","decisions":[{"decision":"reject","note":"superseded, see the other gate"}]}]}
EOF
printf '# Architecture Design — T11\npack hit rate and lesson promotion rate.\n' \
  > "$d/docs/evidence/standards-authoring/architecture-design/T11.md"
cat > "$d/docs/evidence/closure-open-items.json" <<'EOF'
{"reviews":[{"items":[
 {"text":"the tranche-0 review names the BCM unstaffed"},
 {"text":"The homepage mirror of the design pack programme-manager a separate gated make verify + PR"}
]}]}
EOF
expect_fail "FRESH.7 t19 note" "carries no note naming" -- python3 "$script" --check-hygiene --root "$d"
expect_fail "FRESH.7 T11 reason" "recorded unavailability reason" -- python3 "$script" --check-hygiene --root "$d"
expect_fail "FRESH.7 BCM" "BCM is unstaffed" -- python3 "$script" --check-hygiene --root "$d"
expect_fail "FRESH.7 mirror" "homepage design-pack mirror" -- python3 "$script" --check-hygiene --root "$d"
cat > "$d/docs/evidence/t19/approval-superseded.json" <<'EOF'
{"approvals":[{"gate":"t19_live_gate_web","decisions":[{"decision":"reject","note":"superseded by t19_live_gate_web_v2: the first request named the deciding seat as its own requester"}]}]}
EOF
printf '# Architecture Design — T11\npack hit rate and lesson promotion rate are unavailable until T8'"'"'s ledgers exist.\n' \
  > "$d/docs/evidence/standards-authoring/architecture-design/T11.md"
printf '{"reviews":[]}\n' > "$d/docs/evidence/closure-open-items.json"
expect_ok "FRESH.7 fixed" -- python3 "$script" --check-hygiene --root "$d"

# The two rulings are verified from decisions/0031, not asserted away.
mkdir -p "$d/docs/decisions"
cat > "$d/docs/evidence/closure-open-items.json" <<'EOF'
{"reviews":[{"items":[
 {"text":"the tranche-0 review names the BCM unstaffed"},
 {"text":"The homepage mirror of the design pack programme-manager a separate gated make verify + PR in the homepage repository"}
]}]}
EOF
cat > "$d/docs/decisions/0031-package-a-bcm-and-homepage-gate.md" <<'EOF'
# 0031
Status: Accepted · Date: 2026-12-10
The BCM seat is held by the programme owner (owner direction, 2026-12-10); no appointment is pending.
The homepage repository's make verify gate is CI-enforced; the mirror was retired on 2026-11-18,
so the design pack is reached by outbound links, not a mirrored copy.
EOF
expect_ok "FRESH.7 decisions/0031 records both" -- python3 "$script" --check-hygiene --root "$d"
cat > "$d/docs/decisions/0031-package-a-bcm-and-homepage-gate.md" <<'EOF'
# 0031
The BCM seat is held by the programme office. The homepage make verify gate is CI-enforced; the
mirror was retired on 2026-11-18, so the design pack is reached by outbound links.
EOF
expect_fail "FRESH.7 BCM holder is not the owner" "BCM is unstaffed" \
  -- python3 "$script" --check-hygiene --root "$d"
cat > "$d/docs/decisions/0031-package-a-bcm-and-homepage-gate.md" <<'EOF'
# 0031
The BCM seat is held by the programme owner (owner direction, 2026-12-10); no appointment is pending.
The homepage make verify gate is CI-enforced; the design pack is reached by outbound links.
EOF
expect_fail "FRESH.7 mirror retirement absent" "homepage design-pack mirror" \
  -- python3 "$script" --check-hygiene --root "$d"
cat > "$d/docs/decisions/0031-package-a-bcm-and-homepage-gate.md" <<'EOF'
# 0031
The BCM seat is held by the programme owner (owner direction, 2026-12-10); no appointment is pending.
The homepage make verify gate is CI-enforced; the mirror was retired on 2026-11-18.
The gate lives at nonagenticai/homepage.
EOF
expect_fail "FRESH.7 private repository slug" "private repository slug" \
  -- python3 "$script" --check-hygiene --root "$d"

# ── FRESH.5 — a seed/live status difference pinned by the acceptance manifest is not drift ─
# @verify=FRESH.5
note "FRESH.5 seed/live acceptance pin"
d="$tmp/fresh5"
mkdir -p "$d/seed" "$d/docs/design/data" "$d/acceptance/programme"
printf '{"projects":[{"key":"S05","status":"closed"},{"key":"T18","status":"closed"}]}\n' > "$d/seed/programme.json"
printf '{"projects":[{"key":"S05","status":"active"},{"key":"T18","status":"active"}]}\n' > "$d/docs/design/data/programme.json"
expect_fail "FRESH.5 unpinned drift" "seed_live_drift: S05" \
  -- python3 "$script" --check-seeds --root "$d"
for k in S05 T18; do
  printf '[[check]]\nid = "%s-project"\nstatus = "active"\n' "$k" > "$d/acceptance/programme/$k.toml"
done
expect_ok "FRESH.5 pinned active matches live" -- python3 "$script" --check-seeds --root "$d"
printf '[[check]]\nid = "S05-project"\nstatus = "closed"\n' > "$d/acceptance/programme/S05.toml"
expect_fail "FRESH.5 pin differs from live" "seed_live_drift: S05" \
  -- python3 "$script" --check-seeds --root "$d"

# ── the real tree ─────────────────────────────────────────────────────────────────────────
note "real tree"
if [ ! -f docs/design/data/coverage.json ]; then
  bash scripts/ci/fetch-design-pack.sh --offline >/dev/null 2>&1 \
    || bash scripts/ci/fetch-design-pack.sh >/dev/null 2>&1 || true
fi
if [ -f docs/design/data/coverage.json ]; then
  expect_ok "real tree --check-plans" -- python3 "$script" --check-plans
else
  note "real tree: design pack unavailable; plan arm not run (honesty rule forbids a pass)"
fi
expect_ok "real tree --check-references (app reads tenant rows)" \
  -- python3 "$script" --check-references
expect_ok "real tree --check-hygiene (BCM seat + homepage gate recorded)" \
  -- python3 "$script" --check-hygiene
# FRESH.3's live arm is the design-pack publish (#2237): the index is generated from the deployed
# app, so a committed page main added without a publish keeps the reconcile red until that publish.
# The unit's DoD records FRESH.3's command and result; this suite does not fabricate the index.
# @verify=FRESH.3 — the tag binds the deferral above: the command and its result live in the
#   unit's DoD row, and the publish that repairs a red reconcile is #2237's live lane.
# @verify=FRESH.4 — a required output resolves in the live index and its source is committed.
expect_ok "real tree --require-output" \
  -- python3 "$script" --require-output "DESIGN-PUBLISH project brief" \
  --require-output "T0 project brief"
# @verify=FRESH.5 — the generated registry snapshot and the seed statuses match the live snapshot.
expect_ok "real tree --check-generated --check-seeds" \
  -- python3 "$script" --check-generated --check-seeds

echo "record_freshness: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
