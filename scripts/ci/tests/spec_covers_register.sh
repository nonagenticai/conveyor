#!/usr/bin/env bash
# The M5T/M5V spec-coverage gate (#2492).
#
#   spec_covers_register.sh                      check the spec catalogue, BYO surface, M5V contract
#                                                and the register/spec cross-links
#   spec_covers_register.sh --byo                check only the seven-service BYO surface
#   spec_covers_register.sh --m5v                check only the M5V final-composition/caption contract
#   spec_covers_register.sh --catalogue          check only the register catalogue (P1)
#   spec_covers_register.sh --fixtures <dir>     run the negative fixture harness (the checker must
#                                                refuse a missing row and a service without a rule)
#   spec_covers_register.sh --fixtures <dir> --byo
#                                                run only the BYO negative fixture
#   spec_covers_register.sh --spec <path> [--register <json>] [--byo] [--catalogue]
#                                                run the checker over an arbitrary fixture spec
#                                                (exits 1 naming the missing row or service)
#
# P1: every row id in docs/plans/merqi/M5T/coverage-register.json appears exactly once in the
# spec's marked catalogue with its owner and state. P2: the spec's marked BYO surface names the
# seven live-registered services with https://api.nonagentic.ai/... tenant URLs, video_gen as
# unconfigured/NOT-RUN, the vlm/ocr consumer actions, and a resolution and refusal rule for every
# service. P3: the M5V design's §4 and §6 carry the final overlay composition, still-image
# duration and caption modes with the named refusal codes. P4: the spec and register cross-link.
#
# Exit 0 on success; 1 on a violation; 2 on a usage error. The checker is embedded Python
# (stdlib only) so the shell harness and the fixture runs read the same rules.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 2
SPEC_GATE="$0" exec python3 -I - "$@" <<'PY'
import json
import os
import re
import sys
from pathlib import Path

REPO = Path.cwd()
SPEC = "docs/plans/merqi/M5T/tool-estate-spec.md"
M5V = "docs/plans/merqi/M5V/video-editor-design.md"
REGISTER = "docs/plans/merqi/M5T/coverage-register.json"
UNITS = "docs/plans/merqi/M5T/coverage-units.json"
REGISTER_MD = "docs/plans/merqi/M5T/coverage-register.md"

CATALOGUE_RE = re.compile(
    r"<!-- coverage-catalogue:start -->(.*?)<!-- coverage-catalogue:end -->", re.S)
BYO_RE = re.compile(r"<!-- byo-surface:start -->(.*?)<!-- byo-surface:end -->", re.S)
CATALOGUE_ROW_RE = re.compile(
    r"^- `(?P<id>[^`]+)` — owner: (?P<owner>.+?) — state: (?P<state>owned|dropped)"
    r"(?: — note: .*)?$"
)
LIVE_SERVICES = ["inference", "tts", "asr", "image_gen", "vlm", "ocr", "laya"]
ALL_SERVICES = LIVE_SERVICES + ["video_gen"]


def load_json(path):
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise SystemExit(f"spec_covers_register: missing {path}")
    except json.JSONDecodeError as error:
        raise SystemExit(f"spec_covers_register: {path} is not JSON: {error}")


def section(text, number):
    """The body of a level-2 section whose heading starts `## <number>.`."""
    pattern = re.compile(rf"^## {number}\.\s.*?$(.*?)(?=^## |\Z)", re.M | re.S)
    match = pattern.search(text)
    return match.group(1) if match else None


def owner_expected(owner, unit_by_issue):
    if not isinstance(owner, dict):
        return None, None
    if owner.get("kind") == "issue":
        issue = owner.get("issue")
        if not isinstance(issue, int) or isinstance(issue, bool) or issue <= 0:
            return None, None
        text = f"issue #{issue}"
        unit = unit_by_issue.get(issue)
        if unit:
            text += f" ({unit})"
        return text, "owned"
    if owner.get("kind") == "drop":
        return f"drop {owner.get('dr')}", "dropped"
    return None, None


def check_catalogue(spec_text, register, unit_by_issue=None):
    """Errors for P1: every register row appears once in the marked catalogue."""
    unit_by_issue = unit_by_issue or {}
    errors = []
    match = CATALOGUE_RE.search(spec_text)
    if not match:
        return ["coverage-catalogue markers are missing from the spec"]
    seen = {}
    for line in match.group(1).splitlines():
        line = line.rstrip()
        if not line.startswith("- "):
            continue
        row = CATALOGUE_ROW_RE.match(line)
        if not row:
            errors.append(f"catalogue row is malformed: {line[:120]}")
            continue
        row_id = row.group("id")
        seen.setdefault(row_id, []).append((row.group("owner"), row.group("state")))
    rows = register.get("rows", [])
    register_ids = {row.get("id") for row in rows}
    for row in rows:
        row_id = row.get("id")
        hits = seen.get(row_id, [])
        if not hits:
            errors.append(f"{row_id}: missing from the spec catalogue")
            continue
        if len(hits) > 1:
            errors.append(f"{row_id}: appears {len(hits)} times in the spec catalogue")
            continue
        owner_text, state = hits[0]
        expected_owner, expected_state = owner_expected(row.get("owner"), unit_by_issue)
        if expected_owner is None:
            errors.append(f"{row_id}: register owner is not an issue or drop")
        elif owner_text != expected_owner or state != expected_state:
            errors.append(
                f"{row_id}: catalogue shows owner {owner_text!r} state {state!r}, "
                f"register requires owner {expected_owner!r} state {expected_state!r}"
            )
    for row_id in sorted(set(seen) - register_ids):
        errors.append(f"{row_id}: appears in the spec catalogue but not in the register")
    return errors


def check_cross_link(spec_text):
    """Errors for P4: the spec and the register cross-link."""
    errors = []
    if not re.search(r"\]\((?:\./)?coverage-register\.(?:json|md)\)", spec_text):
        errors.append("spec does not link coverage-register.json / coverage-register.md")
    register_md = Path(REGISTER_MD)
    if not register_md.exists():
        errors.append(f"{REGISTER_MD} is missing")
    elif not re.search(r"\]\((?:\./)?tool-estate-spec\.md\)", register_md.read_text(encoding="utf-8")):
        errors.append(f"{REGISTER_MD} does not link back to tool-estate-spec.md")
    return errors


def parse_byo(spec_text):
    match = BYO_RE.search(spec_text)
    if not match:
        return None, ["byo-surface markers are missing from the spec"]
    rows = []
    errors = []
    for line in match.group(1).splitlines():
        line = line.rstrip()
        if not line.startswith("- "):
            continue
        entry = {}
        for part in line[2:].split(" | "):
            if ": " not in part:
                errors.append(f"BYO row item lacks a key/value: {part[:80]}")
                continue
            key, value = part.split(": ", 1)
            entry[key.strip()] = value.strip().strip("`")
        service = entry.get("service", "")
        if not service:
            errors.append(f"BYO row has no service: {line[:80]}")
            continue
        rows.append((service, entry))
    return rows, errors


def check_byo(spec_text, require_sections=True):
    """Errors for P2: the seven-service BYO surface and the vlm/ocr consumer rules."""
    rows, errors = parse_byo(spec_text)
    if rows is None:
        return errors
    by_service = {}
    for service, entry in rows:
        if service in by_service:
            errors.append(f"{service}: duplicated in the BYO surface")
        by_service[service] = entry
    for service in ALL_SERVICES:
        if service not in by_service:
            errors.append(f"{service}: missing from the BYO surface")
            continue
        entry = by_service[service]
        if service in LIVE_SERVICES:
            if entry.get("state", "").lower() != "live-registered":
                errors.append(f"{service}: state is not live-registered")
            if not entry.get("tenant_url", "").startswith("https://api.nonagentic.ai/"):
                errors.append(f"{service}: tenant_url is not https://api.nonagentic.ai/...")
        else:
            state = entry.get("state", "")
            if "unconfigured" not in state or "NOT-RUN" not in state:
                errors.append("video_gen: state is not unconfigured and NOT-RUN")
        if not entry.get("resolution") or not entry.get("refusal"):
            errors.append(f"{service}: missing resolution or refusal rule")
        consumer = entry.get("consumer", "")
        if service == "vlm" and "analyse.vision" not in consumer:
            errors.append("vlm: consumer analyse.vision is not named")
        if service == "ocr" and "analyse.ocr" not in consumer:
            errors.append("ocr: consumer analyse.ocr is not named")
    if require_sections:
        video = section(spec_text, 8)
        if video is None:
            errors.append("spec has no `## 8. Video` section")
        else:
            lowered = video.lower()
            for service in LIVE_SERVICES + ["video_gen"]:
                if f"`{service}`" not in video:
                    errors.append(f"§8 does not name `{service}`")
            for token in ("video_gen", "unconfigured", "not-run",
                          "analyse.vision", "analyse.ocr", "https://api.nonagentic.ai/"):
                if token not in lowered:
                    errors.append(f"§8 is missing {token!r}")
    return errors


def check_m5v(doc):
    """Errors for P3: §4 and §6 carry the final composition, still duration and caption modes."""
    errors = []
    required = [
        "overlay", "track order", "geometry", "opacity", "enable window", "preview",
        "still", "loop", "declared timeline window", "still_clip_duration_required",
        "overlay_final_not_supported", "caption_mode", "cue", "word", "karaoke",
        "phrase", "captions_karaoke_unsupported", "caption_cue_too_long", "42",
        "preview_rotation_unsupported", "video_rotation_unsupported", "sidecar", "whole cues",
    ]
    for number, label in ((4, "§4"), (6, "§6")):
        body = section(doc, number)
        if body is None:
            errors.append(f"M5V design has no {label} section")
            continue
        lowered = body.lower()
        for token in required:
            if token not in lowered:
                errors.append(f"{label} is missing {token!r}")
    return errors


def run_checks(args):
    """(errors, ok_lines) for the positive modes."""
    spec_text = Path(SPEC).read_text(encoding="utf-8")
    register = load_json(REGISTER)
    units = load_json(UNITS)
    unit_by_issue = {int(v): k for k, v in units.items()}
    errors = []
    ok_lines = []
    if args.catalogue:
        errs = check_catalogue(spec_text, register, unit_by_issue)
        if errs:
            errors += [f"SPEC.P1.1: {e}" for e in errs]
        else:
            ok_lines.append(
                f"ok: SPEC.P1.1 catalogue carries all {len(register['rows'])} register rows once "
                "with owner and state")
    if args.byo:
        errs = check_byo(spec_text)
        if errs:
            errors += [f"SPEC.P2.1: {e}" for e in errs]
        else:
            ok_lines.append(
                "ok: SPEC.P2.1 BYO surface names the seven live services, video_gen unconfigured/NOT-RUN, "
                "and the vlm/ocr consumer rules")
    if args.m5v:
        doc = Path(M5V).read_text(encoding="utf-8")
        errs = check_m5v(doc)
        if errs:
            errors += [f"SPEC.P3.1: {e}" for e in errs]
        else:
            ok_lines.append(
                "ok: SPEC.P3.1 M5V §4/§6 carry the final overlay, still-duration and caption-mode "
                "contract with the named refusal codes")
    if args.cross_link:
        errs = check_cross_link(spec_text)
        if errs:
            errors += [f"SPEC.P4.1: {e}" for e in errs]
        else:
            ok_lines.append("ok: SPEC.P4.1 the spec and the register cross-link")
    return errors, ok_lines


def fixtures(directory, only_byo):
    root = Path(directory)
    failures = []
    lines = []
    if not only_byo:
        register = load_json(root / "register.json")
        spec_text = (root / "spec_missing_row.md").read_text(encoding="utf-8")
        errs = check_catalogue(spec_text, register, {})
        missing = [r.get("id") for r in register.get("rows", [])
                   if any(e.startswith(f"{r.get('id')}: missing") for e in errs)]
        if errs and missing:
            lines.append(
                "ok: SPEC.P1.2 the checker refused a register row absent from the spec, "
                f"naming {', '.join(missing)} (checker exit 1)")
        else:
            failures.append(
                "FAIL: SPEC.P1.2 the fixture missing row was not refused naming the row "
                f"(errors: {errs})")
    byo_text = (root / "spec_byo_missing_rule.md").read_text(encoding="utf-8")
    byo_errs = check_byo(byo_text, require_sections=False)
    service_missing = [e.split(":", 1)[0] for e in byo_errs
                       if "missing resolution or refusal rule" in e]
    if byo_errs and service_missing:
        lines.append(
            "ok: SPEC.P2.2 the checker refused a BYO service row without a resolution or refusal "
            f"rule, naming {', '.join(sorted(set(service_missing)))} (checker exit 1)")
    else:
        failures.append(
            "FAIL: SPEC.P2.2 the fixture BYO row without a rule was not refused naming the service "
            f"(errors: {byo_errs})")
    return lines, failures


class Args:
    def __init__(self):
        self.catalogue = False
        self.byo = False
        self.m5v = False
        self.cross_link = False
        self.fixtures = None
        self.spec = None
        self.register = None
        self.only_byo = False


def parse_args(argv):
    args = Args()
    mode_args = [a for a in argv if a in ("--catalogue", "--byo", "--m5v")]
    i = 0
    while i < len(argv):
        arg = argv[i]
        if arg == "--fixtures":
            if i + 1 >= len(argv):
                return None, "usage: spec_covers_register.sh --fixtures <dir>"
            args.fixtures = argv[i + 1]
            i += 2
        elif arg == "--spec":
            if i + 1 >= len(argv):
                return None, "usage: spec_covers_register.sh --spec <path>"
            args.spec = argv[i + 1]
            i += 2
        elif arg == "--register":
            if i + 1 >= len(argv):
                return None, "usage: spec_covers_register.sh --register <json>"
            args.register = argv[i + 1]
            i += 2
        elif arg == "--catalogue":
            args.catalogue = True
            i += 1
        elif arg == "--byo":
            args.byo = True
            i += 1
        elif arg == "--m5v":
            args.m5v = True
            i += 1
        elif arg in ("-h", "--help"):
            return None, None
        else:
            return None, f"spec_covers_register: unknown argument: {arg}"
    if args.fixtures and args.spec:
        return None, "spec_covers_register: --fixtures and --spec are exclusive"
    if not mode_args:
        if args.fixtures:
            pass
        elif args.spec:
            args.catalogue = True
        else:
            args.catalogue = args.byo = args.m5v = args.cross_link = True
    else:
        args.cross_link = False
    if args.fixtures and args.byo:
        args.only_byo = True
    return args, None


def main(argv):
    if argv == ["--help"] or argv == ["-h"]:
        print("usage: spec_covers_register.sh [--catalogue] [--byo] [--m5v] "
              "[--fixtures <dir>] [--spec <path> --register <json>]")
        return 0
    args, error = parse_args(argv)
    if error:
        print(error, file=sys.stderr)
        return 2
    if args is None:
        return 0
    if args.fixtures:
        lines, failures = fixtures(args.fixtures, args.only_byo)
        for line in lines:
            print(line)
        for failure in failures:
            print(failure, file=sys.stderr)
        return 1 if failures else 0
    if args.spec:
        spec_text = Path(args.spec).read_text(encoding="utf-8")
        errors = []
        if args.catalogue or not args.byo:
            register = load_json(args.register or REGISTER)
            units = load_json(UNITS) if Path(UNITS).exists() else {}
            unit_by_issue = {int(v): k for k, v in units.items()}
            errors += check_catalogue(spec_text, register, unit_by_issue)
        if args.byo:
            errors += check_byo(spec_text, require_sections=False)
        if errors:
            print(f"spec_covers_register: {len(errors)} violation(s) in {args.spec}")
            for item in errors:
                print(f"  - {item}")
            return 1
        print(f"spec_covers_register: {args.spec} passed")
        return 0
    errors, ok_lines = run_checks(args)
    if errors:
        print(f"spec_covers_register: {len(errors)} violation(s)")
        for item in errors:
            print(f"  - {item}")
        return 1
    for line in ok_lines:
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
PY

# @verify=SPEC.P1.1 every register row appears once in the spec catalogue with owner and state
# @verify=SPEC.P1.2 a register row absent from the spec catalogue is refused naming the row
# @verify=SPEC.P2.1 the spec carries the seven-service BYO surface, video_gen NOT-RUN and vlm/ocr actions
# @verify=SPEC.P2.2 a BYO service row without its resolution or refusal rule is refused naming the service
# @verify=SPEC.P3.1 the M5V design carries the final overlay composition, still duration and caption modes
# @verify=SPEC.P4.1 the spec and register cross-link and every catalogue row has its owner
