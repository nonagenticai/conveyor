#!/usr/bin/env bash
# Wave E.6 (U7) merqi-site retirement — local parity guard and offline harness.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_u7_retirement.sh WVE.6.1
#   bash scripts/ci/tests/merqi_u7_retirement.sh WVE.6.2
#   bash scripts/ci/tests/merqi_u7_retirement.sh WVE.6.3
#   bash scripts/ci/tests/merqi_u7_retirement.sh WVE.6.4
#   bash scripts/ci/tests/merqi_u7_retirement.sh        # runs all four scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile,
# no live writes. The guard under test is scripts/check-merqi-site-retirement.py and its
# machine-readable parity checklist is docs/plans/merqi/wave-e/u7-retirement-parity.json.
# Each scenario prints one `ok: WVE.6.<n> ...` / `FAIL: WVE.6.<n> ...` line and exits non-zero
# on failure; unknown scenario exits 2. Negative fixtures are refused for the intended reason.
#
# @verify=WVE.6.1 retirement is refused unless all eight locales (ar, de, en, es, fr, he, nl,
#                 pl) are re-authored: the committed parity lists eight locales not yet
#                 re-authored (live-pending); a full eight-locale proposal is accepted; a
#                 partial (7), each single-missing, unknown, duplicate or truncated-locale
#                 fixture is refused for the intended reason.
# @verify=WVE.6.2 the replacement path is proven live before retirement: a proposal needs
#                 site.verify green on plan/route/locale markers with live-probe evidence and a
#                 release receipt naming the deployed revision (matching the probe revision);
#                 live-pending verify/receipt, missing markers, fabricated evidence, revision
#                 mismatch and parity claiming live evidence are refused for the intended
#                 reason.
# @verify=WVE.6.3 no live reference to archived helpers merqi-edge or chat-bridge-merqi remains
#                 and both stay archived; old apps sales, marketing, growth and twenty stay
#                 untouched (D4): proposals with an unarchived/missing helper, a live reference,
#                 a touched/missing old app, parity mutations and deployment/config manifests
#                 referencing the helpers are refused for the intended reason.
# @verify=WVE.6.4 this definition set performs no live retirement act: the parity is
#                 live-pending with performed=false and no changes, the guard source has no
#                 network or write path, the u7 definition records the guard/harness and stays
#                 live-pending, and proposals/parity claiming a live retirement act, a done
#                 status, changes or a merqi-site deployment manifest are refused for the
#                 intended reason.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 2

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$ROOT" "$tag" <<'PY'
import copy
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(sys.argv[1])
TAG = sys.argv[2]

GUARD = ROOT / "scripts" / "check-merqi-site-retirement.py"
PARITY = ROOT / "docs" / "plans" / "merqi" / "wave-e" / "u7-retirement-parity.json"
DOC = ROOT / "docs" / "plans" / "merqi" / "wave-e" / "u7-merqi-site-retirement.md"
HARNESS = ROOT / "scripts" / "ci" / "tests" / "merqi_u7_retirement.sh"

REQUIRED_LOCALES = ("ar", "de", "en", "es", "fr", "he", "nl", "pl")
ARCHIVED_HELPERS = ("merqi-edge", "chat-bridge-merqi")
OLD_APPS = ("sales", "marketing", "growth", "twenty")
REV = "sha256:" + "a1b2c3d4" * 8


def run_guard(*args):
    completed = subprocess.run(
        [sys.executable, "-I", str(GUARD), *args],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
        encoding="utf-8",
    )
    return completed.returncode, (completed.stdout or "") + (completed.stderr or "")


def expect_ok(label, args, needles=()):
    rc, out = run_guard(*args)
    if rc != 0:
        raise AssertionError(
            f"{label}: expected exit 0, got {rc}: {out.strip()[:400]}"
        )
    for needle in needles:
        if needle.lower() not in out.lower():
            raise AssertionError(
                f"{label}: output missing {needle!r}: {out.strip()[:400]}"
            )
    return out


def expect_refused(label, args, needle):
    rc, out = run_guard(*args)
    if rc != 1:
        raise AssertionError(
            f"{label}: expected refusal exit 1, got {rc}: {out.strip()[:400]}"
        )
    if needle.lower() not in out.lower():
        raise AssertionError(
            f"{label}: refused for the wrong reason; wanted {needle!r}, "
            f"got {out.strip()[:400]}"
        )
    return out


def load_parity():
    return json.loads(PARITY.read_text(encoding="utf-8"))


def write_json(tmp, name, data):
    path = Path(tmp) / name
    path.write_text(json.dumps(data, indent=2), encoding="utf-8")
    return path


def base_proposal():
    return {
        "retire": True,
        "locales_re_authored": list(REQUIRED_LOCALES),
        "site_verify": {
            "status": "green",
            "markers": ["plan", "route", "locale"],
            "evidence": {
                "kind": "live-probe",
                "result": "green",
                "revision": REV,
                "observed_at": "2026-12-22T12:00:00Z",
            },
        },
        "release_receipt": {
            "status": "recorded",
            "deployed_revision": REV,
            "evidence": "docs/evidence/u7/merqi-site-verify.json",
        },
        "archived_helpers": [
            {"name": "merqi-edge", "archived": True, "live_references": 0},
            {"name": "chat-bridge-merqi", "archived": True, "live_references": 0},
        ],
        "old_apps": [{"name": name, "touched": False} for name in OLD_APPS],
        "live_retirement_act": {"performed": False, "status": "live-pending"},
    }


def check_wve61():
    if not GUARD.is_file() or not PARITY.is_file() or not DOC.is_file():
        raise AssertionError("guard, parity checklist or u7 definition is missing")
    expect_ok(
        "committed parity check",
        ["--check"],
        ("fewer than all eight locales", "live-pending", "no live retirement act"),
    )
    parity = load_parity()
    codes = [entry.get("code") for entry in parity.get("locales", [])]
    if len(codes) != 8 or set(codes) != set(REQUIRED_LOCALES):
        raise AssertionError(f"committed parity locales are {codes!r}, not the eight locales")
    if any(entry.get("re_authored") is not False for entry in parity["locales"]):
        raise AssertionError("no locale may be marked re-authored at this local stage")
    with tempfile.TemporaryDirectory() as tmp:
        expect_ok(
            "full eight-locale proposal",
            ["--propose", str(write_json(tmp, "full.json", base_proposal()))],
            ("all eight locales re-authored",),
        )
        bad = base_proposal()
        bad["locales_re_authored"] = [
            code for code in REQUIRED_LOCALES if code != "he"
        ]
        expect_refused(
            "partial seven-locale proposal",
            ["--propose", str(write_json(tmp, "partial.json", bad))],
            "fewer than all eight locales",
        )
        for missing in REQUIRED_LOCALES:
            bad = base_proposal()
            bad["locales_re_authored"] = [
                code for code in REQUIRED_LOCALES if code != missing
            ]
            expect_refused(
                f"missing locale {missing}",
                ["--propose", str(write_json(tmp, f"missing-{missing}.json", bad))],
                "fewer than all eight locales",
            )
        bad = base_proposal()
        bad["locales_re_authored"] = [
            "xx" if code == "he" else code for code in REQUIRED_LOCALES
        ]
        expect_refused(
            "unknown locale proposal",
            ["--propose", str(write_json(tmp, "unknown.json", bad))],
            "unknown locale",
        )
        bad = base_proposal()
        bad["locales_re_authored"] = [
            "en" if code == "fr" else code for code in REQUIRED_LOCALES
        ]
        expect_refused(
            "duplicate locale proposal",
            ["--propose", str(write_json(tmp, "duplicate.json", bad))],
            "duplicate locale",
        )
        pmut = copy.deepcopy(parity)
        pmut["locales"] = [
            entry for entry in pmut["locales"] if entry.get("code") != "pl"
        ]
        expect_refused(
            "truncated parity checklist",
            ["--check", "--parity", str(write_json(tmp, "parity-7.json", pmut))],
            "fewer than all eight locales",
        )
    if f"@verify={TAG}" not in HARNESS.read_text(encoding="utf-8"):
        raise AssertionError(f"harness does not carry @verify={TAG}")
    print(
        "ok: WVE.6.1 retirement refused for fewer than all eight locales "
        "(ar, de, en, es, fr, he, nl, pl): committed parity is 0/8 re-authored live-pending, "
        "full proposal accepted, partial/missing/unknown/duplicate/truncated fixtures refused"
    )


def check_wve62():
    expect_ok(
        "committed parity check",
        ["--check"],
        ("site.verify", "release receipt", "live-pending"),
    )
    with tempfile.TemporaryDirectory() as tmp:
        expect_ok(
            "proven-live replacement proposal",
            ["--propose", str(write_json(tmp, "full.json", base_proposal()))],
            ("site.verify green", "release receipt names deployed revision"),
        )
        bad = base_proposal()
        bad["site_verify"]["status"] = "live-pending"
        expect_refused(
            "site.verify live-pending status",
            ["--propose", str(write_json(tmp, "verify-pending.json", bad))],
            "site.verify is not green",
        )
        bad = base_proposal()
        bad["site_verify"]["markers"] = ["plan", "route"]
        expect_refused(
            "missing locale marker",
            ["--propose", str(write_json(tmp, "markers.json", bad))],
            "markers",
        )
        for field, value, name in (
            ("status", "live-pending", "receipt-status.json"),
            ("deployed_revision", None, "receipt-null.json"),
            ("deployed_revision", "live-pending", "receipt-pending.json"),
        ):
            bad = base_proposal()
            bad["release_receipt"][field] = value
            expect_refused(
                f"receipt {field}={value!r}",
                ["--propose", str(write_json(tmp, name, bad))],
                "release receipt",
            )
        bad = base_proposal()
        bad["site_verify"]["evidence"]["result"] = "live-pending"
        expect_refused(
            "fabricated verify result",
            ["--propose", str(write_json(tmp, "fabricated-result.json", bad))],
            "fabricated",
        )
        bad = base_proposal()
        bad["site_verify"]["evidence"]["kind"] = "static-file"
        expect_refused(
            "fabricated verify kind",
            ["--propose", str(write_json(tmp, "fabricated-kind.json", bad))],
            "fabricated",
        )
        bad = base_proposal()
        bad["site_verify"]["evidence"]["observed_at"] = "todo"
        expect_refused(
            "fabricated observed_at",
            ["--propose", str(write_json(tmp, "fabricated-observed.json", bad))],
            "fabricated",
        )
        bad = base_proposal()
        bad["site_verify"]["evidence"]["revision"] = "sha256:" + "b" * 64
        expect_refused(
            "probe/receipt revision mismatch",
            ["--propose", str(write_json(tmp, "mismatch.json", bad))],
            "mismatch",
        )
        bad = base_proposal()
        bad["release_receipt"]["evidence"] = "live-pending"
        expect_refused(
            "fabricated receipt evidence",
            ["--propose", str(write_json(tmp, "receipt-evidence.json", bad))],
            "fabricated",
        )
        parity = load_parity()
        pmut = copy.deepcopy(parity)
        pmut["replacement_path"]["site_verify"]["status"] = "green"
        expect_refused(
            "parity claims green verify",
            ["--check", "--parity", str(write_json(tmp, "parity-verify.json", pmut))],
            "fabricated",
        )
        pmut = copy.deepcopy(parity)
        pmut["replacement_path"]["release_receipt"]["status"] = "recorded"
        pmut["replacement_path"]["release_receipt"]["deployed_revision"] = REV
        expect_refused(
            "parity claims recorded receipt",
            ["--check", "--parity", str(write_json(tmp, "parity-receipt.json", pmut))],
            "fabricated",
        )
    if f"@verify={TAG}" not in HARNESS.read_text(encoding="utf-8"):
        raise AssertionError(f"harness does not carry @verify={TAG}")
    print(
        "ok: WVE.6.2 replacement-path live verify (plan/route/locale markers) and release "
        "receipt naming the deployed revision are required before retirement; live-pending, "
        "missing-marker, fabricated-evidence, mismatch and parity live-claim fixtures refused"
    )


def check_wve63():
    expect_ok(
        "committed parity check",
        ["--check"],
        ("archived helper", "old apps", "untouched (D4)", "no live reference"),
    )
    parity = load_parity()
    archived = {entry.get("name"): entry for entry in parity.get("archived_helpers", [])}
    for helper in ARCHIVED_HELPERS:
        if archived.get(helper, {}).get("archived") is not True:
            raise AssertionError(f"committed parity does not keep {helper} archived")
    old = {entry.get("name"): entry for entry in parity.get("old_apps", [])}
    for app in OLD_APPS:
        if old.get(app, {}).get("untouched") is not True:
            raise AssertionError(f"committed parity does not keep {app} untouched (D4)")
    with tempfile.TemporaryDirectory() as tmp:
        expect_ok(
            "full proposal",
            ["--propose", str(write_json(tmp, "full.json", base_proposal()))],
            ("archived helpers", "old apps", "untouched (D4)"),
        )
        for helper in ARCHIVED_HELPERS:
            bad = base_proposal()
            for entry in bad["archived_helpers"]:
                if entry["name"] == helper:
                    entry["archived"] = False
            expect_refused(
                f"{helper} not archived",
                ["--propose", str(write_json(tmp, f"{helper}-unarchived.json", bad))],
                "not archived",
            )
            bad = base_proposal()
            for entry in bad["archived_helpers"]:
                if entry["name"] == helper:
                    entry["live_references"] = 1
            expect_refused(
                f"{helper} live reference",
                ["--propose", str(write_json(tmp, f"{helper}-live.json", bad))],
                "live reference",
            )
            bad = base_proposal()
            bad["archived_helpers"] = [
                entry for entry in bad["archived_helpers"] if entry["name"] != helper
            ]
            expect_refused(
                f"{helper} missing",
                ["--propose", str(write_json(tmp, f"{helper}-missing.json", bad))],
                "missing",
            )
        for app in OLD_APPS:
            bad = base_proposal()
            for entry in bad["old_apps"]:
                if entry["name"] == app:
                    entry["touched"] = True
            expect_refused(
                f"{app} touched",
                ["--propose", str(write_json(tmp, f"{app}-touched.json", bad))],
                "old application",
            )
            bad = base_proposal()
            bad["old_apps"] = [
                entry for entry in bad["old_apps"] if entry["name"] != app
            ]
            expect_refused(
                f"{app} missing",
                ["--propose", str(write_json(tmp, f"{app}-missing.json", bad))],
                "missing",
            )
        pmut = copy.deepcopy(parity)
        pmut["archived_helpers"][0]["archived"] = False
        expect_refused(
            "parity unarchives a helper",
            ["--check", "--parity", str(write_json(tmp, "parity-unarchived.json", pmut))],
            "not archived",
        )
        pmut = copy.deepcopy(parity)
        pmut["old_apps"][0]["untouched"] = False
        expect_refused(
            "parity touches an old app",
            ["--check", "--parity", str(write_json(tmp, "parity-touched.json", pmut))],
            "old application",
        )
        for helper in ARCHIVED_HELPERS:
            fixture_root = Path(tmp) / f"repo-{helper}"
            parity_path = (
                fixture_root / "docs" / "plans" / "merqi" / "wave-e" /
                "u7-retirement-parity.json"
            )
            parity_path.parent.mkdir(parents=True, exist_ok=True)
            parity_path.write_text(json.dumps(parity, indent=2), encoding="utf-8")
            manifest = fixture_root / "deploy" / f"{helper}.yaml"
            manifest.parent.mkdir(parents=True, exist_ok=True)
            manifest.write_text(f"kind: Service\nname: {helper}\n", encoding="utf-8")
            expect_refused(
                f"{helper} deployment manifest",
                ["--check", "--root", str(fixture_root)],
                "archived helper",
            )
    if f"@verify={TAG}" not in HARNESS.read_text(encoding="utf-8"):
        raise AssertionError(f"harness does not carry @verify={TAG}")
    print(
        "ok: WVE.6.3 archived helpers merqi-edge and chat-bridge-merqi stay archived with no "
        "live reference and old apps sales/marketing/growth/twenty stay untouched (D4); "
        "unarchived/missing/live-reference/touched/manifest fixtures refused"
    )


def check_wve64():
    doc_text = DOC.read_text(encoding="utf-8")
    if "live_status: live-pending" not in doc_text:
        raise AssertionError("u7 definition frontmatter must carry live_status: live-pending")
    for needle in (
        "WVE.6.1",
        "WVE.6.2",
        "WVE.6.3",
        "WVE.6.4",
        "scripts/check-merqi-site-retirement.py",
        "scripts/ci/tests/merqi_u7_retirement.sh",
        "docs/plans/merqi/wave-e/u7-retirement-parity.json",
        "live-pending",
        "no live retirement act",
    ):
        if needle not in doc_text:
            raise AssertionError(f"u7 definition does not record {needle!r}")
    if "@verify=WVE.6.4" not in HARNESS.read_text(encoding="utf-8"):
        raise AssertionError("harness does not carry @verify=WVE.6.4")
    guard_source = GUARD.read_text(encoding="utf-8")
    for forbidden in (
        "import socket",
        "import urllib",
        "import http",
        "import subprocess",
        "http://",
        "https://",
        "write_text(",
        "unlink(",
    ):
        if forbidden in guard_source:
            raise AssertionError(
                f"guard source carries forbidden live/write token {forbidden!r}"
            )
    expect_ok(
        "committed parity check",
        ["--check"],
        ("live-pending", "no live retirement act", "no deployment, DNS, tunnel or traffic change"),
    )
    with tempfile.TemporaryDirectory() as tmp:
        expect_ok(
            "full proposal",
            ["--propose", str(write_json(tmp, "full.json", base_proposal()))],
            ("no live retirement act",),
        )
        bad = base_proposal()
        bad["live_retirement_act"]["performed"] = True
        expect_refused(
            "proposal claims performed live act",
            ["--propose", str(write_json(tmp, "act-performed.json", bad))],
            "live retirement act",
        )
        bad = base_proposal()
        bad["live_retirement_act"]["status"] = "done"
        expect_refused(
            "proposal claims done live act status",
            ["--propose", str(write_json(tmp, "act-done.json", bad))],
            "live retirement act",
        )
        parity = load_parity()
        pmut = copy.deepcopy(parity)
        pmut["live_retirement_act"]["performed"] = True
        expect_refused(
            "parity claims performed live act",
            ["--check", "--parity", str(write_json(tmp, "parity-performed.json", pmut))],
            "live retirement act",
        )
        pmut = copy.deepcopy(parity)
        pmut["live_retirement_act"]["changes"] = ["deployment removed"]
        expect_refused(
            "parity records live changes",
            ["--check", "--parity", str(write_json(tmp, "parity-changes.json", pmut))],
            "live retirement act",
        )
        pmut = copy.deepcopy(parity)
        pmut["live_status"] = "done"
        expect_refused(
            "parity claims done status",
            ["--check", "--parity", str(write_json(tmp, "parity-done.json", pmut))],
            "live-pending",
        )
        fixture_root = Path(tmp) / "repo-site"
        parity_path = (
            fixture_root / "docs" / "plans" / "merqi" / "wave-e" /
            "u7-retirement-parity.json"
        )
        parity_path.parent.mkdir(parents=True, exist_ok=True)
        parity_path.write_text(json.dumps(parity, indent=2), encoding="utf-8")
        manifest = fixture_root / "deploy" / "merqi-site.yaml"
        manifest.parent.mkdir(parents=True, exist_ok=True)
        manifest.write_text("kind: Deployment\nname: merqi-site\n", encoding="utf-8")
        expect_refused(
            "merqi-site deployment manifest",
            ["--check", "--root", str(fixture_root)],
            "merqi-site",
        )
    print(
        "ok: WVE.6.4 no live retirement act this session: parity is live-pending with "
        "performed=false and no changes, guard has no network or write path, u7 definition "
        "records the guard/harness live-pending; live-act/done/change/manifest fixtures refused"
    )


try:
    if TAG == "WVE.6.1":
        check_wve61()
    elif TAG == "WVE.6.2":
        check_wve62()
    elif TAG == "WVE.6.3":
        check_wve63()
    elif TAG == "WVE.6.4":
        check_wve64()
    else:
        print(f"FAIL: {TAG} unknown scenario")
        raise SystemExit(2)
except SystemExit:
    raise
except AssertionError as error:
    print(f"FAIL: {TAG} {error}")
    raise SystemExit(1)
except Exception as error:
    print(f"FAIL: {TAG} harness error: {error}")
    raise SystemExit(1)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  WVE.6.1 | WVE.6.2 | WVE.6.3 | WVE.6.4) run_check "$scenario" ;;
  "")
    run_check WVE.6.1
    run_check WVE.6.2
    run_check WVE.6.3
    run_check WVE.6.4
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_u7_retirement.sh WVE.6.1|WVE.6.2|WVE.6.3|WVE.6.4" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_u7_retirement: FAIL" >&2
  exit 1
fi
