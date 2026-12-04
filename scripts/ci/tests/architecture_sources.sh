#!/usr/bin/env bash
# @verify=ARCSRC.1 — the citation check reports 0 unresolved path-like sources across the manifests.
# @verify=ARCSRC.2 — a rewritten citation names the live register (or the live record), never a
#   build-output path, and its manifest still passes
#   `python3 scripts/model-artefacts.py --check --project <key>`.
#
# Every repository path a model manifest's `sources` entry names must resolve at HEAD.
#
# A model manifest's `sources` arrays (top-level, and the `notation.uml`/`notation.bpmn`
# ones) are citations: a path there says "this is where the claim comes from". A build
# output — docs/plans/asset-authoring.md, docs/design/data/*.json — is not a source: it is
# produced from the live record at publish time and is absent on main. A citation that
# names it is unresolvable to the reviewer, which is the defect conveyor#1576 repairs.
#
# Three rules, checked on every entry (prose entries included, before the path filter):
#   1. no build-output path may appear anywhere in a citation;
#   2. an entry that names a register row says "live register", so the reader knows the row
#      is the record's, not a build artefact's;
#   3. a manifest carrying a rewritten citation passes the offline model check, so the
#      rewrite did not break the graph it cites.
# The leading path-like token of each remaining entry must exist in the working tree.
# Exit 0: every rule holds. Exit 1: names each violation.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
checked=0
build_outputs=("docs/plans/asset-authoring.md" "docs/design/data/")
while IFS= read -r manifest; do
    project=$(basename "$(dirname "$manifest")")
    rewritten=0
    while IFS= read -r entry; do
        [ -n "$entry" ] || continue
        for build_output in "${build_outputs[@]}"; do
            case "$entry" in
                *"$build_output"*) echo "build-output citation: $manifest: $build_output"; fail=1 ;;
            esac
        done
        case "$entry" in
            *"live register"*|*"live record"*) rewritten=1 ;;
        esac
        if printf '%s' "$entry" | grep -q 'register' \
            && printf '%s' "$entry" | grep -Eq 'row [0-9]'; then
            case "$entry" in
                *"live register"*) ;;
                *) echo "register row without the live-register phrasing: $manifest: $entry"; fail=1 ;;
            esac
        fi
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
    if [ "$rewritten" -eq 1 ]; then
        if ! python3 scripts/model-artefacts.py --check --project "$project" > "/tmp/arch-check-$$.log" 2>&1; then
            echo "offline check failed: $manifest"
            sed 's/^/  /' "/tmp/arch-check-$$.log"
            fail=1
        fi
        rm -f "/tmp/arch-check-$$.log"
    fi
done < <(find docs/architecture -mindepth 2 -maxdepth 2 -name manifest.json | sort)

if [ "$fail" -ne 0 ]; then
    echo "architecture-sources: unresolved citation(s) — a manifest must cite a source that exists at HEAD" >&2
    exit 1
fi
echo "architecture-sources: $checked path citations resolve"
