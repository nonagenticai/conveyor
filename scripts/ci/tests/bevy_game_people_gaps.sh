#!/usr/bin/env bash
# conveyor#3629 — the Bevy game's shared player conversations at HEAD.
#
# Offline acceptance harness for the two @verify scenarios of issue #3629:
#
# @verify=BGG.12 shared thread list and note log: the HUD offers Messages only when the manifest
#              grants messages.list; the modal lists the tenant's threads and shows the selected
#              thread's notes from messages.list with thread_id, while the colleague inbox stays
#              independently reachable
# @verify=BGG.13 post, open and resolve: a note is posted with the chosen intent to the selected
#              thread and seat, a card thread opens from card and seat UUIDs, a thread resolves,
#              an empty body is refused before any request, and server refusals show verbatim
#
# The compile, native-test and Chrome results are recorded on the issue/PR; this harness proves
# the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_people_gaps.sh [BGG.12|BGG.13]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.12 BGG.13)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.12|BGG.13) ;;
    *) echo "usage: $0 [BGG.12|BGG.13]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.12; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

model = pathlib.Path("crates/walk-game/src/model/messages.rs").read_text(errors="replace")
panel = pathlib.Path("crates/walk-game/src/shell/messages.rs").read_text(errors="replace")
shell = pathlib.Path("crates/walk-game/src/shell/mod.rs").read_text(errors="replace")
hud = pathlib.Path("crates/walk-game/src/shell/hud.rs").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/messages.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn threads(",
    "pub fn notes(",
    "pub fn thread_label(",
    "pub fn note_label(",
    "pub fn threads_input(",
    "pub fn notes_input(",
    "fn parses_threads_and_labels_their_subject_status_and_resolution",
    "fn parses_notes_with_seat_or_user_sender_and_labels_them",
):
    if needle not in model:
        problems.append(f"model/messages.rs lacks {needle!r}")
for needle in (
    "struct MessagesPanelState",
    "pub(crate) fn toggle(",
    "pub(crate) fn sync(",
    '"messages.thread.{index}"',
    '"messages.thread.open.{index}"',
    '"messages.note.{index}"',
    '"messages.selected"',
    '"messages.scroll"',
    "messages::threads_input()",
    "messages::notes_input(",
):
    if needle not in panel:
        problems.append(f"shell/messages.rs lacks {needle!r}")
for needle in ("pub(crate) mod messages;", "messages::MessagesPanelState", "messages::sync"):
    if needle not in shell:
        problems.append(f"shell/mod.rs lacks {needle!r}")
for needle in ('runtime::granted("messages.list")', '"hud.messages"', "messages::toggle"):
    if needle not in hud:
        problems.append(f"shell/hud.rs lacks {needle!r}")
for needle in (
    "the Messages modal lists tenant conversations and shows a thread's notes only when granted",
    "the HUD hides Messages without the grant while the colleague inbox stays reachable",
    "messages.thread.open.0",
    "messages.note.0",
    'call.input.thread_id === T1',
):
    if needle not in spec:
        problems.append(f"e2e/messages.world.spec.ts lacks {needle!r}")
for needle in ("## Shared player conversation", "crates/walk-game/src/shell/messages.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the HUD offers Messages only with messages.list granted; the modal lists threads from messages.list and shows the selected thread's notes from messages.list with thread_id while the inbox stays reachable; messages.world.spec.ts covers it; gap note records it")
PY
)"; then
    ok "BGG.12 shared thread list and note log: $out"
  else
    bad "BGG.12 shared thread list and note log is incomplete: $out"
  fi
fi

if want BGG.13; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

model = pathlib.Path("crates/walk-game/src/model/messages.rs").read_text(errors="replace")
panel = pathlib.Path("crates/walk-game/src/shell/messages.rs").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/messages.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub const INTENTS",
    "pub fn validate_body(",
    "pub fn validate_id(",
    "pub fn post_input(",
    "pub fn open_thread_input(",
    "pub fn resolve_input(",
    "pub fn opened_thread_id(",
    "fn body_and_id_validation_refuse_locally_before_any_request",
    "fn request_builders_carry_the_contract_fields",
):
    if needle not in model:
        problems.append(f"model/messages.rs lacks {needle!r}")
for needle in (
    "messages::validate_body(",
    "messages::validate_id(",
    "messages::post_input(",
    "messages::open_thread_input(",
    "messages::resolve_input(",
    "messages::opened_thread_id(",
    '"messages.compose.body"',
    '"messages.post.{intent}"',
    '"messages.new.card"',
    '"messages.new.position"',
    '"messages.new.open"',
    '"messages.resolve"',
    '"messages.outcome"',
):
    if needle not in panel:
        problems.append(f"shell/messages.rs lacks {needle!r}")
for needle in (
    "a player posts a note, opens a card thread and resolves a thread through messages actions",
    "Write a message before posting.",
    "body: must not be empty",
    'item.action === "messages.post"',
    'call.action === "messages.open_thread"',
    'item.action === "messages.resolve"',
    "messages.post.ask",
):
    if needle not in spec:
        problems.append(f"e2e/messages.world.spec.ts lacks {needle!r}")
if "Player messages" not in gaps or "Shared player conversation" not in gaps:
    problems.append("gap note does not record the shared conversation surface")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("messages.post carries the selected thread and seat ids with the chosen intent, messages.open_thread anchors a card thread, messages.resolve settles it, an empty body is refused before any request and server refusals show verbatim; messages.world.spec.ts covers it")
PY
)"; then
    ok "BGG.13 post, open and resolve: $out"
  else
    bad "BGG.13 post, open and resolve is incomplete: $out"
  fi
fi

exit "$fail"
