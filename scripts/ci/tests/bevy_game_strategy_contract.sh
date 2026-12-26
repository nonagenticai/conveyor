#!/usr/bin/env bash
# conveyor#3682 — the Strategy contract decision record at HEAD.
#
# Offline acceptance harness for the @verify scenario of issue #3682:
#
# @verify=BGG.30 the decision record docs/design/GEMBA-WALK-STRATEGY-CONTRACT.md states the
#              measured state at the baseline (the strategy artefact contract that exists and
#              what is absent in the game), lays out the three options (documents with a new
#              output category, architecture artefacts under a new kind, tenant templates) with
#              the reads and writes each needs, records the owner decision as pending with the
#              honest-gate default, and the gap note row links the record.
#
# The record and gap note are documentation; this harness proves the offline contract they
# keep. No code, action, schema or migration is changed by this unit.
#
# Usage: bash scripts/ci/tests/bevy_game_strategy_contract.sh [BGG.30]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.30)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.30) ;;
    *) echo "usage: $0 [BGG.30]" >&2; exit 2 ;;
  esac
done

python3 - <<'PY'
import os
import re
import sys

RECORD = "docs/design/GEMBA-WALK-STRATEGY-CONTRACT.md"
GAP = "docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md"

fail = []


def need(cond, message):
    if not cond:
        fail.append(message)


if not os.path.isfile(RECORD):
    print(f"FAIL: BGG.30 record missing: {RECORD}")
    sys.exit(1)
if not os.path.isfile(GAP):
    print(f"FAIL: BGG.30 gap note missing: {GAP}")
    sys.exit(1)

record = open(RECORD, encoding="utf-8").read()
gap = open(GAP, encoding="utf-8").read()


def section(text, start, end):
    """The text from the `start` heading up to the next `end` heading (or EOF)."""
    i = text.find(start)
    if i < 0:
        return ""
    j = text.find(end, i + len(start))
    chunk = text[i:] if j < 0 else text[i:j]
    return " ".join(chunk.split())


# 1. Structure of the decision record.
for heading in [
    "# Strategy contract",
    "## 1. Measured state",
    "### 1.1 What the server contract already serves",
    "### 1.2 What is absent at the baseline",
    "## 2. Options",
    "### Option 1",
    "### Option 2",
    "### Option 3",
    "## 3. Owner decision",
    "## 4. Decision workflows",
    "## 5. Follow-on game unit",
    "## 6. Verification and references",
]:
    need(heading in record, f"record missing heading: {heading}")

# 2. Measured state: the existing contract and the game absence are named with sources.
measured = section(record, "## 1. Measured state", "## 2. Options")
for token in [
    "strategy.artefact_set",
    "strategy.artefact_get",
    "strategy.artefact_list",
    "strategy.set_list",
    "strategy.set_get",
    "business-model-canvas",
    "target-operating-model",
    "go-to-market",
    "15 `strategy.*`",
    "18 `gtm.*`",
    "crates/actions/src/strategy.rs",
    "crates/store/src/strategy_artefact.rs",
    "migrations/0259_icp_gtm_campaign_management.sql",
    "strategy_artefact_tenant_set_category_key",
    "require_publishable_tx",
    "crates/actions/src/strategy.rs:1652",
    "TC-GAP-08",
    "TC-GAP-09",
    "/strategy/business-model-canvas",
    "/strategy/operating-model",
    "/strategy/go-to-market",
    "models.list",
    "workstations.rs",
]:
    need(token in measured, f"measured state missing: {token}")

# 3. Each option carries its own reads and writes with concrete actions.
opt1 = section(record, "### Option 1", "### Option 2")
for token in [
    "Reads:",
    "Writes:",
    "strategy.set_list",
    "strategy.artefact_list",
    "strategy.artefact_get",
    "strategy.artefact_set",
    "documents.publish",
    "approvals.request",
]:
    need(token in opt1, f"option 1 missing: {token}")

opt2 = section(record, "### Option 2", "### Option 3")
for token in [
    "Reads:",
    "Writes:",
    "architecture.artifacts_list",
    "architecture.artifacts_get",
    "architecture.artifacts_create",
    "architecture.artifacts_update",
    "architecture.artifacts_approve",
    "artifact_type",
]:
    need(token in opt2, f"option 2 missing: {token}")

opt3 = section(record, "### Option 3", "## 3. Owner decision")
for token in [
    "Reads:",
    "Writes:",
    "tenant",
    "template",
    "strategy.set_list",
    "strategy.artefact_list",
    "documents.get",
]:
    need(token in opt3, f"option 3 missing: {token}")

# 4. Owner decision: pending, a recommendation, and the honest-gate default; no session signs.
decision = section(record, "## 3. Owner decision", "## 4. Decision workflows")
for token in [
    "pending owner decision",
    "Recommendation",
    "Option 1",
    "Honest default",
    "honest gates",
    "no canvas cell",
    "fabricated",
    "no session",
    "signs as owner",
]:
    need(token.lower() in decision.lower(), f"owner decision missing: {token}")

# 5. Gap note row and dated section link the record.
need("| Strategy |" in gap, "gap note has no `| Strategy |` row")
row = next((line for line in gap.splitlines() if line.startswith("| Strategy |")), "")
need(
    "GEMBA-WALK-STRATEGY-CONTRACT.md" in row,
    "gap note Strategy row does not link the decision record",
)
need(
    "../../../design/GEMBA-WALK-STRATEGY-CONTRACT.md" in row,
    "gap note Strategy row link path is not the design record",
)
dated = section(gap, "## Strategy contract · 2026-12-25", "\n## ")
need(dated, "gap note missing dated section `## Strategy contract · 2026-12-25`")
need(
    "../../../design/GEMBA-WALK-STRATEGY-CONTRACT.md" in dated,
    "gap note dated section does not link the decision record",
)
need(
    "bevy_game_strategy_contract.sh" in dated,
    "gap note dated section does not name the harness",
)

# 6. Every relative link in the record and the dated section resolves on disk.
link_re = re.compile(r"\[[^\]]*\]\(([^)]+)\)")


def check_links(text, base):
    for target in link_re.findall(text):
        target = target.strip().split("#", 1)[0]
        if not target or target.startswith(("http://", "https://", "mailto:")):
            continue
        path = os.path.normpath(os.path.join(base, target))
        need(os.path.exists(path), f"link does not resolve: {target} from {base}")


check_links(record, os.path.dirname(RECORD))
check_links(dated, os.path.dirname(GAP))
if row:
    check_links(row, os.path.dirname(GAP))

if fail:
    for message in fail:
        print(f"FAIL: BGG.30 {message}")
    sys.exit(1)
print("ok: BGG.30")
PY
