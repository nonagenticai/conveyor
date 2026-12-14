#!/usr/bin/env python3
"""The trace-tier producer (conveyor#2580).

Reads a language-neutral JSON-Lines trace and a scenario descriptor (its committed `@verify` id
and requirement predicates), builds the canonical `trace` facts document, and either:

* renders the pure-core Lean source for `lake env lean`/`lean` (no cluster needed), or
* certifies through a live engine: `proofs.render` -> `lean4.check` -> `proofs.record`.

The wire format, predicate vocabulary and honesty boundary (a traced certificate proves the
observed run conforms, never the program) are documented in `proof/trace/README.md`.

Subcommands:
  facts   --trace T --scenario S [--out FILE]
  render  --trace T --scenario S [--theorem NAME] [--out FILE]
  check   --trace T --scenario S [--theorem NAME] [--lean-cmd CMD] [--cwd DIR]
  certify --trace T --scenario S --subject-type TYPE --subject-id UUID
          [--url URL] [--token-file FILE | --token TOKEN] [--spec-name NAME] [--theorem NAME]

`certify` reads `CONVEYOR_BASE_URL`/`CONVEYOR_URL`, `CONVEYOR_TOKEN_FILE` or `CONVEYOR_TOKEN`
when the corresponding flag is omitted. Stdlib only.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import pathlib
import re
import shlex
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
import uuid

ROOT = pathlib.Path(__file__).resolve().parents[2]
TRACE_MODEL = ROOT / "proof" / "trace" / "TraceModel.lean"
DEFAULT_SPEC_NAME = "docs/SPEC_V2.md"
DEFAULT_THEOREM = "trace_ok"
VERIFY_RE = re.compile(r"@verify=([A-Za-z0-9][A-Za-z0-9._-]*)")
THEOREM_RE = re.compile(r"^[A-Za-z_][A-Za-z0-9_']*$")
SHA256_RE = re.compile(r"^[0-9a-f]{64}$")

# predicate -> {argument: kind}, for strict validation and deterministic facts.
PREDICATES: dict[str, dict[str, str]] = {
    "refused_with": {"seq": "nat", "status": "nat", "code": "str"},
    "state_unchanged": {"seq": "nat", "subject": "str", "state": "str"},
    "event_recorded": {"seq": "nat", "kind": "str"},
    "one_event_recorded": {"kind": "str"},
    "zero_events_recorded": {"kind": "str"},
}


class TraceError(Exception):
    """A refusal: malformed trace/scenario or a wrong verify id."""


def sha256_file(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def canonical(value: dict) -> str:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True)


def check_text(where: str, value: object) -> str:
    """The renderer's rule: printable ASCII, no quote/backslash, no native reduction name."""
    if not isinstance(value, str):
        raise TraceError(f"{where} is not a string")
    if "native_decide" in value or "+native" in value:
        raise TraceError(f"{where} names a native reduction, which the kernel does not check")
    if any(ord(char) < 0x20 or ord(char) > 0x7E or char in '"\\' for char in value):
        raise TraceError(
            f"{where} must be printable ASCII without a quote or a backslash"
        )
    return value


def check_nat(where: str, value: object) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or value < 0:
        raise TraceError(f"{where} is not a non-negative integer")
    return value


def committed_verify_ids() -> set[str]:
    """Every `@verify=<id>` tag committed under `proof/features/` or `docs/plans/`."""
    found: set[str] = set()
    for base in (ROOT / "proof" / "features", ROOT / "docs" / "plans"):
        if not base.is_dir():
            continue
        for path in base.rglob("*"):
            if path.suffix not in (".feature", ".md") or not path.is_file():
                continue
            try:
                text = path.read_text(encoding="utf-8", errors="ignore")
            except OSError:
                continue
            if "@verify=" in text:
                found.update(VERIFY_RE.findall(text))
    return found


def load_scenario(path: pathlib.Path) -> dict:
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise TraceError(f"cannot read scenario {path}: {error}") from None
    except json.JSONDecodeError as error:
        raise TraceError(f"scenario {path} is not JSON: {error}") from None
    if not isinstance(raw, dict):
        raise TraceError(f"scenario {path} is not a JSON object")
    allowed_top = {"verify", "requirements", "spec_name", "spec_sha256", "description"}
    extra_top = sorted(set(raw) - allowed_top)
    if extra_top:
        raise TraceError(f"scenario {path} has unknown key(s): {', '.join(extra_top)}")
    verify = raw.get("verify")
    if not isinstance(verify, str) or not verify.strip():
        raise TraceError("scenario has no non-empty verify id")
    if verify != verify.strip():
        raise TraceError(f"scenario verify id {verify!r} has surrounding whitespace")
    known = committed_verify_ids()
    if verify not in known:
        raise TraceError(
            f"verify id {verify!r} is not a committed @verify tag under proof/features or "
            f"docs/plans ({len(known)} known)"
        )
    spec_name = raw.get("spec_name", DEFAULT_SPEC_NAME)
    if not isinstance(spec_name, str) or not spec_name:
        raise TraceError("scenario spec_name is not a non-empty string")
    pinned = raw.get("spec_sha256")
    if pinned is not None:
        if not isinstance(pinned, str) or not SHA256_RE.match(pinned):
            raise TraceError("scenario spec_sha256 is not 64 lower-case hex characters")
    requirements = raw.get("requirements")
    if not isinstance(requirements, list):
        raise TraceError("scenario requirements is not a list")
    normalized = [
        validate_requirement(index, item) for index, item in enumerate(requirements)
    ]
    if not normalized:
        raise TraceError(
            "scenario requirements is empty; a trace certificate needs at least one requirement"
        )
    return {
        "verify": verify,
        "spec_name": spec_name,
        "spec_sha256": pinned,
        "requirements": normalized,
    }


def validate_requirement(index: int, item: object) -> dict:
    where = f"requirements[{index}]"
    if not isinstance(item, dict):
        raise TraceError(f"{where} is not an object")
    predicate = item.get("predicate")
    if not isinstance(predicate, str) or predicate not in PREDICATES:
        raise TraceError(
            f"{where}.predicate {predicate!r} is not one of {', '.join(sorted(PREDICATES))}"
        )
    fields = PREDICATES[predicate]
    expected = {"predicate", *fields}
    unknown = sorted(set(item) - expected)
    if unknown:
        raise TraceError(f"{where} has unknown key(s): {', '.join(unknown)}")
    missing = sorted(expected - set(item))
    if missing:
        raise TraceError(f"{where} is missing key(s): {', '.join(missing)}")
    normalized: dict = {"predicate": predicate}
    for name, kind in fields.items():
        value = item[name]
        if kind == "nat":
            normalized[name] = check_nat(f"{where}.{name}", value)
        else:
            text = check_text(f"{where}.{name}", value)
            if not text:
                raise TraceError(
                    f"{where}.{name} is empty; a trace requirement's string arguments must be "
                    "non-empty"
                )
            normalized[name] = text
    return normalized


def load_trace(path: pathlib.Path) -> list[dict]:
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError as error:
        raise TraceError(f"cannot read trace {path}: {error}") from None
    events: list[dict] = []
    for number, raw in enumerate(lines, start=1):
        line = raw.strip()
        if not line:
            continue
        where = f"{path}:{number}"
        try:
            item = json.loads(line)
        except json.JSONDecodeError as error:
            raise TraceError(f"{where}: not a JSON object: {error}") from None
        if not isinstance(item, dict):
            raise TraceError(f"{where}: not a JSON object")
        unknown = sorted(set(item) - {"seq", "kind", "fields"})
        if unknown:
            raise TraceError(f"{where}: unknown key(s): {', '.join(unknown)}")
        missing = sorted({"seq", "kind", "fields"} - set(item))
        if missing:
            raise TraceError(f"{where}: missing key(s): {', '.join(missing)}")
        seq = check_nat(f"{where}.seq", item["seq"])
        kind = check_text(f"{where}.kind", item["kind"])
        if not kind:
            raise TraceError(f"{where}.kind is empty")
        fields = item["fields"]
        if not isinstance(fields, dict):
            raise TraceError(f"{where}.fields is not an object")
        normalized_fields: dict[str, str] = {}
        for name, value in fields.items():
            check_text(f"{where}.fields key", name)
            normalized_fields[name] = check_text(f"{where}.fields[{name!r}]", value)
        events.append({"seq": seq, "kind": kind, "fields": normalized_fields})
    if not events:
        raise TraceError(
            f"{path}: trace has no events; a trace certificate needs at least one observed event"
        )
    return events


def scenario_spec(scenario: dict) -> tuple[str, str]:
    spec_name = scenario["spec_name"]
    pinned = scenario.get("spec_sha256")
    if pinned:
        return spec_name, pinned
    path = ROOT / spec_name
    if not path.is_file():
        raise TraceError(f"spec file {spec_name!r} is not in this checkout")
    return spec_name, sha256_file(path)


def build_facts(trace_path: pathlib.Path, scenario_path: pathlib.Path) -> tuple[dict, str]:
    scenario = load_scenario(scenario_path)
    events = load_trace(trace_path)
    spec_name, spec_sha = scenario_spec(scenario)
    if not TRACE_MODEL.is_file():
        raise TraceError(f"trace model {TRACE_MODEL} is missing")
    facts = {
        "kind": "trace",
        "spec_sha256": spec_sha,
        "model_sha256": sha256_file(TRACE_MODEL),
        "verify": scenario["verify"],
        "events": events,
        "requirements": scenario["requirements"],
    }
    return facts, spec_name


def lean_string(value: str) -> str:
    return f'"{value}"'


def event_literal(event: dict) -> str:
    fields = sorted(event["fields"].items(), key=lambda pair: pair[0])
    rendered = ", ".join(
        f"({lean_string(name)}, {lean_string(value)})" for name, value in fields
    )
    return (
        f"  {{ seq := {event['seq']}, kind := {lean_string(event['kind'])}, "
        f"fields := [{rendered}] }}"
    )


def requirement_literal(requirement: dict) -> str:
    predicate = requirement["predicate"]
    if predicate == "refused_with":
        return (
            f"Requirement.refusedWith {requirement['seq']} {requirement['status']} "
            f"{lean_string(requirement['code'])}"
        )
    if predicate == "state_unchanged":
        return (
            f"Requirement.stateUnchanged {requirement['seq']} "
            f"{lean_string(requirement['subject'])} {lean_string(requirement['state'])}"
        )
    if predicate == "event_recorded":
        return (
            f"Requirement.eventRecorded {requirement['seq']} "
            f"{lean_string(requirement['kind'])}"
        )
    if predicate == "one_event_recorded":
        return f"Requirement.oneEventRecorded {lean_string(requirement['kind'])}"
    if predicate == "zero_events_recorded":
        return f"Requirement.zeroEventsRecorded {lean_string(requirement['kind'])}"
    raise TraceError(f"requirement predicate {predicate!r} is not known")


def lean_block(items: list[str]) -> str:
    if not items:
        return "[]"
    return "[\n" + ",\n".join(items) + "\n]"


def render_lean(facts: dict, theorem: str = DEFAULT_THEOREM) -> str:
    """Render the same source `crates/actions/src/proof/render.rs` emits for `kind: trace`."""
    if not THEOREM_RE.match(theorem):
        raise TraceError(f"theorem {theorem!r} is not a Lean identifier")
    if facts.get("kind") != "trace":
        raise TraceError("facts kind is not trace")
    if not isinstance(facts.get("verify"), str) or not facts["verify"]:
        raise TraceError("facts verify id is empty")
    check_text("verify", facts["verify"])
    events = facts.get("events")
    requirements = facts.get("requirements")
    if not isinstance(events, list) or not isinstance(requirements, list):
        raise TraceError("facts events/requirements are not lists")
    for index, event in enumerate(events):
        if not isinstance(event, dict):
            raise TraceError(f"events[{index}] is not an object")
        check_nat(f"events[{index}].seq", event.get("seq"))
        kind = check_text(f"events[{index}].kind", event.get("kind"))
        if not kind:
            raise TraceError(f"events[{index}].kind is empty")
        fields = event.get("fields")
        if not isinstance(fields, dict):
            raise TraceError(f"events[{index}].fields is not an object")
        for name, value in fields.items():
            check_text(f"events[{index}].fields key", name)
            check_text(f"events[{index}].fields[{name!r}]", value)
    normalized_requirements = [
        validate_requirement(index, item) for index, item in enumerate(requirements)
    ]
    # `facts` was built from a validated trace/scenario; re-normalising keeps a direct caller
    # from slipping an unknown field into a Lean literal.
    events_lit = lean_block([event_literal(event) for event in events])
    requirements_lit = lean_block(
        ["  " + requirement_literal(item) for item in normalized_requirements]
    )
    model = TRACE_MODEL.read_bytes().decode("utf-8")
    return (
        model
        + "\ndef traceEvents : List Event := "
        + events_lit
        + "\n\ndef traceRequirements : List Requirement := "
        + requirements_lit
        + f"\n\ntheorem {theorem} : conforms traceRequirements traceEvents = true := by decide\n"
    )


# ── the live engine path ──────────────────────────────────────────────────────────────────


class Engine:
    def __init__(self, url: str, token: str) -> None:
        self.url = url.rstrip("/")
        self.token = token

    def call(self, action: str, input_value: dict, key: str) -> dict:
        request = urllib.request.Request(
            f"{self.url}/api/actions/{action}/invocations",
            data=json.dumps({"input": input_value}).encode("utf-8"),
            headers={
                "Authorization": f"Bearer {self.token}",
                "Content-Type": "application/json",
                "Idempotency-Key": key,
                "User-Agent": "conveyor-trace/1.0",
            },
            method="POST",
        )
        try:
            with urllib.request.urlopen(request, timeout=180) as response:
                return json.loads(response.read().decode("utf-8"))
        except urllib.error.HTTPError as error:
            detail = error.read().decode("utf-8", "replace")
            raise TraceError(f"{action} answered {error.code}: {detail}") from None
        except urllib.error.URLError as error:
            raise TraceError(f"{action} could not reach {self.url}: {error.reason}") from None


def token_from_file(path: pathlib.Path) -> str:
    raw = path.read_text(encoding="utf-8").strip()
    if raw.startswith("{"):
        return json.loads(raw)["token"]
    return raw


def certify(args: argparse.Namespace) -> int:
    url = args.url or os.environ.get("CONVEYOR_BASE_URL") or os.environ.get("CONVEYOR_URL")
    if not url:
        raise TraceError("certify needs --url or CONVEYOR_BASE_URL/CONVEYOR_URL")
    token = args.token or os.environ.get("CONVEYOR_TOKEN")
    if not token and args.token_file:
        token = token_from_file(args.token_file)
    if not token:
        raise TraceError("certify needs --token-file, --token or CONVEYOR_TOKEN")
    if not args.subject_type.strip():
        raise TraceError("certify needs --subject-type")
    try:
        parsed_subject = uuid.UUID(args.subject_id)
    except ValueError:
        raise TraceError("certify --subject-id is not a UUID") from None
    subject_id = str(parsed_subject)

    facts, spec_name = build_facts(args.trace, args.scenario)
    facts_text = canonical(facts)
    spec_name = args.spec_name or spec_name
    verify = facts["verify"]
    digest = hashlib.sha256(facts_text.encode("utf-8")).hexdigest()[:16]
    base = args.key_prefix or f"trace:{verify}:{subject_id}:{digest}"
    engine = Engine(url, token)

    rendered = engine.call(
        "proofs.render",
        {"facts_canonical": facts_text, "theorem": args.theorem},
        f"{base}:render",
    )["output"]
    check_input = {"source": rendered["lean_source"], "timeout": 120}
    checked = engine.call("lean4.check", check_input, f"{base}:check")["output"]
    if checked.get("valid") is None:
        raise TraceError(f"the prover answered no verdict: {checked}")
    recorded = engine.call(
        "proofs.record",
        {
            "action": "lean4.check",
            "idempotency_key": f"{base}:check",
            "invocation_input": check_input,
            "subject_type": args.subject_type.strip(),
            "subject_id": subject_id,
            "spec_name": spec_name,
            "spec_sha256": facts["spec_sha256"],
            "facts_canonical": facts_text,
            "theorem": args.theorem,
            "trust": "kernel",
        },
        f"{base}:record",
    )["output"]
    print(
        json.dumps(
            {
                "verify": verify,
                "valid": checked.get("valid"),
                "computation_time_ms": checked.get("computation_time_ms"),
                "facts_sha256": rendered["facts_sha256"],
                "model_sha256": rendered["model_sha256"],
                "certificate_id": recorded["id"],
                "certificate_sha256": recorded["certificate_sha256"],
                "verdict": recorded["verdict"],
                "link_grade": recorded["link_grade"],
                "trust": recorded["trust"],
            },
            indent=2,
            sort_keys=True,
        )
    )
    if checked.get("valid") is not True or recorded.get("verdict") != "proven":
        return 1
    if recorded.get("link_grade") != "traced":
        raise TraceError(
            f"engine recorded link_grade {recorded.get('link_grade')!r}, expected 'traced'"
        )
    return 0


def check_lean(args: argparse.Namespace) -> int:
    facts, _ = build_facts(args.trace, args.scenario)
    source = render_lean(facts, args.theorem)
    command = (
        shlex.split(args.lean_cmd)
        if args.lean_cmd
        else shlex.split(os.environ.get("LEAN", "lean"))
    )
    if "/" in command[0] and not os.path.isabs(command[0]):
        command[0] = str(pathlib.Path(command[0]).resolve())
    cwd = pathlib.Path(args.cwd) if args.cwd else ROOT / "proof"
    with tempfile.TemporaryDirectory(prefix="conveyor-trace-") as tmp:
        path = pathlib.Path(tmp) / f"{args.theorem}.lean"
        path.write_text(source, encoding="utf-8")
        try:
            result = subprocess.run(
                [*command, str(path)],
                cwd=cwd,
                capture_output=True,
                text=True,
                timeout=args.timeout,
            )
        except FileNotFoundError:
            raise TraceError(
                f"Lean command {command[0]!r} was not found; pass --lean-cmd or set LEAN"
            ) from None
        except subprocess.TimeoutExpired:
            raise TraceError(f"Lean check timed out after {args.timeout}s") from None
    if result.stdout:
        sys.stdout.write(result.stdout)
    if result.stderr:
        sys.stderr.write(result.stderr)
    if result.returncode != 0:
        return result.returncode
    print(f"lean: {facts['verify']} accepted ({args.theorem})")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="mode", required=True)

    def add_inputs(command: argparse.ArgumentParser, theorem: bool = True) -> None:
        command.add_argument("--trace", required=True, type=pathlib.Path)
        command.add_argument("--scenario", required=True, type=pathlib.Path)
        if theorem:
            command.add_argument("--theorem", default=DEFAULT_THEOREM)

    facts_parser = sub.add_parser("facts", help="emit the canonical trace facts document")
    add_inputs(facts_parser, theorem=False)
    facts_parser.add_argument("--out", type=pathlib.Path)

    render_parser = sub.add_parser("render", help="render the Lean source for the facts")
    add_inputs(render_parser)
    render_parser.add_argument("--out", type=pathlib.Path)

    check_parser = sub.add_parser("check", help="render and check with a Lean binary")
    add_inputs(check_parser)
    check_parser.add_argument("--lean-cmd", default=None)
    check_parser.add_argument("--cwd", default=None)
    check_parser.add_argument("--timeout", type=int, default=120)

    certify_parser = sub.add_parser("certify", help="render, check and record on a live engine")
    add_inputs(certify_parser)
    certify_parser.add_argument("--url", default=None)
    certify_parser.add_argument("--token-file", type=pathlib.Path, default=None)
    certify_parser.add_argument("--token", default=None)
    certify_parser.add_argument("--subject-type", required=True)
    certify_parser.add_argument("--subject-id", required=True)
    certify_parser.add_argument("--spec-name", default=None)
    certify_parser.add_argument("--key-prefix", default=None)

    args = parser.parse_args(argv)
    try:
        if args.mode == "facts":
            facts, _ = build_facts(args.trace, args.scenario)
            text = canonical(facts) + "\n"
            if args.out:
                args.out.write_text(text, encoding="utf-8")
            else:
                sys.stdout.write(text)
            return 0
        if args.mode == "render":
            facts, _ = build_facts(args.trace, args.scenario)
            source = render_lean(facts, args.theorem)
            if args.out:
                args.out.write_text(source, encoding="utf-8")
            else:
                sys.stdout.write(source)
            return 0
        if args.mode == "check":
            return check_lean(args)
        return certify(args)
    except TraceError as error:
        print(f"trace: refused: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
