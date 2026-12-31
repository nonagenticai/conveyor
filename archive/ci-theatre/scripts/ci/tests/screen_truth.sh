#!/usr/bin/env bash
# conveyor#2165 — every studio destination's controls are observed and its data source is named.
#
# The signed-in browser probe (`claim-screens.cjs` against the deployed build) is the live half
# and is deployment-gated by the issue. This check is the offline half, executed by the
# design-pack data gate: it proves the landed instrument records controls and their API
# outcomes, the verifier proves a screen only from an exercised control or a declared snapshot,
# the three static destinations carry the machine-readable label, `meetings` reads the tenant's
# own rows with no fixture standing in, and the three toast-only study controls are gone.
#
# @verify=SCREEN.1 — the probe clicks each safe manifest-backed control and records
#                     `controls_exercised` (count, api_ok, failures); the verifier proves a
#                     screen only from a successful exercised control, never from a bare load.
# @verify=SCREEN.2 — contribute, documents and validation render the visible
#                     "PUBLISHED SNAPSHOT" statement with `data-source="snapshot"`.
# @verify=SCREEN.3 — meetings loads `meetings.list` and reads `meetings.get` for the selected
#                     row, and the destination is wired into the page map.
# @verify=SCREEN.4 — the agenda/seats/positions fixtures are gone; the empty tenant renders an
#                     honest empty state and the detail rows come from the read.
# @verify=SCREEN.5 — the gate/destructive/blocked toast-only buttons and their handlers are gone.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

# The landed files must still parse before their behaviour is asserted.
node --check docs/design/v2.js
node --check docs/design/scripts/claim-screens.cjs

python3 -I - <<'PY'
import importlib.util
import pathlib
import tempfile

ROOT = pathlib.Path(".").resolve()
v2 = (ROOT / "docs/design/v2.js").read_text(encoding="utf-8")
probe = (ROOT / "docs/design/scripts/claim-screens.cjs").read_text(encoding="utf-8")

failures = []


def check(verify_id, condition, message):
    if condition:
        print(f"ok   {verify_id} {message}")
    else:
        failures.append(f"{verify_id}: {message}")
        print(f"FAIL {verify_id} {message}")


def span(text, marker):
    """The text from `marker` to the next top-level member, enough to cover one function."""
    start = text.find(marker)
    assert start >= 0, f"missing {marker}"
    end = text.find("\n  function ", start + len(marker))
    if end < 0:
        end = text.find("\n  async function ", start + len(marker))
    return text[start : end if end > 0 else start + 4000]


# ── SCREEN.1 — a control is clicked and its action called ──────────────────────────────────
check(
    "SCREEN.1",
    "process.env.INVENTORY" in probe
    and 'safety === "read"' in probe
    and "async function exerciseControls(page)" in probe
    and "element.click(" in probe
    and 'if (url.includes("/api/"))' in probe
    and "controls_exercised: controlsExercised" in probe,
    "the probe clicks the manifest read controls and records controls_exercised with API outcomes",
)

# The verifier's proof rule, on fixtures: a load alone never proves a screen; an exercised
# control with a successful API call, or a declared published snapshot, does.
spec = importlib.util.spec_from_file_location(
    "verify_claims", ROOT / "scripts/verify-claims.py"
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
evidence_file = pathlib.Path(tempfile.mkdtemp()) / "screens.json"
evidence_file.write_text("{}", encoding="utf-8")


def verdict(screen):
    ledger = {
        "schema": "claims/v1",
        "evidence_window_days": 30,
        "rows": [
            {"id": "screen:meetings", "kind": "screen", "subject": "meetings", "verdict": "UNPROVEN"}
        ],
    }
    module.record_screens(
        ledger, {"signed_in": True, "screens": [screen]}, evidence_file
    )
    return ledger["rows"][0]["verdict"]


base = {
    "key": "meetings",
    "api_calls": 1,
    "api_ok": 1,
    "rows": 2,
    "snapshot_declared": False,
    "controls_exercised": {"count": 0, "api_ok": 0, "exercised": [], "failures": []},
}
check(
    "SCREEN.1",
    verdict(base) == "UNPROVEN",
    "a bare API load with no exercised control stays UNPROVEN",
)
check(
    "SCREEN.1",
    verdict(
        {
            **base,
            "controls_exercised": {
                "count": 1,
                "api_ok": 1,
                "exercised": [
                    {
                        "control": "run-open",
                        "label": "run",
                        "actions": ["runs.get"],
                        "api_statuses": [200],
                        "api_ok": 1,
                    }
                ],
                "failures": [],
            },
        }
    )
    == "PROVEN",
    "one exercised read control with a successful API call proves the screen",
)
check(
    "SCREEN.1",
    verdict({**base, "snapshot_declared": True, "snapshot_revision": "rev-1", "served_revision": "rev-1"})
    == "PROVEN",
    "a published snapshot whose declared revision matches the served one proves the screen",
)
check(
    "SCREEN.1",
    verdict({**base, "snapshot_declared": True}) == "UNPROVEN",
    "attribute-only presence with no snapshot revision is not a proof",
)

# ── SCREEN.2 — a static destination is labelled ────────────────────────────────────────────
statement = span(v2, "const snapshotStatement = ")
check(
    "SCREEN.2",
    'data-source="snapshot"' in statement and "PUBLISHED SNAPSHOT" in statement,
    "the snapshot statement is visible and machine-readable",
)
documents_window = v2[v2.find("\n    documents: () =>") :][:700]
check(
    "SCREEN.2",
    "snapshotStatement(" in span(v2, "function contributePage()"),
    "contribute renders the published-snapshot statement",
)
check(
    "SCREEN.2",
    "snapshotStatement(" in documents_window,
    "documents renders the published-snapshot statement",
)
check(
    "SCREEN.2",
    "snapshotStatement(" in span(v2, "function validation()"),
    "validation renders the published-snapshot statement",
)

# ── SCREEN.3 — meetings renders live rows ──────────────────────────────────────────────────
check(
    "SCREEN.3",
    'C.action("meetings.list"' in span(v2, "function consoleLoadMeetings()"),
    "the room list is read from meetings.list",
)
check(
    "SCREEN.3",
    'C.action("meetings.get"' in span(v2, "function consoleLoadMeeting(id)"),
    "a selected row is read from meetings.get",
)
meetings = span(v2, "function meetingsPage()")
check(
    "SCREEN.3",
    "cs.meetings.items" in meetings and "cs.meetings.detail" in meetings,
    "the destination renders the loaded rows and the selected detail",
)
check(
    "SCREEN.3",
    "meetings: meetingsPage" in v2,
    "the meetings destination is wired into the page map",
)

# ── SCREEN.4 — no fixture stands in ────────────────────────────────────────────────────────
fixtures = ("const agenda = [", "const seats = [", "const positions = [")
check(
    "SCREEN.4",
    not any(marker in meetings for marker in fixtures),
    "no agenda/seats/positions fixture stands in the destination",
)
check(
    "SCREEN.4",
    "No meetings in this tenant." in meetings,
    "an empty tenant renders an honest empty state",
)
check(
    "SCREEN.4",
    all(
        read in meetings
        for read in ("list(detail.agenda)", "list(detail.attendance)", "list(detail.positions)")
    ),
    "the detail rows come from the meetings.get read, not a fixture",
)

# ── SCREEN.5 — every rendered control does something ───────────────────────────────────────
removed = (
    'button("Open an incident card", "gate"',
    'button("Request the destructive write", "destructive"',
    'button("Execute without approval", "blocked"',
    'case "gate":',
    'case "destructive":',
    'case "blocked":',
)
check(
    "SCREEN.5",
    not any(marker in v2 for marker in removed),
    "the gate/destructive/blocked toast-only controls and handlers are gone",
)

if failures:
    print(f"\nscreen truth: {len(failures)} failure(s)")
    raise SystemExit(1)
print("screen truth: SCREEN.1-5 landed (offline half; live re-probe deployment-gated)")
PY
