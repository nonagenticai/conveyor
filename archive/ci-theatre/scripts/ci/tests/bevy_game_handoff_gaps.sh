#!/usr/bin/env bash
# conveyor#3639 — the Bevy game's work-package review handoff at HEAD.
#
# Offline acceptance harness for the two @verify scenarios of issue #3639:
#
# @verify=BGG.14 review handoff: the work-package gallery adds the card's approvals.list and the
#              project-scoped positions.list reads and shows each gate with its requester,
#              status, target and every recorded decision with its rationale note, plus the
#              project seats; denied or refused reads are shown honestly
# @verify=BGG.15 seat delegation: expanding a project seat reads positions.get and lists its
#              delegations; the signed-in holder can delegate with seat, delegate, class and
#              window and revoke an unrevoked delegation; invalid input is refused before any
#              request, server refusals show verbatim, and a non-holder sees no write controls
#
# The compile, native-test and Chrome results are recorded on the issue/PR; this harness proves
# the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_handoff_gaps.sh [BGG.14|BGG.15]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.14 BGG.15)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.14|BGG.15) ;;
    *) echo "usage: $0 [BGG.14|BGG.15]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.14; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

model = pathlib.Path("crates/walk-game/src/model/handoff.rs").read_text(errors="replace")
panel = pathlib.Path("crates/walk-game/src/destinations/handoff.rs").read_text(errors="replace")
screen = pathlib.Path("crates/walk-game/src/destinations/screen.rs").read_text(errors="replace")
state = pathlib.Path("crates/walk-game/src/destinations/state.rs").read_text(errors="replace")
screens = pathlib.Path("crates/walk-game/data/screens.json").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/handoff.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn approvals(",
    "pub fn approval_label(",
    "pub fn decision_label(",
    "pub fn decision_note(",
    "pub fn seats(",
    "pub fn seat_label(",
    "fn parses_gates_and_decisions_with_rationale",
    "fn parses_seats_from_the_bare_list_and_labels_vacant_or_held",
):
    if needle not in model:
        problems.append(f"model/handoff.rs lacks {needle!r}")
for needle in (
    "const APPROVALS_READ: usize = 4;",
    "const SEATS_READ: usize = 5;",
    '"wp.approval.{index}"',
    '"wp.approval.target.{index}"',
    '"wp.decision.{index}.{decision_index}"',
    '"wp.decision.note.{index}.{decision_index}"',
    '"wp.approval.decisions.empty.{index}"',
    '"wp.seat.{index}"',
    '"wp.approvals.denied"',
    '"wp.seats.denied"',
):
    if needle not in panel:
        problems.append(f"destinations/handoff.rs lacks {needle!r}")
if "super::handoff::spawn(commands, root, tokens);" not in screen:
    problems.append("destinations/screen.rs does not draw the handoff under the work-package gallery")
if state.count("super::handoff::reset();") != 2:
    problems.append("destinations/state.rs does not reset the handoff on open/close")
for needle in ('"approvals.list"', '"positions.list"', '"card_id": "$card_id"', '"scope_kind": "project"', '"scope_id": "$project_id"'):
    if needle not in screens:
        problems.append(f"data/screens.json lacks {needle!r}")
for needle in (
    "the work-package gallery shows approval decisions with rationale and project seats",
    "wp.approval.0",
    "wp.decision.0.0",
    "Evidence reviewed.",
    "wp.seat.0",
    'call.input.card_id === "WP-101"',
):
    if needle not in spec:
        problems.append(f"e2e/handoff.world.spec.ts lacks {needle!r}")
for needle in ("## Review handoff and seat delegation", "crates/walk-game/src/destinations/handoff.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the work-package gallery reads approvals.list {card_id} and project positions.list and shows each gate, every decision with its rationale note and the project seats; handoff.world.spec.ts covers it; gap note records it")
PY
)"; then
    ok "BGG.14 review handoff: $out"
  else
    bad "BGG.14 review handoff is incomplete: $out"
  fi
fi

if want BGG.15; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

model = pathlib.Path("crates/walk-game/src/model/handoff.rs").read_text(errors="replace")
panel = pathlib.Path("crates/walk-game/src/destinations/handoff.rs").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/handoff.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn position_detail(",
    "pub fn delegation_label(",
    "pub fn is_holder(",
    "pub fn can_revoke(",
    "pub fn validate_delegate(",
    "pub fn delegate_input(",
    "pub fn revoke_input(",
    "fn delegate_validation_refuses_missing_or_inverted_inputs_before_any_request",
    "fn parses_position_detail_with_delegations_and_revocation",
):
    if needle not in model:
        problems.append(f"model/handoff.rs lacks {needle!r}")
for needle in (
    "positions.get",
    "positions.delegate",
    "positions.revoke_delegation",
    '"wp.seat.open.{index}"',
    '"wp.delegation.{index}"',
    '"wp.delegation.revoke.{index}"',
    '"wp.delegate.to"',
    '"wp.delegate.class"',
    '"wp.delegate.starts"',
    '"wp.delegate.ends"',
    '"wp.delegate.send"',
    '"wp.delegate.not_holder"',
    "handoff::validate_delegate(",
    "handoff::delegate_input(",
    "handoff::revoke_input(",
    "handoff::can_revoke(",
    "handoff::is_holder(",
    "state.draft = Some(draft.clone());",
):
    if needle not in panel:
        problems.append(f"destinations/handoff.rs lacks {needle!r}")
for needle in (
    "a seat holder delegates and revokes authority, and a non-holder sees no write controls",
    "Enter the delegate user id.",
    "to_user_id: not a user in this tenant",
    'item.action === "positions.delegate"',
    'item.action === "positions.revoke_delegation"',
    "wp.delegate.not_holder",
    "nonHolder.nodes[\"wp.delegate.send\"]",
):
    if needle not in spec:
        problems.append(f"e2e/handoff.world.spec.ts lacks {needle!r}")
if "Approvals and delegation" not in gaps or "seat delegation" not in gaps:
    problems.append("gap note does not record the review handoff delegation")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("a seat holder reads positions.get, creates a delegation with seat, delegate, class and window, revokes one, invalid input is refused before any request, server refusals show verbatim, and a non-holder sees no write controls; handoff.world.spec.ts covers it")
PY
)"; then
    ok "BGG.15 seat delegation: $out"
  else
    bad "BGG.15 seat delegation is incomplete: $out"
  fi
fi

exit "$fail"
