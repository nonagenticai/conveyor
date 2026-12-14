#!/usr/bin/env bash
# conveyor#2337 — a projectless artefact owes no Links package it can never evidence.
#
# @verify=PLP.1  the generator's fixture case: no project-level instance for an artefact whose
#                project_id is empty, and the artefact stays in the architecture record.
# @verify=PLP.2  the guard: a project-owned artefact with no link still instances an open page.
# @verify=PLP.3  the published-snapshot measurement (PLATFORM-artefact-standard passes) and the
#                live row it rests on. The live read cannot run in CI, so the committed receipt
#                is asserted here, as the other live-evidence tests do.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 scripts/generate-standards.py --self-test

receipt="docs/evidence/standards/2026-12-12-projectless-artefact-links.md"
[ -f "$receipt" ] || { echo "projectless artefact links: missing $receipt" >&2; exit 1; }
grep -q "01a2618d-3b2b-7f17-a5e9-71499e5278db" "$receipt"
grep -q "a projectless artefact must instance no project-level package" "$receipt"
grep -q "PLATFORM-artefact-standard" "$receipt"
grep -q "no open standard artefact package for this project" "$receipt"
echo "projectless artefact links: ok"
