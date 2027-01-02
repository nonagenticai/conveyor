#!/usr/bin/env bash
# game_standard.sh — #1234 P1.1/P1.2: the nine-floor game's landing standard control and the
# Work-packages room.
#
# Static assertions only: the authored page (docs/design/game.html) against the published
# snapshot (docs/design/data/work.json). The live-record browser walk is P2.1 and stays with
# `design-pack.sh --surfaces`; the pack copy is design-pack.sh --data.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 - <<'PY'
import json
import re
import sys
from html import unescape

game = open("docs/design/game.html", encoding="utf-8").read()
# The page code is a same-origin asset under the enforced CSP; the handlers live in game.js.
code = game + "\n" + open("docs/design/game.js", encoding="utf-8").read()
work = json.load(open("docs/design/data/work.json", encoding="utf-8"))
PROJECT = "01a1d039-0d39-79ce-84b6-1173b94bc67f"
IDS = [
    "01a227b1-fcf6-719d-a0ad-26c75cf12b86",
    "01a227b2-105c-7224-a245-59bbb5c55b18",
    "01a227b2-21f2-7fe0-b755-1503667f5406",
    "01a227b2-36c9-7ac3-8683-172295adca71",
]
fail = 0


def ok(message):
    print("ok:", message)


def bad(message):
    global fail
    fail = 1
    print("FAIL:", message)


cards = []
for cid in IDS:
    card = next((c for c in work.get("cards", []) if c.get("id") == cid), None)
    if not card or not isinstance(card.get("spec"), dict):
        bad(f"work.json does not carry {cid} with a §5.8 spec")
    else:
        cards.append(card)
if len(cards) == 4:
    ok("the published snapshot carries the four work-package cards")
scenarios = sum(len(c["spec"].get("scenarios", [])) for c in cards)
if scenarios == 10:
    ok("the snapshot's four cards carry 10 scenarios in all")
else:
    bad(f"the snapshot scenario total is {scenarios}, want 10")

# P1.1 — the landing names the standard ----------------------------------------------------------
CONTROL = "Delivery standard · 4 work packages · 10 scenarios"
control = re.compile(r'<button[^>]*data-do="workPackages"[^>]*>' + re.escape(CONTROL) + "</button>")
matches = control.findall(game)
if len(matches) == 1:
    ok("P1.1 the landing carries the exact control text")
else:
    bad(f"P1.1 the exact control appears {len(matches)} times, want exactly 1")

tools = game.find('<div id="walkTools">')
bottom = game.find('<div class="bottomStage">', max(tools, 0))
pos = game.find(CONTROL)
if tools >= 0 and bottom > tools and tools < pos < bottom:
    ok("P1.1 the control sits in the landing walk HUD (#walkTools)")
else:
    bad("P1.1 the control is not inside the landing walk HUD (#walkTools)")

if '<body data-view="walk">' in game and "body[data-view=walk] #walkTools{display:flex}" in game:
    ok("P1.1 the page lands in the walk view where the HUD is displayed")
else:
    bad("P1.1 the page does not land in the walk view with #walkTools displayed")

# P1.2 — the control opens the Work packages room ------------------------------------------------
room_start = game.find('<section id="workPackages" hidden>')
room_end = game.find("</section>", room_start + 1) if room_start >= 0 else -1
if room_start >= 0:
    ok("P1.2 the Work-packages room exists")
    if "<h1>Work-packages room</h1>" in game[room_start:room_end]:
        ok('P1.2 the room is titled "Work-packages room"')
    else:
        bad("P1.2 the room heading is absent")
else:
    bad("P1.2 the Work-packages room section is absent")

if "case 'workPackages':return openWorkPackages();" in code:
    ok("P1.2 the landing control is wired to open the room")
else:
    bad("P1.2 the click handler does not open the room")

if "function openWorkPackages(){close();$('workPackages').hidden=false" in code:
    ok("P1.2 opening the room unhides it over the building")
else:
    bad("P1.2 openWorkPackages() does not unhide the room")

if "case 'leaveWorkPackages':$('workPackages').hidden=true;return;" in code:
    ok("P1.2 the room closes back to the building")
else:
    bad("P1.2 the room carries no close wiring")

room = game[room_start:room_end] if room_start >= 0 and room_end > room_start else ""
order = re.findall(r'<article class="wpPanel" data-card="([^"]+)">', room)
if order == IDS:
    ok("P1.2 the room opens on the four panels in the published order, first package reachable")
else:
    bad(f"P1.2 the room panels are {order}, want {IDS}")

# P3.1 — each panel is the published §5.8 spec, with its live record ------------------------------
for card in cards:
    cid = card["id"]
    spec = card["spec"]
    rows = spec.get("scenarios", [])
    panel = re.search(
        r'<article class="wpPanel" data-card="' + re.escape(cid) + r'">(.*?)</article>', room, re.S
    )
    if not panel:
        bad(f"{cid[:8]} has no work-package panel")
        continue
    body = panel.group(1)
    plain = unescape(body)
    tag = cid[:8]
    if f'<h2>{card["name"]}</h2>' in body:
        ok(f'{tag} panel names "{card["name"]}"')
    else:
        bad(f"{tag} panel does not name the published card")
    if "Work package spec · SPEC_V2 §5.8" in body:
        ok(f"{tag} panel renders the §5.8 spec")
    else:
        bad(f"{tag} panel does not render the §5.8 spec")
    story = spec.get("story", {})
    if all(str(story.get(key)) in plain for key in ("persona", "action", "benefit")):
        ok(f"{tag} panel carries the published story")
    else:
        bad(f"{tag} panel is missing the published story")
    verify = re.findall(r"@verify=([A-Za-z0-9.\-]+)", body)
    want = [scenario.get("verify") for scenario in rows]
    if verify == want:
        ok(f"{tag} panel carries its {len(rows)} scenarios in order")
    else:
        bad(f"{tag} panel scenarios {verify} != published {want}")
    if "Definition of Ready · INVEST" in body and "Definition of Done · per scenario" in body:
        ok(f"{tag} panel carries INVEST and the per-scenario DoD")
    else:
        bad(f"{tag} panel is missing INVEST or the per-scenario DoD")
    missing = [
        row.get("scenario")
        for row in spec.get("dod", [])
        if f'<td class="mono">{row.get("scenario")}</td>' not in body
    ]
    if not missing:
        ok(f"{tag} panel carries every published DoD row")
    else:
        bad(f"{tag} panel omits DoD rows: {', '.join(map(str, missing))}")
    url = f"https://conveyor.nonagentic.ai/design/#projects/{PROJECT}/wp/{cid}"
    if re.search(
        r'<a class="liveRecord" href="' + re.escape(url) + r'"[^>]*>Live record', body
    ):
        ok(f"{tag} panel carries its Live record link")
    else:
        bad(f"{tag} panel lacks the exact Live record link")

hrefs = re.findall(r'href="(https://conveyor\.nonagentic\.ai/design/#projects/[^"]+/wp/[^"]+)"', game)
if len(hrefs) == 4 and len(set(hrefs)) == 4:
    ok("the page carries exactly four distinct Live record links")
else:
    bad(f"the page carries {len(hrefs)} Live record links ({len(set(hrefs))} distinct), want 4")

sys.exit(1 if fail else 0)
PY
