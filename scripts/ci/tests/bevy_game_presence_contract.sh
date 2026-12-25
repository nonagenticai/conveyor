#!/usr/bin/env bash
# conveyor#3680 — the principal presence design contract at HEAD (GEMBA-WALK BGG.29).
#
# @verify=BGG.29 the design record states every required decision and the gap note links it
#              without changing run presence: docs/design/GEMBA-WALK-PRINCIPAL-PRESENCE.md
#              decides identity, position payload, update path, leave and expiry, tenant
#              isolation, the stream topic and events, and the game's remote-avatar and
#              per-floor roster contract; run presence (presence.list, GEMBA-WALK-PRESENCE.md)
#              is left unchanged; the gap note row links the record and the links resolve.
#
# Offline contract harness: no server, schema, action or game code is part of this unit, so the
# checks read the design record, the gap note and the adjacent run-presence files.
#
# Usage: bash scripts/ci/tests/bevy_game_presence_contract.sh [BGG.29]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.29)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.29) ;;
    *) echo "usage: $0 [BGG.29]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.29; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, re, subprocess, sys

record = pathlib.Path("docs/design/GEMBA-WALK-PRINCIPAL-PRESENCE.md")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md")
run_doc = pathlib.Path("docs/design/GEMBA-WALK-PRESENCE.md")
run_code = pathlib.Path("crates/actions/src/control/presence.rs")
problems = []

if not record.is_file():
    print("missing " + str(record))
    sys.exit(1)
if not gaps.is_file():
    print("missing " + str(gaps))
    sys.exit(1)
if not run_doc.is_file() or not run_code.is_file():
    print("missing the adjacent run-presence files")
    sys.exit(1)

text = record.read_text(encoding="utf-8")
flat = re.sub(r"\s+", " ", text)
if len(text) < 4000:
    problems.append(f"design record is too short to state seven decisions ({len(text)} chars)")

# (a) identity: authenticated principal and tenant only.
for needle in (
    "authenticated principal and tenant only",
    "(tenant_id, principal_id)",
    "Session.principal.user_id",
    "Session.tenant",
    "never",
    "401",
    "machine credential",
):
    if needle not in flat:
        problems.append(f"identity decision lacks {needle!r}")

# (b) position payload: floor and coarse room or bounded coordinates, no free text.
for needle in (
    "no free text",
    "`floor`",
    "`room_id`",
    "`x`, `z`",
    "clamped",
    "0.5 m",
    "422 invalid",
):
    if needle not in flat:
        problems.append(f"position payload decision lacks {needle!r}")

# (c) update path: dedicated tenant-scoped action, fabricated client heartbeat refused.
for needle in (
    "dedicated tenant-scoped action",
    "people.update",
    "people.leave",
    "people.list",
    "fabricated client heartbeat is refused",
    "derived read from existing session traffic",
):
    if needle not in flat:
        problems.append(f"update-path decision lacks {needle!r}")

# (d) leave and expiry: explicit leave event plus a bounded TTL that cannot leave a ghost.
for needle in (
    "people.left",
    "expires_at",
    "server-fixed TTL",
    "expires_at > now()",
    "ghost",
    "60 s",
):
    if needle not in flat:
        problems.append(f"leave/expiry decision lacks {needle!r}")

# (e) isolation: RLS tenant scoping; another tenant sees none of the events.
for needle in (
    "ENABLE ROW LEVEL SECURITY",
    "FORCE ROW LEVEL SECURITY",
    "tenant_id = app_current_tenant()",
    "tenant_isolation",
    "another tenant sees none",
    "replay_scoped",
):
    if needle not in flat:
        problems.append(f"isolation decision lacks {needle!r}")

# (f) stream topic and events on the existing SSE surface.
for needle in (
    "people:<tenant",
    "people.entered",
    "people.moved",
    "people.left",
    "GET /api/events",
    "Last-Event-ID",
    "stream.live",
    "topic_scope",
):
    if needle not in flat:
        problems.append(f"stream decision lacks {needle!r}")

# (g) game client contract: remote avatars and per-floor roster.
for needle in (
    "remote avatar",
    "per-floor roster",
    "never a fabricated crowd",
    "people.list",
    "One remote avatar per `principal_id`",
):
    if needle not in flat:
        problems.append(f"client contract lacks {needle!r}")

# run presence is left unchanged.
for needle in (
    "Run presence",
    "left unchanged",
    "presence.list",
    "presence:<tenant>",
    "presence.changed",
    "GEMBA-WALK-PRESENCE.md",
):
    if needle not in flat:
        problems.append(f"run-presence boundary lacks {needle!r}")

# owner decision pending with default; no implementation from this unit.
for needle in (
    "Owner decision pending",
    "two items in §9",
    "choose that option in §9",
    "Recommendation (default",
    "pending owner",
    "Implementation gate",
    "no server, schema, action or game implementation lands from this unit",
):
    if needle not in flat:
        problems.append(f"owner-decision section lacks {needle!r}")
# The owner decisions live in §9, not in §8 (Decision (g), the game client contract).
for wrong in ("two items in §8", "choose that option in §8"):
    if wrong in flat:
        problems.append(f"owner-decision cross-reference wrongly names §8: {wrong!r}")

# Every relative markdown link in the record and the gap note resolves.
for doc in (record, gaps):
    body = doc.read_text(encoding="utf-8")
    for link in re.findall(r"\]\(([^)#]+)\)", body):
        if link.startswith("http://") or link.startswith("https://"):
            continue
        target = (doc.parent / link).resolve()
        if not target.exists():
            problems.append(f"{doc} link does not resolve: {link}")

# The gap note names the dated section and its row links the record and the record exists.
gap_text = gaps.read_text(encoding="utf-8")
if "## Principal presence contract · 2026-12-25" not in gap_text:
    problems.append("gap note lacks the dated '## Principal presence contract · 2026-12-25' section")
row = next(
    (line for line in gap_text.splitlines() if line.startswith("| Player presence and shared view |")),
    None,
)
if row is None:
    problems.append("gap note lacks the 'Player presence and shared view' row")
else:
    if "GEMBA-WALK-PRINCIPAL-PRESENCE.md" not in row:
        problems.append("gap note row does not link GEMBA-WALK-PRINCIPAL-PRESENCE.md")
    if "pending" not in row:
        problems.append("gap note row does not state the owner decision is pending")
if "GEMBA-WALK-PRINCIPAL-PRESENCE.md" not in gap_text:
    problems.append("gap note lacks the record link")

# Run-presence files are untouched where git history is available.
try:
    has_main = subprocess.run(
        ["git", "rev-parse", "--verify", "--quiet", "origin/main"],
        capture_output=True,
    ).returncode == 0
except OSError:
    has_main = False
if has_main:
    changed = subprocess.run(
        ["git", "diff", "--name-only", "origin/main", "--", str(run_doc), str(run_code)],
        capture_output=True,
        text=True,
    ).stdout.strip()
    if changed:
        problems.append(f"run-presence files changed against origin/main: {changed}")

if problems:
    print("; ".join(problems))
    sys.exit(1)
print(f"record {len(text)} chars; 7 decisions; run presence unchanged; gap note links it")
PY
)"; then
    ok "BGG.29 principal presence contract ($out)"
  else
    bad "BGG.29 principal presence contract: $out"
  fi
fi

exit "$fail"
