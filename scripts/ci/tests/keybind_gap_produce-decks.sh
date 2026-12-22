#!/usr/bin/env bash
# keybind_gap_produce-decks.sh — gap unit #3413 (KBR.PRODUCE.*): bind the unbound closed-unit
# @verify keys for produce blueprints, film package, decks and themes (#2064 #2741 #2742 #2743).
#
# @verify=KBR.PRODUCE.2064
# @verify=KBR.PRODUCE.2741
# @verify=KBR.PRODUCE.2742
# @verify=KBR.PRODUCE.2743
# @verify=DECK-TH.5.1
# @verify=DT.P3.1
#
# Binding status:
#   PRB.3.1      bound — dedicated new node test apps/walk/src/destinations/keybind_gap_studio.test.js
#                plus apps/walk/src/panes.test.js (both executed by this harness; they exercise the
#                real Studio render and pane extractor against shell.rs PANES)
#   PKG-1.1..3.2 bound — #2741 was superseded by #2748 produce.package (and #2935 P4
#                media.verify_recording; scene-list validation by #2746 produce.scene_plan). Each key
#                maps to the current successor contract and a dedicated test in the NEW file
#                crates/actions/tests/keybind_gap_film_package.rs (no legacy tag was added to the
#                existing successor tests). The checks below assert the successor code paths and
#                the tagged dedicated tests, and EXECUTE real offline repo checks:
#                scripts/check-registry-invariants.py --check/--self-test,
#                node docs/design/scripts/check-coverage.cjs (--self-test),
#                scripts/ci/walk-grounding-check.py --actions --served served-spec.lock.json,
#                scripts/verify-claims.py --check and --writes --bindings ...,
#                scripts/claims/generate-write-bindings.py --check,
#                scripts/claims/action-residuals.py --check/--self-test,
#                scripts/build-coverage.py --check, scripts/ci/check-claims-feed.py,
#                scripts/ci/served-spec-lock.sh --self-test:
#                  PKG-1.1 produce.package manifest assembly (films, scenes, file_map, totals)
#                  PKG-1.2 produce.scene_plan duplicate scene id + duration mismatch refusals
#                  PKG-1.3 produce.package unknown/inactive file-map document refusal by label
#                  PKG-2.1 media.verify_recording complete film passes with zero findings
#                  PKG-2.2 media.verify_recording missing mark/screenshot and wrong fps by name
#                  PKG-2.3 media.verify_recording secret and malformed JSON findings
#                  PKG-3.1 produce.package conveyor.delivery/1 delivery manifest export
#                  PKG-3.2 produce.package failed scan refuses export, stores no delivery manifest
#   DECK-TH.5.1  bound — executed repo gates above plus the panes node test, with the deck schema
#                and mirror assertions below
#   DT.P3.1      bound — executed repo gates above plus the analyse.design_tokens registration and
#                mirror assertions below
#
# Usage: bash scripts/ci/tests/keybind_gap_produce-decks.sh [KBR.PRODUCE.<issue>|PRB.3.1|PKG-*|DECK-TH.5.1|DT.P3.1|produce-decks|2064|2741|2742|2743]
#        (no argument checks every part)
#
# Offline and deterministic: no network, no gh, no database, no cargo compile, no Playwright.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

# A dedicated Rust test module runs only when its crate's tests/all.rs registers it; a text
# check alone never proves the module compiles (validator finding).
if ! python3 -I - "$ROOT" <<'PY'
import sys
from pathlib import Path
root = Path(sys.argv[1])
for rel in ("crates/actions/tests/keybind_gap_film_package.rs",):
    p = root / rel
    all_rs = p.parent / "all.rs"
    text = all_rs.read_text(encoding="utf-8") if all_rs.is_file() else ""
    if f'#[path = "{p.name}"]' not in text or f"mod {p.stem};" not in text:
        raise SystemExit(f"{rel} is not registered in {all_rs}")
PY
then
  echo "FAIL: a dedicated keybind_gap Rust test module is not registered in its crate tests/all.rs" >&2
  exit 1
fi

only="${1:-}"
case "$only" in
  ""|produce-decks|2064|2741|2742|2743|\
KBR.PRODUCE.2064|KBR.PRODUCE.2741|KBR.PRODUCE.2742|KBR.PRODUCE.2743|\
PRB.3.1|DECK-TH.5.1|DT.P3.1|\
PKG-1.1|PKG-1.2|PKG-1.3|PKG-2.1|PKG-2.2|PKG-2.3|PKG-3.1|PKG-3.2) ;;
  *) echo "keybind_gap_produce-decks: unknown scenario/unit id: $only" >&2; exit 2 ;;
esac

fails=0
ok() {
  printf 'ok: %s %s\n' "$1" "$2"
}

# Fail verdict (a line the attester can read).
bad() {
  printf 'FAIL: %s %s\n' "$1" "$2"
  fails=$((fails + 1))
}

WORK="$(mktemp -d "${TMPDIR:-/tmp}/keybind-gap-produce-decks.XXXXXX")"
trap 'if [ -n "${WORK:-}" ]; then rm -rf "$WORK"; fi' EXIT

# Run a real repository tool once per harness run; cache its exit status and output so the
# shared gates are not repeated for every key. Failure output is shown on stderr.
cached() {
  local name="$1"
  shift
  local rcfile="$WORK/$name.rc" logfile="$WORK/$name.log"
  if [ ! -f "$rcfile" ]; then
    local rc=0
    "$@" >"$logfile" 2>&1 || rc=$?
    printf '%s\n' "$rc" > "$rcfile"
  fi
  local rc
  rc="$(cat "$rcfile")"
  if [ "$rc" -ne 0 ]; then
    printf 'keybind_gap_produce-decks: %s failed (exit %s)\n' "$name" "$rc" >&2
    cat "$logfile" >&2
  fi
  return "$rc"
}

# Executes the dedicated offline node tests for PRB.3.1 and the deck pane.
check_prb_31() {
  cached walk-studio bash -c \
    'cd apps/walk && node --test src/panes.test.js src/destinations/keybind_gap_studio.test.js'
}

# Executes the repository's offline registry-invariants check and its negative-control self-test.
check_registry_invariants() {
  cached registry-check python3 -I scripts/check-registry-invariants.py --check &&
  cached registry-self-test python3 -I scripts/check-registry-invariants.py --self-test
}

# Real repo checks over the action registry mirrors and claim/coverage records.
design_checks() {
  check_registry_invariants &&
  cached coverage-check node docs/design/scripts/check-coverage.cjs &&
  cached coverage-self node docs/design/scripts/check-coverage.cjs --self-test &&
  cached walk-grounding python3 -I scripts/ci/walk-grounding-check.py --actions \
    --served served-spec.lock.json &&
  cached claims-check python3 -I scripts/verify-claims.py --check &&
  cached residuals-check python3 -I scripts/claims/action-residuals.py --check &&
  cached residuals-self python3 -I scripts/claims/action-residuals.py --self-test &&
  cached build-coverage python3 scripts/build-coverage.py --check &&
  cached claims-feed python3 -I scripts/ci/check-claims-feed.py &&
  cached served-lock-self bash scripts/ci/served-spec-lock.sh --self-test
}

write_binding_checks() {
  cached binding-map python3 -I scripts/claims/generate-write-bindings.py --check &&
  cached binding-writes python3 -I scripts/verify-claims.py --writes \
    --bindings scripts/claims/write-bindings.json
}

# Static schema + mirror checks for DECK-TH.5.1 and DT.P3.1 (read-only, offline).
check_produce() {
  python3 -I - "$ROOT" "$1" <<'PY'
import json
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
key = sys.argv[2]


def fail(message):
    print(f"{key}: {message}", file=sys.stderr)
    sys.exit(1)


def need(condition, message):
    if not condition:
        fail(message)


def read(rel):
    path = root / rel
    if not path.is_file():
        fail(f"missing {rel}")
    return path.read_text(encoding="utf-8")


def has_tag(text, tag):
    return re.search(
        r"@verify\s*[=:]\s*" + re.escape(tag) + r"(?![A-Za-z0-9._:/-])", text
    ) is not None


PKG_TEST = "crates/actions/tests/keybind_gap_film_package.rs"


def struct_body(source, name):
    match = re.search(r"pub struct " + re.escape(name) + r"\s*\{(.*?)\n\}", source, re.S)
    if not match:
        fail(f"struct {name} is missing")
    return match.group(1)


def enum_body(source, name):
    match = re.search(r"pub enum " + re.escape(name) + r"\s*\{(.*?)\n\}", source, re.S)
    if not match:
        fail(f"enum {name} is missing")
    return match.group(1)


def mirror_checks(action):
    registry = read("crates/actions/tests/registry.rs")
    need(f'"{action}",' in registry, f"registry.rs EXPECTED names {action}")
    parity = read("crates/actions/tests/parity_http_mcp.rs")
    need(f'"{action}"' in parity, f"parity_http_mcp.rs has a {action} sample")
    actions = json.loads(read("docs/design/data/actions.json")).get("actions")
    need(isinstance(actions, list), "docs/design/data/actions.json carries an actions list")
    need(action in actions, f"docs/design/data/actions.json names {action}")
    lock = json.loads(read("served-spec.lock.json"))
    operations = lock.get("operations") or {}
    need(
        f"POST /api/actions/{action}/invocations" in operations,
        f"served-spec.lock.json names the {action} invocation operation",
    )
    manifest = json.loads(read("docs/design/data/manifest.json"))
    paths = {entry.get("path") for entry in (manifest.get("files") or [])}
    need("actions.json" in paths, "the design-pack index (docs/design/data/manifest.json) lists actions.json")
    coverage = read("docs/design/data/coverage.json")
    need(f'"action:{action}"' in coverage, f"the design-pack data (coverage.json) carries action:{action}")


ACTION_FOR = {
    "DECK-TH.5.1": ("decks.render", "media.generate_deck"),
    "DT.P3.1": ("analyse.design_tokens",),
    "PKG-1.1": ("produce.package",),
    "PKG-1.2": ("produce.scene_plan",),
    "PKG-1.3": ("produce.package",),
    "PKG-2.1": ("media.verify_recording",),
    "PKG-2.2": ("media.verify_recording",),
    "PKG-2.3": ("media.verify_recording",),
    "PKG-3.1": ("produce.package",),
    "PKG-3.2": ("produce.package",),
}


def binding_checks(action):
    bindings = json.loads(read("scripts/claims/write-bindings.json"))
    binding = (bindings.get("bindings") or {}).get(action)
    need(
        isinstance(binding, dict)
        and isinstance(binding.get("target"), str)
        and binding.get("target"),
        f"write-bindings.json binds {action} to an executing test target",
    )
    coverage = read("docs/design/data/coverage.json")
    need(
        f'"action:{action}"' in coverage,
        f"the design-pack data (coverage.json) carries action:{action}",
    )


for action in ACTION_FOR.get(key, ()):
    binding_checks(action)
    if key.startswith("PKG-"):
        mirror_checks(action)


if key == "DECK-TH.5.1":
    source = read("crates/actions/src/deck.rs")
    need('name = "decks.render"' in source, "decks.render is registered in crates/actions/src/deck.rs")
    need('name = "media.generate_deck"' in source, "media.generate_deck is registered in crates/actions/src/deck.rs")
    need('kind = "internal"' in source and 'effect = "write"' in source,
         "the deck actions are internal write actions")

    render = struct_body(source, "DeckRenderIn")
    need("pub format: DeckFormat," in render, "DeckRenderIn carries the format member")
    need("pub theme: Option<ThemeInput>," in render, "DeckRenderIn carries the theme member")
    need("pub destination: DeckDestination," in render,
         "DeckRenderIn carries the stored-output destination member")
    formats = enum_body(source, "DeckFormat")
    need("Thmx," in formats and "Potx," in formats,
         "DeckFormat carries the Office .thmx and .potx formats")
    destination = enum_body(source, "DeckDestination")
    need("Document," in destination, "DeckDestination carries the stored-document mode")
    render_out = struct_body(source, "DeckRenderOut")
    need("pub document_id: Option<Uuid>," in render_out,
         "DeckRenderOut returns the stored document id in document mode")

    generate = struct_body(source, "GenerateDeckIn")
    need("pub theme: Option<ThemeInput>," in generate, "GenerateDeckIn carries the theme member")
    need("pub formats: Option<Vec<GenerateDeckFormat>>," in generate,
         "GenerateDeckIn carries the stored-output formats member")
    generate_out = struct_body(source, "GenerateDeckOut")
    need("pub document_id: Uuid," in generate_out, "GenerateDeckOut returns the stored document id")

    mirror_checks("decks.render")
    mirror_checks("media.generate_deck")

elif key == "DT.P3.1":
    source = read("crates/actions/src/analysis/design_tokens.rs")
    need('name = "analyse.design_tokens"' in source,
         "analyse.design_tokens is registered in crates/actions/src/analysis/design_tokens.rs")
    need('kind = "internal"' in source, "analyse.design_tokens is an internal action")
    need('"documents:read"' in source, "analyse.design_tokens holds the documents:read scope")
    need(
        re.search(
            r"#\[serde\(deny_unknown_fields\)\]\s*pub struct AnalyseDesignTokensIn",
            source,
        ) is not None,
        "AnalyseDesignTokensIn has a closed input schema",
    )
    mirror_checks("analyse.design_tokens")

elif key == "PKG-1.1":
    handler = read("crates/actions/src/produce/package.rs")
    pure = read("crates/produce/src/package.rs")
    need("fn validate_films" in handler, "produce.package validates the films")
    need("pure::Manifest::new(" in handler, "produce.package builds the package Manifest")
    need("manifest_films," in handler and "file_map," in handler,
         "the manifest carries the films and file_map")
    need("pure::body_json(&manifest)" in handler, "the manifest body is serialised")
    need('"package-manifest"' in handler, "the manifest is stored as package-manifest")
    need("pub struct Manifest" in pure and "pub films: Vec<Film>" in pure
         and "pub file_map: Vec<FileEntry>" in pure,
         "the pure Manifest carries films and file_map")
    need("pub fn derive_status_summary" in pure, "the pure package derives film status summaries")
    actions = json.loads(read("docs/design/data/actions.json")).get("actions") or []
    need("produce.package" in actions, "produce.package is registered")
    test = read(PKG_TEST)
    need(has_tag(test, "PKG-1.1"), f"{PKG_TEST} carries the literal @verify tag for PKG-1.1")
    need("fn manifest_lists_films_scenes_and_file_references" in test,
         "the dedicated test manifest_lists_films_scenes_and_file_references exists")
    need("Manifest::new" in test and "body_json" in test and "file_map" in test,
         "the dedicated test exercises Manifest::new/body_json/file_map")

elif key == "PKG-1.2":
    source = read("crates/produce/src/scene_plan.rs")
    need('pub const DUPLICATE_SCENE_ID: &str = "duplicate_scene_id";' in source,
         "produce.scene_plan defines duplicate_scene_id")
    need('pub const DURATION_MISMATCH: &str = "duration_mismatch";' in source,
         "produce.scene_plan defines duration_mismatch")
    need("if !seen_scene_ids.insert(id.to_owned())" in source,
         "produce.scene_plan refuses a repeated scene id")
    need("if scenes_seconds != u64::from(film.target_seconds)" in source,
         "produce.scene_plan refuses a scene total that disagrees with the film duration")
    actions = json.loads(read("docs/design/data/actions.json")).get("actions") or []
    need("produce.scene_plan" in actions, "produce.scene_plan is registered")
    test = read(PKG_TEST)
    need(has_tag(test, "PKG-1.2"), f"{PKG_TEST} carries the literal @verify tag for PKG-1.2")
    need("fn scene_total_and_duplicate_ids_are_refused" in test,
         "the dedicated test scene_total_and_duplicate_ids_are_refused exists")
    need("scene_plan::generate" in test and "DUPLICATE_SCENE_ID" in test
         and "DURATION_MISMATCH" in test,
         "the dedicated test exercises scene_plan::generate duplicate/duration refusals")

elif key == "PKG-1.3":
    handler = read("crates/actions/src/produce/package.rs")
    need("async fn load_source_document(" in handler,
         "produce.package resolves file-map documents through load_source_document")
    need('"missing_document"' in handler, "an unknown document is refused as missing_document")
    need('"not_active"' in handler, "an inactive document is refused as not_active")
    need("file-map entry `{}`" in handler, "the refusal names the file-map entry label")
    test = read(PKG_TEST)
    need(has_tag(test, "PKG-1.3"), f"{PKG_TEST} carries the literal @verify tag for PKG-1.3")
    need("fn unknown_or_inactive_document_is_refused_by_label" in test,
         "the dedicated test unknown_or_inactive_document_is_refused_by_label exists")
    need('"missing_document"' in test and '"not_active"' in test
         and "file_map[0].document_id" in test,
         "the dedicated test asserts both field-scoped document refusals")

elif key == "PKG-2.1":
    source = read("crates/produce/src/verify_recording.rs")
    need("pub fn verify(evidence: &Evidence) -> Report" in source,
         "media.verify_recording judges the evidence in verify()")
    need("pub fn judge_shape_for(" in source, "media.verify_recording judges the ffprobe shape")
    need("pub const EXPECTED_WIDTH: u32 = 1920;" in source
         and "pub const EXPECTED_HEIGHT: u32 = 1080;" in source,
         "the acceptance shape pins 1920x1080")
    need('pub const EXPECTED_SUBTITLE_CODEC: &str = "mov_text";' in source,
         "the soft-caption shape requires mov_text")
    test = read(PKG_TEST)
    need(has_tag(test, "PKG-2.1"), f"{PKG_TEST} carries the literal @verify tag for PKG-2.1")
    need("fn complete_package_passes_verification" in test,
         "the dedicated test complete_package_passes_verification exists")
    need("verify_recording::verify(" in test and "report.findings.is_empty()" in test,
         "the dedicated test asserts a complete film verifies with zero findings")

elif key == "PKG-2.2":
    source = read("crates/produce/src/verify_recording.rs")
    need('pub const MISSING_MARK: &str = "missing_mark";' in source,
         "media.verify_recording defines missing_mark")
    need('pub const MISSING_SCREENSHOT: &str = "missing_screenshot";' in source,
         "media.verify_recording defines missing_screenshot")
    need('pub const MALFORMED_SHAPE: &str = "malformed_shape";' in source,
         "media.verify_recording defines malformed_shape")
    need('"shape.fps"' in source, "the shape judge names shape.fps")
    test = read(PKG_TEST)
    need(has_tag(test, "PKG-2.2"), f"{PKG_TEST} carries the literal @verify tag for PKG-2.2")
    need("fn missing_mark_screenshot_and_bad_video_shape_are_reported" in test,
         "the dedicated test missing_mark_screenshot_and_bad_video_shape_are_reported exists")
    need("marks.E5" in test and "screenshots.B6" in test and '"shape.fps"' in test,
         "the dedicated test asserts the missing mark, missing screenshot and bad fps by name")

elif key == "PKG-2.3":
    source = read("crates/produce/src/verify_recording.rs")
    need('pub const SECRET: &str = "secret";' in source,
         "media.verify_recording defines the secret finding")
    need('pub const INVALID_FILE: &str = "invalid_file";' in source,
         "media.verify_recording defines the invalid_file finding")
    need("for found in package::scan(&entry, text.as_ref())" in source,
         "verify_recording scans text artifacts with package::scan")
    need("the selector/DOM evidence is not valid JSON" in source,
         "verify_recording refuses a malformed JSON document")
    test = read(PKG_TEST)
    need(has_tag(test, "PKG-2.3"), f"{PKG_TEST} carries the literal @verify tag for PKG-2.3")
    need("fn secret_and_malformed_json_findings_are_reported" in test,
         "the dedicated test secret_and_malformed_json_findings_are_reported exists")
    need("password_literal" in test and "not valid JSON" in test
         and "selector_evidence_document" in test,
         "the dedicated test asserts the secret rule and the malformed JSON finding")

elif key == "PKG-3.1":
    handler = read("crates/actions/src/produce/package.rs")
    need("delivery::build(" in handler, "produce.package builds the delivery manifest")
    need("delivery::body_json(&delivery_manifest)" in handler,
         "produce.package serialises the delivery manifest")
    need('"delivery-manifest"' in handler, "the delivery manifest is stored as delivery-manifest")
    need("delivery_manifest_document_id: delivery_record.id" in handler,
         "produce.package returns the stored delivery manifest id")
    deliver = read("crates/produce/src/deliver.rs")
    need('pub const SCHEMA: &str = "conveyor.delivery/1";' in deliver,
         "the delivery manifest schema is conveyor.delivery/1")
    need("pub fn build(" in deliver and "pub fn body_json(" in deliver,
         "the pure deliver module builds the manifest body and source hash")
    test = read(PKG_TEST)
    need(has_tag(test, "PKG-3.1"), f"{PKG_TEST} carries the literal @verify tag for PKG-3.1")
    need("fn verified_package_exports_delivery_manifest" in test,
         "the dedicated test verified_package_exports_delivery_manifest exists")
    need("deliver::build" in test and "conveyor.delivery/1" in test
         and "verification-report-doc" in test and "source_hash" in test,
         "the dedicated test asserts every document and hash in the delivery manifest")

elif key == "PKG-3.2":
    handler = read("crates/actions/src/produce/package.rs")
    need("if !findings.is_empty() {" in handler and "return Err(scan_refusal(&findings));" in handler,
         "produce.package refuses the package on scan findings")
    need('"package_scan_failed"' in handler, "the refusal is package_scan_failed")
    need("findings.len()" in handler, "the refusal names the finding count")
    need("nothing was written" in handler, "the refusal states no package document was written")
    need(
        handler.index("return Err(scan_refusal(&findings));")
        < handler.index("let manifest_record = create_body_document("),
        "the scan refusal precedes the first persisted package document",
    )
    test = read(PKG_TEST)
    need(has_tag(test, "PKG-3.2"), f"{PKG_TEST} carries the literal @verify tag for PKG-3.2")
    need("fn failed_verification_blocks_export" in test,
         "the dedicated test failed_verification_blocks_export exists")
    need("package_scan_failed" in test and "2 secret or private-reference finding(s)" in test
         and "package_document_count" in test,
         "the dedicated test asserts the two-finding refusal and no stored delivery manifest")

else:
    fail(f"unknown key {key}")

PY
}

check_deck_th_51() {
  if ! design_checks || ! write_binding_checks || ! check_prb_31; then
    echo "DECK-TH.5.1: executed repo gates or walk panes node test failed" >&2
    return 1
  fi
  check_produce DECK-TH.5.1
}

check_dt_p31() {
  if ! design_checks || ! write_binding_checks; then
    echo "DT.P3.1: executed repo gates failed" >&2
    return 1
  fi
  check_produce DT.P3.1
}

check_pkg_key() {
  local key="$1"
  if ! design_checks || ! write_binding_checks; then
    echo "$key: executed registry/coverage/claims/write-binding gates failed" >&2
    return 1
  fi
  check_produce "$key"
}

# ── #2064 — walk Studio lists every console pane and opens captions (PRB.3.1) ────────────────
case "$only" in
  ""|produce-decks|2064|KBR.PRODUCE.2064|PRB.3.1) part_2064=1 ;;
  *) part_2064=0 ;;
esac
if [ "$part_2064" -eq 1 ]; then
  fails_before=$fails
  case "$only" in
    ""|produce-decks|2064|KBR.PRODUCE.2064|PRB.3.1)
      if check_prb_31; then
        ok "PRB.3.1" "the walk Studio overview lists every console pane and opens the captions pane (node tests executed: keybind_gap_studio.test.js and panes.test.js)"
      else
        bad "PRB.3.1" "the dedicated Studio render test failed"
      fi
      ;;
  esac
  case "$only" in
    ""|produce-decks|2064|KBR.PRODUCE.2064)
      if [ "$fails" -eq "$fails_before" ]; then
        ok "KBR.PRODUCE.2064" "the #2064 scenario key is bound to the executed Studio render and panes node tests"
      else
        bad "KBR.PRODUCE.2064" "the #2064 scenario key is not bound"
      fi
      ;;
  esac
fi

# ── #2741 — film package manifest/verify/export via the successor contracts (PKG-1.1..3.2) ──
case "$only" in
  ""|produce-decks|2741|KBR.PRODUCE.2741|PKG-1.1|PKG-1.2|PKG-1.3|PKG-2.1|PKG-2.2|PKG-2.3|PKG-3.1|PKG-3.2) part_2741=1 ;;
  *) part_2741=0 ;;
esac
if [ "$part_2741" -eq 1 ]; then
  fails_before=$fails
  case "$only" in
    ""|produce-decks|2741|KBR.PRODUCE.2741|PKG-1.1)
      if check_pkg_key PKG-1.1; then
        ok "PKG-1.1" "produce.package manifest assembly carries the films/scenes/file_map/totals (successor of #2741) — source/mirror contract + dedicated tagged test; executed registry/coverage/claims/write-binding gates pass; Rust test runs in CI"
      else
        bad "PKG-1.1" "PKG-1.1 successor-contract check or dedicated test failed"
      fi
      ;;
  esac
  case "$only" in
    ""|produce-decks|2741|KBR.PRODUCE.2741|PKG-1.2)
      if check_pkg_key PKG-1.2; then
        ok "PKG-1.2" "produce.scene_plan refuses duplicate scene ids and wrong scene duration totals by field — source/mirror contract + dedicated tagged test; executed registry/coverage/claims/write-binding gates pass; Rust test runs in CI"
      else
        bad "PKG-1.2" "PKG-1.2 successor-contract check or dedicated test failed"
      fi
      ;;
  esac
  case "$only" in
    ""|produce-decks|2741|KBR.PRODUCE.2741|PKG-1.3)
      if check_pkg_key PKG-1.3; then
        ok "PKG-1.3" "produce.package refuses unknown/inactive file-map documents by their file label — source/mirror contract + dedicated tagged test; executed registry/coverage/claims/write-binding gates pass; Rust test runs in CI"
      else
        bad "PKG-1.3" "PKG-1.3 successor-contract check or dedicated test failed"
      fi
      ;;
  esac
  case "$only" in
    ""|produce-decks|2741|KBR.PRODUCE.2741|PKG-2.1)
      if check_pkg_key PKG-2.1; then
        ok "PKG-2.1" "media.verify_recording passes a complete film with zero findings — source/mirror contract + dedicated tagged test; executed registry/coverage/claims/write-binding gates pass; Rust test runs in CI"
      else
        bad "PKG-2.1" "PKG-2.1 successor-contract check or dedicated test failed"
      fi
      ;;
  esac
  case "$only" in
    ""|produce-decks|2741|KBR.PRODUCE.2741|PKG-2.2)
      if check_pkg_key PKG-2.2; then
        ok "PKG-2.2" "media.verify_recording reports missing mark/screenshot and wrong fps by name — source/mirror contract + dedicated tagged test; executed registry/coverage/claims/write-binding gates pass; Rust test runs in CI"
      else
        bad "PKG-2.2" "PKG-2.2 successor-contract check or dedicated test failed"
      fi
      ;;
  esac
  case "$only" in
    ""|produce-decks|2741|KBR.PRODUCE.2741|PKG-2.3)
      if check_pkg_key PKG-2.3; then
        ok "PKG-2.3" "media.verify_recording reports secret-like text and malformed JSON by name — source/mirror contract + dedicated tagged test; executed registry/coverage/claims/write-binding gates pass; Rust test runs in CI"
      else
        bad "PKG-2.3" "PKG-2.3 successor-contract check or dedicated test failed"
      fi
      ;;
  esac
  case "$only" in
    ""|produce-decks|2741|KBR.PRODUCE.2741|PKG-3.1)
      if check_pkg_key PKG-3.1; then
        ok "PKG-3.1" "produce.package exports the conveyor.delivery/1 manifest naming every package document — source/mirror contract + dedicated tagged test; executed registry/coverage/claims/write-binding gates pass; Rust test runs in CI"
      else
        bad "PKG-3.1" "PKG-3.1 successor-contract check or dedicated test failed"
      fi
      ;;
  esac
  case "$only" in
    ""|produce-decks|2741|KBR.PRODUCE.2741|PKG-3.2)
      if check_pkg_key PKG-3.2; then
        ok "PKG-3.2" "produce.package refuses a failed scan naming both findings and stores no delivery manifest — source/mirror contract + dedicated tagged test; executed registry/coverage/claims/write-binding gates pass; Rust test runs in CI"
      else
        bad "PKG-3.2" "PKG-3.2 successor-contract check or dedicated test failed"
      fi
      ;;
  esac
  case "$only" in
    ""|produce-decks|2741|KBR.PRODUCE.2741)
      if [ "$fails" -eq "$fails_before" ]; then
        ok "KBR.PRODUCE.2741" "all eight #2741 scenario keys are literally tagged in the dedicated successor test; source/mirror contract checks and executed registry/coverage/claims/write-binding gates pass; Rust tests run in CI"
      else
        bad "KBR.PRODUCE.2741" "one or more #2741 scenario keys are not bound"
      fi
      ;;
  esac
fi

# ── #2742 — decks theme tokens, Office export and stored render mirrors (DECK-TH.5.1) ───────
case "$only" in
  ""|produce-decks|2742|KBR.PRODUCE.2742|DECK-TH.5.1) part_2742=1 ;;
  *) part_2742=0 ;;
esac
if [ "$part_2742" -eq 1 ]; then
  fails_before=$fails
  case "$only" in
    ""|produce-decks|2742|KBR.PRODUCE.2742|DECK-TH.5.1)
      if check_deck_th_51; then
        ok "DECK-TH.5.1" "the deck schemas carry theme/format/stored-output; mirrors, walk panes/Studio node tests and executed registry/coverage/claims/write-binding gates pass"
      else
        bad "DECK-TH.5.1" "a deck schema or registry mirror check failed"
      fi
      ;;
  esac
  case "$only" in
    ""|produce-decks|2742|KBR.PRODUCE.2742)
      if [ "$fails" -eq "$fails_before" ]; then
        ok "KBR.PRODUCE.2742" "the #2742 scenario key is bound and the executed registry/coverage/claims/write-binding gates pass"
      else
        bad "KBR.PRODUCE.2742" "the #2742 scenario key is not bound"
      fi
      ;;
  esac
fi

# ── #2743 — analyse.design_tokens registry mirrors (DT.P3.1) ────────────────────────────────
case "$only" in
  ""|produce-decks|2743|KBR.PRODUCE.2743|DT.P3.1) part_2743=1 ;;
  *) part_2743=0 ;;
esac
if [ "$part_2743" -eq 1 ]; then
  fails_before=$fails
  case "$only" in
    ""|produce-decks|2743|KBR.PRODUCE.2743|DT.P3.1)
      if check_dt_p31; then
        ok "DT.P3.1" "analyse.design_tokens is registered on every mirror and executed registry/coverage/claims/write-binding gates pass"
      else
        bad "DT.P3.1" "the design_tokens registration or a registry mirror check failed"
      fi
      ;;
  esac
  case "$only" in
    ""|produce-decks|2743|KBR.PRODUCE.2743)
      if [ "$fails" -eq "$fails_before" ]; then
        ok "KBR.PRODUCE.2743" "the #2743 scenario key is bound and the executed registry/coverage/claims/write-binding gates pass"
      else
        bad "KBR.PRODUCE.2743" "the #2743 scenario key is not bound"
      fi
      ;;
  esac
fi

if [ "$fails" -eq 0 ]; then
  exit 0
fi
exit 1
