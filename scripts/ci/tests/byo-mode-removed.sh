#!/usr/bin/env bash
# byo-mode-removed.sh — @verify=TSVC.P4.1 static proof that the retired `byo_mode` vocabulary is gone
# from the licences and inference-router surfaces.
#
# The schema columns stay until the contract-drop migration (old pods must keep working during
# the rolling rollout), so this check deliberately inspects the code, DTO and canonical-policy
# surfaces rather than the historical migration SQL.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# Token match: the standalone `byo_mode` word, not the legacy table name `tenant_app_byo_mode`.
token_hits() {
  python3 -I - "$@" <<'PY'
import pathlib, re, sys
pat = re.compile(r'(?<![A-Za-z0-9_])byo_mode(?![A-Za-z0-9_])')
root = pathlib.Path(sys.argv[1])
paths = [root] if root.is_file() else sorted(root.rglob("*.rs"))
for path in paths:
    for line_no, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if pat.search(line):
            print(f"{path}:{line_no}: {line.strip()}")
PY
}

# 1. The licences source no longer models, reads, routes or serialises byo_mode.
if [ -z "$(token_hits apps/licenses/src)" ]; then
  ok "licences source contains no byo_mode token"
else
  token_hits apps/licenses/src
  bad "licences source still mentions byo_mode"
fi

if grep -rnE '/byo-mode|byo_mode_open_selector|_BYO_MODE_OPEN_ROUTES|tenant_byo' apps/licenses/src >/dev/null; then
  grep -rnE '/byo-mode|byo_mode_open_selector|_BYO_MODE_OPEN_ROUTES|tenant_byo' apps/licenses/src >&2 || true
  bad "licences still registers or exempts a /byo-mode route/module"
else
  ok "licences registers no /byo-mode route, module or auth exemption"
fi

for file in \
  apps/licenses/src/router/mod.rs \
  apps/licenses/src/router/tenants_crud.rs \
  apps/licenses/src/router/tokens.rs \
  apps/licenses/src/router/catalogue_offerings.rs \
  apps/licenses/src/router/tenant_offerings.rs \
  apps/licenses/src/router/tenant_erase.rs
do
  if [ -f "$file" ] && grep -qE '/byo-mode|"byo_mode"|because byo_mode' "$file"; then
    bad "$file still exposes byo_mode"
  fi
done
ok "licences tenant/offering/internal response modules expose no byo_mode"

# 2. inference-router runtime and write models drop the field; only legacy tolerance remains.
if [ -z "$(token_hits apps/inference-router/src/policy.rs)" ]; then
  ok "inference-router policy runtime model has no byo_mode"
else
  token_hits apps/inference-router/src/policy.rs
  bad "inference-router policy runtime model still mentions byo_mode"
fi

if grep -qE 'pub byo_mode|byo_mode_conflict' apps/inference-router/src/admin_policy.rs; then
  bad "inference-router PolicyDocument still declares or validates byo_mode"
else
  ok "inference-router PolicyDocument has no byo_mode field or conflict rule"
fi
if grep -qE 'local_allowed|platform_only' apps/inference-router/src/admin_policy.rs; then
  grep -nE 'local_allowed|platform_only' apps/inference-router/src/admin_policy.rs >&2 || true
  bad "inference-router still carries the retired mode vocabulary"
else
  ok "inference-router carries no local_allowed/platform_only vocabulary"
fi
# The canonical unit test literal must stay free of byo_mode.
if grep -A3 'fn the_canonical_document_is_sorted_compact_and_defaulted' apps/inference-router/src/admin_policy.rs | grep -q 'byo_mode'; then
  bad "inference-router canonical document fixture contains byo_mode"
else
  ok "inference-router canonical document fixture omits byo_mode"
fi

# 3. Fixtures that pin wire shapes omit the field.
python3 -I - <<'PY'
import json, pathlib, sys
for path in [
    pathlib.Path("apps/licenses/contract/golden/introspect-unknown-token.body"),
    pathlib.Path("apps/inference-router/contract/stubs/policy-local.json"),
]:
    value = json.loads(path.read_text(encoding="utf-8"))
    if "byo_mode" in value:
        print(f"FAIL: {path} still contains byo_mode", file=sys.stderr)
        sys.exit(1)
print("ok: introspection golden and policy stub omit byo_mode")
PY

if [ "$fail" -ne 0 ]; then
  echo "byo-mode-removed: FAILED" >&2
  exit 1
fi
echo "byo-mode-removed: OK — no byo_mode response, route or canonical policy surface remains"
