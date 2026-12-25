#!/usr/bin/env bash
# conveyor#3338 — PGST.1–PGST.2: the architecture snapshot's `phase_progress` marks a
# model-bound stale mandatory artefact not-evidenced exactly as `architecture.phases_advance`
# refuses it, and a re-bind restores both.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_phase_model_stale.sh PGST.1
#   bash scripts/ci/tests/arch_phase_model_stale.sh PGST.2
#
# Reads committed source/test files only: no network, no clock, no database, no cargo compile.
# The Rust test targets run under preflight/CI; this harness proves the source surface and the
# test bindings are in place.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=PGST.1 `crates/store/src/snapshot.rs` loads each model's published revision
#                 content_hash (`model_publications`, published only) and `phase_progress` calls
#                 `stale_bound_artifact_refusal` over the satisfied mandatory artefact ids; an
#                 evidenced cell requires `stale_refusal.is_none()` and a stale bound artefact
#                 produces refusal code `architecture_artifact_model_stale` naming the artefact
#                 and the published content hash. `snapshot_measure.rs` carries the PGST.1 test
#                 (stale after republish → not-evidenced) and `arch_model_artefacts.rs` carries
#                 the matching advance refusal (409 `architecture_artifact_model_stale`).
# @verify=PGST.2 the snapshot and advance read the live model revision on every call (no cached
#                 stale verdict): `stale_bound_artifact_refusal` compares `graph_hash` to the
#                 current published hash each run, `snapshot_measure.rs` proves re-binding
#                 restores the `evidenced` cell, and `arch_model_artefacts.rs` re-binds the
#                 artefact to the new published revision and proves the advance accepts.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import sys
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

SNAPSHOT = "crates/store/src/snapshot.rs"
SNAPSHOT_TEST = "crates/store/tests/snapshot_measure.rs"
ACTION_TEST = "crates/actions/tests/arch_model_artefacts.rs"


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(rel):
    try:
        return (Path(ROOT) / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{rel} is unreadable: {exc}")
        return ""


snapshot = read(SNAPSHOT)
snapshot_test = read(SNAPSHOT_TEST)
action_test = read(ACTION_TEST)
advance = read("crates/store/src/architecture.rs")

if tag == "PGST.1":
    for needle in (
        "stale_bound_artifact_refusal",
        "model_publications",
        "JOIN revision r ON r.tenant_id = m.tenant_id AND r.id = m.published_revision_id",
        "r.status = 'published'",
        "published_hashes",
        "architecture_artifact_model_stale",
        "stale_refusal.is_none()",
        "Ok(satisfied) => stale_bound_artifact_refusal(",
    ):
        if needle not in snapshot:
            error(f"{SNAPSHOT} lacks {needle!r}")
    if "assert_bound_models_current_tx" not in advance:
        error("architecture.rs lost assert_bound_models_current_tx (the advance parity rule)")
    if "async fn phase_progress_marks_stale_model_bound_mandatory_artefact_not_evidenced" not in snapshot_test:
        error(f"{SNAPSHOT_TEST} lacks the PGST.1 snapshot test")
    if "// @verify=PGST.1" not in snapshot_test or "// @verify=PGST.1" not in action_test:
        error("PGST.1 @verify tag is missing from a test file")
    if "architecture_artifact_model_stale" not in action_test:
        error(f"{ACTION_TEST} does not assert the advance refusal code")
    if "not-evidenced" not in snapshot_test:
        error(f"{SNAPSHOT_TEST} PGST.1 does not assert not-evidenced")
    if "no longer the published revision" not in snapshot:
        error(f"{SNAPSHOT} refusal detail does not name the published revision")

elif tag == "PGST.2":
    for needle in (
        "let published = published_hashes.get(&model_raw.to_ascii_lowercase());",
        "let current_ok = published.is_some_and(|hash| !graph_hash.is_empty() && hash == graph_hash);",
        "if current_ok {",
    ):
        if needle not in snapshot:
            error(f"{SNAPSHOT} lacks the per-read freshness rule {needle!r}")
    if "async fn re_binding_the_artefact_restores_the_snapshot_cell" not in snapshot_test:
        error(f"{SNAPSHOT_TEST} lacks the PGST.2 re-bind snapshot test")
    if "// @verify=PGST.2" not in snapshot_test or "// @verify=PGST.2" not in action_test:
        error("PGST.2 @verify tag is missing from a test file")
    if "re-bind the artefact to the new published revision" not in action_test:
        error(f"{ACTION_TEST} lacks the PGST.2 re-bind step")
    if "re-binding did not restore the advance" not in action_test:
        error(f"{ACTION_TEST} does not assert the restored advance")
    if '"accepted"' not in action_test:
        error(f"{ACTION_TEST} does not assert the phase is accepted after re-binding")

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)
print(f"ok: {tag} phase model staleness snapshot parity passed")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  PGST.1 | PGST.2) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_phase_model_stale.sh PGST.1|PGST.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_phase_model_stale: FAIL" >&2
  exit 1
fi
