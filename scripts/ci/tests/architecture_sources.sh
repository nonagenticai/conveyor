#!/usr/bin/env bash
# @verify=ARCSRC.1 — the citation check reports 0 unresolved path-like sources across the manifests.
# @verify=ARCSRC.2 — a rewritten citation still names its subject: the manifest still passes
#   `python3 scripts/model-artefacts.py --check --project <key>` (run in the unit's evidence).
#
# Every repository path a model manifest's `sources` entry names must resolve at HEAD.
#
# A model manifest's `sources` arrays (top-level, and the `notation.uml`/`notation.bpmn`
# ones) are citations: a path there says "this is where the claim comes from". A build
# output — docs/plans/asset-authoring.md, docs/design/data/*.json — is not a source: it is
# produced from the live record at publish time and is absent on main. A citation that
# names it is unresolvable to the reviewer, which is the defect conveyor#1576 repairs.
#
# This checker extracts the leading path-like token of each entry and requires it to exist
# in the working tree. It deliberately ignores prose entries (no leading path) and paths
# outside the repository's source dirs. Exit 0: every path resolves. Exit 1: names each
# unresolved citation.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
checked=0
while IFS= read -r manifest; do
    while IFS= read -r entry; do
        [ -n "$entry" ] || continue
        tok=${entry%% *}
        case "$tok" in
            docs/*|crates/*|scripts/*|seed/*|apps/*|.claude/*) ;;
            *) continue ;;
        esac
        tok=${tok%%§*}
        tok=${tok%%:*}
        tok=${tok%%,}
        tok=${tok%.}
        tok=${tok%\"}
        [ -n "$tok" ] || continue
        checked=$((checked + 1))
        if [ ! -e "$tok" ]; then
            echo "unresolved: $manifest: $tok"
            fail=1
        fi
    done < <(jq -r '(.sources[]?, ((.notation // {}) | (.uml?.sources[]?), (.bpmn?.sources[]?))) // empty' "$manifest")
done < <(find docs/architecture -mindepth 2 -maxdepth 2 -name manifest.json | sort)

if [ "$fail" -ne 0 ]; then
    echo "architecture-sources: unresolved citation(s) — a manifest must cite a source that exists at HEAD" >&2
    exit 1
fi
echo "architecture-sources: $checked path citations resolve"
