#!/usr/bin/env python3
"""The claim ledger — every delivered claim carries a live probe, or is downgraded.

The programme publishes a delivery verdict for three kinds of thing: a studio destination
("live"), a project ("built") and a governance output (a closure review that says the work is
done). Until this ledger existed, those verdicts were earned by the existence of a file:
`scripts/build-coverage.py` defaults a page with no `ribbon()` call to `live`, and a project is
`built` when its plan is committed. The owner's 2026-12-10 direction is the opposite rule: a
verdict is earned by observed behaviour, and a claim without a probe is `UNPROVEN`.

This script is the record and the gate:

  * `--build` enumerates every claim into `docs/evidence/claims.json` (schema `claims/v1`) and
    keeps an existing row's verdict and evidence when the claim is unchanged;
  * `--check` refuses a claim with no row, a `PROVEN` with no evidence, a `FALSE` with no
    remediation unit, and (with `--staleness`) a proof older than its window;
  * `--record` writes one agent's observation: the verdict, the evidence file and who observed it;
  * `--receipts --run-id <id>` classifies each command-bearing project row against the named
    green CI run: a probe whose every command is a cargo test/clippy/fmt or scripts/ci
    invocation carries a receipt (exit, run id, revision); anything else carries an execution
    record with the reason and no exit. A non-green run refuses;
  * `--summary` prints the truth table by kind and verdict;
  * `--actions --live` probes every read action with an input synthesised from its own schema;
  * `--outputs --live` reads the published output index and probes the governance pages;
  * `--projects` reads each project's committed acceptance receipt
    (`docs/evidence/rework/<KEY>.json`) and records its verdict;
  * `--screens` emits one job card per screen claim for a browser agent;
  * `--self-test` runs the pure rules on fixtures (no file, no network).

A read action is `PROVEN` only when the invocation answered 2xx, the envelope's `output` (never the
three-key transport envelope) satisfies the action's declared output schema, and the row carries a
receipt: the command, its exit, the body's sha256, the deployed revision and the verifier. A 422 on
a schema-synthesised input is a rejected input, not a proof; a required field the probe cannot
resolve is recorded as `input fixture absent (<field>)`. Writes, destructive and spend actions stay
`UNPROVEN` here: their round trip belongs to the scratch tenant (#2084). Nothing here guesses what
a row would say.

A project claim names the acceptance its own plan declares: the executable `Verify:` command or
test target beside the plan path. A project whose plan declares none is `HONEST-EMPTY` with its
output and gate; the ledger never manufactures a probe on the project's behalf.

    python3 -I scripts/verify-claims.py --build
    python3 -I scripts/verify-claims.py --check
    python3 -I scripts/verify-claims.py --record screen:portfolio --verdict PROVEN \
        --evidence /tmp/portfolio.json --verified-by browser-tester
    python3 -I scripts/verify-claims.py --actions --live --token-file /tmp/t.token
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import importlib.util
import json
import pathlib
import re
import subprocess
import sys
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
SEED = ROOT / "seed" / "programme.json"
ACTIONS_DUMP = ROOT / "docs" / "design" / "data" / "actions.json"
V2_JS = ROOT / "docs" / "design" / "v2.js"
OUTPUTS_INDEX = ROOT / "docs" / "design" / "docs" / "outputs.js"
LIVE = "https://conveyor.nonagentic.ai"

SCHEMA = "claims/v1"
VERDICTS = ("PROVEN", "HONEST-EMPTY", "UNPROVEN", "FALSE", "MISSING")
KINDS = ("screen", "project", "action", "output", "output-category", "instrument")
INSTRUMENTS = (
    ("check-outputs", "docs/design/scripts/check-outputs.cjs"),
    ("check-coverage", "docs/design/scripts/check-coverage.cjs"),
    ("check-data", "docs/design/scripts/check-data.cjs"),
)
# The categories that assert a capability was delivered. The rest are supporting documents and
# are sampled per category rather than probed one by one.
GOVERNANCE = (
    "closure-review",
    "compliance-review",
    "tranche-review",
    "statement-of-architecture-work",
    "decision",
    "evidence",
)
EVIDENCE_WINDOW_DAYS = 30
SKELETON = "The record the section derives from, or an explicit absence."
SHA256 = re.compile(r"^[0-9a-f]{64}$")


class ClaimError(Exception):
    """A ledger rule was broken; the message names the row and the rule."""


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


def iso_now() -> str:
    return dt.datetime.now(dt.timezone.utc).replace(microsecond=0).isoformat()


def parse_time(value: object) -> dt.datetime | None:
    """An ISO timestamp from a receipt or a flag, or None when it is absent or malformed."""
    if not isinstance(value, str) or not value.strip():
        return None
    try:
        at = dt.datetime.fromisoformat(value.strip().replace("Z", "+00:00"))
    except ValueError:
        return None
    return at if at.tzinfo is not None else at.replace(tzinfo=dt.timezone.utc)


def sha256_file(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


# --------------------------------------------------------------------------- claim sources


def load_build_coverage(root: pathlib.Path):
    """The page map used by the coverage instrument, imported rather than copied.

    `scripts/build-coverage.py` is the one parser for `docs/design/v2.js`; a second copy of the
    regexes would drift from it. The module is loaded by path because the file name carries a
    hyphen.
    """
    path = root / "scripts" / "build-coverage.py"
    spec = importlib.util.spec_from_file_location("build_coverage", path)
    if spec is None or spec.loader is None:  # pragma: no cover - defensive
        raise ClaimError(f"cannot import {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def screen_claims(root: pathlib.Path) -> list[dict]:
    module = load_build_coverage(root)
    text = read(root / "docs" / "design" / "v2.js")
    pages = module.page_map(text)
    titles = module.titles_map(text)
    return [
        {
            "id": f"screen:{key}",
            "kind": "screen",
            "subject": key,
            "title": titles.get(key, key),
            "source": "docs/design/v2.js",
            "claim": f"the destination {key} is a working surface",
            "probe": "browser: signed-in load; rows come from the API and every control invokes "
            "its manifest action",
        }
        for key in sorted(pages)
    ]


# --------------------------------------------------------------------------- plan acceptance

GATE_LINE = re.compile(r"\*\*Gate[^*]*?:\*\*\s*(.+)$", re.M)
VERIFY_LINE = re.compile(r"(?:\*\*)?`?Verify:`?(?:\*\*)?\s*(.*)$")
EMBEDDED_COMMAND = re.compile(r"^[A-Z][A-Z0-9_]*=\S+ \S+")
TEST_TARGET = re.compile(
    r"(?:^|/)(?:tests?|e2e)/\S+\.(?:rs|py|ts|js)$|\.(?:spec|test)\.(?:ts|js)$|_test\.py$"
)
RUNNERS = (
    "cargo ",
    "python3 ",
    "python ",
    "node ",
    "npx ",
    "npm ",
    "pnpm ",
    "bash ",
    "sh ",
    "make ",
    "uv ",
    "pytest ",
    "test ",
    "./",
    "scripts/",
)


def plan_section(text: str, fragment: str) -> str | None:
    """The fragment's section of a plan, or None when the plan has no such heading."""
    if not fragment:
        return text

    def slugify(title: str) -> str:
        return re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")

    slug = slugify(fragment)
    lines = text.splitlines()
    start = level = None
    for index, line in enumerate(lines):
        heading = re.match(r"^(#{1,6})\s+(.*)$", line)
        if not heading:
            continue
        title = slugify(heading.group(2))
        if start is None:
            if title == slug or title.startswith(slug + "-"):
                start, level = index, len(heading.group(1))
        elif len(heading.group(1)) <= level:
            return "\n".join(lines[start:index])
    return None if start is None else "\n".join(lines[start:])


def executable_target(span: str) -> bool:
    """A span after `Verify:` is acceptance when it names a runner or a test target."""
    span = span.strip()
    if not span or "\n" in span:
        return False
    if span.startswith(RUNNERS) or EMBEDDED_COMMAND.match(span):
        return True
    return bool(TEST_TARGET.search(span))


def verify_targets(text: str) -> list[str]:
    """Every executable acceptance the plan declares on a `Verify:` line, in plan order."""
    targets: list[str] = []
    for line in text.splitlines():
        match = VERIFY_LINE.search(line)
        if not match:
            continue
        rest = match.group(1)
        spans = re.findall(r"`([^`]+)`", rest) or [rest]
        for span in spans:
            if executable_target(span) and span.strip() not in targets:
                targets.append(span.strip())
    return targets


GATE_HEADING = re.compile(r"^##\s*7\.\s*Gate\s*$", re.M)
BASH_FENCE = re.compile(r"```bash\n(.*?)```", re.S)
GATE_RUNNER = re.compile(
    r"^(?:!\s*)?(?:[A-Z][A-Z0-9_]*=\S+\s+)*"
    r"(?:cargo|python3|python|node|npx|npm|pnpm|pytest|psql|curl|k6|docker|make|bash|sh|"
    r"test|\[)(?=\s|$)"
    r"|^(?:!\s*)?(?:[A-Z][A-Z0-9_]*=\S+\s+)*(?:scripts/|docs/design/scripts/|\./)"
)


def gate_targets(text: str) -> list[str]:
    """The executable acceptance a plan's `## 7. Gate` bash block declares, in plan order.

    The slice plans declare their acceptance as a runnable gate script rather than a `Verify:`
    line; a closure must rest on those commands, so they are read here and named in the probe.
    """
    heading = GATE_HEADING.search(text)
    if not heading:
        return []
    block = BASH_FENCE.search(text, heading.end())
    if not block:
        return []
    lines: list[str] = []
    pending = ""
    for line in block.group(1).splitlines():
        pending = f"{pending} {line.strip()}" if pending else line.strip()
        if pending.endswith("\\"):
            pending = pending[:-1].rstrip()
            continue
        lines.append(pending)
        pending = ""
    if pending:
        lines.append(pending)
    targets: list[str] = []
    for command in lines:
        if not command or command.startswith("#"):
            continue
        if GATE_RUNNER.match(command) and command not in targets:
            targets.append(command)
    return targets


def project_receipt(
    probe: str,
    *,
    exit_code: int | None = None,
    run_id: str | None = None,
    revision: str | None = None,
    conclusion: str | None = None,
    recorded_at: str | None = None,
    executed: bool | None = None,
    basis: str | None = None,
    reason: str | None = None,
) -> dict:
    """A project receipt: the plan's own acceptance, run at a revision.

    Deliberately not the action evidence shape: an action records a probe id and a status class,
    while a project's closure rests on its plan command, so the receipt names the command (the
    probe string), the exit, the run and the revision. `state` is `RUN` for a captured exit 0,
    `FAILED` for a captured non-zero exit, and `NOT-RUN` before any execution; the receipt is the
    run on the merge commit (issue #2167, open question 1) or the declared local run when the
    issue owner asks for the plan's environment. An exit claim carries `executed` and the `basis`
    the run's own steps give it; a probe the run did not execute is recorded as `execution`, never
    as a receipt.
    """
    state = "NOT-RUN" if exit_code is None else ("RUN" if exit_code == 0 else "FAILED")
    return {
        "state": state,
        "command": probe,
        "executed": executed,
        "basis": basis,
        "exit": exit_code,
        "run_id": run_id,
        "revision": revision,
        "conclusion": conclusion,
        "recorded_at": recorded_at,
        "reason": reason,
    }


def gate_of(text: str, key: str) -> str:
    """The gate the plan, or its table row for this project, declares."""
    row = re.search(rf"^\|\s*\*\*{re.escape(key)}\*\*\s*\|(.+?)\|\s*$", text, re.M)
    if row:
        cells = [cell.strip() for cell in row.group(1).split("|") if cell.strip()]
        if cells:
            return cells[-1]
    match = GATE_LINE.search(text)
    return match.group(1).strip() if match else "none declared"


def plan_acceptance(text: str, plan: str, key: str, output: str) -> dict:
    """The plan's declared acceptance: its executable targets, or the honest absence reason."""
    _, _, fragment = plan.partition("#")
    scoped = plan_section(text, fragment) if fragment else text
    if scoped is None:
        return {
            "targets": [],
            "reason": f"the plan {plan} has no section #{fragment}; output: \"{output}\"; "
            "gate: none readable",
        }
    targets = verify_targets(scoped)
    if not targets:
        targets = gate_targets(scoped)
    if targets:
        return {"targets": targets, "reason": None}
    gate = gate_of(scoped, key)
    return {
        "targets": [],
        "reason": f"the plan {plan} declares no executable Verify command; output: \"{output}\"; "
        f"gate: {gate}",
    }


def project_claims(root: pathlib.Path) -> list[dict]:
    """Each project's claim names its own plan's acceptance — never a generic probe."""
    seed = json.loads(read(root / "seed" / "programme.json"))
    rows = []
    for project in seed.get("projects", []):
        key = project.get("key")
        if not key:
            continue
        title = project.get("name", key)
        plan = (project.get("meta") or {}).get("plan", "")
        row = {
            "id": f"project:{key}",
            "kind": "project",
            "subject": key,
            "title": title,
            "source": "seed/programme.json",
            "plan": plan,
            "claim": f"the project {key} is delivered to its acceptance row",
        }
        if not plan:
            row["probe"] = "no plan declared in seed/programme.json meta.plan"
            row["honest_empty"] = f"no plan declared; output: \"{title}\"; gate: none readable"
        elif not (root / plan.partition("#")[0]).exists():
            row["probe"] = f"no executable acceptance: the plan {plan} is missing"
            row["honest_empty"] = (
                f"the plan {plan} is missing; output: \"{title}\"; gate: none readable"
            )
        else:
            acceptance = plan_acceptance(read(root / plan.partition("#")[0]), plan, key, title)
            if acceptance["targets"]:
                row["probe"] = f"{'; '.join(acceptance['targets'])} (declared in {plan})"
                row["receipt"] = project_receipt(
                    row["probe"],
                    reason="the declared acceptance was not executed when the ledger was built; "
                    "run it in the plan's environment and record the exit, run and revision",
                )
            else:
                row["probe"] = f"no executable acceptance in {plan}"
                row["honest_empty"] = acceptance["reason"]
        rows.append(row)
    return sorted(rows, key=lambda row: row["id"])


def action_claims(root: pathlib.Path) -> list[dict]:
    dump = json.loads(read(root / "docs" / "design" / "data" / "actions.json"))
    names = dump.get("actions", [])
    return [
        {
            "id": f"action:{name}",
            "kind": "action",
            "subject": name,
            "title": name,
            "source": "docs/design/data/actions.json",
            "claim": f"the action {name} is served and does what its schema says",
            "probe": f"invoke POST /api/actions/{name}/invocations with a valid input and read "
            "the result back",
        }
        # `fixtures.*` are the engine's own test doubles (a timeout, a canned failure). They are
        # probe subjects for other suites, not a delivered capability, so they are not claims.
        for name in sorted(names)
        if not name.startswith("fixtures.")
    ]


def parse_outputs(text: str) -> dict | None:
    """Parse `window.CONVEYOR_OUTPUTS = {…};`, or None when the file is the placeholder."""
    code = re.sub(r"^\s*//.*$", "", text, flags=re.M)
    marker = "window.CONVEYOR_OUTPUTS"
    at = code.rfind(marker)
    if at == -1:
        return None
    equals = code.find("=", at)
    if equals == -1:
        return None
    body = code[equals + 1 :]
    end = body.rfind(";")
    if end != -1:
        body = body[:end]
    return json.loads(body.strip())


def html_text(page: str) -> str:
    page = re.sub(r"<(script|style)[^>]*>.*?</\1>", " ", page, flags=re.S)
    page = re.sub(r"<[^>]+>", " ", page)
    page = page.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">")
    return re.sub(r"\s+", " ", page).strip()


def output_claims(index: dict) -> list[dict]:
    """One row per governance output; one row per category for the supporting documents."""
    rows: list[dict] = []
    groups: dict[str, list[dict]] = {}
    for item in index.get("outputs", []):
        category = item.get("category") or "uncategorised"
        if category in GOVERNANCE:
            rows.append(
                {
                    "id": f"output:{item['id']}",
                    "kind": "output",
                    "subject": item["id"],
                    "title": item.get("title") or item["id"],
                    "category": category,
                    "source": "published outputs index",
                    "claim": f"the {category} '{item.get('title')}' is true of the live record",
                    "probe": "read the page fact by fact against the live record and map each "
                    "acceptance row to a PROVEN action or screen claim",
                }
            )
        else:
            groups.setdefault(category, []).append(item)
    for category in sorted(groups):
        items = groups[category]
        rows.append(
            {
                "id": f"output-category:{category}",
                "kind": "output-category",
                "subject": category,
                "title": f"{len(items)} {category} outputs",
                "category": category,
                "source": "published outputs index",
                "claim": f"every {category} output is substantive and its provenance is recorded",
                "probe": "a stratified sample per category: page served, provenance recorded, "
                "no template skeleton",
            }
        )
    return sorted(rows, key=lambda row: row["id"])


def instrument_claims() -> list[dict]:
    return [
        {
            "id": f"instrument:{name}",
            "kind": "instrument",
            "subject": name,
            "title": name,
            "source": path,
            "claim": f"{name} refuses the state it exists to catch",
            "probe": "remove the subject in a scratch copy and assert the check fails; run its "
            "self-test",
        }
        for name, path in INSTRUMENTS
    ]


def measured_statuses(root: pathlib.Path) -> dict[str, str]:
    """The status every screen and project measures from the committed artefacts, before proof.

    The ledger's `claimed_status` is the claim, not the verdict: `built` beside an `UNPROVEN`
    verdict is exactly the gap this ledger exists to record. Reading the published
    `coverage.json` was circular — the coverage downgrades a row on the ledger's own verdict, so
    once a row was downgraded the ledger said `unproven` and the downgrade disappeared (measured
    2026-12-10: all 52 unproven project rows recorded `unproven`, none recorded `built`).
    `build-coverage.py`'s measurement is imported, never copied, so the two instruments cannot
    disagree about the static status.
    """
    module = load_build_coverage(root)
    document = module.build(root, apply_proofs=False)
    statuses: dict[str, str] = {}
    for screen in document.get("screens", []):
        statuses[f"screen:{screen.get('key')}"] = screen.get("status", "unrecorded")
    for project in document.get("projects", []):
        statuses[f"project:{project.get('key')}"] = project.get("status", "unrecorded")
    return statuses


# --------------------------------------------------------------------------- the ledger


def enumerate_project_claims(ledger: dict, root: pathlib.Path) -> int:
    """Add a blank row for every seed project the ledger does not yet carry.

    The seed is the project claim source. `--build` enumerates everything, but it also needs the
    built design pack (the publish-derived outputs index) to avoid pruning output observations,
    so a project registration that lands without that pack would otherwise wait for a full
    rebuild. The project probe owns its own row set: it adds the missing row and never drops one,
    so the next `--projects` run records its receipt. A vanished source row is still `--build`'s
    prune, not the probe's.
    """
    existing = {row.get("id") for row in ledger["rows"]}
    added = 0
    for claim in project_claims(root):
        if claim["id"] not in existing:
            ledger["rows"].append(blank_row(claim, "unrecorded"))
            added += 1
    return added


def refresh_claims(ledger: dict, root: pathlib.Path, kinds: tuple[str, ...]) -> None:
    """Refresh each existing row's declaration and static status, in place.

    Only rows the ledger already carries are touched: `--build` owns enumeration (adding a source
    claim and pruning a vanished one), and a refresh must never invent or drop an observation.
    `claimed_status` is `build-coverage.py`'s measurement before the proof rule, so a project the
    ledger downgrades keeps the status the instrument claimed (`built`) beside the verdict.
    """
    declarations = {
        claim["id"]: claim for claim in screen_claims(root) + project_claims(root)
    }
    statuses = measured_statuses(root)
    for row in ledger["rows"]:
        if row.get("kind") not in kinds:
            continue
        claim = declarations.get(row.get("id"))
        if claim:
            for key in ("claim", "probe", "title", "source", "subject"):
                if key in claim:
                    row[key] = claim[key]
        row["claimed_status"] = statuses.get(
            row["id"], row.get("claimed_status", "unrecorded")
        )


def blank_row(claim: dict, claimed: str) -> dict:
    return {
        **claim,
        "claimed_status": claimed,
        "verdict": "UNPROVEN",
        "reason": "no probe recorded",
        "evidence": None,
        "verified_by": None,
        "remediation_issue": None,
    }


def build(root: pathlib.Path, index: dict | None) -> dict:
    statuses = measured_statuses(root)
    claims = (
        screen_claims(root)
        + project_claims(root)
        + action_claims(root)
        + (output_claims(index) if index else [])
        + instrument_claims()
    )
    existing: dict[str, dict] = {}
    if LEDGER.exists():
        try:
            ledger = json.loads(read(LEDGER))
            existing = {row["id"]: row for row in ledger.get("rows", [])}
        except (json.JSONDecodeError, KeyError):
            existing = {}
    rows = []
    for claim in claims:
        honest = claim.get("honest_empty")
        claim = {key: value for key, value in claim.items() if key != "honest_empty"}
        row = existing.get(claim["id"])
        if row is None:
            fresh = blank_row(claim, statuses.get(claim["id"], "unrecorded"))
            if honest:
                fresh["verdict"] = "HONEST-EMPTY"
                fresh["reason"] = honest
            rows.append(fresh)
            continue
        # Keep the observation; refresh the claim's own description so a moved page or a renamed
        # action cannot hide behind a stale row.
        kept = {
            key: row.get(key)
            for key in (
                "verdict",
                "reason",
                "evidence",
                "verified_by",
                "remediation_issue",
            )
        }
        # A document-only project is HONEST-EMPTY even when an earlier probe left a verdict
        # behind: the plan declares no executable acceptance, so no receipt can witness it. The
        # claim, not the stale observation, is authoritative here (#2167, PROJ.2).
        if honest:
            kept["verdict"] = "HONEST-EMPTY"
            kept["reason"] = honest
            kept["evidence"] = None
            kept["verified_by"] = None
            kept.pop("receipt", None)
            kept.pop("execution", None)
        # A plan that now declares executable acceptance is no longer honestly empty: the claim
        # names the command and the receipt sits at NOT-RUN until it is executed and recorded.
        if (
            not honest
            and claim.get("receipt")
            and kept["verdict"] == "HONEST-EMPTY"
            and not kept["evidence"]
        ):
            kept["verdict"] = "UNPROVEN"
            kept["reason"] = claim["receipt"].get("reason") or "declared acceptance not yet executed"
        # A recorded receipt or execution record outlives a rebuild: the same command at the same
        # plan path keeps the run it was recorded under, rather than falling back to the NOT-RUN
        # stub. A not-executed probe keeps its reason and never regains an exit claim.
        recorded = row.get("receipt") if isinstance(row.get("receipt"), dict) else {}
        if (
            claim.get("receipt")
            and recorded.get("state") in ("RUN", "FAILED")
            and recorded.get("command") == claim["probe"]
        ):
            claim["receipt"] = recorded
        recorded_execution = (
            row.get("execution") if isinstance(row.get("execution"), dict) else {}
        )
        if (
            claim.get("receipt")
            and recorded_execution.get("executed") is False
            and recorded_execution.get("command") == claim["probe"]
        ):
            claim.pop("receipt", None)
            claim["execution"] = recorded_execution
        rows.append(
            {
                **claim,
                "claimed_status": statuses.get(claim["id"], row.get("claimed_status", "unrecorded")),
                **kept,
            }
        )
    return {
        "version": 1,
        "schema": SCHEMA,
        "evidence_window_days": EVIDENCE_WINDOW_DAYS,
        "rows": rows,
    }


def receipt_failures(row_id: str, evidence: dict) -> list[str]:
    """A PROVEN action's receipt must be recomputable: command, exit, hash, revision, verifier."""
    receipt = evidence.get("receipt")
    if not isinstance(receipt, dict):
        return [f"{row_id}: PROVEN action without a receipt"]
    failures = []
    for key in ("command", "revision", "verified_by"):
        if not receipt.get(key):
            failures.append(f"{row_id}: PROVEN action receipt has no {key}")
    digest = str(receipt.get("output_sha256", ""))
    if not SHA256.match(digest):
        failures.append(f"{row_id}: PROVEN action receipt has no output hash")
    elif digest != evidence.get("sha256"):
        failures.append(f"{row_id}: PROVEN action receipt hash does not match its evidence")
    try:
        exit_code = int(receipt.get("exit"))
    except (TypeError, ValueError):
        exit_code = -1
    if not (200 <= exit_code < 300):
        failures.append(f"{row_id}: PROVEN action receipt exit {exit_code} is not 2xx")
    return failures


def check_rows(ledger: dict, *, staleness: bool, now: dt.datetime | None = None) -> list[str]:
    """Every rule the ledger must satisfy. Pure, so the self-test drives it with fixtures."""
    failures: list[str] = []
    if ledger.get("schema") != SCHEMA:
        failures.append(f"schema is {ledger.get('schema')!r}, expected {SCHEMA!r}")
    window = int(ledger.get("evidence_window_days", EVIDENCE_WINDOW_DAYS))
    now = now or dt.datetime.now(dt.timezone.utc)
    seen: set[str] = set()
    for row in ledger.get("rows", []):
        row_id = row.get("id", "<no id>")
        if row_id in seen:
            failures.append(f"{row_id}: duplicate row")
        seen.add(row_id)
        if row.get("kind") not in KINDS:
            failures.append(f"{row_id}: unknown kind {row.get('kind')!r}")
        verdict = row.get("verdict")
        if verdict not in VERDICTS:
            failures.append(f"{row_id}: unknown verdict {verdict!r}")
            continue
        evidence = row.get("evidence") or {}
        if verdict == "PROVEN":
            digest = evidence.get("sha256", "")
            if not SHA256.match(digest):
                failures.append(f"{row_id}: PROVEN without a sha256 evidence hash")
            if not row.get("verified_by"):
                failures.append(f"{row_id}: PROVEN without a verifier")
            recorded = evidence.get("recorded_at")
            try:
                at = dt.datetime.fromisoformat(recorded)
                if at.tzinfo is None:
                    at = at.replace(tzinfo=dt.timezone.utc)
            except (TypeError, ValueError):
                failures.append(f"{row_id}: PROVEN without a recorded_at timestamp")
                continue
            if staleness and (now - at).days > window:
                failures.append(
                    f"{row_id}: PROVEN is { (now - at).days } days old (window {window}); re-probe"
                )
            if row.get("kind") == "action":
                failures.extend(receipt_failures(row_id, evidence))
                # A read is proven by an observed conformance, not by a receipt alone: a row
                # whose detail does not record the output-schema check is not a proof.
                if (evidence.get("detail") or {}).get("conforms") is not True:
                    failures.append(
                        f"{row_id}: PROVEN action without an output-schema conformance record"
                    )
        if verdict == "FALSE" and not row.get("remediation_issue"):
            failures.append(f"{row_id}: FALSE without a remediation issue")
        if verdict in ("UNPROVEN", "HONEST-EMPTY") and not row.get("reason"):
            failures.append(f"{row_id}: {verdict} without a reason")
    return failures


def require_claims(ledger: dict, claims: list[dict]) -> list[str]:
    have = {row.get("id") for row in ledger.get("rows", [])}
    return [
        f"{claim['id']}: claim source is not in the ledger" for claim in claims if claim["id"] not in have
    ]


# --------------------------------------------------------------------------- live probes


def bearer(path: pathlib.Path) -> str:
    """`conveyor auth token --out` writes JSON; the bare file is not the bearer."""
    raw = read(path).strip()
    try:
        return json.loads(raw)["token"]
    except (json.JSONDecodeError, KeyError, TypeError):
        return raw


def http(
    method: str,
    url: str,
    token: str,
    body: dict | None = None,
    timeout: int = 15,
    tenant: str | None = None,
    headers: bool = False,
):
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(url, data=data, method=method)
    request.add_header("Authorization", f"Bearer {token}")
    # Cloudflare refuses urllib's default agent (error 1010); the probe is a normal client.
    request.add_header("User-Agent", "conveyor-verify-claims/1")
    if tenant:
        # A human token can hold several memberships; the route requires the active one.
        request.add_header("X-Active-Tenant", tenant)
    if data is not None:
        request.add_header("Content-Type", "application/json")

    def answer(status: int, payload: bytes, message=None):
        if not headers:
            return status, payload
        return status, payload, {key.lower(): value for key, value in message.items()} if message else {}

    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return answer(response.status, response.read(), response.headers)
    except urllib.error.HTTPError as error:
        return answer(error.code, error.read(), error.headers)
    except urllib.error.URLError as error:
        return answer(0, str(error.reason).encode())
    except (TimeoutError, OSError) as error:
        # A slow read (render, export) can outlive the socket timeout; it is a transport
        # failure of this probe, never a finding about the action.
        return answer(0, f"transport: {error}".encode())


def problem_type(payload: bytes) -> str:
    """The RFC 9457 problem `type` a refused invocation carries, or `""` for any other body."""
    try:
        document = json.loads(payload)
    except (json.JSONDecodeError, UnicodeDecodeError):
        return ""
    if not isinstance(document, dict):
        return ""
    marker = document.get("type")
    return marker if isinstance(marker, str) else ""


def classify(status: int, payload: bytes) -> tuple[str, str]:
    """The Tier-A class of one invocation. A class, never a behaviour claim."""
    if status == 0:
        return "UNPROVEN", "transport failure"
    if status == 401:
        return "UNPROVEN", "bearer refused (401)"
    if status == 403:
        # Three different refusals arrive as 403. `internal_action` is the dispatch boundary,
        # not a grant gap: the action is real and broker-only, and no role grant can make it
        # directly callable, so the row must say that rather than blame a scope.
        marker = problem_type(payload)
        if marker == "internal_action":
            return "UNPROVEN", "broker-only internal action (403 internal_action)"
        if marker == "action-upstream-unauthenticated":
            # The action reached an upstream provider that refused the *credential*; a local role
            # grant cannot fix it, so it is an entitlement gap, not a grant gap (#2200).
            return "UNPROVEN", (
                "upstream entitlement refusal (403 action-upstream-unauthenticated)"
            )
        return "UNPROVEN", "grant gap (403)"
    if status in (400, 422):
        return "UNPROVEN", f"schema gate only ({status})"
    if status == 404:
        # A handler that cannot find the synthesised resource answers an RFC 9457 problem; a
        # missing route answers no body. The first is a fixture gap, the second a false claim.
        if problem_type(payload):
            return "UNPROVEN", (
                "input fixture absent (resource not found): the action answered 404 to the "
                f"synthesised input ({problem_reason(payload)})"
            )
        return "FALSE", "served in the manifest but the route is 404"
    if status >= 500:
        # A typed unconfigured refusal is an honest absence of a deployment credential, not a
        # server fault: the action is served, the refusal names what is missing, and no call
        # was made. Anything else at 5xx stays FALSE.
        if problem_type(payload) == "action-service-unconfigured":
            return "HONEST-EMPTY", f"typed not configured ({status} action-service-unconfigured)"
        return "FALSE", f"server error ({status})"
    if status == 200:
        try:
            document = json.loads(payload)
        except json.JSONDecodeError:
            return "HONEST-EMPTY", "200 with a non-JSON body"
        data = document.get("data", document) if isinstance(document, dict) else document
        if isinstance(data, list):
            return ("HONEST-EMPTY" if not data else "HONEST-EMPTY"), f"200 with {len(data)} rows"
        if isinstance(data, dict):
            return "HONEST-EMPTY", f"200 with {len(data)} keys"
        return "HONEST-EMPTY", "200"
    return "UNPROVEN", f"unclassified status {status}"


def problem_type(payload: bytes) -> str:
    """The RFC 9457 problem `type` a refused invocation carries, or `""` for any other body."""
    try:
        document = json.loads(payload)
    except (json.JSONDecodeError, UnicodeDecodeError):
        return ""
    if not isinstance(document, dict):
        return ""
    marker = document.get("type")
    return marker if isinstance(marker, str) else ""


def envelope(payload: bytes) -> dict | None:
    """The success envelope `{output, request_id, duration_ms}`, or None for a non-JSON body.

    The envelope's own three keys are not the action's data; a probe that classifies them is
    measuring the transport, which is the defect this rewrite removes.
    """
    try:
        document = json.loads(payload)
    except json.JSONDecodeError:
        return None
    if isinstance(document, dict) and "output" in document:
        return document
    return {"output": document, "request_id": "", "duration_ms": None}


def problem_reason(payload: bytes) -> str:
    """A compact reason from an RFC 9457 problem body."""
    try:
        document = json.loads(payload)
    except json.JSONDecodeError:
        return "a non-JSON body"
    if not isinstance(document, dict):
        return "a non-object body"
    detail = document.get("detail") or document.get("title") or ""
    errors = document.get("errors")
    if isinstance(errors, list) and errors:
        fields = ", ".join(
            f"{item.get('field', '?')}:{item.get('code', '?')}"
            for item in errors[:4]
            if isinstance(item, dict)
        )
        return f"{detail} [{fields}]".strip()
    return str(detail) if detail else "no detail"


def resolve_ref(schema, root):
    """Follow a local `#/$defs/...` reference; an unresolvable one is returned unchanged."""
    while isinstance(schema, dict) and "$ref" in schema:
        ref = schema["$ref"]
        if not isinstance(ref, str) or not ref.startswith("#/"):
            return schema
        node = root
        for part in ref[2:].split("/"):
            part = part.replace("~1", "/").replace("~0", "~")
            if not isinstance(node, dict) or part not in node:
                return schema
            node = node[part]
        schema = node
    return schema


def conforms(value, schema, root, path: str = "output") -> tuple[bool, str]:
    """Whether `value` satisfies `schema` — the shape, not a full JSON Schema validator.

    Covers type, required, properties, items, enum, anyOf/oneOf and local `$ref`, which is what
    the action contract's Schemars output uses. A keyword it does not know is not a failure: the
    claim is that the returned document has the declared shape, not that every annotation holds.
    """
    schema = resolve_ref(schema, root)
    if not isinstance(schema, dict):
        return True, ""
    if "anyOf" in schema or "oneOf" in schema:
        reasons = []
        for branch in schema.get("anyOf") or schema.get("oneOf"):
            ok, why = conforms(value, branch, root, path)
            if ok:
                return True, ""
            reasons.append(why)
        return False, f"{path}: no branch matched ({'; '.join(reasons[:2])})"
    if "enum" in schema and value not in schema["enum"]:
        return False, f"{path}: {value!r} is not one of the declared values"
    kind = schema.get("type")
    kinds = kind if isinstance(kind, list) else ([kind] if kind else [])

    def matches(expected: str) -> bool:
        if expected == "object":
            return isinstance(value, dict)
        if expected == "array":
            return isinstance(value, list)
        if expected == "string":
            return isinstance(value, str)
        if expected == "integer":
            return isinstance(value, int) and not isinstance(value, bool)
        if expected == "number":
            return isinstance(value, (int, float)) and not isinstance(value, bool)
        if expected == "boolean":
            return isinstance(value, bool)
        if expected == "null":
            return value is None
        return True

    if kinds and not any(matches(expected) for expected in kinds):
        return False, f"{path}: expected {'/'.join(kinds)}, got {type(value).__name__}"
    if isinstance(value, dict):
        required = schema.get("required") or []
        missing = [name for name in required if name not in value]
        if missing:
            return False, f"{path}: missing {', '.join(missing[:4])}"
        for name, subschema in (schema.get("properties") or {}).items():
            if name in value:
                ok, why = conforms(value[name], subschema, root, f"{path}.{name}")
                if not ok:
                    return False, why
    if isinstance(value, list):
        items = schema.get("items")
        if isinstance(items, dict):
            for index, item in enumerate(value[:20]):
                ok, why = conforms(item, items, root, f"{path}[{index}]")
                if not ok:
                    return False, why
    return True, ""


# The discovery that resolves an action's ambiguous id fields: how `(action, field)` finds a real
# value on the tenant, read-only. A field with no entry is `input fixture absent`, never a pass.
RESOLVE = {    ("architecture.artifacts_get", "id"): ("architecture.artifacts_list", {}, "id"),
    ("architecture.artifacts_entries", "id"): ("architecture.artifacts_list", {}, "id"),
    ("architecture.artifacts_links", "id"): ("architecture.artifacts_list", {}, "id"),
    ("architecture.board_get", "id"): ("architecture.board_list", {}, "id"),
    ("architecture.contracts_get", "id"): ("architecture.contracts_list", {}, "id"),
    ("architecture.reviews_get", "id"): ("architecture.reviews_list", {}, "id"),
    ("architecture.iterations_list", "project_id"): (
        "development_projects.list",
        {},
        "project_id",
    ),
    ("architecture.iterations_get", "id"): (
        "architecture.iterations_list",
        {"project_id": "$project_id"},
        "id",
    ),
    ("architecture.iterations_get", "project_id"): (
        "development_projects.list",
        {},
        "project_id",
    ),
    ("models.get", "id"): ("models.list", {}, "id"),
    ("models.compare", "model_id"): ("models.list", {}, "id"),
    ("models.render", "model_id"): ("models.list", {}, "id"),
    ("models.export_xmi", "model_id"): ("models.list", {}, "id"),
    ("models.export_bpmn", "model_id"): ("models.list", {}, "id"),
    ("models.traceability", "model_id"): ("models.list", {}, "id"),
    ("models.gaps", "model_id"): ("models.list", {}, "id"),
    ("models.impact", "model_id"): ("models.list", {}, "id"),
    ("models.completeness", "model_id"): ("models.list", {}, "id"),
    ("models.impact", "element_id"): ("model_elements.list", {"model_id": "$model_id"}, "id"),
    # programme_id — every programme-scoped read starts from the tenant's programme page.
    ("benefits.dependency_list", "programme_id"): ("programmes.list", {}, "id"),
    ("benefits.link_list", "programme_id"): ("programmes.list", {}, "id"),
    ("benefits.list", "programme_id"): ("programmes.list", {}, "id"),
    ("benefits.transition_list", "programme_id"): ("programmes.list", {}, "id"),
    ("cadences.list", "programme_id"): ("programmes.list", {}, "id"),
    ("metrics.programme", "programme_id"): ("programmes.list", {}, "id"),
    ("programme_lessons.list", "programme_id"): ("programmes.list", {}, "id"),
    ("programmes.baselines_list", "programme_id"): ("programmes.list", {}, "id"),
    ("programmes.stream_list", "programme_id"): ("programmes.list", {}, "id"),
    ("programmes.stream_matrix", "programme_id"): ("programmes.list", {}, "id"),
    ("stakeholders.profile_list", "programme_id"): ("programmes.list", {}, "id"),
    ("tranches.list", "programme_id"): ("programmes.list", {}, "id"),
    ("tranches.review_list", "programme_id"): ("programmes.list", {}, "id"),
    # run_id — each consumer reads its own run family; only a real run of that family is sent.
    ("benchmark_cases.list", "run_id"): ("benchmark_runs.list", {}, "id"),
    ("eval_results.get", "run_id"): ("eval_runs.list", {}, "id"),
    ("eval_results.list", "run_id"): ("eval_runs.list", {}, "id"),
    ("eval_runs.report", "run_id"): ("eval_runs.list", {}, "id"),
    # document_id — the stored page an analysis reads.
    ("analyse.assess", "document_id"): ("documents.list", {}, "id"),
    ("analyse.brand", "document_id"): ("documents.list", {}, "id"),
    ("analyse.report", "document_id"): ("documents.list", {}, "id"),
    ("analyse.site", "document_id"): ("documents.list", {}, "id"),
    # position_id — a real seat from the tenant's organisation chart.
    ("authority.resolve", "position_id"): ("positions.list", {}, "id"),
    ("positions.escalate_for", "position_id"): ("positions.list", {}, "id"),
    ("queues.position", "position_id"): ("positions.list", {}, "id"),
    ("queues.working_set", "position_id"): ("positions.list", {}, "id"),
    # project_id — the ordinary project a development unit charters (`DevelopmentUnitOut.project_id`).
    ("baselines.list", "project_id"): ("development_projects.list", {}, "project_id"),
    ("pm.get", "project_id"): ("development_projects.list", {}, "project_id"),
    ("project_dependencies.list", "project_id"): ("development_projects.list", {}, "project_id"),
    ("wbs.list", "project_id"): ("development_projects.list", {}, "project_id"),
    # card_id — `RunOut.card_id` names the card a card-scoped run executes.
    ("cards.ledger_list", "card_id"): ("runs.list", {}, "card_id"),
    ("cards.spec_get", "card_id"): ("runs.list", {}, "card_id"),
    ("memory.recall", "card_id"): ("runs.list", {}, "card_id"),
    # model_id — the tenant's model page.
    ("model_elements.list", "model_id"): ("models.list", {}, "id"),
    ("model_relationships.list", "model_id"): ("models.list", {}, "id"),
    ("model_views.list", "model_id"): ("models.list", {}, "id"),
    # The remaining tenant reads whose own list returns the row's `id` with no input.
    # Each is the `.get` sibling of its own `.list` in the served spec (2026-12-10).
    ("benchmark_runs.get", "id"): ("benchmark_runs.list", {}, "id"),
    ("business_capabilities.get", "id"): ("business_capabilities.list", {}, "id"),
    ("decisions.get", "id"): ("decisions.list", {}, "id"),
    ("documents.download", "id"): ("documents.list", {}, "id"),
    ("documents.get", "id"): ("documents.list", {}, "id"),
    ("documents.preview", "id"): ("documents.list", {}, "id"),
    ("documents.revision_get", "id"): ("documents.list", {}, "id"),
    ("documents.revision_list", "id"): ("documents.list", {}, "id"),
    ("epics.get", "id"): ("epics.list", {}, "id"),
    ("eval_audits.get", "id"): ("eval_audits.list", {}, "id"),
    ("eval_climbs.get", "id"): ("eval_climbs.list", {}, "id"),
    ("eval_runs.get", "id"): ("eval_runs.list", {}, "id"),
    ("evals.get", "id"): ("evals.list", {}, "id"),
    ("features.get", "id"): ("features.list", {}, "id"),
    ("governed_assets.get", "id"): ("governed_assets.list", {}, "id"),
    ("industries.get", "id"): ("industries.list", {}, "id"),
    ("job_catalogue.get", "id"): ("job_catalogue.list", {}, "id"),
    ("jobs.get", "id"): ("jobs.list", {}, "id"),
    ("kata.get", "id"): ("kata.list", {}, "id"),
    ("lessons.get", "id"): ("lessons.list", {}, "id"),
    ("meetings.get", "id"): ("meetings.list", {}, "id"),
    ("nonfunctional_requirements.get", "id"): ("nonfunctional_requirements.list", {}, "id"),
    ("portfolios.get", "id"): ("portfolios.list", {}, "id"),
    ("positions.chain", "id"): ("positions.list", {}, "id"),
    ("positions.get", "id"): ("positions.list", {}, "id"),
    ("principles.get", "id"): ("principles.list", {}, "id"),
    ("programmes.get", "id"): ("programmes.list", {}, "id"),
    ("project_requests.get", "id"): ("project_requests.list", {}, "id"),
    ("prompt_audits.get", "id"): ("prompt_audits.list", {}, "id"),
    ("registers.get", "id"): ("registers.list", {}, "id"),
    ("repositories.get", "id"): ("repositories.list", {}, "id"),
    ("requirements.compare", "id"): ("requirements.list", {}, "id"),
    ("requirements.get", "id"): ("requirements.list", {}, "id"),
    ("runs.get", "id"): ("runs.list", {}, "id"),
    ("secrets.get", "id"): ("secrets.list", {}, "id"),
    ("stakeholders.get", "id"): ("stakeholders.list", {}, "id"),
    ("strategic_themes.get", "id"): ("strategic_themes.list", {}, "id"),
    ("teams.get", "id"): ("teams.list", {}, "id"),
    ("value_stream_budgets.get", "id"): ("value_stream_budgets.list", {}, "id"),
    ("value_streams.get", "id"): ("value_streams.list", {}, "id"),
    # The same sibling, where the list itself needs one parent id the tenant can supply.
    ("baselines.get", "project_id"): ("development_projects.list", {}, "project_id"),
    ("baselines.get", "id"): ("baselines.list", {"project_id": "$project_id"}, "id"),
    ("wbs.get", "project_id"): ("development_projects.list", {}, "project_id"),
    ("wbs.get", "id"): ("wbs.list", {"project_id": "$project_id"}, "id"),
    ("benefits.get", "programme_id"): ("programmes.list", {}, "id"),
    ("benefits.get", "id"): ("benefits.list", {"programme_id": "$programme_id"}, "id"),
    ("benefits.accountable_seat", "programme_id"): ("programmes.list", {}, "id"),
    ("benefits.accountable_seat", "id"): ("benefits.list", {"programme_id": "$programme_id"}, "id"),
    ("eval_versions.get", "eval_id"): ("evals.list", {}, "id"),
    ("eval_versions.get", "id"): ("eval_versions.list", {"eval_id": "$eval_id"}, "id"),
    ("eval_versions.list", "eval_id"): ("evals.list", {}, "id"),
    ("eval_cases.list", "eval_id"): ("evals.list", {}, "id"),
    ("eval_cases.list", "version_id"): ("eval_versions.list", {"eval_id": "$eval_id"}, "id"),
    ("job_bindings.get", "job_id"): ("jobs.list", {}, "id"),
    ("job_bindings.get", "id"): ("job_bindings.list", {"job_id": "$job_id"}, "id"),
    ("job_bindings.list", "job_id"): ("jobs.list", {}, "id"),
    ("job_releases.list", "job_id"): ("jobs.list", {}, "id"),
    ("model_views.get", "model_id"): ("models.list", {}, "id"),
    ("model_views.get", "id"): ("model_views.list", {"model_id": "$model_id"}, "id"),
    ("pi_objectives.get", "programme_id"): ("programmes.list", {}, "id"),
    ("pi_objectives.get", "cadence_id"): ("cadences.list", {"programme_id": "$programme_id"}, "id"),
    ("pi_objectives.get", "id"): ("pi_objectives.list", {"cadence_id": "$cadence_id"}, "id"),
    ("pi_risks.get", "programme_id"): ("programmes.list", {}, "id"),
    ("pi_risks.get", "cadence_id"): ("cadences.list", {"programme_id": "$programme_id"}, "id"),
    ("pi_risks.get", "id"): ("pi_risks.list", {"cadence_id": "$cadence_id"}, "id"),
    ("pi_objectives.list", "programme_id"): ("programmes.list", {}, "id"),
    ("pi_objectives.list", "cadence_id"): ("cadences.list", {"programme_id": "$programme_id"}, "id"),
    ("pi_risks.list", "programme_id"): ("programmes.list", {}, "id"),
    ("pi_risks.list", "cadence_id"): ("cadences.list", {"programme_id": "$programme_id"}, "id"),
    ("pi_confidence_votes.list", "programme_id"): ("programmes.list", {}, "id"),
    ("pi_confidence_votes.list", "cadence_id"): ("cadences.list", {"programme_id": "$programme_id"}, "id"),
    ("cadences.credit_list", "programme_id"): ("programmes.list", {}, "id"),
    ("cadences.credit_list", "cadence_id"): ("cadences.list", {"programme_id": "$programme_id"}, "id"),
    ("tranche_teams.list", "programme_id"): ("programmes.list", {}, "id"),
    ("tranche_teams.list", "tranche_id"): ("tranches.list", {"programme_id": "$programme_id"}, "id"),
    # A development project's own id is the unit row `id`, not its `project_id`.
    ("development_projects.get", "development_project_id"): (
        "development_projects.list",
        {},
        "id",
    ),
    ("proofs.attest", "development_project_id"): ("development_projects.list", {}, "id"),
    ("registers.get", "project_id"): ("development_projects.list", {}, "project_id"),
    ("registers.get", "id"): ("registers.list", {"project_id": "$project_id"}, "id"),
    # One-off parents and run families whose list is the discovery.
    ("benchmark_runs.trend", "suite_id"): ("benchmark_suites.list", {}, "id"),
    ("benchmark_runs.compare", "a_run_id"): ("benchmark_runs.list", {}, "id"),
    ("benchmark_runs.compare", "b_run_id"): ("benchmark_runs.list", {}, "id"),
    ("eval_climbs.compare", "a_run_id"): ("eval_climbs.list", {}, "id"),
    ("eval_climbs.compare", "b_run_id"): ("eval_climbs.list", {}, "id"),
    ("capability_agents.get", "agent_id"): ("capability_agents.list", {}, "id"),
    ("queues.team", "team_root_id"): ("positions.list", {}, "id"),
    ("tools.call", "run_id"): ("runs.list", {}, "id"),
    ("procedures.validate", "process_id"): ("processes.list", {}, "id"),
    ("prompt_audits.check", "process_id"): ("processes.list", {}, "id"),
    # blog.pr_status is deliberately unlisted: it also needs a live PR number, so a repository
    # alone synthesises a 502 (measured 2026-12-10) — a manufactured FALSE, not a fixture it can
    # honestly resolve.
    ("publish.status", "repository_id"): ("repositories.list", {}, "id"),
    # --- Envelope and field-name discoveries (2026-12-10, envelope slice) ---
    # `channels.list` pages its bindings under `bindings`, not `items`: the fourth element names
    # the array key, and each row carries the `id` the read takes as `binding_id`.
    ("channels.get", "binding_id"): ("channels.list", {}, "id", "bindings"),
    # These page under the default `items`, but the read's field is not `id`; each row carries it.
    ("lessons.get", "lesson_id"): ("lessons.list", {}, "id"),
    ("meetings.get", "meeting_id"): ("meetings.list", {}, "id"),
    ("knowledge.query", "capability_id"): ("capabilities.list", {}, "id"),
    # Kanban: a development project carries the kanban `project_id`; `projects.get` pages its
    # boards under `boards`, and a board's `id` is what the board and card reads take.
    ("projects.get", "id"): ("development_projects.list", {}, "project_id"),
    ("projects.get", "project_id"): ("development_projects.list", {}, "project_id"),
    ("boards.get", "id"): ("projects.get", {"id": "$project_id"}, "id", "boards"),
    ("boards.get", "project_id"): ("development_projects.list", {}, "project_id"),
    ("cards.list", "board_id"): ("projects.get", {"id": "$project_id"}, "id", "boards"),
    ("cards.list", "project_id"): ("development_projects.list", {}, "project_id"),
    ("cards.get", "id"): ("cards.list", {"board_id": "$board_id"}, "id"),
    ("cards.get", "board_id"): ("projects.get", {"id": "$project_id"}, "id", "boards"),
    ("cards.get", "project_id"): ("development_projects.list", {}, "project_id"),
}

# Fields the JSON schema marks optional but a handler needs one of (measured 2026-12-10:
# `architecture.board_get` answers 422 key:required when neither id nor key is sent). The probe
# fills them when it can; failing one does not fail the whole input.
EXTRA_FIELDS = {
    "architecture.board_get": ("id",),
}

# A required string field whose value must name a real row: the probe uses a known one instead
# of its generic placeholder, so the action is proven rather than recorded as a fixture gap.
LITERALS = {
    ("actions.describe", "name"): "actions.list",
    # A discovery read needs a real work identifier, not the generic placeholder: the service
    # answers 422 to "verify-claims" (measured 2026-12-10). Any spelling it parses proves the
    # route, so one DOI stands in for every identifier kind.
    ("discovery.paper", "id"): "doi:10.1038/nature12373",
    ("discovery.references", "id"): "doi:10.1038/nature12373",
    ("discovery.citations", "id"): "doi:10.1038/nature12373",
}

# An object field whose value must be a real document, not `{}`: laya answers 422 to an empty
# `questions` map (measured 2026-12-10). The documented System-1 request carries one score
# question over the two levels the ladder parses (crates/actions/src/ladder/laya.rs,
# crates/actions/src/process/judge.rs).
STRUCTURED_LITERALS = {
    ("laya.classify", "questions"): {
        "decision": {
            "type": "score",
            "instructions": "probe",
            "criteria": ["rejected", "accepted"],
        }
    },
    ("laya.judge", "questions"): {
        "decision": {
            "type": "score",
            "instructions": "probe",
            "criteria": ["rejected", "accepted"],
        }
    },
}


def _is_url_field(field: str) -> bool:
    """A string field that must carry a URL, not the generic placeholder (measured 2026-12-10:
    the scraper answered 400 to "verify-claims")."""
    return field in ("url", "uri") or field.endswith("_url")


def synth_input(schema, root, action: str, values: dict, resolve) -> tuple[dict, str]:
    """Build an input whose required fields are synthesised from the action's own schema.

    Returns `(input, missing)`: `missing` names the first required field this probe could not
    fill, and an input is never sent when one is missing. Optional fields are omitted so the
    probe asks for nothing the caller would not ask.
    """
    schema = resolve_ref(schema, root)
    if not isinstance(schema, dict):
        return {}, "input schema is not an object"
    if "anyOf" in schema or "oneOf" in schema:
        for branch in schema.get("anyOf") or schema.get("oneOf"):
            value, missing = synth_input(branch, root, action, values, resolve)
            if not missing:
                return value, ""
        return {}, "input schema has no satisfiable branch"
    if "enum" in schema and schema["enum"]:
        return schema["enum"][0], ""
    out: dict = {}
    properties = schema.get("properties") or {}
    required = list(schema.get("required") or [])
    names = required + [
        name
        for name in EXTRA_FIELDS.get(action, ())
        if name in properties and name not in required
    ]
    for name in names:
        subschema = properties.get(name) or {}
        value, missing = synth_field(subschema, root, action, name, values, resolve)
        if missing:
            if name in required:
                return {}, missing
            continue
        out[name] = value
    return out, ""


def synth_field(schema, root, action: str, field: str, values: dict, resolve) -> tuple[object, str]:
    schema = resolve_ref(schema, root)
    if not isinstance(schema, dict):
        return None, f"input fixture absent ({field}: no schema)"
    if (action, field) in STRUCTURED_LITERALS:
        return STRUCTURED_LITERALS[(action, field)], ""
    if "anyOf" in schema or "oneOf" in schema:
        for branch in schema.get("anyOf") or schema.get("oneOf"):
            value, missing = synth_field(branch, root, action, field, values, resolve)
            if not missing:
                return value, ""
        return None, f"input fixture absent ({field}: no branch is satisfiable)"
    if "enum" in schema and schema["enum"]:
        return schema["enum"][0], ""
    kind = schema.get("type")
    if isinstance(kind, list):
        kind = next((item for item in kind if item != "null"), None)
    if schema.get("format") == "uuid":
        if values.get(field):
            return values[field], ""
        value, why = resolve(action, field, values)
        if why:
            return None, why
        values[field] = value
        return value, ""
    if kind == "string":
        if (action, field) in LITERALS:
            return LITERALS[(action, field)], ""
        if _is_url_field(field):
            return "https://example.com", ""
        return "verify-claims", ""
    if kind == "integer":
        return 1, ""
    if kind == "number":
        return 1.0, ""
    if kind == "boolean":
        return False, ""
    if kind == "array":
        # An array of numbers is a sample the service can read; an array of objects/refs stays
        # empty because the probe cannot invent one (measured 2026-12-10: scientific_stats
        # values answered 422 to []).
        items = schema.get("items") or {}
        item_kind = items.get("type") if isinstance(items, dict) else None
        if isinstance(item_kind, list):
            item_kind = next((item for item in item_kind if item != "null"), None)
        if item_kind == "number":
            return [1.0], ""
        if item_kind == "integer":
            return [1], ""
        return [], ""
    if kind == "object":
        return {}, ""
    return None, f"input fixture absent ({field}: unsupported type {kind})"


def describe_action(token: str, base: str, tenant: str | None, name: str) -> tuple[dict | None, str]:
    """The action's full contract (`input` and `output` schemas), or the reason it is absent."""
    status, payload = http(
        "POST",
        f"{base}/api/actions/actions.describe/invocations",
        token,
        {"input": {"name": name}},
        tenant=tenant,
    )
    if status != 200:
        return None, f"actions.describe answered {status}"
    document = envelope(payload)
    view = document.get("output") if document else None
    if not isinstance(view, dict):
        return None, "actions.describe returned no contract"
    if not isinstance(view.get("input"), dict) or not isinstance(view.get("output"), dict):
        return None, "actions.describe returned a contract without input/output schemas"
    return view, ""


def schemas_from_openapi(document: dict, name: str) -> tuple[dict | None, str]:
    """The action's input and output schemas from the served OpenAPI document.

    The document is generated from the same registry that serves the manifest, so this is the
    deployed contract without a grant: `actions.describe` needs `actions:read`, which a machine
    token does not necessarily hold (measured 2026-12-10).
    """
    path = f"/api/actions/{name}/invocations"
    post = ((document.get("paths") or {}).get(path) or {}).get("post") or {}
    request = (
        ((post.get("requestBody") or {}).get("content") or {}).get("application/json") or {}
    ).get("schema") or {}
    input_schema = (request.get("properties") or {}).get("input")
    responses = post.get("responses") or {}
    success = responses.get("200") or responses.get("201") or responses.get("204") or {}
    envelope = ((((success.get("content") or {}).get("application/json") or {}).get("schema")) or {})
    output_schema = (envelope.get("properties") or {}).get("output")
    if not isinstance(input_schema, dict):
        return None, "the served spec has no input schema for this action"
    if not isinstance(output_schema, dict):
        return None, "the served spec has no output schema for this action"
    return {"input": input_schema, "output": output_schema}, ""


def discovery_rows(output, envelope: str = "items"):
    """The rows a discovery page carries: a bare array wins; otherwise the named key/dotted path."""
    if isinstance(output, dict):
        node = output
        for part in envelope.split("."):
            node = node.get(part) if isinstance(node, dict) else None
        return node
    return output


def make_resolver(token: str, base: str, tenant: str | None):
    """One read-only discovery call per `(discovery, input)` per sweep; never a write."""
    cache: dict[tuple[str, str], tuple[object, str]] = {}

    def invoke(name: str, body: dict) -> tuple[object, str]:
        status, payload = http(
            "POST",
            f"{base}/api/actions/{name}/invocations",
            token,
            {"input": body},
            tenant=tenant,
        )
        if not (200 <= status < 300):
            return None, f"{name} answered {status}"
        document = envelope(payload)
        return (document or {}).get("output"), ""

    def resolve(action: str, field: str, values: dict) -> tuple[object, str]:
        entry = RESOLVE.get((action, field))
        if entry is None:
            return None, f"input fixture absent ({field}: no discovery is declared for {action})"
        discovery, template, item_field, *rest = entry
        # An optional fourth element names where the discovery's rows sit when the output is not
        # a bare array and not the default `items` page: an array key (`bindings`, `boards`) or a
        # dotted path (`data.rows`). A bare array still wins over the key.
        envelope = rest[0] if rest else "items"
        body: dict = {}
        for key, value in template.items():
            if isinstance(value, str) and value.startswith("$"):
                reference = value[1:]
                if not values.get(reference):
                    resolved, why = resolve(action, reference, values)
                    if why:
                        return None, why
                    values[reference] = resolved
                body[key] = values[reference]
            else:
                body[key] = value
        key = (discovery, json.dumps(body, sort_keys=True))
        if key not in cache:
            cache[key] = invoke(discovery, body)
        output, why = cache[key]
        if why:
            return None, f"input fixture absent ({field}): {why}"
        if isinstance(output, dict):
            items = discovery_rows(output, envelope)
        else:
            items = output
        if not isinstance(items, list) or not items:
            return None, f"input fixture absent ({field}): {discovery} returned no rows"
        first = items[0]
        if not isinstance(first, dict) or first.get(item_field) in (None, ""):
            return None, f"input fixture absent ({field}): no {item_field} on {discovery}'s first row"
        return first[item_field], ""

    return resolve


# The authors a governance output may not carry: a test identity is not a person behind a gate.
TEST_IDENTITY_AUTHORS = {"conveyor-e2e", "FR Test"}


def classify_output_gate(
    gate: str | None, resolved: bool | None, author: str | None
) -> tuple[str | None, str | None]:
    """The verdict a published output earns from its gate and its author.

    `(None, None)` means the caller keeps its own handling (no gate and no test author).
    `resolved` is None when the run carried no bearer and could not check the approval.
    """
    if author in TEST_IDENTITY_AUTHORS:
        return "FALSE", f"a test identity ({author}) authors a governance output"
    if gate is None:
        return None, None
    if resolved is None:
        return "UNPROVEN", "gate recorded; the run did not resolve it (no bearer)"
    if resolved:
        return "PROVEN", "the gate names a recorded approval"
    return "FALSE", f"the gate {gate} names no approval"


def approvals_list_body(cursor: str | None = None) -> dict:
    """The `approvals.list` input: `PageIn` is flattened into `ApprovalListIn`, so the page
    fields are top-level. A nested `{"page": …}` envelope is not in the action's schema.
    """
    body: dict = {"limit": 200}
    if cursor:
        body["cursor"] = cursor
    return body


def approval_ids(token: str, base: str, tenant: str | None) -> set[str] | None:
    """Every approval id `approvals.list` serves, or None when the run cannot see them all.

    Soundness over reach: a partial page set would report a recorded gate as FALSE, so any
    failed page or an exhausted page budget returns None and the rows stay UNPROVEN.
    """
    ids: set[str] = set()
    cursor: str | None = None
    for _ in range(50):  # 50 x 200 rows is far beyond the estate's approval population
        body = approvals_list_body(cursor)
        status, payload = http(
            "POST",
            f"{base}/api/actions/approvals.list/invocations",
            token,
            {"input": body},
            tenant=tenant,
        )
        if status != 200:
            return None
        try:
            document = json.loads(payload)
        except json.JSONDecodeError:
            return None
        data = document.get("data", document) if isinstance(document, dict) else None
        if not isinstance(data, dict):
            return None
        items = data.get("items")
        if not isinstance(items, list):
            return None
        ids.update(item["id"] for item in items if isinstance(item, dict) and item.get("id"))
        cursor = data.get("next_cursor")
        if not cursor:
            return ids
    return None


def jwt_expiry(token: str) -> dt.datetime | None:
    """The `exp` claim of a Keycloak access token, or None when it is opaque."""
    import base64

    parts = token.split(".")
    if len(parts) != 3:
        return None
    payload = parts[1] + "=" * (-len(parts[1]) % 4)
    try:
        claims = json.loads(base64.urlsafe_b64decode(payload))
    except (ValueError, json.JSONDecodeError):
        return None
    exp = claims.get("exp")
    return dt.datetime.fromtimestamp(exp, dt.timezone.utc) if isinstance(exp, int) else None


def probe_actions(
    ledger: dict, token: str, base: str, limit: int | None, tenant: str | None = None,
    workers: int = 6, domain: str | None = None, spec_document: dict | None = None,
) -> int:
    """Probe every read action with an input synthesised from its own schema.

    A row is `PROVEN` only on a 2xx whose envelope's `output` satisfies the action's declared
    output schema, and only with a receipt (command, exit, body hash, deployed revision,
    verifier). A 422 is a rejected input; a required field the probe cannot resolve is
    `input fixture absent (<field>)`. Writes, destructive and spend actions are not invoked: their
    round trip belongs to the scratch tenant (#2084) and stays `UNPROVEN` here.

    The sweep is concurrent because a Keycloak access token lives minutes: a serial 360-call
    sweep measured 2026-12-10 ran past its bearer's expiry and recorded 189 false 401s. The
    token's `exp` is checked up front; if it cannot outlive the sweep, the run refuses rather than
    recording the expiry as a finding.
    """
    if workers < 1:
        raise ClaimError("workers must be at least 1")
    status, payload, response_headers = http(
        "GET", f"{base}/api/actions", token, tenant=tenant, headers=True
    )
    if status != 200:
        raise ClaimError(f"the actions manifest answered {status}; no sweep is possible")
    document = json.loads(payload)
    manifest = {item["name"]: item for item in document.get("actions", [])}
    generated_at = str(document.get("generated_at") or "")
    revision = f"etag:{response_headers.get('etag', '')}; manifest:{generated_at}"
    rows = [row for row in ledger["rows"] if row["kind"] == "action"]
    if domain:
        rows = [row for row in rows if str(row["subject"]).startswith(f"{domain}.")]
    if limit is not None:
        rows = rows[:limit]
    reads = [row for row in rows if (manifest.get(row["subject"]) or {}).get("effect") == "read"]
    expiry = jwt_expiry(token)
    if expiry is not None:
        remaining = (expiry - dt.datetime.now(dt.timezone.utc)).total_seconds()
        # Each read costs a contract lookup, possibly a discovery, and its invocation.
        needed = max(90, len(reads) * 4 / workers)
        if remaining < needed:
            raise ClaimError(
                f"the bearer expires in {int(remaining)}s; the sweep needs about {int(needed)}s. "
                "Re-mint and rerun — a 401 from an expired token is not a finding."
            )

    resolve = make_resolver(token, base, tenant)

    def probe(row: dict) -> tuple[dict, str, str, dict, bytes]:
        name = row["subject"]
        item = manifest.get(name)
        if item is None:
            return row, "MISSING", (
                "the deployed manifest does not serve this action (declared at main; check the "
                "deploy lag before calling it broken)"
            ), {}, b""
        effect = item.get("effect")
        if effect != "read":
            return row, "UNPROVEN", (
                f"effect {effect}: this probe invokes reads; the scratch round trip is #2084"
            ), {"effect": effect}, b""
        view, why = (schemas_from_openapi(spec_document, name) if spec_document is not None else describe_action(token, base, tenant, name))
        if why:
            return row, "UNPROVEN", why, {"contract": why}, b""
        values: dict = {}
        input_body, missing = synth_input(view["input"], view["input"], name, values, resolve)
        if missing:
            return row, "UNPROVEN", missing, {"input": missing}, b""
        command = f"POST {base}/api/actions/{name}/invocations"
        code, body, headers = http(
            "POST",
            f"{base}/api/actions/{name}/invocations",
            token,
            {"input": input_body},
            timeout=30,
            tenant=tenant,
            headers=True,
        )
        request_id = headers.get("x-request-id", "") or headers.get("request-id", "")
        detail: dict = {
            "status": code,
            "command": command,
            "input": input_body,
            "request_id": request_id,
        }
        if 200 <= code < 300:
            document = envelope(body)
            if document is None:
                return row, "UNPROVEN", "2xx with a non-JSON body", detail, body
            detail["request_id"] = request_id or str(document.get("request_id") or "")
            ok, mismatch = conforms(document.get("output"), view["output"], view["output"])
            detail["conforms"] = ok
            if not ok:
                return row, "UNPROVEN", (
                    f"2xx body does not satisfy the output schema: {mismatch}"
                ), detail, body
            return row, "PROVEN", (
                "2xx with an output that satisfies the action's schema"
            ), detail, body
        marker = problem_type(body)
        if code == 0:
            verdict, reason = "UNPROVEN", "transport failure"
        elif code == 401:
            verdict, reason = "UNPROVEN", "bearer refused (401)"
        elif code == 403:
            if marker == "internal_action":
                # The dispatch boundary, not a grant gap: the action is broker-only.
                verdict, reason = "UNPROVEN", "broker-only internal action (403 internal_action)"
            elif marker == "action-upstream-unauthenticated":
                # An upstream provider refused the credential; no local grant fixes it (#2200).
                verdict, reason = "UNPROVEN", (
                    "upstream entitlement refusal (403 action-upstream-unauthenticated)"
                )
            else:
                verdict, reason = "UNPROVEN", "grant gap (403)"
        elif code in (400, 422):
            verdict, reason = "UNPROVEN", f"input rejected ({code}): {problem_reason(body)}"
        elif code == 404:
            # Two different 404s: a missing route answers with no problem body, while a handler
            # that cannot find the synthesised resource answers an RFC 9457 problem. The second
            # is a fixture gap, not a broken action (measured 2026-12-10: actions.describe 404s
            # for the probe's synthetic name and the old classifier called it a false claim).
            if problem_type(body):
                verdict, reason = "UNPROVEN", (
                    "input fixture absent (resource not found): the action answered 404 to the "
                    f"synthesised input ({problem_reason(body)})"
                )
            else:
                verdict, reason = "FALSE", "served in the manifest but the route is 404"
        elif code >= 500:
            if marker == "action-service-unconfigured":
                # A typed absence of a deployment credential or base URL: the action is served,
                # the refusal names what is missing, and no call was made. Honest absence, not a
                # server fault (measured 2026-12-10: billing.rollup, ops.ci_status).
                verdict, reason = "HONEST-EMPTY", (
                    f"typed not configured ({code} action-service-unconfigured)"
                )
            else:
                verdict, reason = "FALSE", f"server error ({code})"
        else:
            verdict, reason = "UNPROVEN", f"unclassified status {code}"
        return row, verdict, reason, detail, body

    import concurrent.futures

    failures = 0
    unauthorised = 0
    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        for row, verdict, reason, detail, body in pool.map(probe, rows):
            row["verdict"] = verdict
            row["reason"] = reason
            row["verified_by"] = "verify-claims --actions (read proof)"
            evidence: dict = {
                "probe_id": "read-proof",
                "recorded_at": iso_now(),
                "detail": detail,
            }
            if detail.get("command"):
                digest = hashlib.sha256(body or b"").hexdigest()
                evidence["sha256"] = digest
                evidence["receipt"] = {
                    "command": detail["command"],
                    "exit": detail.get("status", 0),
                    "output_sha256": digest,
                    "revision": revision,
                    "verified_by": "verify-claims --actions (read proof)",
                }
            row["evidence"] = evidence
            if verdict == "FALSE":
                failures += 1
            if detail.get("status") == 401:
                unauthorised += 1
    if unauthorised:
        raise ClaimError(
            f"{unauthorised} invocation(s) answered 401 invalid token; the bearer did not "
            "outlive the sweep. Nothing was written — re-mint and rerun."
        )
    return failures


def fetch(url: str) -> tuple[int, bytes]:
    request = urllib.request.Request(url)
    request.add_header("User-Agent", "conveyor-verify-claims/1")
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            return response.status, response.read()
    except urllib.error.HTTPError as error:
        return error.code, error.read()
    except (urllib.error.URLError, TimeoutError, OSError):
        return 0, b""


def probe_outputs(
    ledger: dict,
    base: str,
    limit: int | None,
    token: str | None = None,
    tenant: str | None = None,
) -> tuple[int, dict]:
    status, payload = fetch(f"{base}/design/docs/outputs.js")
    if status != 200:
        raise ClaimError(f"outputs index {base}/design/docs/outputs.js answered {status}")
    index = parse_outputs(payload.decode("utf-8", "replace"))
    if index is None:
        raise ClaimError("the live outputs index is the placeholder")
    by_id = {item["id"]: item for item in index.get("outputs", [])}
    rows = [row for row in ledger["rows"] if row["kind"] == "output"]
    if limit is not None:
        rows = rows[:limit]
    known_approvals = approval_ids(token, base, tenant) if token else None

    def page_of(path: str) -> tuple[int, bytes]:
        code, page = fetch(f"{base}/design/{path}")
        if code == 0:
            code, page = fetch(f"{base}/design/{path}")  # one retry on a transient read
        return code, page

    import concurrent.futures

    def probe(row: dict) -> tuple[dict, int, str, str, dict]:
        item = by_id.get(row["subject"])
        if item is None:
            return row, 404, "MISSING", "the live index does not publish this output", {}
        page_status, page = page_of(item["path"])
        text = html_text(page.decode("utf-8", "replace"))
        gate = (item.get("provenance") or {}).get("gate")
        skeleton = SKELETON in text
        detail = {
            "status": page_status,
            "gate": gate,
            "commit": (item.get("provenance") or {}).get("commit"),
            "author": item.get("author"),
            "skeleton": skeleton,
            "bytes": len(page),
            "sha256": hashlib.sha256(page).hexdigest(),
        }
        if page_status == 404:
            return row, page_status, "MISSING", "the page is not served", detail
        if page_status != 200:
            # A 5xx or a transport failure is the upstream's, not the claim's: the output is not
            # disproved by an outage, so it stays unproven with the status recorded.
            return row, page_status, "UNPROVEN", f"the page answered {page_status}; the claim is not disproved", detail
        resolved = None if known_approvals is None else gate in known_approvals
        detail["gate_resolved"] = resolved
        # A test-identity author or a gate that names no approval is a contradiction the row
        # carries; a gate that resolves to a recorded approval is the PROVEN evidence.
        verdict, reason = classify_output_gate(gate, resolved, item.get("author"))
        if verdict == "FALSE":
            return row, page_status, verdict, reason, detail
        if skeleton:
            return row, page_status, "UNPROVEN", (
                "the page still carries the template skeleton sentence"
            ), detail
        if verdict is not None:
            return row, page_status, verdict, reason, detail
        return row, page_status, "UNPROVEN", "published with no recorded gate", detail

    failures = 0
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
        for row, page_status, verdict, reason, detail in pool.map(probe, rows):
            row["verdict"] = verdict
            row["reason"] = reason
            row["verified_by"] = "verify-claims --outputs"
            row["evidence"] = {
                "probe_id": "outputs-live",
                "recorded_at": iso_now(),
                "detail": detail,
            }
            if verdict in ("MISSING", "FALSE"):
                failures += 1
    return failures, {"outputs": len(index.get("outputs", [])), "probed": len(rows)}


def sha256_text(text: str) -> str:
    return hashlib.sha256(text.encode()).hexdigest()


def run(cmd: list[str], cwd: pathlib.Path, timeout: int = 300, env: dict | None = None) -> tuple[int, str]:
    import os
    import subprocess

    merged = {**os.environ, **(env or {})}
    try:
        proc = subprocess.run(
            cmd, cwd=cwd, capture_output=True, text=True, timeout=timeout, env=merged
        )
    except (OSError, subprocess.TimeoutExpired) as error:
        return 1, str(error)
    return proc.returncode, proc.stdout + proc.stderr


def mutate_check_outputs(root: pathlib.Path) -> tuple[int, int, str]:
    """A scratch copy where the index names one page: remove the page and the check must fail."""
    import shutil
    import tempfile

    with tempfile.TemporaryDirectory() as tmp:
        base = pathlib.Path(tmp) / "docs" / "design"
        (base / "scripts").mkdir(parents=True)
        (base / "docs").mkdir(parents=True)
        shutil.copy2(root / "docs" / "design" / "scripts" / "check-outputs.cjs", base / "scripts")
        index = {"outputs": [{"id": "x", "path": "docs/output-x.html"}], "schema": "design-outputs/v1"}
        (base / "docs" / "outputs.js").write_text(
            "window.CONVEYOR_OUTPUTS = " + json.dumps(index) + ";\n", encoding="utf-8"
        )
        page = base / "docs" / "output-x.html"
        page.write_text("<!doctype html><title>x</title>\n", encoding="utf-8")
        before, _ = run(["node", "scripts/check-outputs.cjs"], base)
        page.unlink()
        after, output = run(["node", "scripts/check-outputs.cjs"], base)
        return before, after, output


def probe_instruments(ledger: dict, root: pathlib.Path) -> int:
    failures = 0
    for row in ledger["rows"]:
        if row["kind"] != "instrument":
            continue
        path = next(path for name, path in INSTRUMENTS if name == row["subject"])
        self_exit, self_out = run(["node", path, "--self-test"], root)
        detail: dict = {"self_test_exit": self_exit}
        transcript = self_out
        verdict = "PROVEN" if self_exit == 0 else "FALSE"
        reason = "self-test green" if self_exit == 0 else "the self-test is red"
        if row["subject"] == "check-outputs":
            before, after, output = mutate_check_outputs(root)
            detail.update({"fixture_exit": before, "mutated_exit": after})
            transcript += output
            if before != 0 or after == 0:
                verdict = "FALSE"
                reason = "the check does not refuse a page removed from its index"
            else:
                reason = "self-test green; a removed page is refused"
        row["verdict"] = verdict
        row["reason"] = reason
        row["verified_by"] = "verify-claims --instruments"
        row["evidence"] = {
            "probe_id": "instruments",
            "sha256": sha256_text(transcript),
            "recorded_at": iso_now(),
            "detail": detail,
        }
        if verdict == "FALSE":
            failures += 1
    return failures


def project_receipt_problem(
    receipt: object, key: str, now: dt.datetime, window: int
) -> str | None:
    """Why a project's acceptance receipt does not prove the project, or None when it does.

    Pure, so the self-test and the ledger's own tests drive it with fixtures. The receipt is
    `scripts/verify-project.py`'s `project-acceptance/v1` document: the manifest's checks, their
    results and the snapshot they ran against.
    """
    if not isinstance(receipt, dict):
        return "the acceptance receipt is not a JSON object"
    named = receipt.get("project")
    if named and named != key:
        return f"the receipt names project {named!r}, not {key!r}"
    verdict = receipt.get("verdict")
    if verdict != "green":
        failures = receipt.get("failures") or []
        first = str(failures[0]) if failures else "no failure text recorded"
        return f"the acceptance receipt is {verdict or 'without a verdict'}: {first}"
    checks = receipt.get("checks") or []
    if not checks:
        return "the receipt records no check; a green verdict with no check is not a probe"
    not_passed = [
        str((check or {}).get("id") or "?")
        for check in checks
        if str((check or {}).get("result")) != "pass"
    ]
    if not_passed:
        return (
            f"the receipt is green but {len(not_passed)} check(s) did not pass: "
            + ", ".join(not_passed[:3])
        )
    generated = parse_time(receipt.get("generated_at"))
    if generated is None:
        return "the receipt carries no valid generated_at; the probe time is unknown"
    age = (now - generated).days
    if age > window:
        return f"the acceptance receipt is {age} days old (window {window}); re-probe"
    return None


def probe_projects(ledger: dict, root: pathlib.Path, now: dt.datetime | None = None) -> int:
    """Read each project's committed acceptance receipt; the receipt is the project's probe.

    `docs/evidence/rework/<KEY>.json` is written by `scripts/verify-project.py` when the project's
    acceptance manifest runs. A green receipt whose every check passed and whose `generated_at`
    is inside the ledger's window proves the project. `recorded_at` is that probe time, never
    the time this reader ran: a 2026-11-29 receipt read on 2026-12-10 is eleven days old, not
    zero, and must age out of the thirty-day window on its own date. A red, absent, malformed or
    expired receipt is `UNPROVEN` with the reason it fails. Nothing here re-runs the harness or
    invents a run: the executor reads what the harness committed.
    """
    now = now or dt.datetime.now(dt.timezone.utc)
    window = int(ledger.get("evidence_window_days", EVIDENCE_WINDOW_DAYS))
    unproven = 0
    for row in ledger["rows"]:
        if row.get("kind") != "project":
            continue
        # A document-only project is HONEST-EMPTY by the lane's own rule (#2167, PROJ.2): its
        # plan declares no executable acceptance, so a committed rework receipt is not a witness
        # to an acceptance the plan never declared. `build()` owns the transition out of this
        # verdict — when a plan now declares a command, the probe is the one that proves it.
        if row.get("verdict") == "HONEST-EMPTY":
            continue
        key = row.get("subject") or row["id"].split(":", 1)[1]
        relative = pathlib.PurePosixPath("docs", "evidence", "rework", f"{key}.json")
        receipt_path = root / relative
        row["verified_by"] = "verify-project.py (acceptance manifest)"
        row["remediation_issue"] = None
        # One provenance per row: the committed receipt is the executed witness, so the
        # CI-run receipt/execution record (#2167) is cleared when the probe writes its evidence.
        row.pop("receipt", None)
        row.pop("execution", None)
        if not receipt_path.exists():
            row["verdict"] = "UNPROVEN"
            row["reason"] = f"no acceptance receipt at {relative}"
            row["evidence"] = None
            unproven += 1
            continue
        try:
            receipt = json.loads(read(receipt_path))
        except (json.JSONDecodeError, OSError, UnicodeDecodeError) as error:
            row["verdict"] = "UNPROVEN"
            row["reason"] = f"the acceptance receipt is unreadable: {error}"
            row["evidence"] = None
            unproven += 1
            continue
        checks = receipt.get("checks") if isinstance(receipt, dict) else []
        evidence = {
            "probe_id": "projects",
            "sha256": sha256_file(receipt_path),
            "recorded_at": None,
            "file": str(relative),
            "detail": {
                "schema": receipt.get("schema") if isinstance(receipt, dict) else None,
                "snapshot_sha": (
                    (receipt.get("snapshot") or {}).get("git_sha")
                    if isinstance(receipt, dict)
                    else None
                ),
                "checks": len(checks or []),
            },
        }
        row["evidence"] = evidence
        problem = project_receipt_problem(receipt, key, now, window)
        if problem is not None:
            row["verdict"] = "UNPROVEN"
            row["reason"] = problem
            unproven += 1
            continue
        generated = parse_time(receipt.get("generated_at"))
        evidence["recorded_at"] = generated.isoformat()
        row["verdict"] = "PROVEN"
        row["reason"] = (
            f"acceptance receipt green: {len(checks)} checks passed; "
            f"probed {generated.isoformat()}"
        )
    return unproven


def probe_screens(
    ledger: dict,
    root: pathlib.Path,
    base: str,
    password_file: pathlib.Path,
    out: pathlib.Path,
    username: str = "conveyor-approver",
    only: list[str] | None = None,
) -> int:
    """Run the signed-in browser probe and record one row per screen from its evidence.

    The probe signs in as the designated approver (the password is read from `password_file` by
    the script, never printed), visits each screen, exercises its safe controls and writes
    `screens.json`. A screen is PROVEN only with either an exercised control that produced a
    successful API call, or a visible published-snapshot declaration; a load-time API read with no
    control exercised and no declared snapshot is UNPROVEN, rows rendered with no API read, no
    exercised control and no snapshot are FALSE, and an empty screen is UNPROVEN.
    """
    rows = [row for row in ledger["rows"] if row["kind"] == "screen"]
    if only:
        wanted = set(only)
        rows = [row for row in rows if row["subject"] in wanted]
    if not rows:
        return 0
    out.mkdir(parents=True, exist_ok=True)
    env = {
        "BASE": base,
        "USERNAME": username,
        "PASSWORD_FILE": str(password_file),
        "SCREENS": ",".join(row["subject"] for row in rows),
        "OUT": str(out),
    }
    code, log = run(["node", "docs/design/scripts/claim-screens.cjs"], root, timeout=900, env=env)
    evidence_file = out / "screens.json"
    if not evidence_file.exists():
        raise ClaimError(f"the screen probe wrote no evidence (exit {code}): {log[-400:]}")
    evidence = json.loads(read(evidence_file))
    return record_screens(ledger, evidence, evidence_file, only={row["subject"] for row in rows})


def record_screens(
    ledger: dict, evidence: dict, evidence_file: pathlib.Path, only: set[str] | None = None
) -> int:
    """Turn one probe's evidence into ledger rows. Pure enough to re-record without a browser."""
    by_key = {item["key"]: item for item in evidence.get("screens", [])}
    rows = [row for row in ledger["rows"] if row["kind"] == "screen"]
    if only:
        rows = [row for row in rows if row["subject"] in only]
    failures = 0
    for row in rows:
        screen = by_key.get(row["subject"])
        detail = screen or {}
        controls = detail.get("controls_exercised") if isinstance(detail, dict) else None
        controls = controls if isinstance(controls, dict) else {}
        controls_count = controls.get("count", 0) or 0
        controls_api = controls.get("api_ok", 0) or 0
        controls_failures = controls.get("failures") or []
        snapshot_declared = bool(screen.get("snapshot_declared")) if screen else False
        row["verified_by"] = "claim-screens.cjs (signed-in browser)"
        row["evidence"] = {
            "probe_id": "screens",
            "sha256": sha256_file(evidence_file),
            "recorded_at": iso_now(),
            "detail": {
                **detail,
                "signed_in": evidence.get("signed_in"),
            },
        }
        if not evidence.get("signed_in"):
            row["verdict"] = "UNPROVEN"
            row["reason"] = "the probe did not reach a signed-in console"
        elif screen is None:
            row["verdict"] = "UNPROVEN"
            row["reason"] = "the probe produced no record for this screen"
        elif snapshot_declared:
            row["verdict"] = "PROVEN"
            row["reason"] = "signed in; the page declares its source as a published snapshot"
        elif controls_api > 0 and not controls_failures:
            row["verdict"] = "PROVEN"
            row["reason"] = (
                f"signed in; {controls_count} control(s) exercised, {controls_api} successful "
                "API call(s)"
            )
        elif screen.get("api_ok", 0) > 0:
            row["verdict"] = "UNPROVEN"
            row["reason"] = (
                "signed in; loaded by API read but no control was exercised and the page "
                "declares no published snapshot"
            )
        elif screen.get("rows", 0) > 0 and screen.get("snapshot_present"):
            # The pack renders the published snapshot without an API call; the rows are the
            # record's, but the screen is not proven to read live and declares no snapshot source.
            row["verdict"] = "UNPROVEN"
            row["reason"] = (
                "signed in; rows render from the published snapshot, not from a live API read"
            )
        elif screen.get("rows", 0) > 0:
            row["verdict"] = "FALSE"
            row["reason"] = (
                f"rendered {screen['rows']} row(s) with no API read, no exercised control and "
                "no published snapshot: the data is not the record"
            )
            failures += 1
        else:
            row["verdict"] = "UNPROVEN"
            row["reason"] = (
                "signed in; no API read, no exercised control and no published snapshot; the "
                "surface may read on interaction, which this pass did not observe"
            )
    return failures


# --------------------------------------------------------------------------- recording


def evidence_time(evidence: pathlib.Path | None, recorded_at: str | None) -> str:
    """When the observation was made: the flag, the evidence's own generated_at, else now.

    A recorded claim is not a fresh probe. Stamping record time let a 2026-11-29 receipt recorded
    on 2026-12-10 buy thirty days of proof from an eleven-day-old snapshot; the window measures
    when the probe ran. `--recorded-at` is for evidence that carries no timestamp of its own.
    """
    if recorded_at:
        at = parse_time(recorded_at)
        if at is None:
            raise ClaimError(f"--recorded-at {recorded_at!r} is not an ISO timestamp")
        return at.isoformat()
    if evidence is not None:
        try:
            document = json.loads(read(evidence))
        except (json.JSONDecodeError, OSError, UnicodeDecodeError):
            document = None
        if isinstance(document, dict):
            at = parse_time(document.get("generated_at"))
            if at is not None:
                return at.isoformat()
    return iso_now()


def record(ledger: dict, subject: str, verdict: str, evidence: pathlib.Path | None,
           verified_by: str, reason: str, remediation: str | None,
           recorded_at: str | None = None,
           command: str = "", exit_code: int | None = None, revision: str = "") -> dict:
    row = next((item for item in ledger["rows"] if item["id"] == subject), None)
    if row is None:
        raise ClaimError(f"{subject}: no such claim in the ledger")
    if verdict not in VERDICTS:
        raise ClaimError(f"{subject}: unknown verdict {verdict!r}")
    if evidence is not None and not evidence.exists():
        raise ClaimError(f"{subject}: evidence file {evidence} does not exist")
    if verdict == "PROVEN" and row.get("kind") == "action":
        # A read action is proven only by the sweep, which observes the 2xx, checks the output
        # schema and writes the receipt. A hand-recorded PROVEN would be the instrument
        # certifying itself; it is refused outright (measured 2026-12-10 by a fresh audit).
        raise ClaimError(
            f"{subject}: a read action is proven only by --actions --live; --record cannot prove one"
        )
    row["verdict"] = verdict
    row["reason"] = reason
    row["verified_by"] = verified_by
    row["remediation_issue"] = remediation
    row["evidence"] = {
        "probe_id": subject,
        "sha256": sha256_file(evidence) if evidence is not None else None,
        "recorded_at": evidence_time(evidence, recorded_at),
        "file": str(evidence) if evidence is not None else None,
    }
    return row


# --------------------------------------------------------------------------- fixture rules


def self_test() -> None:
    """The ledger rules on fixtures: no files, no network, no clock."""
    now = dt.datetime(2026, 12, 10, tzinfo=dt.timezone.utc)
    good = {
        "id": "screen:a",
        "kind": "screen",
        "verdict": "PROVEN",
        "verified_by": "browser-tester",
        "evidence": {"sha256": "0" * 64, "recorded_at": "2026-12-09T10:00:00+00:00"},
        "reason": "",
    }
    ledger = {"schema": SCHEMA, "evidence_window_days": 30, "rows": [good]}
    assert check_rows(ledger, staleness=True, now=now) == [], check_rows(ledger, staleness=True, now=now)

    bare = {**good, "evidence": None}
    assert any("sha256" in failure for failure in check_rows({"schema": SCHEMA, "rows": [bare]}, staleness=False, now=now))

    no_verifier = {**good, "verified_by": ""}
    assert any("verifier" in failure for failure in check_rows({"schema": SCHEMA, "rows": [no_verifier]}, staleness=False, now=now))

    false_row = {"id": "action:x", "kind": "action", "verdict": "FALSE", "reason": "500"}
    assert any("remediation" in failure for failure in check_rows({"schema": SCHEMA, "rows": [false_row]}, staleness=False, now=now))
    false_row["remediation_issue"] = "#1"
    assert check_rows({"schema": SCHEMA, "rows": [false_row]}, staleness=False, now=now) == []

    unknown = {"id": "screen:b", "kind": "screen", "verdict": "MAYBE"}
    assert any("unknown verdict" in failure for failure in check_rows({"schema": SCHEMA, "rows": [unknown]}, staleness=False, now=now))

    stale = {**good, "evidence": {"sha256": "0" * 64, "recorded_at": "2026-11-01T10:00:00+00:00"}}
    assert any("re-probe" in failure for failure in check_rows({"schema": SCHEMA, "rows": [stale]}, staleness=True, now=now))
    assert check_rows({"schema": SCHEMA, "rows": [stale]}, staleness=False, now=now) == []

    missing = require_claims({"rows": [{"id": "screen:a"}]}, [{"id": "screen:a"}, {"id": "screen:b"}])
    assert missing == ["screen:b: claim source is not in the ledger"], missing

    command = "cargo test -p conveyor-api --test meetings_authoring a_case"
    assert verify_targets(f"  `Verify:` `{command}`\n") == [command]
    assert verify_targets("Verify: `crates/actions/tests/registry.rs` (to update)\n") == [
        "crates/actions/tests/registry.rs"
    ]
    assert verify_targets("each with a BDD `Verify:`; dependencies as in §8\n") == []
    assert verify_targets("| Acceptance | a BDD scenario with a `Verify:` command |\n") == []
    assert verify_targets("`Verify:` the read-back under `docs/evidence/t19f/`\n") == []
    section = "## 12. Delivery plan\n| **T0** | slice | the gate |\n## 13. Next\n"
    assert plan_section(section, "12") == "## 12. Delivery plan\n| **T0** | slice | the gate |"
    assert plan_section(section, "99") is None
    assert gate_of("| **T0** | slice | the gate |\n", "T0") == "the gate"
    assert gate_of("**Gate (SPEC §8 S2):** login works.\n", "S02") == "login works."
    absent = plan_acceptance(
        "## 1. Objective\n**Gate (SPEC §8 S2):** login works.\n", "plan.md", "S02", "Skeleton"
    )
    assert absent["targets"] == [] and "login works" in absent["reason"] and "Skeleton" in absent["reason"]

    gate = (
        "## 7. Gate\n\n```bash\nset -euo pipefail\nsource ~/.cargo/env\n"
        "cargo fmt --check\ncargo test --workspace \\\n  --locked\n```\n## 8. Traps\n"
    )
    assert gate_targets(gate) == ["cargo fmt --check", "cargo test --workspace --locked"]
    assert gate_targets("## 7. Gate\n\nno block\n") == []
    assert gate_targets("## 6. Build order\n```bash\ncargo test\n```\n") == []
    acceptance = plan_acceptance(gate, "plan.md", "S02", "Skeleton")
    assert acceptance["targets"] == ["cargo fmt --check", "cargo test --workspace --locked"]
    receipt = project_receipt("cargo test --workspace (declared in plan.md)")
    assert receipt["state"] == "NOT-RUN" and receipt["exit"] is None, receipt
    assert receipt["command"].startswith("cargo test"), receipt
    run = project_receipt(
        "cargo test --workspace (declared in plan.md)",
        exit_code=0,
        run_id="123",
        revision="abc",
        conclusion="success",
        recorded_at="2026-12-10T00:00:00+00:00",
    )
    assert run["state"] == "RUN" and run["exit"] == 0 and run["run_id"] == "123", run
    assert run["conclusion"] == "success" and run["revision"] == "abc", run
    failed = project_receipt(
        "cargo test --workspace (declared in plan.md)",
        exit_code=1,
        run_id="123",
        revision="abc",
        conclusion="failure",
        recorded_at="2026-12-10T00:00:00+00:00",
        executed=True,
        reason="cargo test --workspace exited 1",
    )
    assert failed["state"] == "FAILED" and failed["exit"] == 1 and failed["reason"], failed

    assert executed_probe("cargo test --workspace; cargo clippy --workspace --all-targets -- -D warnings")
    assert executed_probe("cargo test -p conveyor-api --test golden_path  # a comment (declared in x)")
    assert not executed_probe("cargo test --workspace && docker compose up -d db")
    assert not executed_probe("docker compose up -d db && cargo run -p conveyor-server -- migrate --dev-seed")
    assert not executed_probe("crates/actions/tests/registry.rs; crates/produce/tests/manifest.rs")
    assert not executed_probe("cargo run -q -p conveyor-server -- --print-openapi --check-lock")
    assert not executed_probe('test "$(psql "$DATABASE_URL" -tAc "select 1")" = "t"')

    assert classify(422, b"") == ("UNPROVEN", "schema gate only (422)")
    assert classify(403, b"") == ("UNPROVEN", "grant gap (403)")
    assert classify(403, b'{"type":"internal_action"}') == (
        "UNPROVEN", "broker-only internal action (403 internal_action)")
    assert classify(403, b'{"type":"action-upstream-unauthenticated"}') == (
        "UNPROVEN", "upstream entitlement refusal (403 action-upstream-unauthenticated)")
    assert classify(403, b'{"type":"action-upstream-unauthenticated","status":403}')[1].startswith(
        "upstream entitlement refusal")
    assert classify(403, b'{"type":"other_denied"}') == ("UNPROVEN", "grant gap (403)")
    assert classify(503, b'{"type":"action-service-unconfigured"}')[0] == "HONEST-EMPTY"
    assert classify(503, b"")[0] == "FALSE"
    assert classify(500, b"")[0] == "FALSE"
    assert classify(404, b"")[0] == "FALSE"
    assert problem_type(b'{"type":"resource_not_found"}') == "resource_not_found"
    assert problem_type(b"not json") == ""
    assert classify(503, b'{"type":"action-service-unconfigured"}')[0] == "HONEST-EMPTY"
    assert classify(503, b"")[0] == "FALSE"
    assert classify(403, b'{"type":"internal_action"}')[0] == "UNPROVEN"
    assert classify(404, b'{"type":"resource_not_found"}')[0] == "UNPROVEN"
    assert classify(404, b"")[0] == "FALSE"
    # A hand-recorded PROVEN read is refused outright: the sweep is the only proof.
    hand_row = {
        "id": "action:y", "kind": "action", "verdict": "UNPROVEN",
        "reason": "no probe recorded", "evidence": None, "verified_by": None,
        "remediation_issue": None,
    }
    try:
        record({"rows": [hand_row]}, "action:y", "PROVEN", None, "hand", "", None)
    except ClaimError:
        pass
    else:
        raise AssertionError("record() accepted a hand-written PROVEN read")
    literal, missing = synth_field(
        {"type": "string"}, {"type": "string"}, "actions.describe", "name", {},
        lambda action, field, values: (None, f"no fixture ({field})"),
    )
    assert literal == "actions.list" and missing == "", (literal, missing)
    assert classify(0, b"")[0] == "UNPROVEN"
    assert classify(200, b'{"data": []}')[0] == "HONEST-EMPTY"
    assert classify(200, b'{"data": [1, 2]}')[1] == "200 with 2 rows"

    # #2143 — the read proof. A receipt cannot be typed, the envelope is not the output, and an
    # input comes from the action's own schema.
    proven_action = {
        "id": "action:x",
        "kind": "action",
        "verdict": "PROVEN",
        "verified_by": "fresh-verifier",
        "evidence": {
            "sha256": "0" * 64,
            "recorded_at": "2026-12-09T10:00:00+00:00",
            "detail": {"conforms": True, "effect": "read", "status": 200},
            "receipt": {
                "command": "POST /api/actions/x/invocations",
                "exit": 200,
                "output_sha256": "0" * 64,
                "revision": "etag:e; manifest:2026-12-09T09:00:00Z",
                "verified_by": "fresh-verifier",
            },
        },
        "reason": "",
    }
    assert check_rows({"schema": SCHEMA, "rows": [proven_action]}, staleness=False, now=now) == []
    no_conforms = json.loads(json.dumps(proven_action))
    no_conforms["evidence"]["detail"].pop("conforms")
    assert any(
        "conformance" in failure
        for failure in check_rows({"schema": SCHEMA, "rows": [no_conforms]}, staleness=False, now=now)
    ), "a PROVEN action without the schema check was accepted"
    no_receipt = json.loads(json.dumps(proven_action))
    del no_receipt["evidence"]["receipt"]
    assert any(
        "receipt" in failure
        for failure in check_rows({"schema": SCHEMA, "rows": [no_receipt]}, staleness=False, now=now)
    )
    bad_hash = json.loads(json.dumps(proven_action))
    bad_hash["evidence"]["receipt"]["output_sha256"] = "f" * 64
    assert any(
        "does not match" in failure
        for failure in check_rows({"schema": SCHEMA, "rows": [bad_hash]}, staleness=False, now=now)
    )
    bad_exit = json.loads(json.dumps(proven_action))
    bad_exit["evidence"]["receipt"]["exit"] = 422
    assert any(
        "not 2xx" in failure
        for failure in check_rows({"schema": SCHEMA, "rows": [bad_exit]}, staleness=False, now=now)
    )
    stale_receipt = json.loads(json.dumps(proven_action))
    stale_receipt["evidence"]["receipt"]["revision"] = ""
    assert any(
        "no revision" in failure
        for failure in check_rows({"schema": SCHEMA, "rows": [stale_receipt]}, staleness=False, now=now)
    )

    document = envelope(b'{"output": {"items": []}, "request_id": "r", "duration_ms": 1}')
    assert document is not None and document["output"] == {"items": []}, document
    assert envelope(b'{"items": []}')["output"] == {"items": []}
    assert envelope(b"// placeholder") is None
    # A discovery page's rows: bare array wins; a named key and a dotted path both resolve.
    assert discovery_rows([{"id": "a"}]) == [{"id": "a"}]
    assert discovery_rows({"items": [1]}) == [1]
    assert discovery_rows({"bindings": [2]}, "bindings") == [2]
    assert discovery_rows({"data": {"rows": [3]}}, "data.rows") == [3]
    assert discovery_rows({"items": [1]}, "bindings") is None
    assert discovery_rows({"bindings": [2]}, "items") is None

    page_schema = {
        "type": "object",
        "required": ["items"],
        "properties": {
            "items": {
                "type": "array",
                "items": {
                    "type": "object",
                    "required": ["id"],
                    "properties": {"id": {"type": "string"}},
                },
            }
        },
    }
    assert conforms({"items": [{"id": "a"}]}, page_schema, page_schema) == (True, "")
    assert not conforms({"items": "nope"}, page_schema, page_schema)[0]
    assert not conforms({}, page_schema, page_schema)[0]
    ref_root = {
        "$defs": {
            "Item": {
                "type": "object",
                "required": ["id"],
                "properties": {"id": {"type": "string"}},
            }
        },
        "type": "array",
        "items": {"$ref": "#/$defs/Item"},
    }
    assert conforms([{"id": "a"}], ref_root, ref_root) == (True, "")
    assert not conforms([{"id": 1}], ref_root, ref_root)[0]

    input_schema = {
        "type": "object",
        "required": ["name", "project_id"],
        "properties": {
            "name": {"type": "string"},
            "project_id": {"type": "string", "format": "uuid"},
        },
    }

    def resolves(action, field, values):
        if field == "project_id":
            return "00000000-0000-0000-0000-000000000001", ""
        return None, f"input fixture absent ({field})"

    value, missing = synth_input(input_schema, input_schema, "x.y", {}, resolves)
    assert value == {
        "name": "verify-claims",
        "project_id": "00000000-0000-0000-0000-000000000001",
    }, (value, missing)
    assert missing == ""
    value, missing = synth_input(
        input_schema, input_schema, "x.y", {},
        lambda action, field, values: (None, f"input fixture absent ({field})"),
    )
    assert value == {} and missing.startswith("input fixture absent (project_id)"), (value, missing)

    spec = {
        "paths": {
            "/api/actions/x.y/invocations": {
                "post": {
                    "requestBody": {
                        "content": {"application/json": {"schema": {"properties": {"input": input_schema}}}}
                    },
                    "responses": {
                        "200": {
                            "content": {
                                "application/json": {
                                    "schema": {"properties": {"output": page_schema}}
                                }
                            }
                        }
                    },
                }
            }
        }
    }
    view, why = schemas_from_openapi(spec, "x.y")
    assert view is not None and view["input"] == input_schema, (view, why)
    assert view["output"] == page_schema, view
    missing_spec, why = schemas_from_openapi({"paths": {}}, "x.y")
    assert missing_spec is None and "input schema" in why, (missing_spec, why)

    index = parse_outputs('window.CONVEYOR_OUTPUTS = {"outputs":[{"id":"1","category":"closure-review"}]};')
    assert index["outputs"][0]["id"] == "1", index
    assert parse_outputs("// placeholder\n") is None

    assert classify_output_gate("ap-1", True, "georgiedekker") == (
        "PROVEN",
        "the gate names a recorded approval",
    )
    gate_verdict, gate_reason = classify_output_gate("ap-x", False, "georgiedekker")
    assert gate_verdict == "FALSE", gate_verdict
    assert "ap-x" in gate_reason and "names no approval" in gate_reason, gate_reason
    author_verdict, author_reason = classify_output_gate("ap-1", True, "conveyor-e2e")
    assert author_verdict == "FALSE" and "test identity" in author_reason, author_reason
    assert classify_output_gate(None, None, "georgiedekker") == (None, None)
    assert classify_output_gate("ap-1", None, "georgiedekker")[0] == "UNPROVEN"

    # `approvals.list` flattens PageIn (crates/actions/src/control/views.rs): the first page's
    # input is exactly {"limit": 200} and the next page carries `cursor` at the same level. A
    # nested {"page": …} envelope is not in the schema, so the call ignores paging and the gates
    # never resolve — every recorded gate would read UNPROVEN and the FALSE contradiction never
    # fires. Assert the exact flat shape the client sends.
    assert approvals_list_body() == {"limit": 200}, approvals_list_body()
    assert approvals_list_body("cursor-2") == {"limit": 200, "cursor": "cursor-2"}, approvals_list_body("cursor-2")
    # The project receipt rule: a green receipt inside the window proves; red, checkless,
    # mismatched and expired receipts are refused with their own reason.
    green_receipt = {
        "schema": "project-acceptance/v1",
        "project": "X",
        "gate": "the fixture gate",
        "generated_at": "2026-12-09T10:00:00+00:00",
        "snapshot": {"git_sha": "0" * 40},
        "checks": [{"id": "X-project", "result": "pass"}],
        "failures": [],
        "verdict": "green",
    }
    assert project_receipt_problem(green_receipt, "X", now, 30) is None
    red = {**green_receipt, "verdict": "red", "failures": ["X-project (P0): boom"]}
    assert "red" in (project_receipt_problem(red, "X", now, 30) or "")
    assert "boom" in (project_receipt_problem(red, "X", now, 30) or "")
    expired = {**green_receipt, "generated_at": "2026-11-01T10:00:00+00:00"}
    assert "re-probe" in (project_receipt_problem(expired, "X", now, 30) or "")
    checkless = {**green_receipt, "checks": []}
    assert "no check" in (project_receipt_problem(checkless, "X", now, 30) or "")
    assert "names project" in (
        project_receipt_problem({**green_receipt, "project": "Y"}, "X", now, 30) or ""
    )
    assert parse_time("2026-12-09T10:00:00Z") == dt.datetime(
        2026, 12, 9, 10, tzinfo=dt.timezone.utc
    )
    print(
        "verify-claims: self-test OK — verdict rules, staleness, evidence, the Tier-A classes, "
        "the output gate rules, the approvals page envelope, the project receipt, receipts, "
        "schema conformance and schema-synthesised input"
    )


# --------------------------------------------------------------------------- CLI


def load_ledger() -> dict:
    if not LEDGER.exists():
        raise ClaimError(f"{LEDGER.relative_to(ROOT)} does not exist; run --build first")
    return json.loads(read(LEDGER))


def write_ledger(ledger: dict) -> None:
    """One row per line: two agents recording different claims never conflict in a merge."""
    rows = sorted(ledger["rows"], key=lambda row: row["id"])
    header = {
        key: ledger[key]
        for key in ("version", "schema", "evidence_window_days")
        if key in ledger
    }
    lines = ["{"]
    for key, value in header.items():
        lines.append(f"  {json.dumps(key)}: {json.dumps(value)},")
    lines.append('  "rows": [')
    for index, row in enumerate(rows):
        suffix = "," if index < len(rows) - 1 else ""
        lines.append(f"    {json.dumps(row, sort_keys=True, separators=(',', ':'))}{suffix}")
    lines.append("  ]")
    lines.append("}")
    LEDGER.parent.mkdir(parents=True, exist_ok=True)
    LEDGER.write_text("\n".join(lines) + "\n", encoding="utf-8")


def run_facts(run_id: str) -> dict:
    """The named CI run's own facts — one gh read, no guessing."""
    try:
        result = subprocess.run(
            ["gh", "run", "view", run_id, "--json", "databaseId,conclusion,headSha"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
    except FileNotFoundError:
        raise ClaimError("gh is not installed; the receipt needs the run's own facts")
    if result.returncode != 0:
        raise ClaimError(f"cannot read run {run_id}: {(result.stderr or result.stdout).strip()}")
    try:
        facts = json.loads(result.stdout)
    except json.JSONDecodeError:
        raise ClaimError(f"run {run_id}: gh returned no JSON")
    if not facts.get("databaseId") or not facts.get("conclusion"):
        raise ClaimError(f"run {run_id}: the run carries no id or conclusion")
    return facts


def command_bearing(row: dict) -> bool:
    """A project row whose probe carries its plan's executable acceptance."""
    probe = row.get("probe") or ""
    return (
        row.get("kind") == "project"
        and row.get("verdict") != "HONEST-EMPTY"
        and bool(probe)
        and not probe.startswith("no ")
    )


EXECUTED_BASIS = "the ci run's workspace test/clippy steps"
NOT_EXECUTED_REASON = "not executed by the named CI run; the run is the programme verdict only"
EXECUTED_COMMAND = re.compile(r"^(?:cargo (?:test|clippy|fmt)\b|scripts/ci/|python3 scripts/ci/)")


def executed_probe(probe: str) -> bool:
    """Every declared command is an invocation the CI run's own steps execute.

    The checks-shard jobs run `cargo nextest` over the whole workspace, so every workspace test
    binary and its tests run; the lint job runs `cargo fmt --all -- --check` and
    `cargo clippy --all-targets --locked -- -D warnings`. Anything else — a dev stack, a
    migration, psql, curl, playwright, node, an inline shell — is not executed by that run, and
    a receipt must never claim it was. `&&` is split too, so a whitelisted head cannot hide a
    tail the run did not execute.
    """
    declared = probe.partition(" (declared in ")[0]
    commands = [part.strip() for part in re.split(r";|&&", declared) if part.strip()]
    return bool(commands) and all(EXECUTED_COMMAND.match(command) for command in commands)


def record_receipts(ledger: dict, run_id: str | None, revision: str | None) -> list[dict]:
    """P2: every command-bearing project row carries the named run's receipt.

    The run on the merge commit is the receipt (issue #2167, open question 1): its conclusion,
    head sha and id are recorded against each declared command. A run that is not green, or a
    command-bearing project with no resolvable plan path, refuses before anything is written.
    """
    if not run_id:
        raise ClaimError("--receipts needs --run-id: the CI run on the merge commit is the receipt")
    facts = run_facts(run_id)
    if facts["conclusion"] != "success":
        raise ClaimError(f"run {run_id} concluded {facts['conclusion']!r}; a receipt needs a green run")
    recorded_revision = revision or facts.get("headSha")
    if not recorded_revision:
        raise ClaimError(f"run {run_id} reports no head sha; pass --revision")
    recorded_at = iso_now()
    receipted: list[dict] = []
    for row in ledger.get("rows", []):
        if row.get("kind") != "project":
            continue
        if row.get("verdict") == "HONEST-EMPTY":
            # HONEST-EMPTY rows get no receipt and no execution record, even when an older build
            # left one behind.
            row.pop("receipt", None)
            row.pop("execution", None)
            continue
        if not command_bearing(row):
            continue
        plan = (row.get("plan") or "").partition("#")[0]
        if not plan or not (ROOT / plan).exists():
            raise ClaimError(f"{row['id']}: a command-bearing project names no resolvable plan path")
        if executed_probe(row["probe"]):
            row.pop("execution", None)
            row["receipt"] = project_receipt(
                row["probe"],
                exit_code=0,
                run_id=str(facts["databaseId"]),
                revision=recorded_revision,
                conclusion=facts["conclusion"],
                recorded_at=recorded_at,
                executed=True,
                basis=EXECUTED_BASIS,
            )
        else:
            # No exit claim and no run receipt: the run is the programme verdict, not a witness
            # to this command. The row is UNPROVEN — an execution record and a proven verdict
            # are mutually exclusive (#2167, PROJ.4).
            row.pop("receipt", None)
            row["verdict"] = "UNPROVEN"
            row["reason"] = NOT_EXECUTED_REASON
            row["evidence"] = None
            row["verified_by"] = None
            row["execution"] = {
                "executed": False,
                "command": row["probe"],
                "reason": NOT_EXECUTED_REASON,
                "run_id": str(facts["databaseId"]),
                "revision": recorded_revision,
            }
        receipted.append(row)
    if not receipted:
        raise ClaimError("no command-bearing project row to receipt; run --build first")
    return receipted


def print_summary(ledger: dict, domain: str | None = None) -> None:
    rows = ledger["rows"]
    if domain:
        rows = [row for row in rows if str(row.get("subject", "")).startswith(f"{domain}.")]
    table: dict[str, dict[str, int]] = {}
    for row in rows:
        kind = row["kind"]
        table.setdefault(kind, {verdict: 0 for verdict in VERDICTS})
        table[kind][row["verdict"]] += 1
    print("kind".ljust(18) + "".join(verdict.ljust(14) for verdict in VERDICTS))
    for kind in sorted(table):
        print(kind.ljust(18) + "".join(str(table[kind][v]).ljust(14) for v in VERDICTS))

def claim_check(claim_id: str) -> None:
    """Check one release/live-proof claim against its recorded receipts (#2094 REL.1, REL.3)."""
    import os
    import subprocess

    receipts = ROOT / "docs" / "evidence"

    def need_live(message: str, command: str) -> None:
        print(f"claims: {claim_id} NEEDS-LIVE — {message}", file=sys.stderr)
        print(f"claims:   {command}", file=sys.stderr)
        sys.exit(1)

    if claim_id == "REL.1":
        receipt = receipts / "v4-release-receipt.json"
        validator = ROOT / "scripts" / "release-receipt.py"
        cmd = [sys.executable, "-I", str(validator), "check", "--receipt", str(receipt)]
        deployed = os.environ.get("CONVEYOR_DEPLOYED_SHA", "").strip()
        if deployed:
            cmd += ["--deployed", deployed]
        result = subprocess.run(cmd)
        if result.returncode != 0:
            sys.exit(result.returncode)
        bound = "against the deployed revision" if deployed else "shape only; set CONVEYOR_DEPLOYED_SHA to bind the live revision"
        print(f"claims: REL.1 — the V4 receipt validates ({bound})")
        return

    # @verify=REL.3 — the licence-gated model leg and router-plus-laya leg, each read from its
    # recorded receipt; absent legs refuse as NEEDS-LIVE rather than passing on shape.
    if claim_id == "REL.3":
        legs = {
            "model": receipts / "rel3-model-leg.json",
            "router-laya": receipts / "rel3-router-laya-leg.json",
        }
        for name, path in legs.items():
            if not path.exists():
                need_live(
                    f"the {name} leg has no recorded run receipt",
                    "run the owner-approved scratch-tenant chain (#2084) and record "
                    + str(path.relative_to(ROOT)),
                )
            try:
                leg = json.loads(path.read_text())
            except json.JSONDecodeError as error:
                raise ClaimError(f"{path.relative_to(ROOT)} is not JSON: {error}")
            for field in ("request", "provider_response", "token_tenant"):
                if not leg.get(field):
                    raise ClaimError(f"{path.relative_to(ROOT)} does not record {field}")
        print("claims: REL.3 — both licence-gated legs recorded (request, provider response, token tenant)")
        return

    raise ClaimError(f"unknown claim {claim_id!r}; known: REL.1, REL.3")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--build", action="store_true", help="enumerate the claims into the ledger")
    parser.add_argument("--check", action="store_true", help="refuse a broken or unproven ledger")
    parser.add_argument("--staleness", action="store_true", help="with --check: refuse an old proof")
    parser.add_argument("--summary", action="store_true", help="print the truth table")
    parser.add_argument("--record", metavar="ID", help="write one agent observation")
    parser.add_argument("--verdict", choices=VERDICTS, help="with --record")
    parser.add_argument("--evidence", type=pathlib.Path, help="with --record: the evidence file")
    parser.add_argument("--verified-by", default="", help="with --record: who observed it")
    parser.add_argument("--reason", default="", help="with --record: the observation")
    parser.add_argument("--remediation", help="with --record: the unit that fixes a FALSE")
    parser.add_argument("--receipts", action="store_true", help="record the declared project acceptance")
    parser.add_argument("--run-id", help="with --receipts: the green CI run that is the receipt")
    parser.add_argument(
        "--revision",
        default="",
        help="with --receipts: the revision to record, when not the run's head sha; "
        "with --record: the revision observed",
    )
    parser.add_argument(
        "--recorded-at",
        help="with --record: the probe's ISO timestamp (default: the evidence's generated_at, "
        "else now)",
    )
    parser.add_argument("--remediate", metavar="ID", help="link a FALSE row to its remediation issue")
    parser.add_argument("--issue", help="with --remediate: the issue number or #N")
    parser.add_argument("--actions", action="store_true", help="probe the served read actions")
    parser.add_argument(
        "--domain",
        help="with --actions: one action domain (the name before the dot) and with --summary",
    )
    parser.add_argument(
        "--openapi",
        type=pathlib.Path,
        help="with --actions: the served OpenAPI document; the deployed contract, no grant needed",
    )
    parser.add_argument("--command", default="", help="with --record: the command the receipt names")
    parser.add_argument("--exit", type=int, help="with --record: that command's exit code")
    parser.add_argument("--outputs", action="store_true", help="probe the published governance outputs")
    parser.add_argument("--instruments", action="store_true", help="mutation-test the claim-bearing checks")
    parser.add_argument(
        "--projects",
        action="store_true",
        help="read every project's committed acceptance receipt into the ledger",
    )
    parser.add_argument("--screens", action="store_true", help="emit one browser card per screen claim")
    parser.add_argument(
        "--screens-record-only",
        action="store_true",
        help="with --screens: re-record from an existing screens.json, no browser",
    )
    parser.add_argument("--live", action="store_true", help="probe the deployed site")
    parser.add_argument(
        "--password-file",
        type=pathlib.Path,
        help="with --screens --live: the 0600 file holding the probe user's password",
    )
    parser.add_argument("--username", default="conveyor-approver", help="with --screens --live")
    parser.add_argument(
        "--screens-out",
        type=pathlib.Path,
        default=ROOT / "docs" / "evidence" / "claim-screens",
        help="where the screen probe writes screens.json and screenshots",
    )
    parser.add_argument("--base-url", default=LIVE)
    parser.add_argument("--token-file", type=pathlib.Path)
    parser.add_argument(
        "--workers",
        type=int,
        default=6,
        help="with --actions: concurrent probes; a 300 s bearer needs them",
    )
    parser.add_argument(
        "--tenant", default="nonagentic", help="X-Active-Tenant for a token holding several memberships"
    )
    parser.add_argument("--outputs-file", type=pathlib.Path, help="an offline outputs index")
    parser.add_argument("--limit", type=int, help="cap the rows a live probe touches")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument(
        "--claim",
        metavar="ID",
        help="check one release/live-proof claim (REL.1, REL.3) against its recorded receipts",
    )
    args = parser.parse_args()

    if args.claim:
        claim_check(args.claim)
        return

    if args.self_test:
        self_test()
        return

    if args.build:
        index = None
        if args.outputs_file and args.outputs_file.exists():
            index = parse_outputs(read(args.outputs_file))
        elif OUTPUTS_INDEX.exists():
            index = parse_outputs(read(OUTPUTS_INDEX))
        ledger = build(ROOT, index)
        write_ledger(ledger)
        counts: dict[str, int] = {}
        for row in ledger["rows"]:
            counts[row["verdict"]] = counts.get(row["verdict"], 0) + 1
        print(f"claims: {len(ledger['rows'])} rows {counts} -> {LEDGER.relative_to(ROOT)}")
        return

    ledger = load_ledger()

    if args.receipts:
        receipted = record_receipts(ledger, args.run_id, args.revision)
        write_ledger(ledger)
        for row in receipted:
            if "receipt" in row:
                receipt = row["receipt"]
                print(
                    f"claims: {row['subject']} -> EXECUTED run {receipt['run_id']} @ "
                    f"{receipt['revision']} exit {receipt['exit']} ({receipt['conclusion']})"
                )
            else:
                execution = row["execution"]
                print(
                    f"claims: {row['subject']} -> NOT-EXECUTED by run {execution['run_id']} @ "
                    f"{execution['revision']}; UNPROVEN"
                )
        return

    if args.remediate:
        if not args.issue:
            raise SystemExit("--remediate needs --issue #N")
        row = next((item for item in ledger["rows"] if item["id"] == args.remediate), None)
        if row is None:
            raise SystemExit(f"--remediate {args.remediate}: no such claim in the ledger")
        if row["verdict"] != "FALSE":
            raise SystemExit(f"--remediate {args.remediate}: only a FALSE row needs a remediation unit")
        row["remediation_issue"] = args.issue if args.issue.startswith("#") else f"#{args.issue}"
        write_ledger(ledger)
        print(f"claims: {row['id']} -> remediation {row['remediation_issue']}")
        return

    if args.record:
        if not args.verdict:
            raise SystemExit("--record needs --verdict")
        row = record(
            ledger,
            args.record,
            args.verdict,
            args.evidence,
            args.verified_by,
            args.reason,
            args.remediation,
            recorded_at=args.recorded_at,
            command=args.command,
            exit_code=args.exit,
            revision=args.revision,
        )
        write_ledger(ledger)
        print(f"claims: {row['id']} = {row['verdict']} ({row['reason'] or 'no reason'})")
        return

    if args.actions and args.live:
        if not args.token_file or not args.token_file.exists():
            raise SystemExit("--actions --live needs --token-file with the machine bearer")
        spec_document = None
        if args.openapi:
            if not args.openapi.exists():
                raise ClaimError(f"--openapi file {args.openapi} does not exist")
            spec_document = json.loads(read(args.openapi))
        failures = probe_actions(
            ledger, bearer(args.token_file), args.base_url, args.limit, args.tenant,
            workers=args.workers, domain=args.domain, spec_document=spec_document,
        )
        write_ledger(ledger)
        scope = f" in {args.domain}" if args.domain else ""
        print(
            f"claims: read proof wrote {sum(1 for r in ledger['rows'] if r['kind']=='action')} "
            f"action rows{scope}; {failures} FALSE"
        )
        if args.summary:
            print_summary(ledger, args.domain)
        return

    if args.outputs and args.live:
        token = (
            bearer(args.token_file)
            if args.token_file and args.token_file.exists()
            else None
        )
        failures, detail = probe_outputs(
            ledger, args.base_url, args.limit, token, args.tenant
        )
        write_ledger(ledger)
        print(f"claims: outputs probe {detail}; {failures} failures")
        return

    if args.instruments:
        failures = probe_instruments(ledger, ROOT)
        write_ledger(ledger)
        print(f"claims: instrument probes wrote {len(INSTRUMENTS)} rows; {failures} FALSE")
        return

    if args.projects:
        added = enumerate_project_claims(ledger, ROOT)
        unproven = probe_projects(ledger, ROOT)
        # The probe owns the rows it observed: its declaration (the manifest and receipt, not a
        # SPEC_V2 prose command) and the static status the downgrade is measured against.
        refresh_claims(ledger, ROOT, ("project",))
        written = sum(1 for row in ledger["rows"] if row["kind"] == "project")
        write_ledger(ledger)
        print(
            f"claims: project probe read {written} receipts ({added} added); "
            f"{unproven} unproven"
        )
        return

    if args.screens:
        if args.screens_record_only:
            evidence_file = args.screens_out / "screens.json"
            if not evidence_file.exists():
                raise ClaimError(f"{evidence_file} does not exist; run the browser probe first")
            evidence = json.loads(read(evidence_file))
            failures = record_screens(ledger, evidence, evidence_file)
            write_ledger(ledger)
            print(f"claims: re-recorded the screen rows from {evidence_file}; {failures} FALSE")
            return
        if not args.live:
            for row in ledger["rows"]:
                if row["kind"] != "screen":
                    continue
                print(f"{row['id']:24} {row['title']:24} verdict={row['verdict']}")
                print(f"  probe: {row['probe']}")
            return
        if not args.password_file or not args.password_file.exists():
            raise ClaimError("--screens --live needs --password-file with the probe user's password")
        only = [row["subject"] for row in ledger["rows"] if row["kind"] == "screen"][: args.limit]
        failures = probe_screens(
            ledger,
            ROOT,
            args.base_url,
            args.password_file,
            args.screens_out,
            args.username,
            only=only,
        )
        write_ledger(ledger)
        print(f"claims: screen probe wrote {len(only)} rows; {failures} FALSE")
        return

    if args.check:
        failures = check_rows(ledger, staleness=args.staleness)
        # The observation file is not the claim set. The set is enumerated from the sources at
        # read time, so a pull request that adds an action cannot red this one by adding a source
        # the ledger could not have known (measured 2026-12-10: the merge queue merged #2025's
        # three `app_review.*` actions into a green branch and this check failed on them).
        # An *observation* whose source has vanished is stale and must be pruned by --build.
        claims = screen_claims(ROOT) + project_claims(ROOT) + action_claims(ROOT) + instrument_claims()
        source_ids = {claim["id"] for claim in claims}
        # Output observations come from the published index, which an offline check does not
        # have; they are not orphans when the index is absent.
        observed = {
            row["id"]
            for row in ledger["rows"]
            if row["kind"] in ("screen", "project", "action", "instrument")
        }
        orphans = sorted(observed - source_ids)
        for orphan in orphans:
            failures.append(
                f"{orphan}: an observation names a claim the sources no longer carry; run --build"
            )
        unobserved = sorted(source_ids - observed)
        if failures:
            for failure in failures:
                print(f"claims: FAIL {failure}", file=sys.stderr)
            sys.exit(1)
        print(
            f"claims: {len(ledger['rows'])} observations; every verdict has its evidence; "
            f"{len(unobserved)} source claim(s) await intake (unproven)"
        )
        if unobserved:
            for claim_id in unobserved[:20]:
                print(f"claims: await intake {claim_id}")
        return

    if args.summary:
        print_summary(ledger, args.domain)
        return

    parser.print_help()


if __name__ == "__main__":
    try:
        main()
    except ClaimError as error:
        print(f"claims: {error}", file=sys.stderr)
        sys.exit(1)
