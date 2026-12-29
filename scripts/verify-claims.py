#!/usr/bin/env python3
"""The claim ledger — every delivered claim carries a live probe, or is downgraded.

The programme publishes a delivery verdict for three kinds of thing: a studio destination
("live"), a project ("built") and a published output (a governance document that says the work is
done, or a project-level artefact that presents it). Until this ledger existed, those verdicts
were earned by the existence of a file: `scripts/build-coverage.py` defaults a page with no
`ribbon()` call to `live`, and a project is `built` when its plan is committed. The owner's
2026-12-10 direction is the opposite rule: a verdict is earned by observed behaviour, and a claim
without a probe is `UNPROVEN`. The owner's 2026-12-12 direction widens the claim set: the page
lists every published output, so every output is a claim, and an output authored by a test
identity is FALSE rather than a delivered artefact (#2408).

This script is the record and the gate:

  * `--build` enumerates every claim into `docs/evidence/claims.json` (schema `claims/v1`) and
    keeps an existing row's verdict and evidence when the claim is unchanged;
  * `--check` refuses a claim with no row, a `PROVEN` with no evidence, a `FALSE` with no
    remediation unit, and (with `--staleness`) a proof older than its window; a PROVEN project
    receipt is refused when the design-pack snapshot is absent, unless the explicit opt-in
    `--allow-absent-snapshot` is given for a bare checkout (which skips ONLY that refusal and
    still validates the receipt's basics, manifest and behavioural evidence);
  * `--record` writes one agent's observation: the verdict, the evidence file and who observed it,
    refreshing an action row's `detail.effect` from its source declaration and clearing stale
    write-run fields (run id, revision, test, hash, status, target) when the row is re-recorded;
  * `--receipts --run-id <id>` classifies each command-bearing project row against the named
    green CI run: a probe whose every command is a cargo test/clippy/fmt or scripts/ci
    invocation carries a receipt (exit, run id, revision); anything else carries an execution
    record with the reason and no exit. A non-green run refuses;
  * `--summary` prints the truth table by kind and verdict, and the exact residual set of the
    write, destructive, spend and send claims by class and reason;
  * `--actions --live` probes every read action with an input synthesised from its own schema —
    the Tier-A reachability sweep against the deployed API;
  * `--outputs --live` reads the published output index and probes the governance pages;
    page existence (a 200 page under a recorded publication gate) proves the page only — a claim
    is `PROVEN` only by a behavioural proof: a scenario run keyed by `@verify` id, a live probe,
    a command receipt at a commit, or CI at the merge SHA (2026-12-25 remediation U3.3);
  * `--projects` reads each project's committed acceptance receipt
    (`docs/evidence/rework/<KEY>.json`), its scenario runs from the installed snapshot and its
    closure truth, and records the verdict only when the receipt is green, behavioural and fresh
    at the snapshot `git_sha`;
  * `--screens` emits one job card per screen claim for a browser agent;
  * `--writes --bindings PATH` refuses a write, destructive, spend or send claim that is neither bound
    to a `#[test]` that execution-references the action, nor proven by a scratch-tenant live
    probe receipt, nor named as a residual with a reason;
  * `--writes --record-runs RUNS` earns PROVEN only when the cited run's own log carries the test
    PASS; a typed status the log does not support is refused, and a failed run is FALSE with its
    remediation unit;
  * `--self-test` runs the pure rules on fixtures (no network).

A read action is `PROVEN` only when the invocation answered 2xx, the envelope's `output` (never the
three-key transport envelope) satisfies the action's declared output schema, and the row carries a
receipt: the command, its exit, the body's sha256, the deployed revision and the verifier. A read
proved through the pod's operator transport (#2353) has no HTTP status: its receipt records
`transport: operator` and exit 0 for a successful invocation, with the same output-schema check. A 422 on
a schema-synthesised input is a rejected input, not a proof; a required field the probe cannot
resolve is recorded as `input fixture absent (<field>)`. Writes, destructive, spend and send actions stay
`UNPROVEN` here: their round trip belongs to the scratch tenant (#2084). Nothing here guesses what
a row would say.

A project claim names the acceptance its own acceptance manifest declares
(`acceptance/programme/<KEY>.toml`): its gate checks are the probe, and its receipt
(`docs/evidence/rework/<KEY>.json`) is the only proof. The receipt must be green, fresh at the
installed snapshot `git_sha` and behavioural — a command receipt at the commit, a scenario run
keyed by `@verify` id, a live probe receipt or CI at the merge SHA; every declared work-package
scenario must have a succeeded scenario run keyed by its `@verify` id, and closure truth must
hold. A project with no manifest is `HONEST-EMPTY` naming the absent manifest, its output and
its gate; the ledger never manufactures a probe on the project's behalf or calls a plan's prose
an acceptance.

An output claim is `PROVEN` only by a behavioural proof (scenario run keyed by `@verify` id,
live probe, command receipt at a commit, CI at the merge SHA) recorded in `evidence.proof`.
Page existence proves a page: a 200 page under a resolved publication gate is recorded as a page
observation (`detail.page_proven`) and never upgrades the claim to `PROVEN`.

    python3 -I scripts/verify-claims.py --build
    python3 -I scripts/verify-claims.py --check
    python3 -I scripts/verify-claims.py --check --allow-absent-snapshot
    python3 -I scripts/verify-claims.py --intake-missing-outputs
    python3 -I scripts/verify-claims.py --record screen:portfolio --verdict UNPROVEN \
        --reason "the probe did not reach the surface" --verified-by browser-tester
    python3 -I scripts/verify-claims.py --actions --live --token-file /tmp/t.token
    python3 -I scripts/verify-claims.py --writes --bindings scripts/claims/write-bindings.json
    python3 -I scripts/verify-claims.py --writes --record-runs scripts/claims/write-runs.json
    python3 -I scripts/verify-claims.py --writes --record-runs /tmp/runs.json --live
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import importlib.util
import json
import os
import pathlib
import re
import subprocess
import sys
import time
import tomllib
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
SEED = ROOT / "seed" / "programme.json"
ACTIONS_DUMP = ROOT / "docs" / "design" / "data" / "actions.json"
OUTPUTS_INDEX = ROOT / "docs" / "design" / "docs" / "outputs.js"
LIVE = "https://conveyor.nonagentic.ai"

SCHEMA = "claims/v1"
VERDICTS = ("PROVEN", "HONEST-EMPTY", "UNPROVEN", "FALSE", "MISSING")
KINDS = ("screen", "project", "action", "output", "output-category", "instrument")
PROJECT_REMEDIATION = "#2997"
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
# One category claim is a stratified sample of its own pages: three pages, or every page where
# the category holds fewer (#2408 P3; a category with no sampled page is never PROVEN).
CATEGORY_SAMPLE = 3
SKELETON = "The record the section derives from, or an explicit absence."
SHA256 = re.compile(r"^[0-9a-f]{64}$")
# The classes that need an execution, not a declaration. The measured effect is recorded by the
# Tier-A sweep in the row's evidence; bindings and residuals speak the same write classes.
# `publish` is the canonical scale's own class (crates/proof-core: read < write < publish < send <
# spend < destructive): an action that surfaces outside the tenant (a repository, a feed) is named
# as such rather than folded into write (#3382).
WRITE_CLASSES = ("write", "publish", "destructive", "spend", "send")
BINDINGS = ROOT / "scripts" / "claims" / "write-bindings.json"
WRITE_RUNS = ROOT / "scripts" / "claims" / "write-runs.json"
# The action declarations under `crates/actions/src` are the source of truth for what an action
# does; the ledger's `evidence.detail.effect` is a sweep observation and must agree with the
# declaration for write-class effects.
ACTION_ATTR = re.compile(r"#\[crate::action\((.*?)\)\]", re.S)
ACTION_ATTR_NAME = re.compile(r'\bname\s*=\s*"([^"]+)"')
ACTION_ATTR_EFFECT = re.compile(r'\beffect\s*=\s*"([^"]+)"')
# A live probe's receipt is only proof when the round trip ran on the scratch tenant; the
# programme tenant's rows are never the subject of a destructive probe.
SCRATCH_TENANT = "claims-scratch-conveyor"
# The behavioural proof kinds that earn PROVEN (2026-12-25 remediation U3.3). Page existence
# under a resolved publication gate proves the page only; a claim needs one of these proofs.
PROOF_KINDS = ("scenario_run", "live_probe", "command_receipt", "ci_merge_sha")
HEX40 = re.compile(r"^[0-9a-f]{40}$")
HEX64 = re.compile(r"^[0-9a-f]{64}$")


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
    """The screen catalogue used by the coverage instrument, imported rather than copied.

    `scripts/build-coverage.py` is the one source for the measured screen rows; a second copy
    would drift from it. The module is loaded by path because the file name carries a hyphen.
    """
    path = root / "scripts" / "build-coverage.py"
    spec = importlib.util.spec_from_file_location("build_coverage", path)
    if spec is None or spec.loader is None:  # pragma: no cover - defensive
        raise ClaimError(f"cannot import {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


_CLAIM_TRUTH_MODULE = None


def load_claim_truth():
    """The shared pure claim-truth rules (also used by `scripts/verify-project.py`)."""
    global _CLAIM_TRUTH_MODULE
    if _CLAIM_TRUTH_MODULE is None:
        path = ROOT / "scripts" / "ci" / "claim_truth.py"
        spec = importlib.util.spec_from_file_location("claim_truth_verify_claims", path)
        if spec is None or spec.loader is None:  # pragma: no cover - defensive
            raise ClaimError(f"cannot import {path}")
        module = importlib.util.module_from_spec(spec)
        # Register before exec: Python 3.14 dataclasses/typing resolve cls.__module__ via
        # sys.modules during class creation; an unregistered module raises AttributeError.
        sys.modules[spec.name] = module
        spec.loader.exec_module(module)
        _CLAIM_TRUTH_MODULE = module
    return _CLAIM_TRUTH_MODULE


def screen_claims(root: pathlib.Path) -> list[dict]:
    module = load_build_coverage(root)
    catalogue = module.SCREEN_CATALOGUE
    return [
        {
            "id": f"screen:{key}",
            "kind": "screen",
            "subject": key,
            "title": catalogue[key]["title"],
            "source": "docs/design/data/coverage.json",
            "claim": f"the destination {key} is a working surface",
            "probe": "browser: signed-in load; rows come from the API and every control invokes "
            "its manifest action",
        }
        for key in sorted(catalogue)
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


def project_manifest(root: pathlib.Path, key: str) -> pathlib.Path:
    """The project's own acceptance manifest — the one acceptance source for the project."""
    return root / "acceptance" / "programme" / f"{key}.toml"


def manifest_probe(manifest_path: pathlib.Path, key: str) -> tuple[str, list[str]]:
    """The probe description: the manifest path and the gate checks it declares."""
    document = tomllib.loads(read(manifest_path))
    declared = document.get("project") or {}
    gate_checks = [
        str(item) for item in (declared.get("gate_checks") or []) if str(item).strip()
    ]
    relative = f"acceptance/programme/{key}.toml"
    if gate_checks:
        return f"{relative} gate_checks: {', '.join(gate_checks)}", gate_checks
    return f"{relative} (gate_checks: none declared)", gate_checks


def project_claims(root: pathlib.Path) -> list[dict]:
    """Each project's claim names its own acceptance manifest, or is honestly empty.

    The manifest `acceptance/programme/<KEY>.toml` is the project's acceptance source: a
    manifest-bearing project is probed by its receipt, never called HONEST-EMPTY because its
    plan has no `Verify:` line (#2497 P1). A project with no manifest is HONEST-EMPTY naming the
    absent manifest, its output and its gate — never the plan's prose alone.
    """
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
        manifest = project_manifest(root, key)
        if manifest.is_file():
            probe, _gate_checks = manifest_probe(manifest, key)
            row["probe"] = probe
            row["manifest"] = f"acceptance/programme/{key}.toml"
            row["receipt"] = project_receipt(
                probe,
                reason="the project's acceptance manifest has not been executed; run "
                "scripts/verify-project.py --project <KEY> and commit its receipt",
            )
        else:
            if not plan:
                gate = "none readable"
            elif not (root / plan.partition("#")[0]).exists():
                gate = "none readable"
            else:
                gate = gate_of(read(root / plan.partition("#")[0]), key)
            row["probe"] = f"no acceptance manifest at acceptance/programme/{key}.toml"
            row["honest_empty"] = (
                f"the acceptance manifest acceptance/programme/{key}.toml is absent; "
                f'output: "{title}"; gate: {gate}'
            )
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


def intake_failures(root: pathlib.Path, ledger: dict) -> list[str]:
    """The standing intake gate (#2353 P1): every non-fixture registry action has one
    evidenced ledger row.

    The registry is the source set: `--check` names an action that awaits intake but tolerates
    it, because a merge can add an action after the ledger was last built. This gate is the
    stricter half: a source action with no row, a duplicated row or a row carrying no evidence
    object is refused by name, so a ledger rebuild cannot introduce an unproven action. It is
    pure so the test drives it with a fixture registry and ledger; `fixtures.*` is the engine's
    test-double namespace and is never a claim.
    """
    rows: dict[str, list[dict]] = {}
    for row in ledger.get("rows", []):
        if row.get("kind") == "action":
            rows.setdefault(str(row.get("subject", "")), []).append(row)
    failures: list[str] = []
    for claim in action_claims(root):
        name = claim["subject"]
        matches = rows.get(name, [])
        if not matches:
            failures.append(f"{claim['id']}: the registry declares it, but the ledger carries no row")
        elif len(matches) > 1:
            failures.append(
                f"{claim['id']}: the ledger carries {len(matches)} rows; a claim is one row"
            )
        elif not isinstance(matches[0].get("evidence"), dict):
            failures.append(f"{claim['id']}: the ledger row carries no evidence object")
    return failures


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
    """One row per published output; one row per category for the stratified sample.

    The page the owner reads lists every output, so every output is a claim. A capability
    outside the claim set cannot be reported, and a test fixture inside it cannot hide: the
    earlier six-category set judged 258 of 2,180 pages (measured 2026-12-12).
    """
    rows: list[dict] = []
    groups: dict[str, list[dict]] = {}
    for item in index.get("outputs", []):
        category = item.get("category") or "uncategorised"
        groups.setdefault(category, []).append(item)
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
                "claim": f"a stratified sample of the {category} outputs is substantive and "
                "their provenance is recorded",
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


def refresh_project_claims(
    ledger: dict, root: pathlib.Path, *, probe: bool = True
) -> tuple[int, int | None]:
    """Enumerate seed projects, optionally probe receipts, and refresh claimed_status.

    #3674: the registry refresh runs in a bare checkout with no design pack, so probe_projects()
    cannot see outputs.js/work.json and rewrites PROVEN verdicts to UNPROVEN. With probe=False the
    refresh only enumerates seed rows and refreshes claimed_status from the static measurement;
    verdicts, reasons and evidence stay untouched.
    """
    added = enumerate_project_claims(ledger, root)
    unproven = probe_projects(ledger, root) if probe else None
    # The probe owns the rows it observed: its declaration (the manifest and receipt, not a
    # SPEC_V2 prose command) and the static status the downgrade is measured against.
    refresh_claims(ledger, root, ("project",))
    return added, unproven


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
            for key in ("claim", "probe", "title", "source", "subject", "manifest"):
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


def derive_output_claim(row: dict, root: pathlib.Path | None = None) -> None:
    """Re-derive an output row's verdict under the behavioural-proof rule (U3.3).

    A PROVEN row with no valid, hash-bound behavioural proof rested on page existence alone:
    downgrade it to UNPROVEN naming why, keeping the page observation in its evidence.
    """
    if row.get("verdict") != "PROVEN":
        return
    problem = output_proof_problem(row, root=root)
    if problem is None:
        return
    evidence = row.get("evidence") if isinstance(row.get("evidence"), dict) else {}
    detail = evidence.get("detail") if isinstance(evidence.get("detail"), dict) else {}
    if behavioural_proof_of(row) is None and (
        detail.get("page_proven") or detail.get("gate_resolved")
    ):
        row["reason"] = (
            "the page is served under a recorded approval; page existence proves the page, not "
            "the claim — no scenario run keyed by @verify, live probe, command receipt at a "
            "commit or CI at the merge SHA is recorded"
        )
    else:
        row["reason"] = f"behavioural proof rejected: {problem}"
    row["verdict"] = "UNPROVEN"
    if not row.get("remediation_issue"):
        row["remediation_issue"] = PROJECT_REMEDIATION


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
                if claim["kind"] == "project":
                    fresh["remediation_issue"] = PROJECT_REMEDIATION
            # Every non-PROVEN published output is a gap owned by the unit that closes it
            # (the same #2997 owner the existing output rows carry); a fresh output row
            # without one fails --check's owner rule.
            if fresh["verdict"] not in ("PROVEN", "HONEST-EMPTY"):
                fresh["remediation_issue"] = PROJECT_REMEDIATION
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
        # The re-author provenance (#2414/#2628) rides on the observation: a rebuild keeps it.
        for key in ("reauth", "disposition"):
            if key in row:
                kept[key] = row[key]
        # A document-only project is HONEST-EMPTY even when an earlier probe left a verdict
        # behind: the plan declares no executable acceptance, so no receipt can witness it. The
        # claim, not the stale observation, is authoritative here (#2167, PROJ.2).
        if honest:
            kept["verdict"] = "HONEST-EMPTY"
            kept["reason"] = honest
            kept["evidence"] = None
            kept["verified_by"] = None
            if claim["kind"] == "project":
                kept["remediation_issue"] = PROJECT_REMEDIATION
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
        if kept["verdict"] not in ("PROVEN", "HONEST-EMPTY") and not kept["remediation_issue"]:
            kept["remediation_issue"] = PROJECT_REMEDIATION
        rebuilt = {
            **claim,
            "claimed_status": statuses.get(claim["id"], row.get("claimed_status", "unrecorded")),
            **kept,
        }
        if rebuilt.get("kind") == "output":
            derive_output_claim(rebuilt, root)
        rows.append(rebuilt)
    # A rebuild derives every manifest-bearing project's claim through the same rule the
    # `--projects` probe uses, so `--build` cannot carry a stale PROVEN across a manifest that
    # declares open acceptance or a closure review that still lists open items.
    now = dt.datetime.now(dt.timezone.utc)
    window = int(EVIDENCE_WINDOW_DAYS)
    claim_truth = load_claim_truth()
    for row in rows:
        if row.get("kind") != "project":
            continue
        key = row.get("subject") or str(row.get("id") or "").split(":", 1)[-1]
        if not project_manifest(root, key).is_file():
            continue
        _derive_project_row(row, root, now, window, claim_truth)
    ledger_out = {
        "version": 1,
        "schema": SCHEMA,
        "evidence_window_days": EVIDENCE_WINDOW_DAYS,
        "rows": rows,
    }
    # A category claim never outranks its sample: re-derive the category rows from the rebuilt
    # output rows so a rebuild cannot leave a PROVEN category beside unproven members. A row
    # whose derived sample is unchanged keeps its recorded_at so a rebuild is idempotent.
    if any(row.get("kind") == "output-category" for row in rows):
        recategorize_outputs(ledger_out)
        for row in rows:
            if row.get("kind") != "output-category" or row["id"] not in existing:
                continue
            old_evidence = existing[row["id"]].get("evidence") or {}
            new_evidence = row.get("evidence") or {}
            if (
                old_evidence.get("probe_id") == new_evidence.get("probe_id")
                and old_evidence.get("detail") == new_evidence.get("detail")
                and old_evidence.get("recorded_at")
            ):
                new_evidence["recorded_at"] = old_evidence["recorded_at"]
                new_evidence["sha256"] = old_evidence.get("sha256", new_evidence.get("sha256"))
    return ledger_out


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
    if receipt.get("transport") == "operator":
        # The operator transport has no HTTP status: its exit is the pod CLI's process exit, so
        # a successful invocation records 0 where an HTTP receipt records 2xx.
        if exit_code != 0:
            failures.append(f"{row_id}: PROVEN operator receipt exit {exit_code} is not 0")
    elif not (200 <= exit_code < 300):
        failures.append(f"{row_id}: PROVEN action receipt exit {exit_code} is not 2xx")
    return failures


def reauth_source_ids(ledger: dict) -> set[str]:
    """The former output ids a PROVEN re-authored successor supersedes (#3043).

    A governed re-author publishes a successor and unpublishes the source; the published design
    pack may still list the source until its snapshot refreshes. The successor's
    `reauth.source_document_id` names the source it replaced, and only a PROVEN successor
    accounts for it.
    """
    superseded: set[str] = set()
    for row in ledger.get("rows", []):
        if row.get("kind") != "output" or row.get("verdict") != "PROVEN":
            continue
        source = (row.get("reauth") or {}).get("source_document_id")
        if isinstance(source, str) and source.strip():
            superseded.add(f"output:{source.strip()}")
    return superseded


def missing_published_outputs(ledger: dict, index: dict) -> list[str]:
    """The published output ids the ledger does not carry.

    The check is set-based, not count-based. A ledger rebuilt without the index keeps every
    remaining row internally consistent and passes `check_rows` — which is how PR #2533 dropped
    2,180 output rows and 72 category rows while `--check` stayed green (measured 2026-12-14).
    A published id superseded by a PROVEN re-authored successor (#3043) is carried, not missing.
    """
    published = {claim["id"] for claim in output_claims(index)}
    recorded = {row.get("id") for row in ledger.get("rows", [])}
    return sorted(published - recorded - reauth_source_ids(ledger))


def intake_missing_outputs(ledger: dict, index: dict) -> list[dict]:
    """Derive and append the ledger row for every published output the ledger does not carry.

    The published index is the output claim set (#2549). A fresh database bundle can publish a
    new output before its row is merged on main, which reded `design-pack-publish` on every main
    commit (measured 2026-12-23: six closure-review outputs, 2,215 published against 2,209
    rows). The build path (`scripts/ci/build-design-pack.sh`, `design-pack.sh --precheck`) calls
    this before a ledger consumer reads `docs/evidence/claims.json`, so the row exists when
    `--check` runs. It only adds: an existing row is never rewritten, and a derived row is
    always UNPROVEN with its reason and open owner (#2997), never PROVEN. A ledger that carries
    no output rows while the index publishes outputs is a whole-ledger prune (#2533) and is
    refused for `--build` review instead of being silently refilled.
    """
    missing = set(missing_published_outputs(ledger, index))
    if not missing:
        return []
    if index.get("outputs") and not any(
        row.get("kind") == "output" for row in ledger.get("rows", [])
    ):
        raise ClaimError(
            f"the ledger carries no output rows while the published index names "
            f"{len(index.get('outputs', []))}; refusing to refill a pruned ledger — run --build"
        )
    added: list[dict] = []
    for claim in output_claims(index):
        if claim["id"] not in missing:
            continue
        row = blank_row(claim, "unrecorded")
        if claim["kind"] in ("output", "output-category") and row["verdict"] != "PROVEN":
            row["remediation_issue"] = PROJECT_REMEDIATION
        added.append(row)
    ledger.setdefault("rows", []).extend(added)
    return added


def owner_problem(registry: dict[int, dict], value: object) -> str | None:
    """Why a non-PROVEN row's remediation issue cannot own its gap, or None when it can.

    A non-PROVEN row must name an existing OPEN `unit` in the committed issue registry: a
    closed, absent or non-unit issue cannot finish an open gap (#3043).
    """
    if value is None or not str(value).strip():
        return "is absent (a non-PROVEN row must name an OPEN unit)"
    digits = str(value).strip().lstrip("#").strip()
    if not digits.isdigit():
        return f"{value!r} is not an issue number"
    number = int(digits)
    issue = registry.get(number)
    if issue is None:
        return f"#{number} is absent from the snapshot issue_registry (a non-PROVEN row must name an OPEN unit)"
    state = issue.get("state")
    if state != "OPEN":
        return f"#{number} is {state}, not OPEN (a non-PROVEN row must name an OPEN unit)"
    labels = {
        label.get("name")
        for label in issue.get("labels", [])
        if isinstance(label, dict)
    }
    if "unit" not in labels:
        return f"#{number} carries no unit label (a non-PROVEN row must name an OPEN unit)"
    return None


def row_action_subject(row: dict) -> str:
    """The action name a ledger row names: `subject`, or the part after `action:` in its id."""
    subject = row.get("subject")
    if isinstance(subject, str) and subject.strip():
        return subject.strip()
    return str(row.get("id", "")).partition(":")[2]


def evidence_effect(row: dict) -> str | None:
    """The action effect a row's evidence detail records, or None when it records none."""
    detail = (row.get("evidence") or {}).get("detail")
    if not isinstance(detail, dict):
        return None
    effect = detail.get("effect")
    return effect if isinstance(effect, str) else None


def declared_action_effects(root: pathlib.Path | None) -> dict[str, str]:
    """The effect each `#[crate::action(...)]` declaration under `crates/actions/src` sources.

    The declaration is the source of truth for an action's effect; a ledger row is an observation
    and must not keep a stale class after the declaration changes (for example
    `prompt_recipes.discard` moved from `write` to `destructive`). Only the attribute declarations
    are parsed here; manual `inventory::submit!` ActionSpecs remain governed by the ledger sweep.
    A root with no actions source (a fixture tree) yields an empty map.
    """
    if root is None:
        return {}
    base = root / "crates" / "actions" / "src"
    if not base.is_dir():
        return {}
    effects: dict[str, str] = {}
    for path in sorted(base.rglob("*.rs")):
        try:
            text = read(path)
        except (OSError, UnicodeDecodeError):
            continue
        for block in ACTION_ATTR.findall(text):
            name = ACTION_ATTR_NAME.search(block)
            effect = ACTION_ATTR_EFFECT.search(block)
            if name and effect:
                effects[name.group(1)] = effect.group(1).strip().lower()
    return effects


def effect_disagreements(ledger: dict, declared: dict[str, str]) -> list[str]:
    """Proof-class action rows whose measured ledger effect disagrees with the declaration.

    A declaration in the proof classes (write/publish/destructive/spend/send) is the source of
    truth; when the sweep measured an effect on the row, it must be that class. A row the sweep
    never classed (`.effect` absent) is settled by `unclassified_declared_actions` against the
    bindings map instead.
    """
    failures: list[str] = []
    if not declared:
        return failures
    for row in ledger.get("rows", []):
        if row.get("kind") != "action":
            continue
        subject = row_action_subject(row)
        ledger_effect = evidence_effect(row)
        declared_effect = declared.get(subject)
        if (
            ledger_effect is not None
            and declared_effect in WRITE_CLASSES
            and ledger_effect != declared_effect
        ):
            failures.append(
                f"{row.get('id', f'action:{subject}')}: ledger effect {ledger_effect!r} disagrees "
                f"with the declared effect {declared_effect!r}"
            )
    return failures


def unclassified_declared_actions(
    ledger: dict,
    declared: dict[str, str],
    bindings: dict | None,
    root: pathlib.Path | None = None,
) -> list[str]:
    """Declared proof-class actions with no measured effect must be classified in the bindings map.

    #3382: an action declaring write/publish/destructive/spend/send whose row the sweep never
    classed (`.effect` absent) was invisible to the write gate, which iterates measured rows only.
    It is refused until the bindings map classifies it with the declared class: a binding whose
    target resolves, a residual with its reason, owner and review date, or a live probe.
    """
    if not declared:
        return []
    rows: dict[str, dict] = {}
    for row in ledger.get("rows", []):
        if row.get("kind") == "action":
            rows[row_action_subject(row)] = row
    sections: dict[str, dict] = {}
    if isinstance(bindings, dict):
        for key in ("bindings", "residuals", "live_probes"):
            part = bindings.get(key)
            if isinstance(part, dict):
                sections[key] = part
    failures: list[str] = []
    for name, declared_effect in sorted(declared.items()):
        if declared_effect not in WRITE_CLASSES:
            continue
        row = rows.get(name)
        if row is None:
            failures.append(
                f"action:{name}: declared effect {declared_effect!r} has no ledger row; run --build"
            )
            continue
        if evidence_effect(row) is not None:
            continue
        entry = None
        kind = ""
        for key, part in sections.items():
            if name in part:
                entry, kind = part[name], key
                break
        if entry is None:
            failures.append(
                f"action:{name}: declared effect {declared_effect!r} has no measured ledger effect "
                "and no binding or residual classification in scripts/claims/write-bindings.json"
            )
            continue
        if not isinstance(entry, dict):
            failures.append(f"action:{name}: its {kind} classification is not an object")
            continue
        entry_class = entry.get("class")
        if entry_class != declared_effect:
            failures.append(
                f"action:{name}: declared effect {declared_effect!r} has no measured ledger effect "
                f"and its {kind} class {entry_class!r} disagrees with the declaration"
            )
            continue
        if kind == "residuals":
            if not isinstance(entry.get("reason"), str) or not entry.get("reason").strip():
                failures.append(f"action:{name}: its residual has no reason")
            elif not isinstance(entry.get("owner"), str) or not entry.get("owner").strip():
                failures.append(f"action:{name}: its residual has no owner")
            elif not _valid_iso_date(entry.get("review_at")):
                failures.append(
                    f"action:{name}: residual review date {entry.get('review_at')!r} is not an ISO date"
                )
        elif kind == "bindings":
            target = entry.get("target")
            if isinstance(target, str) and "::" in target:
                resolves, detail = resolve_target(root or ROOT, target, name)
                if not resolves:
                    failures.append(
                        f"action:{name}: binding target {target!r} does not resolve: {detail}"
                    )
            else:
                failures.append(
                    f"action:{name}: binding target {target!r} is not <path>::<test fn>"
                )
    return failures


def write_run_entries(value: object) -> list[dict]:
    """The run entries in a write-runs document (a `runs` object or a bare list)."""
    if isinstance(value, dict):
        entries = value.get("runs")
    elif isinstance(value, list):
        entries = value
    else:
        entries = []
    return [entry for entry in entries or [] if isinstance(entry, dict)]


def load_write_runs(root: pathlib.Path | None) -> list[dict] | None:
    """The committed write-run register under `root`, or None when no root was given.

    A root that carries no `scripts/claims/write-runs.json` yields an empty list: a write-run
    citation then matches no entry and is refused rather than trusted.
    """
    if root is None:
        return None
    path = root / "scripts" / "claims" / "write-runs.json"
    if not path.is_file():
        return []
    try:
        return write_run_entries(json.loads(read(path)))
    except (json.JSONDecodeError, UnicodeDecodeError, OSError):
        return []


def write_run_disagreements(
    ledger: dict, entries: list[dict], source: str = "scripts/claims/write-runs.json"
) -> list[str]:
    """PROVEN/FALSE `write-run` rows must cite an actual entry in the write-run register.

    The citation is the triple `(run_id, test, revision)`; the verdict must also match the entry's
    recorded status (`passed` -> PROVEN, `failed` -> FALSE). A hand-injected run id that never
    ran — or a status the register contradicts — proves nothing. Scratch live-probe rows carry a
    different `probe_id` and are untouched by this rule.
    """
    failures: list[str] = []
    for row in ledger.get("rows", []):
        if row.get("kind") != "action":
            continue
        verdict = row.get("verdict")
        if verdict not in ("PROVEN", "FALSE"):
            continue
        evidence = row.get("evidence")
        if not isinstance(evidence, dict) or evidence.get("probe_id") != "write-run":
            continue
        row_id = row.get("id", "<no id>")
        run_id = evidence.get("run_id")
        test = evidence.get("test")
        revision = evidence.get("revision")
        expected = "passed" if verdict == "PROVEN" else "failed"
        matches = [
            entry
            for entry in entries
            if entry.get("run_id") == run_id
            and entry.get("test") == test
            and entry.get("revision") == revision
        ]
        if not matches:
            failures.append(
                f"{row_id}: {verdict} write-run cites run {run_id!r}, test {test!r} at revision "
                f"{revision!r}, which is not recorded in {source}"
            )
            continue
        statuses = sorted({str(entry.get("status")) for entry in matches})
        if expected not in statuses:
            failures.append(
                f"{row_id}: {verdict} write-run cites run {run_id!r}, test {test!r} at revision "
                f"{revision!r}, recorded in {source} as {', '.join(statuses) or 'absent'}, not "
                f"{expected!r}"
            )
    return failures


def check_rows(
    ledger: dict,
    *,
    staleness: bool,
    now: dt.datetime | None = None,
    write_rows: dict[str, str] | None = None,
    root: pathlib.Path | None = None,
    declared_effects: dict[str, str] | None = None,
    write_runs: object = None,
    bindings: dict | None = None,
    require_snapshot: bool = True,
) -> list[str]:
    """Every rule the ledger must satisfy. Pure, so the self-test drives it with fixtures.

    With a `root`, action declarations under `crates/actions/src` and the write-run register under
    `scripts/claims/write-runs.json` are read from it; callers testing fixtures may pass both
    explicitly, and a call with no root and no `write_runs` skips the run-provenance rule.
    `require_snapshot=False` (the `--allow-absent-snapshot` opt-in) skips ONLY the design-pack
    snapshot-absent refusal for a PROVEN project receipt; every other project proof rule still runs.
    """
    failures: list[str] = []
    if declared_effects is None:
        declared_effects = declared_action_effects(root)
    if write_runs is None:
        runs_entries = load_write_runs(root)
    else:
        runs_entries = write_run_entries(write_runs)
    if ledger.get("schema") != SCHEMA:
        failures.append(f"schema is {ledger.get('schema')!r}, expected {SCHEMA!r}")
    registry: dict[int, dict] | None = None
    if root is not None:
        programme_path = root / "docs" / "design" / "data" / "programme.json"
        if programme_path.is_file():
            programme_doc = json.loads(read(programme_path))
            embedded = programme_doc.get("issue_registry") if isinstance(programme_doc, dict) else None
            if isinstance(embedded, dict) and isinstance(embedded.get("issues"), list):
                registry = {
                    issue["number"]: issue
                    for issue in embedded.get("issues", [])
                    if isinstance(issue, dict) and "number" in issue
                }
    if write_rows is None:
        # The sweep records each action's effect in its own evidence, so the write set is in the
        # ledger. A caller may widen it with the bindings file's names.
        write_rows = {row["id"]: effect for row, effect in write_claim_rows(ledger)}
    # Every write, destructive, spend and send claim, whatever its proof: a test run or a scratch
    # receipt. Its receipt rule is the write gate (`--writes`), never the read rule below, so a
    # live-probe row a caller pruned from `write_rows` is still not held to a read receipt.
    write_class_ids = {row["id"] for row, _effect in write_claim_rows(ledger)}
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
            # A write claim is an execution, not an existence: the revision it ran at, the test
            # that ran and the run that carried it. A PROVEN row without them proves nothing.
            if row_id in write_rows:
                for field, problem in (
                    ("revision", "without the revision it ran at"),
                    ("test", "without the test name"),
                    ("run_id", "without the run id"),
                ):
                    value = evidence.get(field)
                    if not isinstance(value, str) or not value.strip():
                        failures.append(f"{row_id}: PROVEN write claim {problem}")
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
            if at > now + dt.timedelta(minutes=5):
                # A future timestamp passes every age window for as long as it is ahead of the
                # clock; it is a typing defect, not evidence (#2408 P4.2).
                failures.append(f"{row_id}: PROVEN recorded_at is in the future")
            file = evidence.get("file")
            if root is not None and isinstance(file, str) and file:
                path = root / file
                if not path.is_file():
                    failures.append(f"{row_id}: PROVEN evidence file {file} does not exist")
                elif sha256_file(path) != digest:
                    failures.append(
                        f"{row_id}: PROVEN evidence file {file} does not hash to its recorded sha256"
                    )
                if row.get("kind") == "project":
                    # #2497 P4 / U3.3: a PROVEN project names a green, in-window, behavioural
                    # receipt at the installed snapshot git_sha, its declared scenarios have
                    # succeeded runs and closure truth holds; the receipt itself is re-read here.
                    key = str(row.get("subject") or row_id.split(":", 1)[1])
                    try:
                        receipt = json.loads(read(path))
                    except (json.JSONDecodeError, OSError, UnicodeDecodeError) as error:
                        failures.append(f"{row_id}: PROVEN project receipt is unreadable: {error}")
                    else:
                        for problem in load_claim_truth().project_proof_problems(
                            root,
                            key,
                            receipt,
                            now,
                            window,
                            require_snapshot=require_snapshot,
                        ):
                            failures.append(
                                f"{row_id}: PROVEN project receipt is not proof: {problem}"
                            )
                        receipt_sha = (receipt.get("snapshot") or {}).get("git_sha")
                        detail_sha = (evidence.get("detail") or {}).get("snapshot_sha")
                        if not receipt_sha or receipt_sha != detail_sha:
                            failures.append(
                                f"{row_id}: PROVEN project receipt names snapshot "
                                f"{receipt_sha!r}, evidence names {detail_sha!r}"
                            )
            elif root is not None and row.get("kind") == "project":
                failures.append(
                    f"{row_id}: PROVEN project without an acceptance receipt evidence file"
                )
            if row.get("kind") == "action" and row_id not in write_class_ids:
                failures.extend(receipt_failures(row_id, evidence))
                # A read is proven by an observed conformance, not by a receipt alone: a row
                # whose detail does not record the output-schema check is not a proof.
                if (evidence.get("detail") or {}).get("conforms") is not True:
                    failures.append(
                        f"{row_id}: PROVEN action without an output-schema conformance record"
                    )
            if row.get("kind") == "action" and row_id not in write_class_ids:
                probe_id = evidence.get("probe_id")
                if probe_id not in ("read-proof", "write-run") and root is not None:
                    # A scratch-tenant live probe is proven by its own receipt, never by a
                    # bare evidence hash (#2084).
                    live_probes = (
                        (bindings or {}).get("live_probes")
                        if isinstance(bindings, dict)
                        else None
                    )
                    name = str(row.get("subject") or row_id.split(":", 1)[1])
                    entry = live_probes.get(name) if isinstance(live_probes, dict) else None
                    if not isinstance(entry, dict):
                        failures.append(
                            f"{row_id}: PROVEN action without a read-proof, write-run or "
                            "live-probe receipt"
                        )
                    else:
                        problem = live_probe_problem(root, name, entry)
                        if problem:
                            failures.append(f"{row_id}: PROVEN action live probe is not proof: {problem}")
            if row.get("kind") == "output":
                problem = output_proof_problem(row, root=root)
                if problem:
                    failures.append(
                        f"{row_id}: PROVEN output rests on page existence — page existence proves "
                        "the page, not the claim; a claim is PROVEN only by a scenario run keyed "
                        "by @verify, a live probe, a command receipt at a commit or CI at the "
                        f"merge SHA ({problem})"
                    )
            if row.get("kind") == "output-category":
                problem = category_proof_problem(row, ledger.get("rows", []), root=root)
                if problem:
                    failures.append(f"{row_id}: PROVEN output category outruns its sample: {problem}")
            if row.get("kind") == "screen":
                detail = evidence.get("detail") or {}
                if evidence.get("probe_id") != "screens" or detail.get("signed_in") is not True:
                    failures.append(f"{row_id}: PROVEN screen without a signed-in live probe")
                else:
                    controls = detail.get("controls_exercised") or {}
                    exercised = [
                        control
                        for control in (controls.get("exercised") or [])
                        if isinstance(control, dict) and control.get("api_ok")
                    ]
                    snapshot_match = bool(
                        detail.get("snapshot_declared")
                        and detail.get("snapshot_revision")
                        and detail.get("served_revision")
                        and detail.get("snapshot_revision") == detail.get("served_revision")
                    )
                    if not exercised and not snapshot_match:
                        failures.append(
                            f"{row_id}: PROVEN screen without an exercised 2xx control or a "
                            "matched snapshot revision"
                        )
            if row.get("kind") == "instrument":
                detail = evidence.get("detail") or {}
                if evidence.get("probe_id") != "instruments" or detail.get("self_test_exit") != 0:
                    failures.append(f"{row_id}: PROVEN instrument without a green self-test execution")
                if row.get("subject") == "check-outputs" and (
                    detail.get("fixture_exit") != 0 or not detail.get("mutated_exit")
                ):
                    failures.append(f"{row_id}: PROVEN instrument without the mutation refusal")
        if verdict == "FALSE" and not row.get("remediation_issue"):
            failures.append(f"{row_id}: FALSE without a remediation issue")
        if verdict in ("UNPROVEN", "HONEST-EMPTY") and not row.get("reason"):
            failures.append(f"{row_id}: {verdict} without a reason")
        if verdict != "PROVEN" and registry is not None:
            owner = row.get("remediation_issue")
            problem = owner_problem(registry, owner)
            if problem:
                failures.append(
                    f"{row_id}: {verdict} remediation_issue {owner} {problem}"
                )
    failures.extend(effect_disagreements(ledger, declared_effects))
    failures.extend(unclassified_declared_actions(ledger, declared_effects, bindings, root))
    if runs_entries is not None:
        failures.extend(write_run_disagreements(ledger, runs_entries))
    return failures


def require_claims(ledger: dict, claims: list[dict]) -> list[str]:
    have = {row.get("id") for row in ledger.get("rows", [])}
    return [
        f"{claim['id']}: claim source is not in the ledger" for claim in claims if claim["id"] not in have
    ]


# --------------------------------------------------------------------------- write bindings


def write_claim_rows(ledger: dict) -> list[tuple[dict, str]]:
    """The action rows the sweep measured as write-class (write/destructive/spend/send), with that effect.

    The deployed manifest is not available offline; the ledger is the record of what the sweep
    measured, so the row's own evidence is the class source. A row the sweep could not class (the
    action is not served) is not a write claim and stays UNPROVEN.
    """
    rows: list[tuple[dict, str]] = []
    for row in ledger.get("rows", []):
        if row.get("kind") != "action":
            continue
        detail = (row.get("evidence") or {}).get("detail")
        effect = detail.get("effect") if isinstance(detail, dict) else None
        if effect in WRITE_CLASSES:
            rows.append((row, effect))
    return rows


def _valid_iso_date(value: object) -> bool:
    """A residual's review date: an ISO 8601 calendar date (`YYYY-MM-DD`), never free prose."""
    if not isinstance(value, str) or not value.strip():
        return False
    try:
        dt.date.fromisoformat(value)
        return True
    except ValueError:
        return False


def load_bindings(path: pathlib.Path) -> dict:
    if not path.exists():
        raise ClaimError(f"{path} does not exist; it maps each write claim to its proof")
    try:
        document = json.loads(read(path))
    except json.JSONDecodeError as error:
        raise ClaimError(f"{path} is not JSON: {error}")
    if not isinstance(document, dict):
        raise ClaimError(f"{path} is not a JSON object")
    return document


def validate_bindings(document: dict) -> list[str]:
    """The bindings schema: schema 1, `bindings`, `residuals` and optional `live_probes`."""
    failures: list[str] = []
    if document.get("schema") != 1:
        failures.append(f"bindings schema is {document.get('schema')!r}, expected 1")
    bindings = document.get("bindings")
    residuals = document.get("residuals")
    live_probes = document.get("live_probes", {})
    if not isinstance(bindings, dict):
        failures.append("the bindings file has no bindings object")
        bindings = {}
    if not isinstance(residuals, dict):
        failures.append("the bindings file has no residuals object")
        residuals = {}
    if not isinstance(live_probes, dict):
        failures.append("the bindings file's live_probes is not an object")
        live_probes = {}
    for name, entry in bindings.items():
        if not isinstance(entry, dict):
            failures.append(f"action:{name}: a binding is not an object")
            continue
        target = entry.get("target")
        if not isinstance(target, str) or "::" not in target:
            failures.append(
                f"action:{name}: binding target {target!r} is not <path>::<test fn> or crate::<test>"
            )
        if entry.get("class") not in WRITE_CLASSES:
            failures.append(
                f"action:{name}: binding class {entry.get('class')!r} is not one of "
                f"{', '.join(WRITE_CLASSES)}"
            )
    for name, entry in residuals.items():
        if not isinstance(entry, dict):
            failures.append(f"action:{name}: a residual is not an object")
            continue
        if entry.get("class") not in WRITE_CLASSES:
            failures.append(
                f"action:{name}: residual class {entry.get('class')!r} is not one of "
                f"{', '.join(WRITE_CLASSES)}"
            )
        reason = entry.get("reason")
        if not isinstance(reason, str) or not reason.strip():
            failures.append(f"action:{name}: residual has no reason")
        # #2496: a residual is an owned gap — it names who resolves it and when it is reviewed.
        owner = entry.get("owner")
        if not isinstance(owner, str) or not owner.strip():
            failures.append(f"action:{name}: residual has no owner")
        review_at = entry.get("review_at")
        if not _valid_iso_date(review_at):
            failures.append(f"action:{name}: residual review date {review_at!r} is not an ISO date")
    for name, entry in live_probes.items():
        if not isinstance(entry, dict):
            failures.append(f"action:{name}: a live probe is not an object")
            continue
        receipt = entry.get("receipt")
        if not isinstance(receipt, str) or not receipt.strip():
            failures.append(f"action:{name}: live probe has no receipt path")
        if entry.get("class") not in WRITE_CLASSES:
            failures.append(
                f"action:{name}: live probe class {entry.get('class')!r} is not one of "
                f"{', '.join(WRITE_CLASSES)}"
            )
    return failures


def live_probe_problem(root: pathlib.Path, name: str, entry: dict) -> str | None:
    """Why a live probe receipt proves nothing, or None when it is a scratch-tenant round trip.

    The receipt is the probe's own record: it must exist under the repository root, parse, name
    the action it is bound to, and carry `proven: true` with a non-null read-back. A receipt that
    says it ran on another tenant is refused whatever else it claims.
    """
    receipt = entry.get("receipt")
    if not isinstance(receipt, str) or not receipt.strip():
        return "live probe has no receipt path"
    path = (root / receipt).resolve()
    if not _within(root, path):
        return f"live probe receipt {receipt!r} escapes the repository root"
    if not path.is_file():
        return f"live probe receipt {receipt!r} does not exist"
    try:
        document = json.loads(read(path))
    except (json.JSONDecodeError, UnicodeDecodeError) as error:
        return f"live probe receipt {receipt!r} is not JSON: {error}"
    if not isinstance(document, dict):
        return f"live probe receipt {receipt!r} is not a JSON object"
    observed = document.get("action")
    if document.get("tenant") != SCRATCH_TENANT:
        return (
            f"live probe receipt {receipt!r} is tenant {document.get('tenant')!r}, not "
            f"{SCRATCH_TENANT!r}"
        )
    if observed != name:
        return f"live probe receipt {receipt!r} names action {observed!r}, not {name!r}"
    if document.get("proven") is not True:
        return f"live probe receipt {receipt!r} is not proven"
    if document.get("read_back") is None:
        return f"live probe receipt {receipt!r} has no read-back"
    return None


def binding_test_name(entry: dict) -> str:
    target = entry.get("target")
    return target.rpartition("::")[2].strip() if isinstance(target, str) else ""


_RUST_FILE_INDEX: dict[str, dict] = {}
_STRING_LITERAL = re.compile(r'"((?:[^"\\]|\\.)*)"', re.DOTALL)


def _strip_rust_comments(text: str) -> str:
    """Remove `//` and `/* */` comments, keeping string and raw-string literals intact.

    A registry mention in a comment is not an invocation. The binding gate reads the literal
    arguments a test passes, so comments are stripped before anything is searched.
    """
    out: list[str] = []
    i, n = 0, len(text)
    while i < n:
        if text.startswith("//", i):
            newline = text.find("\n", i)
            i = n if newline == -1 else newline
        elif text.startswith("/*", i):
            close = text.find("*/", i + 2)
            i = n if close == -1 else close + 2
        elif text[i] == "r" and re.match(r'r(#*)"', text[i:]):
            match = re.match(r'r(#*)"', text[i:])
            shebang = match.group(1)
            start = i + len(match.group(0))
            end = text.find('"' + shebang, start)
            end = n if end == -1 else end + len(shebang) + 1
            out.append(text[i:end])
            i = end
        elif text[i] == '"':
            out.append(text[i])
            i += 1
            while i < n:
                out.append(text[i])
                if text[i] == "\\" and i + 1 < n:
                    out.append(text[i + 1])
                    i += 2
                    continue
                if text[i] == '"':
                    i += 1
                    break
                i += 1
        elif text[i] == "'":
            char = re.match(r"'(?:\\.|[^'\\])'", text[i:])
            if char:
                out.append(char.group(0))
                i += len(char.group(0))
            else:
                out.append(text[i])
                i += 1
        else:
            out.append(text[i])
            i += 1
    return "".join(out)


def _balanced_body(text: str, opening: int) -> str:
    """The braced body starting at `opening`, skipping braces inside string literals."""
    depth = 0
    i = opening
    in_string = False
    while i < len(text):
        char = text[i]
        if in_string:
            if char == "\\":
                i += 2
                continue
            if char == '"':
                in_string = False
        elif char == '"':
            in_string = True
        elif char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return text[opening:i + 1]
        i += 1
    return text[opening:]


def _rust_parse(path: pathlib.Path) -> dict:
    """The Rust file's functions (with their bodies and test markers), string consts and mods."""
    key = str(path)
    cached = _RUST_FILE_INDEX.get(key)
    if cached is not None:
        return cached
    text = _strip_rust_comments(read(path))
    fns: dict[str, list[tuple[bool, str]]] = {}
    for match in re.finditer(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)\s*(?:<[^>{]*>)?\s*\(", text):
        name = match.group(1)
        before = text[max(0, match.start() - 400):match.start()]
        is_test = bool(re.search(r"#\[(?:tokio::)?test[^\]]*\]", before))
        i = match.end() - 1
        depth = 0
        while i < len(text):
            if text[i] == "(":
                depth += 1
            elif text[i] == ")":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        opening = text.find("{", i)
        if opening == -1:
            continue
        fns.setdefault(name, []).append((is_test, _balanced_body(text, opening)))
    consts = {
        match.group(1): match.group(2)
        for match in re.finditer(
            r"\b(?:const|static)\s+([A-Za-z_][A-Za-z0-9_]*)\s*:\s*&(?:'static\s+)?str\s*=\s*\"([^\"]*)\"",
            text,
        )
    }
    mods = {
        match.group(2): match.group(1)
        for match in re.finditer(
            r"(?:#\[path\s*=\s*\"([^\"]+)\"\]\s*)?\bmod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;", text
        )
    }
    parsed = {"fns": fns, "consts": consts, "mods": mods}
    _RUST_FILE_INDEX[key] = parsed
    return parsed


def _within(root: pathlib.Path, path: pathlib.Path) -> bool:
    try:
        path.resolve().relative_to(root.resolve())
        return True
    except ValueError:
        return False


def _module_file(root: pathlib.Path, current: pathlib.Path, alias: str, parsed: dict):
    """Resolve `mod alias;` (including the `#[path = "..."]` form) to its file, inside `root`.

    A merged integration target (issue #1893) declares its shared helper modules once in the
    crate root `tests/all.rs`; a test file reaches them with `use crate::<alias>;`, so when the
    file itself carries no `mod alias;` declaration, fall back to the sibling `all.rs`.
    """
    declared = parsed["mods"].get(alias)
    if declared:
        candidate = (current.parent / declared).resolve()
        return candidate if candidate.is_file() and _within(root, candidate) else None
    base = current.parent / alias
    for candidate in (base.with_suffix(".rs"), base / "mod.rs"):
        if candidate.is_file() and _within(root, candidate):
            return candidate.resolve()
    crate_root = None
    for ancestor in current.parents:
        if not _within(root, ancestor):
            break
        candidate = ancestor / "all.rs"
        if ancestor.name == "tests" and candidate.is_file():
            crate_root = candidate
            break
    if crate_root is not None and crate_root.resolve() != current.resolve():
        root_parsed = _rust_parse(crate_root)
        declared = root_parsed["mods"].get(alias)
        if declared:
            candidate = (crate_root.parent / declared).resolve()
            if candidate.is_file() and _within(root, candidate):
                return candidate
        crate_base = crate_root.parent / alias
        for candidate in (crate_base.with_suffix(".rs"), crate_base / "mod.rs"):
            if candidate.is_file() and _within(root, candidate):
                return candidate.resolve()
    return None


def _rust_reachable_literals(root: pathlib.Path, path: pathlib.Path, name: str) -> set[str]:
    """Every string literal a test can pass to a call: its body, the helpers it calls, and consts.

    Follows calls in the same file, associated-function calls (`Type::fn`) defined in the file, and
    `Module::fn` calls resolved through the file's `mod` declarations. One direction only, so a
    mention that is not on the path from the test to an invocation does not count.
    """
    if not path.is_file():
        raise ClaimError(f"{path.relative_to(root)} does not exist under the repository root")
    parsed = _rust_parse(path)
    if name not in parsed["fns"]:
        raise ClaimError(f"{path.relative_to(root)} defines no fn named {name}")
    if not any(is_test for is_test, _ in parsed["fns"][name]):
        raise ClaimError(
            f"{path.relative_to(root)}::{name} is not a #[test] or #[tokio::test] function"
        )
    seen = {(path.resolve(), name)}
    queue = [(path.resolve(), name)]
    literals: set[str] = set()
    while queue:
        current, function = queue.pop(0)
        item = _rust_parse(current)
        bodies = [body for _, body in item["fns"].get(function, [])]
        for body in bodies:
            literals.update(match.group(1) for match in _STRING_LITERAL.finditer(body))
            for const_name, value in item["consts"].items():
                if re.search(rf"\b{re.escape(const_name)}\b", body):
                    literals.add(value)
            # `Module::fn(` (a module of this file) and `Type::fn(` (an associated function here)
            for alias, callee in re.findall(
                r"\b([A-Za-z_][A-Za-z0-9_]*)::([A-Za-z_][A-Za-z0-9_]*)\s*\(", body
            ):
                module = _module_file(root, current, alias, item)
                if module is not None and callee in _rust_parse(module)["fns"]:
                    key = (module, callee)
                elif callee in item["fns"]:
                    key = (current, callee)
                else:
                    continue
                if key not in seen:
                    seen.add(key)
                    queue.append(key)
            # Unqualified calls and method calls (`fixture.helper(`) defined in the same file.
            for callee in re.findall(
                r"(?<![:A-Za-z0-9_])([A-Za-z_][A-Za-z0-9_]*)\s*\(", body
            ):
                if callee in item["fns"] and (current, callee) not in seen:
                    seen.add((current, callee))
                    queue.append((current, callee))
            for callee in re.findall(r"\.([a-z_][A-Za-z0-9_]*)\s*\(", body):
                if callee in item["fns"] and (current, callee) not in seen:
                    seen.add((current, callee))
                    queue.append((current, callee))
    return literals


def resolve_target(root: pathlib.Path, target: str, action: str) -> tuple[bool, str]:
    """A target resolves only when it is a test that execution-references the bound action.

    `<path>::<test fn>` names the file; `crate::<test>` searches the workspace's Rust sources. The
    resolved function must carry `#[test]` / `#[tokio::test]` within a few lines above it, and its
    body (or the helpers it calls) must pass the action name to an invocation — a quoted literal,
    a string const with that value, or an `/api/actions/<name>/invocations` path. A same-named
    non-test, a test that names another action, and a test that only mentions the action in a
    comment all fail.
    """
    target = (target or "").strip()
    if "::" not in target:
        return False, "the target is not <path>::<test fn> or crate::<test>"
    head, _, rest = target.partition("::")
    name = rest.rsplit("::", 1)[-1].strip()
    if not name:
        return False, "the target names no test function"
    if not action:
        return False, "the target names no action to bind"
    if head == "crate":
        candidates = [
            path
            for path in sorted((root / "crates").rglob("*.rs"))
            if f"fn {name}" in read(path)
        ]
        if not candidates:
            return False, f"no Rust source under crates/ defines fn {name}"
    else:
        path = root / head
        if not _within(root, path):
            return False, f"{head} escapes the repository root"
        if not path.is_file():
            return False, f"{head} does not exist under the repository root"
        if not re.search(rf"\bfn\s+{re.escape(name)}\b", read(path)):
            return False, f"{head} defines no fn named {name}"
        candidates = [path]
    invocation = f"/api/actions/{action}/invocations"
    reasons: list[str] = []
    for path in candidates:
        try:
            literals = _rust_reachable_literals(root, path, name)
        except ClaimError as error:
            reasons.append(str(error))
            continue
        if action in literals or invocation in literals:
            return True, f"{path.relative_to(root)}::{name} invokes {action}"
        reasons.append(
            f"{path.relative_to(root)}::{name} is a test but neither its body nor the "
            f"helpers it calls names {action}"
        )
    return False, "; ".join(dict.fromkeys(reasons))


def check_writes(
    ledger: dict,
    document: dict,
    root: pathlib.Path,
    declared_effects: dict[str, str] | None = None,
    write_runs: object = None,
) -> tuple[list[str], dict]:
    """WRITE.1/WRITE.2: every write-class claim is bound to a resolving target, proven by a
    scratch-tenant live probe, or named as a residual.

    A claim that is none of the three is refused by name; a target that does not resolve, a live
    probe whose receipt proves nothing, and an action named twice are refused by name with the
    action. The ledger is never written by this check. A ledger effect, a binding class or a
    write-run citation that disagrees with the action declaration or the write-run register is
    refused by name.
    """
    failures = validate_bindings(document)
    if declared_effects is None:
        declared_effects = declared_action_effects(root)
    failures.extend(effect_disagreements(ledger, declared_effects))
    failures.extend(unclassified_declared_actions(ledger, declared_effects, document, root))
    runs_entries = load_write_runs(root) if write_runs is None else write_run_entries(write_runs)
    if runs_entries is not None:
        failures.extend(write_run_disagreements(ledger, runs_entries))
    bindings = document.get("bindings") if isinstance(document.get("bindings"), dict) else {}
    residuals = document.get("residuals") if isinstance(document.get("residuals"), dict) else {}
    live_probes = document.get("live_probes") if isinstance(document.get("live_probes"), dict) else {}
    action_effects: dict[str, str | None] = {}
    for row in ledger.get("rows", []):
        if row.get("kind") != "action":
            continue
        action_effects[row_action_subject(row)] = evidence_effect(row)
    measured = {name: effect for name, effect in action_effects.items() if effect in WRITE_CLASSES}
    for section, entries in (
        ("binding", bindings),
        ("residual", residuals),
        ("live probe", live_probes),
    ):
        for name in sorted(entries):
            entry = entries[name]
            if not isinstance(entry, dict):
                continue
            entry_class = entry.get("class")
            declared_effect = declared_effects.get(name)
            if (
                declared_effect in WRITE_CLASSES
                and entry_class in WRITE_CLASSES
                and entry_class != declared_effect
            ):
                failures.append(
                    f"action:{name}: {section} class {entry_class!r} disagrees with the declared "
                    f"effect {declared_effect!r}"
                )
    for name in sorted(set(bindings) & set(residuals)):
        failures.append(f"action:{name}: both bound and residual; a claim is one or the other")
    for name in sorted(set(live_probes) & set(bindings)):
        failures.append(
            f"action:{name}: both a live probe and a binding; a claim is one or the other"
        )
    for name in sorted(set(live_probes) & set(residuals)):
        failures.append(
            f"action:{name}: both a live probe and a residual; a claim is one or the other"
        )
    for name in sorted(set(bindings) | set(residuals) | set(live_probes)):
        if name not in action_effects:
            failures.append(
                f"action:{name}: the bindings file names it, but the ledger carries no action "
                "claim for it"
            )
        elif action_effects[name] is not None and action_effects[name] not in WRITE_CLASSES:
            failures.append(
                f"action:{name}: the bindings file names it, but the ledger measures it as "
                f"{action_effects[name]!r}, not a write, destructive, spend or send claim"
            )
    for name, effect in sorted(measured.items()):
        if name in live_probes:
            entry = live_probes[name]
            if not isinstance(entry, dict):
                continue  # validation refused it
            declared = entry.get("class")
            if declared in WRITE_CLASSES and declared != effect:
                failures.append(
                    f"action:{name}: live probe class {declared!r} disagrees with the measured "
                    f"effect {effect!r}"
                )
            problem = live_probe_problem(root, name, entry)
            if problem is not None:
                failures.append(f"action:{name}: {problem}")
        elif name in bindings:
            entry = bindings[name]
            if not isinstance(entry, dict):
                continue  # validation refused it
            declared = entry.get("class")
            if declared in WRITE_CLASSES and declared != effect:
                failures.append(
                    f"action:{name}: binding class {declared!r} disagrees with the measured "
                    f"effect {effect!r}"
                )
            target = entry.get("target")
            if isinstance(target, str) and "::" in target:
                resolves, detail = resolve_target(root, target, name)
                if not resolves:
                    failures.append(
                        f"action:{name}: binding target {target!r} does not resolve: {detail}"
                    )
        elif name in residuals:
            entry = residuals[name]
            if not isinstance(entry, dict):
                continue  # validation refused it
            declared = entry.get("class")
            if declared in WRITE_CLASSES and declared != effect:
                failures.append(
                    f"action:{name}: residual class {declared!r} disagrees with the measured "
                    f"effect {effect!r}"
                )
            reason = entry.get("reason")
            if not isinstance(reason, str) or not reason.strip():
                failures.append(f"action:{name}: residual has no reason")
        else:
            failures.append(
                f"action:{name}: no binding and no residual; a {effect} claim needs an execution"
            )
    # A live probe is validated even when the ledger's measured class is no longer in its
    # evidence (a re-recorded row), so a declared probe can never stand unread.
    for name in sorted(set(live_probes) - set(measured)):
        entry = live_probes[name]
        if not isinstance(entry, dict):
            continue  # validation refused it
        problem = live_probe_problem(root, name, entry)
        if problem is not None:
            failures.append(f"action:{name}: {problem}")
    classes: dict[str, int] = {}
    for effect in measured.values():
        classes[effect] = classes.get(effect, 0) + 1
    bound = sum(1 for name in measured if name in bindings or name in live_probes)
    stats = {
        "claims": len(measured),
        "bound": bound,
        "residual": sum(1 for name in measured if name in residuals),
        "unbound": sum(
            1
            for name in measured
            if name not in bindings and name not in residuals and name not in live_probes
        ),
        "live_probes": sum(1 for name in measured if name in live_probes),
        "classes": classes,
    }
    return failures, stats


_NEXTEST_LINE = re.compile(r"\b(PASS|FAIL)\s*\[[^\]]*\]\s*(?:\(\s*\d+/\d+\s*\)\s*)?([^\r\n]*)")
_LIBTEST_LINE = re.compile(r"\b([A-Za-z0-9_:]+)\s+\.\.\.\s+(ok|FAILED|ignored)\b")


def _nextest_name(rest: str) -> str:
    """The test's last `::` segment from a nextest line after the duration and `(n/m)` counter."""
    rest = re.sub(r"\s+\([^)]*\)\s*$", "", rest.strip())
    tokens = rest.split()
    return tokens[-1].rsplit("::", 1)[-1] if tokens else ""


def test_verdict(log: str, test: str) -> str | None:
    """The test's own PASS/FAIL from a cargo-nextest or libtest log; None when absent.

    nextest prints `PASS [ 0.12s] ( 1/2094) package path::to::name`; libtest prints
    `name ... ok`. Both are matched on the last `::` segment, the way the bindings name the
    function. A log that does not carry the test proves nothing, whatever the runs file typed.
    """
    saw_failure = False
    for match in _NEXTEST_LINE.finditer(log):
        if _nextest_name(match.group(2)) != test:
            continue
        if match.group(1) == "PASS":
            return "passed"
        saw_failure = True
    for match in _LIBTEST_LINE.finditer(log):
        if match.group(1).rsplit("::", 1)[-1] != test:
            continue
        if match.group(2) == "ok":
            return "passed"
        if match.group(2) == "FAILED":
            saw_failure = True
    return "failed" if saw_failure else None


def _run_log(entry: dict, runs_path: pathlib.Path, log_source) -> str | None:
    """The cited run's log: through the supplied live/offline source, or the entry's `log_file`."""
    run_id = entry.get("run_id")
    if log_source is not None:
        return log_source(run_id)
    log_file = entry.get("log_file")
    if isinstance(log_file, str) and log_file.strip():
        path = (runs_path.parent / log_file).resolve()
        if path.is_file():
            return read(path)
    return None


def record_runs(
    ledger: dict,
    runs: dict,
    document: dict,
    root: pathlib.Path,
    evidence_path: pathlib.Path,
    now: str | None = None,
    log_source=None,
    declared_effects: dict[str, str] | None = None,
) -> tuple[int, int, int, list[str]]:
    """WRITE.3/WRITE.4: one recorded run proves one bound action; a failed run is FALSE.

    A run applies to its named action, its named target, or (with neither) every binding whose
    test function it names; a run that names no binding is ignored, not guessed at. It must carry
    the revision, the test function and the run id — without all three the file is refused. The
    cited run's own output is then read (a `--run-log-dir` fixture, the entry's `log_file`, or a
    live `gh run view --log`) and the test must appear PASS there; a typed `status` that the log
    does not carry, or that disagrees with it, is refused. Only then is a passed run PROVEN and a
    failed run FALSE (with its remediation issue). Nothing is written until every run is accepted.

    The recorded `detail.effect` comes from the action's current declaration (when it names a
    write class) and otherwise from the binding's class — never from the row's prior detail, which
    may be a stale observation. A binding class that disagrees with a declared write-class effect
    is refused rather than silently recorded.
    """
    failures = validate_bindings(document)
    if declared_effects is None:
        declared_effects = declared_action_effects(root)
    bindings = document.get("bindings") if isinstance(document.get("bindings"), dict) else {}
    if runs.get("schema") != 1:
        failures.append(f"runs schema is {runs.get('schema')!r}, expected 1")
    runs_rows = runs.get("runs")
    if not isinstance(runs_rows, list):
        raise ClaimError("the runs file has no runs array")
    by_id = {row.get("id"): row for row in ledger.get("rows", [])}
    digest = sha256_file(evidence_path)
    recorded_at = now or iso_now()
    proven = failed = ignored = 0
    for index, entry in enumerate(runs_rows):
        label = f"run {index}"
        if not isinstance(entry, dict):
            failures.append(f"{label}: is not an object")
            continue
        test = entry.get("test")
        revision = entry.get("revision")
        run_id = entry.get("run_id")
        status = entry.get("status")
        absent = [
            field
            for field, value in (("revision", revision), ("test", test), ("run id", run_id))
            if not isinstance(value, str) or not value.strip()
        ]
        if absent:
            failures.append(f"{label}: no {', no '.join(absent)}; a run proves nothing without them")
            continue
        if status is not None and status not in ("passed", "failed"):
            failures.append(f"{label} ({test}): status {status!r} is neither 'passed' nor 'failed'")
            continue
        remediation = entry.get("remediation_issue")
        if status == "failed" and (not isinstance(remediation, str) or not remediation.strip()):
            failures.append(f"{label} ({test}): a failed run must name its remediation issue")
            continue
        log = _run_log(entry, evidence_path, log_source)
        if log is None:
            failures.append(
                f"{label} ({test}): no test output for run {run_id}; a typed status proves "
                "nothing (supply --run-log-dir or --live)"
            )
            continue
        observed = test_verdict(log, test)
        if observed is None:
            failures.append(
                f"{label} ({test}): run {run_id}'s log does not contain the test; it proves nothing"
            )
            continue
        if status is not None and status != observed:
            failures.append(
                f"{label} ({test}): the file says {status!r} but run {run_id}'s log says "
                f"{observed!r}"
            )
            continue
        status = observed
        if status == "failed" and (not isinstance(remediation, str) or not remediation.strip()):
            failures.append(f"{label} ({test}): a failed run must name its remediation issue")
            continue
        action = entry.get("action")
        target = entry.get("target")
        if isinstance(action, str) and action.strip():
            if action not in bindings:
                failures.append(f"{label}: action {action} has no binding in the bindings file")
                continue
            names = [action]
        elif isinstance(target, str) and target.strip():
            names = sorted(
                name
                for name, item in bindings.items()
                if isinstance(item, dict) and item.get("target") == target
            )
            if not names:
                failures.append(f"{label}: target {target!r} is not bound to any action")
                continue
        else:
            names = sorted(
                name
                for name, item in bindings.items()
                if isinstance(item, dict) and binding_test_name(item) == test
            )
            if not names:
                ignored += 1
                continue
        before = len(failures)
        matched = 0
        for name in names:
            item = bindings.get(name)
            if not isinstance(item, dict):
                failures.append(f"{label}: action {name} has no usable binding")
                continue
            bound_test = binding_test_name(item)
            if bound_test != test:
                failures.append(
                    f"{label}: test {test!r} is not the test {bound_test!r} bound to action {name}"
                )
                continue
            declared_effect = declared_effects.get(name)
            binding_class = item.get("class")
            if (
                declared_effect in WRITE_CLASSES
                and binding_class in WRITE_CLASSES
                and binding_class != declared_effect
            ):
                failures.append(
                    f"{label}: action {name}'s binding class {binding_class!r} disagrees with "
                    f"the declared effect {declared_effect!r}"
                )
                continue
            resolves, detail = resolve_target(root, item.get("target", ""), name)
            if not resolves:
                failures.append(
                    f"{label}: action {name}'s bound target {item.get('target')!r} does not "
                    f"resolve: {detail}"
                )
                continue
            row = by_id.get(f"action:{name}")
            if row is None:
                failures.append(f"{label}: action {name} is bound but the ledger has no row for it")
                continue
            effect = declared_effect if declared_effect in WRITE_CLASSES else binding_class
            row["verified_by"] = entry.get("runner") or "verify-claims --writes --record-runs"
            row["evidence"] = {
                "probe_id": "write-run",
                "sha256": digest,
                "revision": revision,
                "test": test,
                "run_id": run_id,
                "recorded_at": recorded_at,
                "detail": {
                    "effect": effect,
                    "target": item.get("target"),
                    "status": status,
                },
            }
            if status == "passed":
                row["verdict"] = "PROVEN"
                row["reason"] = f"the bound test {test} passed at {revision} (run {run_id})"
                row["remediation_issue"] = None
                proven += 1
            else:
                row["verdict"] = "FALSE"
                row["reason"] = f"the bound test {test} failed at {revision} (run {run_id})"
                row["remediation_issue"] = remediation
                failed += 1
            matched += 1
        if matched == 0 and len(failures) == before:
            ignored += 1
    return proven, failed, ignored, failures


def residual_report(ledger: dict, document: dict) -> dict:
    """The exact residual set: counts by class, by (class, reason), and a residual proven.

    A residual is a named gap, so a residual row reported PROVEN is a contradiction, counted in
    `proven` and reported by id so `--summary` can refuse it.
    """
    measured = {row["subject"]: effect for row, effect in write_claim_rows(ledger)}
    ledger_ids = {row.get("id") for row in ledger.get("rows", [])}
    bindings = document.get("bindings") if isinstance(document.get("bindings"), dict) else {}
    residuals = document.get("residuals") if isinstance(document.get("residuals"), dict) else {}
    live_probes = document.get("live_probes") if isinstance(document.get("live_probes"), dict) else {}
    by_class: dict[str, int] = {}
    by_reason: dict[tuple[str, str], int] = {}
    by_owner: dict[str, int] = {}
    unowned: list[str] = []
    unmeasured = 0
    for name, entry in sorted(residuals.items()):
        if not isinstance(entry, dict):
            continue
        effect = measured.get(name) or entry.get("class") or "unmeasured"
        if f"action:{name}" not in ledger_ids:
            unmeasured += 1
        reason = (entry.get("reason") or "").strip() or "<no reason>"
        by_class[effect] = by_class.get(effect, 0) + 1
        by_reason[(effect, reason)] = by_reason.get((effect, reason), 0) + 1
        owner = entry.get("owner")
        if isinstance(owner, str) and owner.strip() and _valid_iso_date(entry.get("review_at")):
            by_owner[owner] = by_owner.get(owner, 0) + 1
        else:
            unowned.append(f"action:{name}")
    rows = {row.get("id"): row for row in ledger.get("rows", [])}
    proven = [
        f"action:{name}"
        for name in residuals
        if (rows.get(f"action:{name}") or {}).get("verdict") == "PROVEN"
    ]
    return {
        "claims": len(measured),
        "bound": sum(
            1 for name in measured if name in bindings or name in live_probes
        ),
        "unbound": sum(
            1
            for name in measured
            if name not in bindings and name not in residuals and name not in live_probes
        ),
        "residuals": sum(1 for entry in residuals.values() if isinstance(entry, dict)),
        "by_class": by_class,
        "by_reason": by_reason,
        "by_owner": by_owner,
        "unowned": unowned,
        "unmeasured": unmeasured,
        "proven": sorted(proven),
    }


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


def refuse_programme_tenant(target_tenant: str, programme_tenant: str) -> str | None:
    """WRITE.6: the scratch-tenant guard. A probe aimed at the programme tenant is refused
    before any invocation.

    A live write probe passes the tenant it is about to act in and the programme tenant it must
    never touch; any non-None return is the refusal and the probe must not run. An empty target
    is refused too: an unset `X-Active-Tenant` falls back to the token's membership, which is how
    a "scratch" probe lands on the programme tenant. An unconfigured programme tenant refuses
    every probe (fail closed).
    """
    target = (target_tenant or "").strip()
    programme = (programme_tenant or "").strip()
    if not programme:
        return "refused: the programme tenant is not configured; no scratch probe may run"
    if not target:
        return (
            "refused: the probe names no tenant; an unset tenant falls back to the token's "
            "membership"
        )
    if target.lower() == programme.lower():
        return f"refused: the probe targets the programme tenant {target!r}"
    return None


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
    # anchor_id — the compiled context manifest's first anchor kind is `run`, so a run id is a
    # real anchor for the probe (#2997: context.manifest_get needs no input fixture gap).
    ("context.manifest_get", "anchor_id"): ("runs.list", {}, "id"),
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
    # prompt_recipes.get with no version reads the key's active version, so its key comes from an
    # active list row; prompt_recipes.diff compares two existing versions of one key, so its sides
    # come from the key's own list page (newest version first, any status readable): the first and
    # second rows, so the probe compares two distinct versions.
    ("prompt_recipes.get", "key"): ("prompt_recipes.list", {"status": "active"}, "key"),
    ("prompt_recipes.diff", "key"): ("prompt_recipes.list", {}, "key"),
    ("prompt_recipes.diff", "from_version"): (
        "prompt_recipes.list",
        {"key": "$key"},
        "version",
        "items",
        0,
    ),
    ("prompt_recipes.diff", "to_version"): (
        "prompt_recipes.list",
        {"key": "$key"},
        "version",
        "items",
        1,
    ),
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
    # --- Deterministic discoveries for #3011 residuals ---
    ("capabilities.get", "capability_id"): ("capabilities.list", {}, "id"),
    ("benefits.measurement_list", "programme_id"): ("programmes.list", {}, "id"),
    ("benefits.report", "programme_id"): ("programmes.list", {}, "id"),
    ("authority.autonomy", "capability_id"): ("capabilities.list", {}, "id"),
    ("annotations.list", "run_id"): ("runs.list", {}, "id"),
    ("blog.metrics", "project_id"): ("development_projects.list", {}, "project_id"),
    ("blog.metrics", "programme_id"): ("programmes.list", {}, "id"),
    ("blog.metrics", "tranche_id"): ("tranches.list", {"programme_id": "$programme_id"}, "id"),
    ("blog.pr_status", "repository_id"): ("repositories.list", {}, "id"),
    ("metrics.job", "run_id"): ("runs.list", {}, "id"),
    ("registers.list", "project_id"): ("development_projects.list", {}, "project_id"),
    ("registers.list", "programme_id"): ("programmes.list", {}, "id"),
    ("trace_links.view", "run_id"): ("runs.list", {}, "id"),
    ("trace_links.view", "requirement_id"): ("requirements.list", {}, "id"),
    ("procedures.get", "procedure_id"): ("procedures.list", {}, "id"),
    ("process_maps.get", "map_id"): ("process_maps.list", {}, "id"),
    ("processes.get", "process_id"): ("processes.list", {}, "id"),
    ("runs.checkpoints_get", "run_id"): ("runs.list", {}, "id"),
    ("studio.presence_list", "document_id"): ("documents.list", {}, "id"),
    ("studio.presence_report", "document_id"): ("documents.list", {}, "id"),
    ("studio.timeline_get", "document_id"): ("documents.list", {}, "id"),
    ("studio.timeline_revisions", "document_id"): ("documents.list", {}, "id"),
    ("storyboards.get", "id"): ("storyboards.list", {}, "id"),
    ("storyboards.branches", "storyboard_id"): ("storyboards.list", {}, "id"),
    ("coding_jobs.get", "id"): ("coding_jobs.list", {}, "id", "jobs"),
    ("coding_jobs.events", "id"): ("coding_jobs.list", {}, "id", "jobs"),
    ("coding_jobs.files", "id"): ("coding_jobs.list", {}, "id", "jobs"),
    ("coding_workspaces.read", "id"): ("coding_workspaces.list", {}, "id", "workspaces"),
    ("coding_workspaces.diff", "id"): ("coding_workspaces.list", {}, "id", "workspaces"),
    ("coding_workspaces.tree", "id"): ("coding_workspaces.list", {}, "id", "workspaces"),
    ("coding_workspaces.blob", "id"): ("coding_workspaces.list", {}, "id", "workspaces"),
    ("coding_workspaces.search", "id"): ("coding_workspaces.list", {}, "id", "workspaces"),
    ("coding_workspaces.status", "id"): ("coding_workspaces.list", {}, "id", "workspaces"),
    ("coding_workspaces.symbols", "id"): ("coding_workspaces.list", {}, "id", "workspaces"),
    ("coding_workspaces.architecture", "id"): ("coding_workspaces.list", {}, "id", "workspaces"),
    ("coding_workspaces.diagrams", "id"): ("coding_workspaces.list", {}, "id", "workspaces"),
    ("coding_workspaces.graph", "id"): ("coding_workspaces.list", {}, "id", "workspaces"),
    ("coding_workspaces.impact", "id"): ("coding_workspaces.list", {}, "id", "workspaces"),
    ("coding_workspaces.revisions", "id"): ("coding_workspaces.list", {}, "id", "workspaces"),
    ("coding_workspaces.traceability", "id"): ("coding_workspaces.list", {}, "id", "workspaces"),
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
    ("blog.vocabulary_fetch", "reference"): "main",
    # The renderer refuses `{}` (no kind): a minimal closed slice naming the embedded DeliveryModel
    # digest is a valid facts document, so the read route is proved without recording a certificate.
    ("proofs.render", "facts_canonical"): '{"kind":"slice","model_sha256":"c142c4d3d3b47bfabfb0a877cfe7e2b0e242a957399c5ebbdfb584564c451a44","present":[],"required":[],"spec_sha256":"0000000000000000000000000000000000000000000000000000000000000000","state":"closed"}',
    # A theorem name is a Lean identifier: the generic placeholder's hyphen answers 422
    # (measured 2026-12-17).
    ("proofs.render", "theorem"): "VerifyClaims",
    # A real stored-artifact duplication analyze job (the 2026-12-19 LIVE.2 proof run) so the
    # artifact read reaches the service with a job id that has a `duplication_report`; the
    # synthetic placeholder answers 422 (`measured 2026-12-18`).
    ("coding_jobs.artifacts", "id"): "72cb3629-0fcb-45a9-90e2-2dd2f5f35879",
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
    if "const" in schema:
        return schema["const"], ""
    if "anyOf" in schema or "oneOf" in schema:
        branches = schema.get("anyOf") or schema.get("oneOf")
        # A branch may carry only `required` while the parent carries `properties` (JSON Schema
        # idiom used by several action schemas); merge the parent fields into each branch.
        base = {key: value for key, value in schema.items() if key not in ("anyOf", "oneOf")}
        for branch in branches:
            branch = branch if isinstance(branch, dict) else {}
            merged = {**base, **branch}
            props = {**(base.get("properties") or {}), **(branch.get("properties") or {})}
            if props:
                merged["properties"] = props
            required = list(dict.fromkeys(
                list(base.get("required") or []) + list(branch.get("required") or [])
            ))
            if required:
                merged["required"] = required
            value, missing = synth_input(merged, root, action, values, resolve)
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
    if "const" in schema:
        return schema["const"], ""
    if (action, field) in STRUCTURED_LITERALS:
        return STRUCTURED_LITERALS[(action, field)], ""
    if "anyOf" in schema or "oneOf" in schema:
        branches = schema.get("anyOf") or schema.get("oneOf")
        base = {key: value for key, value in schema.items() if key not in ("anyOf", "oneOf")}
        for branch in branches:
            branch = branch if isinstance(branch, dict) else {}
            merged = {**base, **branch}
            props = {**(base.get("properties") or {}), **(branch.get("properties") or {})}
            if props:
                merged["properties"] = props
            required = list(dict.fromkeys(
                list(base.get("required") or []) + list(branch.get("required") or [])
            ))
            if required:
                merged["required"] = required
            value, missing = synth_field(merged, root, action, field, values, resolve)
            if not missing:
                return value, ""
        return None, f"input fixture absent ({field}: no branch is satisfiable)"
    if "enum" in schema and schema["enum"]:
        return schema["enum"][0], ""
    kind = schema.get("type")
    if isinstance(kind, list):
        kind = next((item for item in kind if item != "null"), None)
    if schema.get("format") == "uuid" or (action, field) in RESOLVE:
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
        if field == "repo":
            return "nonagenticai/conveyor", ""
        if schema.get("format") == "date-time":
            if field in ("until", "end", "to"):
                return "2027-01-01T00:00:00Z", ""
            return "2026-01-01T00:00:00Z", ""
        if schema.get("format") == "date":
            return "2026-01-01", ""
        if field.endswith("_base64"):
            return "YSxiCjEsMgo=", ""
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
        props = schema.get("properties") or {}
        required = schema.get("required") or []
        out = {}
        for name in required:
            subschema = props.get(name) or {}
            value, missing = synth_field(subschema, root, action, name, values, resolve)
            if missing:
                return None, missing
            out[name] = value
        return out, ""
    if kind is None:
        return {}, ""
    if kind == "null":
        return None, ""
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
        # dotted path (`data.rows`). A bare array still wins over the key. An optional fifth
        # element picks the row (0-based, default 0) so two fields can discover distinct siblings.
        envelope = rest[0] if rest else "items"
        row_index = int(rest[1]) if len(rest) > 1 else 0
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
        if not isinstance(items, list) or len(items) <= row_index:
            return None, f"input fixture absent ({field}): {discovery} returned no row {row_index}"
        row = items[row_index]
        if not isinstance(row, dict) or row.get(item_field) in (None, ""):
            return None, (
                f"input fixture absent ({field}): no {item_field} on {discovery}'s row {row_index}"
            )
        return row[item_field], ""

    return resolve


# The authors a published output may not carry: a test identity is not a person behind a gate.
TEST_IDENTITY_AUTHORS = {"conveyor-e2e", "FR Test"}


def classify_output_gate(
    gate: str | None, resolved: bool | None, author: str | None
) -> tuple[str | None, str | None]:
    """The verdict a published output earns from its gate and its author.

    `(None, None)` means the caller keeps its own handling (no gate and no test author).
    `resolved` is None when the run carried no bearer and could not check the approval.
    """
    if author in TEST_IDENTITY_AUTHORS:
        return "FALSE", f"a test identity ({author}) authors a published output"
    if gate is None:
        return None, None
    if resolved is None:
        return "UNPROVEN", "gate recorded; the run did not resolve it (no bearer)"
    if resolved:
        return "PROVEN", "the gate names a recorded approval"
    return "FALSE", f"the gate {gate} names no approval"


def _proof_commit(proof: dict, kind: str) -> str:
    """The 40-hex commit a proof is bound to, from its kind's own field."""
    if kind == "command_receipt":
        return str(proof.get("revision") or proof.get("commit") or "")
    if kind == "ci_merge_sha":
        return str(proof.get("head_sha") or proof.get("commit") or "")
    return str(proof.get("commit") or "")


def behavioural_proof_problem(
    proof: object, kind: str | None = None, *, root: pathlib.Path | None = None
) -> str | None:
    """Why a recorded behavioural proof does not prove its claim, or None when it does.

    The four accepted proof kinds (2026-12-25 remediation U3.3, audit-tightened):
      * `scenario_run` — a succeeded run at a 40-hex commit, keyed by its `@verify` id, with a
        non-empty `scenario_keys` list carrying that id, checked against the snapshot's
        `work.json` by `run_id`;
      * `live_probe` — a 2xx (or operator exit 0) probe at a 40-hex commit with its probe
        URL/action, output sha256, deployed revision and verifier;
      * `command_receipt` — a non-trivial behavioural command with an existing in-repo target
        (never `true`, shell-masked, vacuous-selected, a self-test, a record read or a static
        mapping gate) with exit 0 at a 40-hex commit, its output sha256 and the verifier;
      * `ci_merge_sha` — a green CI conclusion at a 40-hex merge SHA with its run id and check.
    A page served under a resolved gate is a page observation, never a proof of the claim. The
    proof schema is lexical and self-reported: it binds receipts and fields, but cannot prove
    that an existing harness semantically tests the claim.
    """
    if not isinstance(proof, dict):
        return "a behavioural proof is a JSON object naming its kind and receipt"
    chosen = str(kind or proof.get("kind") or "").strip()
    if chosen not in PROOF_KINDS:
        return f"proof kind {chosen or None!r} is not one of {', '.join(PROOF_KINDS)}"
    commit = _proof_commit(proof, chosen)
    if not HEX40.match(commit):
        return f"a {chosen} proof names no 40-hex commit (got {commit or None!r})"
    if chosen == "scenario_run":
        run_id = str(proof.get("run_id") or "").strip()
        if not run_id:
            return "a scenario_run proof names no run_id"
        keys = proof.get("scenario_keys")
        if not isinstance(keys, list) or not keys or not all(str(item).strip() for item in keys):
            return "a scenario_run proof carries no scenario_keys"
        key_list = [str(item).strip() for item in keys]
        scenario = str(
            proof.get("verify")
            or proof.get("scenario_key")
            or proof.get("scenario")
            or ""
        ).strip()
        if not scenario:
            return "a scenario_run proof names no @verify id or scenario key"
        if scenario not in key_list:
            return f"the scenario_run scenario_keys do not carry {scenario!r}"
        if str(proof.get("status") or "").lower() != "succeeded":
            return f"the scenario run status is {proof.get('status')!r}, not succeeded"
        problem = load_claim_truth()._scenario_run_evidence_problem(
            root, None, run_id, key_list, scenario
        )
        if problem:
            return f"scenario_run proof: {problem}"
        return None
    if chosen == "live_probe":
        exit_code = proof.get("exit")
        http_status = proof.get("http_status", proof.get("status_code"))
        if http_status is None:
            http_status = proof.get("status")
        ok = (isinstance(exit_code, int) and (exit_code == 0 or 200 <= exit_code < 300)) or (
            isinstance(http_status, int) and 200 <= http_status < 300
        )
        if not ok:
            return (
                "a live_probe proof records no 2xx HTTP status or operator exit 0 "
                f"(exit {exit_code!r}, status {http_status!r})"
            )
        digest = str(proof.get("output_sha256") or proof.get("sha256") or "")
        if not HEX64.match(digest):
            return "a live_probe proof records no sha256 output hash"
        if not str(proof.get("revision") or proof.get("deployed_revision") or "").strip():
            return "a live_probe proof names no deployed revision"
        target = next(
            (
                str(proof.get(key) or "").strip()
                for key in ("command", "url", "action", "endpoint", "path", "route")
                if str(proof.get(key) or "").strip()
            ),
            "",
        )
        if not target:
            return "a live_probe proof names no probe URL/action"
        if not str(proof.get("verified_by") or "").strip():
            return "a live_probe proof names no verifier"
        return None
    if chosen == "command_receipt":
        command = str(proof.get("command") or "")
        if not command.strip():
            return "a command_receipt proof names no command"
        command_problem = load_claim_truth().behavioural_command_problem(
            command, root=root
        )
        if command_problem:
            return f"command_receipt proof: {command_problem}"
        if proof.get("exit") != 0:
            return f"the command receipt exit is {proof.get('exit')!r}, not 0"
        digest = str(proof.get("output_sha256") or proof.get("sha256") or "")
        if not HEX64.match(digest):
            return "a command_receipt proof records no sha256 output hash"
        if not str(proof.get("verified_by") or "").strip():
            return "a command_receipt proof names no verifier"
        return None
    # ci_merge_sha
    if not str(proof.get("run_id") or "").strip():
        return "a ci_merge_sha proof names no run_id"
    if str(proof.get("conclusion") or "").lower() != "success":
        return f"the CI conclusion is {proof.get('conclusion')!r}, not success"
    if not str(proof.get("check") or proof.get("job") or "").strip():
        return "a ci_merge_sha proof names no check"
    return None


def behavioural_proof_of(row: dict) -> object:
    """The behavioural proof recorded on a claim row (`evidence.proof`, else `detail.proof`)."""
    evidence = row.get("evidence") if isinstance(row.get("evidence"), dict) else {}
    if isinstance(evidence.get("proof"), dict):
        return evidence.get("proof")
    detail = evidence.get("detail")
    if isinstance(detail, dict) and isinstance(detail.get("proof"), dict):
        return detail.get("proof")
    if str(evidence.get("kind") or "") in PROOF_KINDS:
        return evidence
    return None


def _receipt_content_problem(
    document: object, proof: dict, proof_commit: str
) -> str | None:
    """Why a hashed proof receipt file does not carry the ledger proof, or None when it does.

    The receipt file is parsed: it must be a JSON object that carries the proof's fields with
    equal values, a 40-hex commit equal to the proof commit and a successful result. A ledger
    row pointing at any hash-matching `{}` file is refused.
    """
    if not isinstance(document, dict):
        return "the proof receipt file is not a JSON object"
    file_proof = document.get("proof") if isinstance(document.get("proof"), dict) else None
    if file_proof is None and str(document.get("kind") or "").strip():
        file_proof = document
    if not isinstance(file_proof, dict) or not file_proof:
        return "the proof receipt file carries no proof object matching the claim"
    for key, value in proof.items():
        if file_proof.get(key) != value:
            return (
                f"the proof receipt file's proof field {key!r} does not match the ledger proof"
            )
    kind = str(proof.get("kind") or "")
    file_commit = (
        document.get("commit") if "commit" in document else _proof_commit(file_proof, kind)
    )
    if not HEX40.match(str(file_commit or "")):
        return "the proof receipt file names no 40-hex commit"
    if str(file_commit) != proof_commit:
        return (
            f"the proof receipt file commit {file_commit!r} does not match the proof commit "
            f"{proof_commit!r}"
        )
    if "result" in document or "result" in file_proof:
        result = document.get("result") if "result" in document else file_proof.get("result")
        if str(result or "").strip().lower() not in (
            "pass", "passed", "success", "succeeded", "ok", "true",
        ):
            return f"the proof receipt file result {result!r} is not a pass"
    else:
        outcome = file_proof.get(
            "status", file_proof.get("conclusion", file_proof.get("exit"))
        )
        ok = (
            (isinstance(outcome, int) and (outcome == 0 or 200 <= outcome < 300))
            or str(outcome or "").strip().lower()
            in ("succeeded", "success", "passed", "pass", "ok")
        )
        if not ok:
            return f"the proof receipt file carries no successful result (got {outcome!r})"
    return None


def output_proof_problem(row: dict, root: pathlib.Path | None = None) -> str | None:
    """Why an output claim has no valid behavioural proof, or None when its proof is bound.

    Page existence (a 200 page under a resolved publication gate) is not a proof of the claim:
    it proves only that the page is served. A behavioural proof must be bound to a hashed
    receipt/evidence file (`evidence.file` exists under the root and hashes to
    `evidence.sha256`), name its 40-hex proof commit in `evidence.commit`, and the parsed
    receipt file must carry the ledger proof fields, commit and successful result. The rule
    remains lexical/self-reported for semantic relevance of a declared harness.
    """
    proof = behavioural_proof_of(row)
    if proof is None:
        return (
            "page existence proves the page, not the claim: no scenario run keyed by @verify, "
            "live probe, command receipt at a commit or CI at the merge SHA is recorded"
        )
    evidence = row.get("evidence") if isinstance(row.get("evidence"), dict) else {}
    relative = evidence.get("file")
    digest = str(evidence.get("sha256") or "")
    if not isinstance(relative, str) or not relative.strip():
        return (
            "the behavioural proof is not bound to a hashed receipt/evidence file "
            "(evidence.file is absent)"
        )
    if not HEX64.match(digest):
        return "the behavioural proof receipt names no sha256 evidence hash"
    if not isinstance(root, pathlib.Path):
        return "the behavioural proof cannot be verified without the repository root"
    path = root / relative
    if not _within(root, path):
        return f"the proof receipt {relative!r} escapes the repository root"
    if not path.is_file():
        return f"the proof receipt {relative!r} does not exist"
    if sha256_file(path) != digest:
        return f"the proof receipt {relative!r} does not hash to its recorded sha256"
    kind = proof.get("kind") if isinstance(proof, dict) else None
    problem = behavioural_proof_problem(proof, kind, root=root)
    if problem:
        return problem
    proof_commit = _proof_commit(proof, str(kind or ""))
    evidence_commit = str(evidence.get("commit") or "")
    if not HEX40.match(evidence_commit):
        return (
            "the behavioural proof receipt names no 40-hex commit "
            "(evidence.commit is absent)"
        )
    if evidence_commit != proof_commit:
        return (
            f"the proof commit {proof_commit!r} does not match the receipt commit "
            f"{evidence_commit!r}"
        )
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as error:
        return f"the proof receipt {relative!r} is not readable JSON: {error}"
    content_problem = _receipt_content_problem(document, proof, proof_commit)
    if content_problem:
        return content_problem
    return None


def category_proof_problem(
    row: dict, rows: list[dict] | None = None, root: pathlib.Path | None = None
) -> str | None:
    """Why a PROVEN output category outruns its member rows, or None when it does not.

    The verdict is validated against the ledger's own output rows, never the row's recorded
    counters: a stratified sample of the category's members must each be PROVEN with a valid
    behavioural proof, served under a resolved gate by a non-test author and not a skeleton.
    """
    subject = str(row.get("subject") or row.get("category") or "")
    members = [
        item
        for item in (rows or [])
        if isinstance(item, dict)
        and item.get("kind") == "output"
        and str(item.get("category") or "uncategorised") == subject
    ]
    if not members:
        return f"the category {subject!r} has no member output rows to validate its sample"
    sample = stratified_sample(members, CATEGORY_SAMPLE)
    if not sample:
        return f"the category {subject!r} has no sampled member rows"
    for item in sample:
        if item.get("verdict") != "PROVEN":
            return (
                f"sampled member {item.get('id')} is {item.get('verdict')!r}, not PROVEN"
            )
        problem = output_proof_problem(item, root=root)
        if problem:
            return f"sampled member {item.get('id')} has no valid behavioural proof: {problem}"
        detail = ((item.get("evidence") or {}).get("detail")) or {}
        if detail.get("status") != 200:
            return (
                f"sampled member {item.get('id')} was not served "
                f"(status {detail.get('status')!r})"
            )
        if detail.get("skeleton"):
            return f"sampled member {item.get('id')} carries the template skeleton sentence"
        if detail.get("gate_resolved") is not True:
            return f"sampled member {item.get('id')} records no resolved publication gate"
        author = detail.get("author")
        if not author or author in ("conveyor-e2e", "FR Test"):
            return f"sampled member {item.get('id')} records no non-test author"
    return None


def approvals_list_body(cursor: str | None = None) -> dict:
    """The `approvals.list` input: `PageIn` is flattened into `ApprovalListIn`, so the page
    fields are top-level. A nested `{"page": …}` envelope is not in the action's schema.
    """
    body: dict = {"limit": 200}
    if cursor:
        body["cursor"] = cursor
    return body


def approval_page(payload: bytes) -> tuple[list[str], str | None] | None:
    """One `approvals.list` page: its ids and next cursor, or None when unreadable.

    The live invocation route wraps the action's value under `output`
    (`{"duration_ms":…,"output":{"items":[…],"next_cursor":…}}`); an in-process caller and the
    fixtures write `data`. Accept both, then the bare document. Measured 2026-12-11: only
    `data` was accepted, every live page parsed as empty, and 258 gated outputs read UNPROVEN
    with a reason that blamed the bearer.
    """
    try:
        document = json.loads(payload)
    except (json.JSONDecodeError, UnicodeDecodeError):
        return None
    if isinstance(document, dict):
        data = document.get("output")
        if data is None:
            data = document.get("data", document)
    else:
        return None
    if not isinstance(data, dict):
        return None
    items = data.get("items")
    if not isinstance(items, list):
        return None
    ids = [
        str(item["id"]) for item in items if isinstance(item, dict) and item.get("id")
    ]
    return ids, data.get("next_cursor")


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
        page = approval_page(payload)
        if page is None:
            return None
        ids.update(page[0])
        cursor = page[1]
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
    `input fixture absent (<field>)`. Write-class (write, destructive, spend, send) actions are not invoked: their
    round trip belongs to the scratch tenant (#2084). A non-read row already PROVEN by its bound
    write run or a live scratch probe is left untouched; an unproven non-read row records its
    manifest effect so the write-binding map owns it; an operator-transport proof is preserved.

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
    # The sweep covers read actions, declared-but-unserved actions (carried as MISSING), and
    # UNPROVEN non-read actions (classified by manifest effect for the write-binding map). A
    # write/destructive/spend/send row already PROVEN by its bound write run or live probe, and any
    # operator-transport proof, is left untouched.
    def swept(row: dict) -> bool:
        # A row proven through the operator transport (author `conveyor admin action invoke`,
        # e.g. the scratch-tenant reads) is not an HTTP sweep row; leave that receipt intact.
        detail = (row.get("evidence") or {}).get("detail") or {}
        if isinstance(detail, dict) and detail.get("transport") == "operator":
            return False
        item = manifest.get(row["subject"])
        if item is None or item.get("effect") == "read":
            return True
        # A write/destructive/spend/send row that is already PROVEN keeps its proof (the bound
        # write run or live probe). An unproven non-read row is classified by its manifest
        # effect so it is owned by the write-binding map, never left as an unclassified residual.
        return row.get("verdict") != "PROVEN"

    sweep_rows = [row for row in rows if swept(row)]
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
                # server fault (measured 2026-12-10: billing.rollup, ops.git_ci_status).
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
        for row, verdict, reason, detail, body in pool.map(probe, sweep_rows):
            row["verdict"] = verdict
            row["reason"] = reason
            # A proven row carries no remediation pointer; a non-PROVEN row keeps its owner link
            # (stamped by --remediate-residuals) and is never left pointing at a closed unit.
            if verdict == "PROVEN":
                row["remediation_issue"] = None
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


def stratified_sample(items: list[dict], count: int) -> list[dict]:
    """`count` items spread evenly across the category, not the first `count`.

    Index order clusters one project's outputs, so a sample of the first three describes one
    project, not the category (#2408 P3; found by the PR audit).
    """
    if len(items) <= count:
        return list(items)
    step = len(items) / count
    return [items[int(index * step)] for index in range(count)]


def category_sample_verdict(observations: list[dict]) -> tuple[str, str, dict]:
    """The verdict a category earns from its sampled pages' observations.

    `observations` are the probed `detail` dicts of up to CATEGORY_SAMPLE pages, each carrying
    the row's own verdict. No sample is no proof; a sampled page that is FALSE (a test identity
    or a contradiction), not served, still skeleton, or authorless is a named gap — a category
    is never PROVEN over a sample its own ledger marks undelivered (#2408 P3).
    """
    served = sum(1 for item in observations if item.get("status") == 200)
    skeletons = sum(1 for item in observations if item.get("skeleton"))
    no_provenance = sum(1 for item in observations if not item.get("author"))
    false_sample = sum(1 for item in observations if item.get("verdict") == "FALSE")
    not_proven = sum(1 for item in observations if item.get("verdict") != "PROVEN")
    detail = {
        "sample": len(observations),
        "served": served,
        "skeletons": skeletons,
        "unprovenance": no_provenance,
        "false_sample": false_sample,
        "not_proven": not_proven,
    }
    if not observations:
        return "UNPROVEN", "no published output to sample in this category", detail
    if false_sample:
        return (
            "UNPROVEN",
            f"{false_sample} sampled page(s) are FALSE: a test identity authors the output",
            detail,
        )
    if not_proven:
        # A category never outranks its own sample: if the ledger records no proof for a
        # sampled page, the category is not proved either (#2408 P3; PR audit, second finding).
        return (
            "UNPROVEN",
            f"{not_proven} of {len(observations)} sampled page(s) are not PROVEN in the ledger",
            detail,
        )
    if served < len(observations):
        return (
            "UNPROVEN",
            f"{len(observations) - served} of {len(observations)} sampled page(s) were not served",
            detail,
        )
    if skeletons:
        return (
            "UNPROVEN",
            "a sampled page still carries the template skeleton sentence",
            detail,
        )
    if no_provenance:
        return "UNPROVEN", "a sampled page records no provenance (author)", detail
    return (
        "PROVEN",
        f"{len(observations)} sampled page(s) served, no skeleton, provenance recorded",
        detail,
    )


def recategorize_outputs(ledger: dict) -> int:
    """Re-derive every category row from the ledger's recorded output observations.

    The category verdict is a pure function of the sampled shots the probe recorded, so it can
    be recomputed offline after a rule change without re-fetching 2,180 pages (#2408 P3). The
    evidence names its source, so a derived row is never mistaken for a fresh probe.
    """
    by_category: dict[str, list[dict]] = {}
    for row in ledger["rows"]:
        if row["kind"] == "output":
            by_category.setdefault(row.get("category") or "uncategorised", []).append(row)
    changed = 0
    for row in ledger["rows"]:
        if row["kind"] != "output-category":
            continue
        sample = stratified_sample(by_category.get(row["subject"], []), CATEGORY_SAMPLE)
        observations: list[dict] = []
        for item in sample:
            detail = dict((item.get("evidence") or {}).get("detail") or {})
            detail["verdict"] = item.get("verdict")
            observations.append(detail)
        verdict, reason, detail = category_sample_verdict(observations)
        detail["category"] = row["subject"]
        detail["derived_from"] = "the ledger's recorded output observations"
        row["verdict"] = verdict
        row["reason"] = reason
        row["verified_by"] = "verify-claims --outputs --recategorize"
        if verdict != "PROVEN" and not row.get("remediation_issue"):
            row["remediation_issue"] = PROJECT_REMEDIATION
        row["evidence"] = {
            "probe_id": "outputs-category",
            "recorded_at": iso_now(),
            "sha256": hashlib.sha256(json.dumps(detail, sort_keys=True).encode()).hexdigest(),
            "detail": detail,
        }
        changed += 1
    return changed


def probe_outputs(
    ledger: dict,
    base: str,
    limit: int | None,
    token: str | None = None,
    tenant: str | None = None,
) -> tuple[int, dict]:
    status, payload = fetch(f"{base}/design/docs/outputs.js")
    if status == 0:
        # The page fetch retries a transient transport read; the index deserves the same
        # (measured 2026-12-11: two of five live runs answered 0 on the first read).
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
        # A transport read is retried with backoff: with 258 pages in flight, single resets
        # are the normal case (measured 2026-12-11: runs varied 0–52 transient reads). The
        # verdict stays sound either way — a transport failure leaves the row UNPROVEN and
        # is never counted FALSE — but the acceptance wants every row proven in one pass.
        code, page = 0, b""
        for attempt in range(3):
            code, page = fetch(f"{base}/design/{path}")
            if code != 0:
                break
            if attempt < 2:
                time.sleep(0.5 * (attempt + 1))
        return code, page

    import concurrent.futures

    existing_proofs = {row["id"]: behavioural_proof_of(row) for row in rows}
    existing_evidence = {
        row["id"]: row.get("evidence") if isinstance(row.get("evidence"), dict) else {}
        for row in rows
    }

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
        # carries. A gate that resolves to a recorded approval proves the page exists under a
        # recorded approval — never the claim itself (2026-12-25 remediation U3.3): the claim is
        # PROVEN only when a behavioural proof is recorded on the row.
        verdict, reason = classify_output_gate(gate, resolved, item.get("author"))
        if verdict == "FALSE":
            return row, page_status, verdict, reason, detail
        if skeleton:
            return row, page_status, "UNPROVEN", (
                "the page still carries the template skeleton sentence"
            ), detail
        if verdict == "PROVEN":
            detail["page_proven"] = True
            proof = existing_proofs.get(row["id"])
            problem = (
                output_proof_problem(row, root=ROOT)
                if proof is not None
                else "no behavioural proof recorded"
            )
            if proof is not None and problem is None:
                return row, page_status, "PROVEN", (
                    "the page is served under a recorded approval and a behavioural proof is "
                    f"recorded ({proof.get('kind')})"
                ), detail
            detail["page_only"] = True
            return row, page_status, "UNPROVEN", (
                f"the page is served under a recorded approval (gate {gate}); page existence "
                "proves the page, not the claim — no scenario run keyed by @verify, live probe, "
                "command receipt at a commit or CI at the merge SHA is recorded"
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
            evidence: dict = {
                "probe_id": "outputs-live",
                "recorded_at": iso_now(),
                # `--check` requires a PROVEN row to carry its content digest at the top of
                # the evidence; the rest of the observation rides in `detail` (measured
                # 2026-12-11: the digest lived only in detail and check 1b refused the gate).
                "sha256": detail.get("sha256"),
                "detail": detail,
            }
            if verdict == "PROVEN":
                old_evidence = existing_evidence.get(row["id"]) or {}
                proof = existing_proofs.get(row["id"])
                if isinstance(proof, dict):
                    evidence["proof"] = proof
                for key in ("file", "sha256", "commit"):
                    if old_evidence.get(key):
                        evidence[key] = old_evidence[key]
            row["evidence"] = evidence
            if verdict != "PROVEN" and not row.get("remediation_issue"):
                row["remediation_issue"] = PROJECT_REMEDIATION
            if verdict in ("MISSING", "FALSE"):
                failures += 1
    # The category claim is executed, never asserted: a stratified sample of the category's
    # own recorded pages decides it, and a category with no sampled page is never PROVEN.
    recategorize_outputs(ledger)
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

    The receipt rules live in `scripts/ci/claim_truth.py` (`receipt_problem`) so they are shared
    with the pure claim-truth module and never duplicated. Pure, so the self-test and the
    ledger's own tests drive it with fixtures.
    """
    return load_claim_truth().receipt_problem(receipt, key, now, window)


def _derive_project_row(
    row: dict,
    root: pathlib.Path,
    now: dt.datetime,
    window: int,
    claim_truth=None,
) -> bool:
    """Derive one project row's verdict; True when it is UNPROVEN.

    A project claim is PROVEN only when `scripts/ci/claim_truth.py:project_proof_problems`
    finds nothing: the receipt is green, behavioural (a command receipt, scenario run, live probe
    or CI check — not snapshot/file-shape checks only) and fresh at the installed snapshot
    `git_sha`; the manifest declares no open acceptance; the published closure review and
    distinct-approver closure gate hold; and every declared work-package scenario has a
    succeeded scenario run keyed by its `@verify` id. Returns False for an HONEST-EMPTY row
    (no manifest), which is not counted as unproven.
    """
    claim_truth = claim_truth or load_claim_truth()
    key = row.get("subject") or row["id"].split(":", 1)[1]
    # A project with no acceptance manifest is HONEST-EMPTY (its reason names the absent
    # manifest, output and gate); there is no manifest receipt to probe. The probe owns the
    # verdict, so a ledger row inherited as UNPROVEN from a plan's prose is re-derived here.
    if not project_manifest(root, key).is_file():
        plan = str(row.get("plan") or "")
        gate = "none readable"
        if plan and (root / plan.partition("#")[0]).exists():
            gate = gate_of(read(root / plan.partition("#")[0]), key)
        row["verdict"] = "HONEST-EMPTY"
        row["reason"] = (
            f"the acceptance manifest acceptance/programme/{key}.toml is absent; "
            f'output: "{row.get("title") or key}"; gate: {gate}'
        )
        row["evidence"] = None
        row["verified_by"] = None
        row.pop("receipt", None)
        row.pop("execution", None)
        row["remediation_issue"] = PROJECT_REMEDIATION
        return False
    relative = pathlib.PurePosixPath("docs", "evidence", "rework", f"{key}.json")
    receipt_path = root / relative
    row["verified_by"] = "verify-project.py (acceptance manifest)"
    row["remediation_issue"] = PROJECT_REMEDIATION
    # One provenance per row: the committed receipt is the executed witness, so the
    # CI-run receipt/execution record (#2167) is cleared when the probe writes its evidence.
    row.pop("receipt", None)
    row.pop("execution", None)
    if not receipt_path.exists():
        row["verdict"] = "UNPROVEN"
        row["reason"] = f"no acceptance receipt at {relative}"
        row["evidence"] = None
        return True
    try:
        receipt = json.loads(read(receipt_path))
    except (json.JSONDecodeError, OSError, UnicodeDecodeError) as error:
        row["verdict"] = "UNPROVEN"
        row["reason"] = f"the acceptance receipt is unreadable: {error}"
        row["evidence"] = None
        return True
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
    problems = claim_truth.project_proof_problems(root, key, receipt, now, window)
    if problems:
        row["verdict"] = "UNPROVEN"
        # Name every blocker, not only the first: a red acceptance receipt can sit in front of
        # the tightened behavioural-proof rule, and a reader must see both reasons the project
        # is not PROVEN (the red receipt and the missing behavioural evidence).
        row["reason"] = "; ".join(problems)
        return True
    generated = parse_time(receipt.get("generated_at"))
    evidence["recorded_at"] = generated.isoformat()
    row["verdict"] = "PROVEN"
    row["remediation_issue"] = None
    row["reason"] = (
        f"acceptance receipt green: {len(checks)} checks passed; "
        f"probed {generated.isoformat()}"
    )
    return False


def probe_projects(ledger: dict, root: pathlib.Path, now: dt.datetime | None = None) -> int:
    """Read each project's committed acceptance receipt and derive its truthful claim.

    `docs/evidence/rework/<KEY>.json` is written by `scripts/verify-project.py` when the project's
    acceptance manifest runs. A green receipt whose every check passed and whose `generated_at`
    is inside the ledger's window proves the project only when it is behavioural (a command
    receipt, scenario run, live probe or CI check — not snapshot/file-shape checks only), fresh
    at the installed snapshot `git_sha`, `scripts/ci/claim_truth.py` finds the acceptance manifest
    closed (no open acceptance items), a published closure review with no open items and a
    distinct-approver closure gate, and every declared work-package scenario has a succeeded
    scenario run in the snapshot's `work.json` keyed by its `@verify` id. `recorded_at` is that
    probe time, never the time this reader ran. A red, absent, malformed, stale, page-only or
    expired receipt — or open acceptance / closure evidence or an unrun scenario — is `UNPROVEN`
    with the reason it fails. Nothing here re-runs the harness or invents a run: the executor
    reads what the harness committed.
    """
    now = now or dt.datetime.now(dt.timezone.utc)
    window = int(ledger.get("evidence_window_days", EVIDENCE_WINDOW_DAYS))
    claim_truth = load_claim_truth()
    unproven = 0
    for row in ledger["rows"]:
        if row.get("kind") != "project":
            continue
        if _derive_project_row(row, root, now, window, claim_truth):
            unproven += 1
    return unproven


def screen_inventory(root: pathlib.Path) -> dict:
    """The read-safe action inventory the browser probe exercises, from the kept manifest.

    The action manifest (`docs/design/data/actions.json`) is the one source: every read-verb
    action is a candidate control for the signed-in probe.
    """
    path = root / "docs" / "design" / "data" / "actions.json"
    try:
        actions = json.loads(read(path)).get("actions", {})
    except (OSError, ValueError):
        return {}
    read_verbs = (".list", ".get", ".describe", ".query", ".dashboard", ".status")
    return {
        name: {"actions": [name], "safety": "read"}
        for name in sorted(actions)
        if isinstance(name, str) and name.endswith(read_verbs)
    }


def probe_screens(
    ledger: dict,
    root: pathlib.Path,
    base: str,
    password_file: pathlib.Path,
    out: pathlib.Path,
    username: str = "conveyor-approver",
    only: list[str] | None = None,
) -> int:
    """Run the signed-in browser probe under the machine-wide lease and record one row per screen.

    The probe signs in as the designated approver (the password is read from `password_file` by
    the script, never printed), visits each screen, and exercises the read-safe controls its
    manifest declares (the inventory, never a hand list) and writes `screens.json`. A screen is
    PROVEN only with either an exercised read control that produced a successful API call, or a
    declared published-snapshot source; a failing control is FALSE; a bare load with no control
    and no snapshot is UNPROVEN. The probe refuses without the machine-wide browser lease so a
    second Chrome never starts (SCR.P4.1).
    """
    rows = [row for row in ledger["rows"] if row["kind"] == "screen"]
    if only:
        wanted = set(only)
        rows = [row for row in rows if row["subject"] in wanted]
    if not rows:
        return 0
    out.mkdir(parents=True, exist_ok=True)
    lease = pathlib.Path(
        os.environ.get(
            "BROWSER_LEASE",
            str(pathlib.Path.home() / ".claude" / "scripts" / "browser-lease.py"),
        )
    )
    if not lease.is_file():
        raise ClaimError(
            "the machine-wide browser lease (browser-lease.py) is unavailable; refusing to "
            "launch a second Chrome"
        )
    inventory = screen_inventory(root)
    owner = f"claim-screens-{os.getpid()}"
    env = {
        "BASE": base,
        "USERNAME": username,
        "PASSWORD_FILE": str(password_file),
        "SCREENS": ",".join(row["subject"] for row in rows),
        "OUT": str(out),
        "INVENTORY": json.dumps(inventory),
        # The lease owner the probe acquires; the probe records it in the evidence so the lease
        # that serialised the run is part of the record (SCR.P4.1).
        "LEASE_OWNER": owner,
    }
    command = [
        "python3",
        str(lease),
        "run",
        "--owner",
        owner,
        "--wait",
        "1800",
        "--",
        "node",
        "docs/design/scripts/claim-screens.cjs",
    ]
    code, log = run(command, root, timeout=1800, env=env)
    evidence_file = out / "screens.json"
    if not evidence_file.exists():
        raise ClaimError(f"the screen probe wrote no evidence (exit {code}): {log[-400:]}")
    evidence = json.loads(read(evidence_file))
    return record_screens(
        ledger, evidence, evidence_file, only={row["subject"] for row in rows}
    )


SCREEN_REMEDIATION = "#2997"


def record_screens(
    ledger: dict,
    evidence: dict,
    evidence_file: pathlib.Path,
    only: set[str] | None = None,
    remediation: str = SCREEN_REMEDIATION,
    *,
    record_only: bool = False,
) -> int:
    """Turn one probe's evidence into ledger rows. Pure enough to re-record without a browser.

    A screen is proven by a successful exercised read control (naming the control and its
    manifest action) or a declared published snapshot; a failing control is FALSE naming the
    control and its status; every UNPROVEN or FALSE row names this unit as its remediation.

    A record-only replay (`--screens-record-only`) is not a new observation: it may repair the
    rows from an existing evidence file, but it never mints PROVEN, because the file could have
    been written by hand (#2408 P4.3).
    """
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
        exercised = [
            item
            for item in (controls.get("exercised") or [])
            if isinstance(item, dict) and item.get("api_ok")
        ]
        control_failures = [
            item for item in (controls.get("failures") or []) if isinstance(item, dict)
        ]
        # A non-2xx API answer is the screen's defect (FALSE). A click that timed out or detached
        # (no status) is a probe race, not an observed wrong answer: it never makes a screen FALSE.
        api_failures = [item for item in control_failures if item.get("status")]
        click_failures = [item for item in control_failures if not item.get("status")]
        snapshot_declared = bool(screen.get("snapshot_declared")) if screen else False
        # A snapshot proves a screen only when the rendered declaration names the snapshot
        # revision AND it matches the revision actually served (#2498 open question 1). Attribute
        # presence alone, an unnamed revision, or a mismatch is not a proof.
        snapshot_revision = str(screen.get("snapshot_revision") or "") if screen else ""
        served_revision = str(screen.get("served_revision") or "") if screen else ""
        snapshot_proven = bool(
            snapshot_declared
            and snapshot_revision
            and served_revision
            and snapshot_revision == served_revision
        )
        if snapshot_declared and not snapshot_proven:
            if not snapshot_revision:
                snapshot_gap = "the declaration names no snapshot revision (data-snapshot-revision)"
            elif not served_revision:
                snapshot_gap = "the served snapshot names no revision to match"
            else:
                snapshot_gap = (
                    f"the declared revision {snapshot_revision!r} does not match the served "
                    f"snapshot {served_revision!r}"
                )
        else:
            snapshot_gap = ""
        if screen is None:
            # The probe produced no record for this destination (it is enumerated from the page
            # map). The honest state carries no evidence and no verifier; the test requires
            # evidence to be None for a screen the probe did not visit (#2408 P4.3).
            row["verified_by"] = None
            row["evidence"] = None
        else:
            row["verified_by"] = "claim-screens.cjs (signed-in browser)"
            row["evidence"] = {
                "probe_id": "screens",
                "sha256": sha256_file(evidence_file),
                "recorded_at": iso_now(),
                "detail": {
                    **detail,
                    "signed_in": evidence.get("signed_in"),
                    "lease_owner": evidence.get("lease_owner"),
                },
            }
        row["remediation_issue"] = None
        if not evidence.get("signed_in"):
            row["verdict"] = "UNPROVEN"
            row["reason"] = "the probe did not reach a signed-in console"
        elif screen is None:
            row["verdict"] = "UNPROVEN"
            row["reason"] = "the probe produced no record for this screen"
        elif api_failures:
            named = ", ".join(
                f"{item.get('control')} ({item.get('status')})" for item in api_failures
            )
            row["verdict"] = "FALSE"
            row["reason"] = f"signed in; control(s) answered non-2xx: {named}"
            failures += 1
        elif exercised:
            control_names = ", ".join(str(item.get("control")) for item in exercised)
            actions = sorted(
                {
                    action
                    for item in exercised
                    for action in (item.get("actions") or [])
                }
            )
            row["verdict"] = "PROVEN"
            row["reason"] = (
                f"signed in; exercised {control_names} -> "
                f"{', '.join(actions) or 'their read'} (2xx)"
            )
        elif snapshot_proven:
            row["verdict"] = "PROVEN"
            row["reason"] = (
                "signed in; the page declares its source as the published snapshot "
                f"{snapshot_revision} (matches the served snapshot)"
            )
        elif snapshot_declared:
            row["verdict"] = "UNPROVEN"
            row["reason"] = f"signed in; the page declares a published snapshot but {snapshot_gap}"
        elif screen.get("api_ok", 0) > 0:
            row["verdict"] = "UNPROVEN"
            row["reason"] = (
                "signed in; loaded by API read but no read control was exercised and the page "
                "declares no proven published snapshot"
            )
        elif screen.get("rows", 0) > 0 and screen.get("snapshot_present"):
            row["verdict"] = "UNPROVEN"
            row["reason"] = (
                "signed in; rows render from the published snapshot, not from a live API read, "
                "and the page declares no snapshot source"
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
                "signed in; no API read, no read control exercised and no declared snapshot; the "
                "surface may read on interaction, which this pass did not observe"
            )
        if record_only and row["verdict"] == "PROVEN":
            row["verdict"] = "UNPROVEN"
            row["reason"] = (
                "re-recorded from an existing evidence file without a browser; only the live "
                "probe proves a screen"
            )
        if row["verdict"] in ("UNPROVEN", "FALSE") and remediation:
            row["remediation_issue"] = remediation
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
           command: str = "", exit_code: int | None = None, revision: str = "",
           declared_effects: dict[str, str] | None = None) -> dict:
    """Record one observation on a row, refreshing its effect from the action declaration.

    A write-run observation cannot survive a re-record: its run id, revision, test, sha256 hash,
    status and target described a proof that is no longer this row's record. Recording a row
    UNPROVEN through `--record` clears those stale write-run fields and refreshes
    `evidence.detail.effect` from the action's `#[crate::action(...)]` declaration, so the
    sanctioned route for downgrading a hand-injected or stale write row also corrects a stale
    effect (and a row with no declaration keeps its prior effect or takes the caller's evidence).
    """
    row = next((item for item in ledger["rows"] if item["id"] == subject), None)
    if row is None:
        raise ClaimError(f"{subject}: no such claim in the ledger")
    if verdict not in VERDICTS:
        raise ClaimError(f"{subject}: unknown verdict {verdict!r}")
    if evidence is not None and not evidence.exists():
        raise ClaimError(f"{subject}: evidence file {evidence} does not exist")
    if verdict == "PROVEN":
        # A PROVEN verdict is earned by the probe that owns the claim's kind, never typed by a
        # caller. A hand-recorded PROVEN is the instrument certifying itself (#2408 P4.1).
        raise ClaimError(
            f"{subject}: a PROVEN verdict is earned by its probe, never typed; run the probe "
            "that owns a " + str(row.get("kind") or "claim") + " (--actions --live, --writes, "
            "--projects, --outputs --live, --screens --live, --instruments)"
        )
    if declared_effects is None:
        declared_effects = declared_action_effects(ROOT)
    prior_evidence = row.get("evidence") if isinstance(row.get("evidence"), dict) else {}
    prior_detail = prior_evidence.get("detail")
    prior_probe = prior_evidence.get("probe_id")
    row["verdict"] = verdict
    row["reason"] = reason
    row["verified_by"] = verified_by
    row["remediation_issue"] = remediation
    detail: dict = {}
    if isinstance(prior_detail, dict):
        if prior_probe == "write-run":
            # Keep only the effect from a write-run observation; its status and target described
            # the cited run, which this new record does not rest on.
            effect = prior_detail.get("effect")
            if isinstance(effect, str) and effect:
                detail["effect"] = effect
        else:
            # The sweep's measured detail is the ledger's offline class source for other probes.
            detail = dict(prior_detail)
    if row.get("kind") == "action":
        declared_effect = declared_effects.get(row_action_subject(row))
        if declared_effect in WRITE_CLASSES:
            # The source declaration is authoritative: a re-record after an action's effect
            # changed cannot keep the stale measured class.
            detail["effect"] = declared_effect
    row["evidence"] = {
        "probe_id": subject,
        "sha256": sha256_file(evidence) if evidence is not None else None,
        "recorded_at": evidence_time(evidence, recorded_at),
        "file": str(evidence) if evidence is not None else None,
    }
    if detail:
        row["evidence"]["detail"] = detail
    return row


# --------------------------------------------------------------------------- fixture rules


def self_test() -> None:
    """The ledger rules on fixtures: temp files, no network, no clock."""
    now = dt.datetime(2026, 12, 10, tzinfo=dt.timezone.utc)
    good = {
        "id": "screen:a",
        "kind": "screen",
        "verdict": "PROVEN",
        "verified_by": "browser-tester",
        "evidence": {
            "sha256": "0" * 64,
            "recorded_at": "2026-12-09T10:00:00+00:00",
            "probe_id": "screens",
            "detail": {
                "signed_in": True,
                "controls_exercised": {
                    "exercised": [{"control": "page-read", "api_ok": 1}]
                },
            },
        },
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

    # #3043: a non-PROVEN row must name an existing OPEN unit in the committed registry.
    import tempfile

    with tempfile.TemporaryDirectory() as registry_tmp:
        registry_root = pathlib.Path(registry_tmp)
        registry_dir = registry_root / "docs" / "design" / "data"
        registry_dir.mkdir(parents=True)
        (registry_dir / "programme.json").write_text(
            json.dumps(
                {
                    "issue_registry": {
                        "issues": [
                            {"number": 2997, "state": "OPEN", "labels": [{"name": "unit"}]},
                            {"number": 1, "state": "CLOSED", "labels": [{"name": "unit"}]},
                            {"number": 2, "state": "OPEN", "labels": []},
                        ]
                    }
                }
            ),
            encoding="utf-8",
        )

        def owned(row_id: str, owner: object) -> dict:
            return {
                "id": row_id,
                "kind": "screen",
                "verdict": "UNPROVEN",
                "reason": "not proven",
                "remediation_issue": owner,
            }

        clean = {"schema": SCHEMA, "rows": [owned("screen:open", "#2997")]}
        assert check_rows(clean, staleness=False, now=now, root=registry_root) == [], (
            check_rows(clean, staleness=False, now=now, root=registry_root)
        )
        cases = (
            (owned("screen:closed", "#1"), ("screen:closed", "UNPROVEN", "#1", "CLOSED")),
            (owned("screen:absent", "#7777"), ("screen:absent", "UNPROVEN", "#7777", "absent")),
            (owned("screen:nounit", "#2"), ("screen:nounit", "UNPROVEN", "#2", "unit")),
            (owned("screen:unowned", None), ("screen:unowned", "UNPROVEN", "None", "absent")),
        )
        for row, expected in cases:
            refused = check_rows(
                {"schema": SCHEMA, "rows": [row]},
                staleness=False,
                now=now,
                root=registry_root,
            )
            assert any(all(token in failure for token in expected) for failure in refused), (
                row,
                refused,
            )

    unknown = {"id": "screen:b", "kind": "screen", "verdict": "MAYBE"}
    assert any("unknown verdict" in failure for failure in check_rows({"schema": SCHEMA, "rows": [unknown]}, staleness=False, now=now))

    stale = {
        **good,
        "evidence": {**good["evidence"], "recorded_at": "2026-11-01T10:00:00+00:00"},
    }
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

    # #2408 — the claim set is the whole record, and no verdict can be typed.
    index = {
        "outputs": [
            {"id": "o1", "category": "closure-review", "title": "A", "path": "docs/a.html"},
            {"id": "o2", "category": "user-stories", "title": "B", "path": "docs/b.html"},
        ]
    }
    rows = output_claims(index)
    ids = {row["id"] for row in rows}
    assert ids == {
        "output:o1",
        "output:o2",
        "output-category:closure-review",
        "output-category:user-stories",
    }, ids
    later = output_claims(
        {"outputs": index["outputs"] + [
            {"id": "o3", "category": "decision", "title": "C", "path": "docs/c.html"}
        ]}
    )
    assert "output:o3" in {row["id"] for row in later}
    # A category claim is executed from its sample, never asserted.
    assert category_sample_verdict([])[0] == "UNPROVEN"
    assert category_sample_verdict(
        [{"status": 200, "author": "georgiedekker", "skeleton": False, "verdict": "PROVEN"}]
    )[0] == "PROVEN"
    assert category_sample_verdict(
        [{"status": 404, "author": "x", "skeleton": False}]
    )[0] == "UNPROVEN"
    assert category_sample_verdict(
        [{"status": 200, "author": "x", "skeleton": True}]
    )[0] == "UNPROVEN"
    assert category_sample_verdict(
        [{"status": 200, "author": None, "skeleton": False}]
    )[0] == "UNPROVEN"
    # A category is never PROVEN over a sample its own ledger marks undelivered: neither a
    # FALSE page nor an UNPROVEN one.
    assert category_sample_verdict(
        [{"status": 200, "author": "conveyor-e2e", "skeleton": False, "verdict": "FALSE"}]
    )[1].find("FALSE") != -1
    assert category_sample_verdict(
        [{"status": 200, "author": "georgiedekker", "skeleton": False, "verdict": "UNPROVEN"}]
    )[0] == "UNPROVEN"
    # The sample is stratified across the category, not the first three rows.
    spread = [{"id": f"o{index}"} for index in range(9)]
    assert stratified_sample(spread, 3) == [spread[0], spread[3], spread[6]]
    assert stratified_sample(spread, 10) == spread
    # A verdict is earned by its probe: --record cannot type PROVEN for any kind.
    for kind in ("screen", "output", "project", "instrument", "output-category"):
        typed = {
            "id": f"{kind}:s",
            "kind": kind,
            "verdict": "UNPROVEN",
            "reason": "x",
            "evidence": None,
            "verified_by": None,
            "remediation_issue": None,
        }
        try:
            record({"rows": [typed]}, f"{kind}:s", "PROVEN", None, "hand", "", None)
        except ClaimError:
            pass
        else:
            raise AssertionError(f"record() accepted a typed PROVEN {kind}")
    # The check recomputes the receipt file and refuses a future timestamp.
    future = {
        **good,
        "evidence": {"sha256": "0" * 64, "recorded_at": "2027-01-01T00:00:00+00:00"},
    }
    assert any(
        "future" in failure
        for failure in check_rows({"schema": SCHEMA, "rows": [future]}, staleness=False, now=now)
    )
    import tempfile

    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        (root / "e.json").write_text("{}", encoding="utf-8")
        wrong = {
            **good,
            "evidence": {
                "sha256": "0" * 64,
                "recorded_at": "2026-12-09T10:00:00+00:00",
                "file": "e.json",
            },
        }
        failures = check_rows({"schema": SCHEMA, "rows": [wrong]}, staleness=False, now=now, root=root)
        assert any("does not hash" in failure for failure in failures), failures
        absent = {
            **good,
            "evidence": {
                "sha256": "0" * 64,
                "recorded_at": "2026-12-09T10:00:00+00:00",
                "file": "nope.json",
            },
        }
        failures = check_rows({"schema": SCHEMA, "rows": [absent]}, staleness=False, now=now, root=root)
        assert any("does not exist" in failure for failure in failures), failures
        # A record-only replay of a screen never mints PROVEN.
        screen_row = {
            "id": "screen:s",
            "kind": "screen",
            "subject": "s",
            "verdict": "UNPROVEN",
            "reason": "x",
        }
        evidence = {
            "signed_in": True,
            "screens": [
                {
                    "key": "s",
                    "api_ok": 1,
                    "controls_exercised": {
                        "count": 1,
                        "api_ok": 1,
                        "failures": [],
                        "exercised": [
                            {"control": "rows", "api_ok": True, "actions": ["actions.list"]}
                        ],
                    },
                }
            ],
        }
        path = root / "screens.json"
        path.write_text(json.dumps(evidence), encoding="utf-8")
        replay = {"schema": SCHEMA, "rows": [dict(screen_row)]}
        record_screens(replay, evidence, path, record_only=True)
        assert replay["rows"][0]["verdict"] == "UNPROVEN", replay["rows"][0]
        live = {"schema": SCHEMA, "rows": [dict(screen_row)]}
        record_screens(live, evidence, path)
        assert live["rows"][0]["verdict"] == "PROVEN", live["rows"][0]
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
    # #2353 — the operator transport has no HTTP status: a successful invocation records exit 0,
    # and a refused one is never a proof.
    operator_ok = json.loads(json.dumps(proven_action))
    operator_ok["evidence"]["receipt"].update({"transport": "operator", "exit": 0})
    assert check_rows({"schema": SCHEMA, "rows": [operator_ok]}, staleness=False, now=now) == []
    operator_refused = json.loads(json.dumps(operator_ok))
    operator_refused["evidence"]["receipt"]["exit"] = 1
    assert any(
        "operator" in failure and "exit 1" in failure
        for failure in check_rows(
            {"schema": SCHEMA, "rows": [operator_refused]}, staleness=False, now=now
        )
    ), "a refused operator receipt was accepted as proof"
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

    # WRITE.2 / WRITE.1: a target resolves only when its file defines the test; every write-class
    # claim is bound to one or named as a residual, and an unresolved target is refused by name.
    import tempfile

    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        tests = root / "crates" / "api" / "tests"
        tests.mkdir(parents=True)
        (tests / "writes.rs").write_text(
            "#[tokio::test]\n"
            "async fn widgets_create_round_trip() {\n"
            '    invoke(registry(), "widgets.create", json!({}));\n'
            "}\n"
            "#[test]\n"
            "fn widgets_destroy_round_trip() {\n"
            '    invoke(registry(), "widgets.destroy", json!({}));\n'
            "}\n",
            encoding="utf-8",
        )
        good = "crates/api/tests/writes.rs::widgets_create_round_trip"
        resolves, detail = resolve_target(root, good, "widgets.create")
        assert resolves, detail
        resolves, detail = resolve_target(root, "crate::widgets_create_round_trip", "widgets.create")
        assert resolves, detail
        resolves, detail = resolve_target(
            root, "crates/api/tests/writes.rs::absent_from_the_file", "widgets.create"
        )
        assert not resolves and "no fn named" in detail, detail
        resolves, detail = resolve_target(
            root, "crates/api/tests/absent.rs::widgets_create_round_trip", "widgets.create"
        )
        assert not resolves and "does not exist" in detail, detail

        # The binding is execution-level: a same-named non-test, a test that does not reference
        # the action, and a test that references a different action all fail.
        (tests / "not_a_test.rs").write_text(
            'fn widgets_create_round_trip() { invoke(registry(), "widgets.create"); }\n',
            encoding="utf-8",
        )
        resolves, detail = resolve_target(
            root, "crates/api/tests/not_a_test.rs::widgets_create_round_trip", "widgets.create"
        )
        assert not resolves and "not a #[test]" in detail, detail

        (tests / "silent.rs").write_text(
            "#[test]\nfn widgets_create_round_trip() { let _ = 1; }\n", encoding="utf-8"
        )
        resolves, detail = resolve_target(
            root, "crates/api/tests/silent.rs::widgets_create_round_trip", "widgets.create"
        )
        assert not resolves and "names widgets.create" in detail, detail

        (tests / "other.rs").write_text(
            '#[test]\nfn widgets_create_round_trip() { invoke(registry(), "widgets.destroy"); }\n',
            encoding="utf-8",
        )
        resolves, detail = resolve_target(
            root, "crates/api/tests/other.rs::widgets_create_round_trip", "widgets.create"
        )
        assert not resolves and "names widgets.create" in detail, detail

        # A helper the test calls carries the invocation: the binding follows the call site.
        (tests / "helper.rs").write_text(
            'fn call_widget() { invoke(registry(), "widgets.create"); }\n'
            "#[test]\nfn widgets_create_round_trip() { call_widget(); }\n",
            encoding="utf-8",
        )
        resolves, detail = resolve_target(
            root, "crates/api/tests/helper.rs::widgets_create_round_trip", "widgets.create"
        )
        assert resolves, detail

        writes = {
            "schema": SCHEMA,
            "rows": [
                {
                    "id": "action:widgets.create",
                    "kind": "action",
                    "subject": "widgets.create",
                    "verdict": "UNPROVEN",
                    "reason": "no probe",
                    "evidence": {"detail": {"effect": "write"}},
                },
                {
                    "id": "action:widgets.destroy",
                    "kind": "action",
                    "subject": "widgets.destroy",
                    "verdict": "UNPROVEN",
                    "reason": "no probe",
                    "evidence": {"detail": {"effect": "destructive"}},
                },
            ],
        }
        document = {
            "schema": 1,
            "bindings": {"widgets.create": {"target": good, "class": "write"}},
            "residuals": {
                "widgets.destroy": {
                    "class": "destructive",
                    "reason": "no local service",
                    "owner": "programme owner",
                    "review_at": "2027-01-12",
                }
            },
        }
        failures, stats = check_writes(writes, document, root)
        assert failures == [], failures
        assert (
            stats["claims"],
            stats["bound"],
            stats["residual"],
            stats["unbound"],
        ) == (2, 1, 1, 0), stats

        # #2496: a residual is an owned gap — one without an owner or a review date is refused.
        for field in ("owner", "review_at"):
            unowned = json.loads(json.dumps(document))
            del unowned["residuals"]["widgets.destroy"][field]
            failures, _ = check_writes(writes, unowned, root)
            assert any(
                "widgets.destroy" in failure and field.replace("_at", "") in failure
                for failure in failures
            ), (field, failures)

        broken = json.loads(json.dumps(document))
        broken["bindings"]["widgets.create"]["target"] = (
            "crates/api/tests/absent.rs::widgets_create_round_trip"
        )
        failures, _ = check_writes(writes, broken, root)
        assert any(
            "widgets.create" in failure and "absent.rs::widgets_create_round_trip" in failure
            for failure in failures
        ), failures

        unbound, _ = check_writes(writes, {"schema": 1, "bindings": {}, "residuals": {}}, root)
        assert any("widgets.create" in failure and "no binding" in failure for failure in unbound), unbound
        assert any("widgets.destroy" in failure and "no binding" in failure for failure in unbound), unbound

        # WRITE.3 / WRITE.4: a passed run proves with the revision, the test and the run id; a
        # failed run is FALSE with its remediation issue; a run without the run id is refused.
        # The receipt is the run's own log: a typed status is checked against it, and a log that
        # does not carry the test proves nothing.
        runs_file = root / "runs.json"
        runs_file.write_text("{}", encoding="utf-8")
        logs = root / "logs"
        logs.mkdir()
        (logs / "run-9.log").write_text(
            "        PASS [   0.001s] conveyor_api::tests::widgets_create_round_trip\n",
            encoding="utf-8",
        )
        (logs / "run-10.log").write_text(
            "        FAIL [   0.001s] conveyor_api::tests::widgets_create_round_trip\n",
            encoding="utf-8",
        )
        (logs / "run-11.log").write_text(
            "        PASS [   0.001s] conveyor_api::tests::some_other_test\n", encoding="utf-8"
        )
        (logs / "run-12.log").write_text(
            "        FAIL [   0.001s] conveyor_api::tests::widgets_create_round_trip\n",
            encoding="utf-8",
        )

        def log_source(run_id):
            path = logs / f"{run_id}.log"
            return path.read_text(encoding="utf-8") if path.is_file() else None

        passed = {
            "schema": 1,
            "runs": [
                {
                    "action": "widgets.create",
                    "target": good,
                    "test": "widgets_create_round_trip",
                    "revision": "abc1234",
                    "run_id": "run-9",
                    "status": "passed",
                    "runner": "ci",
                }
            ],
        }
        recorded = json.loads(json.dumps(writes))
        proven, failed, ignored, failures = record_runs(
            recorded, passed, document, root, runs_file, now="2026-12-10T00:00:00+00:00",
            log_source=log_source,
        )
        assert (proven, failed, ignored, failures) == (1, 0, 0, []), (proven, failed, failures)
        row = next(item for item in recorded["rows"] if item["id"] == "action:widgets.create")
        assert row["verdict"] == "PROVEN", row
        assert (
            row["evidence"]["revision"],
            row["evidence"]["test"],
            row["evidence"]["run_id"],
        ) == ("abc1234", "widgets_create_round_trip", "run-9"), row["evidence"]
        assert check_rows(recorded, staleness=False, now=now) == []

        failed_run = json.loads(json.dumps(passed))
        failed_run["runs"][0].update(
            {"status": "failed", "remediation_issue": "#2084", "run_id": "run-10"}
        )
        recorded = json.loads(json.dumps(writes))
        proven, failed, ignored, failures = record_runs(
            recorded, failed_run, document, root, runs_file, now="2026-12-10T00:00:00+00:00",
            log_source=log_source,
        )
        assert (proven, failed, ignored, failures) == (0, 1, 0, []), (proven, failed, failures)
        row = next(item for item in recorded["rows"] if item["id"] == "action:widgets.create")
        assert row["verdict"] == "FALSE" and row["remediation_issue"] == "#2084", row

        no_remediation = json.loads(json.dumps(failed_run))
        no_remediation["runs"][0].pop("remediation_issue")
        _, _, _, failures = record_runs(
            json.loads(json.dumps(writes)), no_remediation, document, root, runs_file,
            log_source=log_source,
        )
        assert any("remediation" in failure for failure in failures), failures

        no_run_id = json.loads(json.dumps(passed))
        no_run_id["runs"][0].pop("run_id")
        _, _, _, failures = record_runs(
            json.loads(json.dumps(writes)), no_run_id, document, root, runs_file,
            log_source=log_source,
        )
        assert any("run id" in failure for failure in failures), failures

        # A run whose log does not carry the test must fail; so must a typed status the log
        # contradicts; and a run with no output at all is not a receipt.
        silent = json.loads(json.dumps(passed))
        silent["runs"][0]["run_id"] = "run-11"
        _, _, _, failures = record_runs(
            json.loads(json.dumps(writes)), silent, document, root, runs_file,
            log_source=log_source,
        )
        assert any("does not contain the test" in failure for failure in failures), failures

        contradicted = json.loads(json.dumps(passed))
        contradicted["runs"][0]["run_id"] = "run-12"
        _, _, _, failures = record_runs(
            json.loads(json.dumps(writes)), contradicted, document, root, runs_file,
            log_source=log_source,
        )
        assert any("log says 'failed'" in failure for failure in failures), failures

        no_output = json.loads(json.dumps(passed))
        no_output["runs"][0]["run_id"] = "run-404"
        _, _, _, failures = record_runs(
            json.loads(json.dumps(writes)), no_output, document, root, runs_file,
            log_source=log_source,
        )
        assert any("no test output" in failure for failure in failures), failures

        # WRITE.3: a PROVEN write row missing any of the three fails the ledger check.
        bare_proven = {
            "id": "action:widgets.spend",
            "kind": "action",
            "verdict": "PROVEN",
            "verified_by": "ci",
            "evidence": {
                "sha256": "0" * 64,
                "recorded_at": "2026-12-09T10:00:00+00:00",
                "detail": {"effect": "spend"},
            },
        }
        refusals = check_rows({"schema": SCHEMA, "rows": [bare_proven]}, staleness=False, now=now)
        assert any("run id" in failure for failure in refusals), refusals
        assert any("revision" in failure for failure in refusals), refusals
        assert any("test name" in failure for failure in refusals), refusals

    # WRITE.6: the scratch-tenant guard refuses the programme tenant and an unset target.
    assert refuse_programme_tenant("nonagentic", "nonagentic") is not None
    assert refuse_programme_tenant(" NONAGENTIC ", "nonagentic") is not None
    assert refuse_programme_tenant("", "nonagentic") is not None
    assert refuse_programme_tenant("scratch-2084", "") is not None
    assert refuse_programme_tenant("scratch-2084", "nonagentic") is None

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
    # The RESPONSE envelope: the live route wraps the page under `output`, the fixtures under
    # `data`. Both must parse — a live page that parsed as empty left every recorded gate
    # UNPROVEN on 2026-12-11, with a reason that blamed the bearer.
    assert approval_page(b'{"output":{"items":[{"id":"ap-1"}],"next_cursor":null}}') == (["ap-1"], None)
    assert approval_page(b'{"data":{"items":[{"id":"ap-2"}],"next_cursor":"c2"}}') == (["ap-2"], "c2")
    assert approval_page(b'{"duration_ms":1}') is None
    assert approval_page(b"not json") is None
    print(
        "verify-claims: self-test OK — verdict rules, staleness, evidence, the Tier-A classes, "
        "the write bindings and the scratch-tenant guard, the output gate rules and the "
        "approvals page envelope"
    )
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
    # #3382: publish is a proof class; a declared proof-class action with no measured effect is
    # refused until the bindings map classifies it with the declared class.
    declared_fixture = {"widgets.publish": "publish"}
    unmeasured_fixture = {
        "schema": SCHEMA,
        "rows": [
            {
                "id": "action:widgets.publish",
                "kind": "action",
                "subject": "widgets.publish",
                "verdict": "UNPROVEN",
                "reason": "no probe",
                "evidence": {"detail": {}},
            }
        ],
    }
    assert any(
        "no binding or residual classification" in failure
        for failure in unclassified_declared_actions(unmeasured_fixture, declared_fixture, {})
    )
    assert unclassified_declared_actions(
        unmeasured_fixture,
        declared_fixture,
        {
            "residuals": {
                "widgets.publish": {
                    "class": "publish",
                    "reason": "owned gap",
                    "owner": "programme owner",
                    "review_at": "2027-01-12",
                }
            }
        },
    ) == []
    stale_publish = {
        "schema": SCHEMA,
        "rows": [
            {**unmeasured_fixture["rows"][0], "evidence": {"detail": {"effect": "write"}}}
        ],
    }
    assert any(
        "disagrees with the declared effect 'publish'" in failure
        for failure in effect_disagreements(stale_publish, declared_fixture)
    )

    # U3.3 (audit-tightened) — a claim is PROVEN only by a hash-bound behavioural proof. Page
    # existence (a 200 page under a resolved publication gate) proves the page, not the claim.
    with tempfile.TemporaryDirectory() as proof_tmp:
        proof_root = pathlib.Path(proof_tmp)
        script = proof_root / "scripts" / "ci" / "tests" / "verify_claims_proof.sh"
        script.parent.mkdir(parents=True)
        script.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
        receipt_file = proof_root / "proof-receipt.json"
        receipt_file.write_text(json.dumps({"proof": "fixture"}), encoding="utf-8")
        receipt_sha = sha256_file(receipt_file)
        work_dir = proof_root / "docs" / "design" / "data"
        work_dir.mkdir(parents=True)
        (work_dir / "manifest.json").write_text(
            json.dumps({"schema": "design-snapshot/v1", "git_sha": "a" * 40}),
            encoding="utf-8",
        )
        (work_dir / "work.json").write_text(
            json.dumps(
                {
                    "runs": [
                        {
                            "id": "run-1",
                            "status": "succeeded",
                            "scenario_keys": ["P1.1", "a-scenario"],
                        }
                    ]
                }
            ),
            encoding="utf-8",
        )
        page_row = {
            "id": "output:page-only",
            "kind": "output",
            "verdict": "PROVEN",
            "verified_by": "verify-claims --outputs",
            "evidence": {
                "probe_id": "outputs-live",
                "sha256": "0" * 64,
                "recorded_at": "2026-12-09T10:00:00+00:00",
                "detail": {
                    "status": 200,
                    "gate": "ap-1",
                    "gate_resolved": True,
                    "page_proven": True,
                    "author": "georgiedekker",
                    "skeleton": False,
                },
            },
            "reason": "the gate names a recorded approval",
        }
        page_problem = output_proof_problem(page_row)
        assert "page existence proves the page" in (page_problem or ""), page_problem
        refusals = check_rows(
            {"schema": SCHEMA, "rows": [page_row]}, staleness=False, now=now
        )
        assert any("PROVEN output rests on page existence" in failure for failure in refusals), refusals
        proven_scenario = {
            "kind": "scenario_run",
            "run_id": "run-1",
            "verify": "P1.1",
            "scenario_key": "a-scenario",
            "scenario_keys": ["P1.1", "a-scenario"],
            "status": "succeeded",
            "commit": "c" * 40,
        }
        proven_live = {
            "kind": "live_probe",
            "command": "POST /api/actions/x/invocations",
            "exit": 200,
            "output_sha256": "0" * 64,
            "revision": "etag:e; manifest:2026-12-09T09:00:00Z",
            "verified_by": "verifier",
            "commit": "c" * 40,
        }
        proven_command = {
            "kind": "command_receipt",
            "command": "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
            "exit": 0,
            "revision": "a" * 40,
            "output_sha256": "0" * 64,
            "verified_by": "verifier",
        }
        proven_ci = {
            "kind": "ci_merge_sha",
            "run_id": "12345",
            "head_sha": "b" * 40,
            "conclusion": "success",
            "check": "checks",
        }
        asserted_rows = []
        for proof in (proven_scenario, proven_live, proven_command, proven_ci):
            assert behavioural_proof_problem(proof, proof["kind"], root=proof_root) is None, proof
            commit = _proof_commit(proof, proof["kind"])
            name = f"proof-{proof['kind']}.json"
            proof_path = proof_root / name
            proof_path.write_text(
                json.dumps(
                    {
                        "schema": "proof-receipt/v1",
                        "commit": commit,
                        "result": "pass",
                        "proof": proof,
                    }
                ),
                encoding="utf-8",
            )
            asserted = {
                **page_row,
                "id": f"output:{proof['kind']}",
                "evidence": {
                    **page_row["evidence"],
                    "sha256": sha256_file(proof_path),
                    "file": name,
                    "commit": commit,
                    "proof": proof,
                },
            }
            assert output_proof_problem(asserted, root=proof_root) is None, proof
            assert check_rows(
                {"schema": SCHEMA, "rows": [asserted]},
                staleness=False,
                now=now,
                root=proof_root,
            ) == [], proof
            asserted_rows.append(asserted)
        asserted_command = asserted_rows[2]
        # Each proof refuses when its own identity, outcome, commit or keys are missing.
        malformed = (
            (proven_scenario, {"status": "failed"}, "not succeeded"),
            (proven_scenario, {"run_id": ""}, "run_id"),
            (proven_scenario, {"verify": "", "scenario_key": ""}, "@verify"),
            (proven_scenario, {"scenario_keys": []}, "scenario_keys"),
            (proven_scenario, {"run_id": "run-404"}, "not recorded"),
            (proven_scenario, {"verify": "P9.9", "scenario_key": ""}, "do not carry"),
            (proven_live, {"exit": 500}, "2xx"),
            (proven_live, {"output_sha256": "not-a-hash"}, "sha256"),
            (proven_live, {"revision": ""}, "revision"),
            (proven_live, {"commit": "bad"}, "40-hex"),
            (proven_command, {"exit": 1}, "not 0"),
            (proven_command, {"revision": "abc123"}, "40-hex"),
            (proven_command, {"output_sha256": ""}, "sha256"),
            (proven_command, {"command": "true"}, "trivial"),
            (
                proven_command,
                {"command": "python3 -I scripts/check-t15-tool-gate.py --self-test"},
                "self-test",
            ),
            (
                proven_command,
                {"command": "python3 scripts/programme-record.py --check --action pm.get"},
                "record read",
            ),
            (proven_ci, {"head_sha": "abc"}, "40-hex"),
            (proven_ci, {"conclusion": "failure"}, "success"),
            (proven_ci, {"run_id": ""}, "run_id"),
        )
        for proof, change, needle in malformed:
            bad = {**proof, **change}
            problem = behavioural_proof_problem(bad, proof["kind"], root=proof_root)
            assert problem is not None and needle in problem, (bad, needle, problem)
        assert "not one of" in behavioural_proof_problem({"kind": "page"}, "page")
        # A self-asserted proof is not proof: the receipt file must exist, hash, carry the
        # ledger proof and commit, and the row must name its commit.
        for change, needle in (
            ({"file": None}, "evidence.file is absent"),
            ({"file": "missing.json"}, "does not exist"),
            ({"sha256": "f" * 64}, "does not hash"),
            ({"commit": None}, "evidence.commit is absent"),
            ({"commit": "d" * 40}, "does not match the receipt commit"),
        ):
            evidence = {**asserted_command["evidence"], **change}
            if change.get("commit") is None and "commit" in change:
                evidence.pop("commit", None)
            bad = {**asserted_command, "evidence": evidence}
            problem = output_proof_problem(bad, root=proof_root)
            assert problem is not None and needle in problem, (change, problem)
        empty_path = proof_root / "empty.json"
        empty_path.write_text("{}", encoding="utf-8")
        bad = {
            **asserted_command,
            "evidence": {
                **asserted_command["evidence"],
                "file": "empty.json",
                "sha256": sha256_file(empty_path),
            },
        }
        problem = output_proof_problem(bad, root=proof_root)
        assert problem is not None and "carries no proof object" in problem, problem
        # Command targets must resolve, selectors must run tests and shell chaining cannot
        # mask a failure.
        assert load_claim_truth().behavioural_command_problem(
            "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2", root=proof_root
        ) is None
        cargo_test = "car" + "go test"
        for command in (
            "T20_CI_EVIDENCE='123@abc 456@def' bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
            "env FOO=1 bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
            "timeout 10 bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
            "nice -n 5 bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
            "command bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
        ):
            assert load_claim_truth().behavioural_command_problem(
                command, root=proof_root
            ) is None, command
        for bad_command, needle in (
            ("bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
            ("python3 -I scripts/ci/tests/does_not_exist.py", "does not exist"),
            ("cargo test || true", "shell control operator"),
            ("curl http://127.0.0.1:1 || true", "shell control operator"),
            ("pytest -k ^$", "matches no test"),
            ("pytest --collect-only", "collect"),
            ("pytest -n 0", "-n 0"),
            ("cargo test --no-run", "collect"),
            ("env bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
            ("FOO=1 bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
            ("timeout 10 bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
            ("env python3 -I scripts/ci/tests/does_not_exist.py", "does not exist"),
            (
                "env bash -c 'bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2'",
                "resolvable behaviour target",
            ),
            (f"env bash -c '({cargo_test})'", "resolvable behaviour target"),
            ("env pytest", "no test target file"),
            ("go test ./...", "go.mod"),
            ("bun test", "package.json"),
            ("vitest run", "package.json"),
            ("jest", "package.json"),
            ("rspec", "Gemfile"),
            ("mix test", "mix.exs"),
            (
                "eval bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
                "shell wrapper 'eval'",
            ),
            (
                "sudo bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
                "shell wrapper 'sudo'",
            ),
            (
                "xargs bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
                "shell wrapper 'xargs'",
            ),

            (
                "bash -c 'bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2'",
                "resolvable behaviour target",
            ),
        ):
            problem = load_claim_truth().behavioural_command_problem(
                bad_command, root=proof_root
            )
            assert problem is not None and needle in problem, (bad_command, needle, problem)
        # Category rows are validated against their member rows, not their recorded counters.
        proven_category = {
            "id": "output-category:x",
            "kind": "output-category",
            "subject": "x",
            "category": "x",
            "verdict": "PROVEN",
            "verified_by": "verify-claims --outputs --recategorize",
            "evidence": {
                "sha256": "0" * 64,
                "recorded_at": "2026-12-09T10:00:00+00:00",
                "probe_id": "outputs-category",
                "detail": {"sample": 1, "served": 1, "skeletons": 0, "unprovenance": 0,
                           "false_sample": 0, "not_proven": 0},
            },
            "reason": "1 sampled page(s) served, no skeleton, provenance recorded",
        }
        unproven_member = {
            **page_row,
            "id": "output:member",
            "subject": "member",
            "category": "x",
            "verdict": "UNPROVEN",
            "reason": "the page is served under a recorded approval; page existence proves the page",
        }
        proven_member = {
            **asserted_command,
            "id": "output:member",
            "subject": "member",
            "category": "x",
            "remediation_issue": None,
        }
        assert "no member output rows" in (
            category_proof_problem(proven_category, [], root=proof_root) or ""
        )
        assert "sampled member" in (
            category_proof_problem(proven_category, [unproven_member], root=proof_root) or ""
        )
        assert category_proof_problem(proven_category, [proven_member], root=proof_root) is None
        assert any(
            "outruns its sample" in failure
            for failure in check_rows(
                {"schema": SCHEMA, "rows": [proven_category, unproven_member]},
                staleness=False,
                now=now,
                root=proof_root,
            )
        )
        # A receipt's behavioural proof rule: a manifest-declared harness command proves;
        # snapshot-only, file-shape, self-test, record-read, `true`, undeclared and stale
        # receipts are refused.
        truth = load_claim_truth()
        manifest_fixture = {
            "project": {"gate_checks": ["X-project", "X-gate"]},
            "check": [
                {"id": "X-project", "check": "project", "kind": "snapshot", "result": "pass"},
                {
                    "id": "X-gate",
                    "kind": "command",
                    "command": "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
                },
            ],
        }
        good_command_check = {
            "id": "X-gate",
            "kind": "command",
            "command": "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
            "exit": 0,
            "result": "pass",
        }
        receipt_checks = {
            "snapshot": {"git_sha": "a" * 40},
            "checks": [
                {"id": "X-project", "check": "project", "kind": "snapshot", "result": "pass"},
                good_command_check,
            ],
        }
        assert truth.receipt_behaviour_problems(
            receipt_checks, "a" * 40, manifest=manifest_fixture, root=proof_root
        ) == []
        page_only_receipt = {
            "checks": [
                {"id": "X-project", "check": "project", "kind": "snapshot", "result": "pass"}
            ]
        }
        assert any(
            "no qualifying behavioural evidence" in problem
            for problem in truth.receipt_behaviour_problems(
                page_only_receipt, None, manifest=manifest_fixture, root=proof_root
            )
        )
        file_shape_receipt = {
            "checks": [
                {"id": "X-file", "check": "file_exists", "kind": "file_exists", "result": "pass"},
                {
                    "id": "X-gate",
                    "kind": "command",
                    "command": "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
                    "exit": 0,
                    "result": "pass",
                },
            ]
        }
        assert any(
            "file-shape/file-existence" in problem
            for problem in truth.receipt_behaviour_problems(
                file_shape_receipt, None, manifest=manifest_fixture, root=proof_root
            )
        )
        stale_receipt = {
            "snapshot": {"git_sha": "a" * 40},
            "checks": receipt_checks["checks"],
        }
        assert any(
            "stale" in problem
            for problem in truth.receipt_behaviour_problems(
                stale_receipt, "b" * 40, manifest=manifest_fixture, root=proof_root
            )
        )
        for command, needle in (
            ("true", "trivial"),
            ("python3 -I scripts/check-t15-tool-gate.py --self-test", "self-test"),
            ("python3 scripts/programme-record.py --check --action pm.get", "record read"),
        ):
            bad_manifest = {
                "project": {"gate_checks": ["X-gate"]},
                "check": [{"id": "X-gate", "kind": "command", "command": command}],
            }
            bad_receipt = {
                "snapshot": {"git_sha": "a" * 40},
                "checks": [
                    {
                        "id": "X-gate",
                        "kind": "command",
                        "command": command,
                        "exit": 0,
                        "result": "pass",
                    }
                ],
            }
            problems = truth.receipt_behaviour_problems(
                bad_receipt, "a" * 40, manifest=bad_manifest, root=proof_root
            )
            assert any(needle in problem for problem in problems), (command, problems)
        undeclared_receipt = {
            "snapshot": {"git_sha": "a" * 40},
            "checks": [
                {
                    "id": "X-undeclared",
                    "kind": "command",
                    "command": "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
                    "exit": 0,
                    "result": "pass",
                }
            ],
        }
        problems = truth.receipt_behaviour_problems(
            undeclared_receipt, "a" * 40, manifest=manifest_fixture, root=proof_root
        )
        assert any("not declared in the manifest's gate_checks" in problem for problem in problems), problems
        # CI commits must be the snapshot git_sha; live-probe receipts must carry the commit
        # and URL/action they were taken at.
        ci_manifest = {
            "project": {"gate_checks": ["X-ci"]},
            "check": [{"id": "X-ci", "kind": "ci"}],
        }
        ci_bad = {
            "snapshot": {"git_sha": "a" * 40},
            "checks": [
                {
                    "id": "X-ci",
                    "kind": "ci",
                    "run_id": "12345",
                    "head_sha": "b" * 40,
                    "conclusion": "success",
                    "result": "pass",
                }
            ],
        }
        problems = truth.receipt_behaviour_problems(
            ci_bad, "a" * 40, manifest=ci_manifest, root=proof_root
        )
        assert any("snapshot git_sha" in problem for problem in problems), problems
        ci_good = {
            "snapshot": {"git_sha": "a" * 40},
            "checks": [{**ci_bad["checks"][0], "head_sha": "a" * 40}],
        }
        assert truth.receipt_behaviour_problems(
            ci_good, "a" * 40, manifest=ci_manifest, root=proof_root
        ) == []
        probe_manifest = {
            "project": {"gate_checks": ["X-probe"]},
            "check": [{"id": "X-probe", "kind": "live_probe"}],
        }
        probe_path = proof_root / "probe.json"
        probe_path.write_text(
            json.dumps({"status": 200, "read_back": {}}), encoding="utf-8"
        )
        bare_probe = {
            "snapshot": {"git_sha": "a" * 40},
            "checks": [
                {
                    "id": "X-probe",
                    "kind": "live_probe",
                    "receipt": "probe.json",
                    "sha256": sha256_file(probe_path),
                    "result": "pass",
                }
            ],
        }
        problems = truth.receipt_behaviour_problems(
            bare_probe, "a" * 40, manifest=probe_manifest, root=proof_root
        )
        assert any("commit it was taken at" in problem for problem in problems), problems
        probe_path.write_text(
            json.dumps(
                {
                    "status": 200,
                    "commit": "a" * 40,
                    "url": "https://example.invalid/api/health",
                    "read_back": {"ok": True},
                }
            ),
            encoding="utf-8",
        )
        good_probe = {
            "snapshot": {"git_sha": "a" * 40},
            "checks": [
                {
                    "id": "X-probe",
                    "kind": "live_probe",
                    "receipt": "probe.json",
                    "sha256": sha256_file(probe_path),
                    "result": "pass",
                }
            ],
        }
        assert truth.receipt_behaviour_problems(
            good_probe, "a" * 40, manifest=probe_manifest, root=proof_root
        ) == []
    print(
        "verify-claims: self-test OK — verdict rules, staleness, evidence, the Tier-A classes, "
        "the output gate rules, the behavioural proof rule, the approvals page envelope, the "
        "project receipt, receipts, schema conformance and schema-synthesised input"
    )


# --------------------------------------------------------------------------- CLI


def load_ledger() -> dict:
    if not LEDGER.exists():
        raise ClaimError(f"{LEDGER.relative_to(ROOT)} does not exist; run --build first")
    return json.loads(read(LEDGER))


def write_ledger(ledger: dict, path: pathlib.Path | None = None) -> None:
    """One row per line: two agents recording different claims never conflict in a merge."""
    target = path or LEDGER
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
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("\n".join(lines) + "\n", encoding="utf-8")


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
    parser.add_argument(
        "--intake-missing-outputs",
        action="store_true",
        help="append the derived UNPROVEN row for each published output the ledger lacks "
        "(build-time self-heal; never rewrites an existing row)",
    )
    parser.add_argument("--staleness", action="store_true", help="with --check: refuse an old proof")
    parser.add_argument(
        "--allow-absent-snapshot",
        action="store_true",
        help="with --check: in a bare checkout with no design pack, skip ONLY the snapshot-absent "
        "refusal for a PROVEN project receipt (still validates receipt basics, manifest and "
        "behavioural evidence); default stays fail-closed",
    )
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
    parser.add_argument(
        "--actions",
        action="store_true",
        help="probe the served read actions as a Tier-A sweep; every input synthesised from schema",
    )
    parser.add_argument(
        "--writes", action="store_true", help="check the write, destructive, spend and send bindings"
    )
    parser.add_argument(
        "--bindings",
        type=pathlib.Path,
        help=f"the write binding map (default {BINDINGS.relative_to(ROOT)})",
    )
    parser.add_argument(
        "--record-runs",
        type=pathlib.Path,
        metavar="RUNS",
        help="with --writes: record test executions (revision, test and run id) from a runs file",
    )
    parser.add_argument(
        "--run-log-dir",
        type=pathlib.Path,
        metavar="DIR",
        help="with --record-runs: a directory of <run_id>.log fixtures; the test must appear PASS",
    )
    parser.add_argument("--remediate", metavar="ID", help="link a FALSE row to its remediation issue")
    parser.add_argument("--issue", help="with --remediate: the issue number or #N")
    parser.add_argument(
        "--remediate-residuals",
        action="store_true",
        help="stamp the remediation issue on every non-PROVEN action row (#2997: the feed's link)",
    )
    parser.add_argument(
        "--residual-issue",
        default="2997",
        help="with --remediate-residuals: the owning unit every non-PROVEN action row names",
    )
    parser.add_argument(
        "--remediate-category",
        metavar="CATEGORY",
        help="with --issue: link every FALSE row of a category (or * for all) to its unit",
    )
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
    parser.add_argument("--outputs", action="store_true", help="probe every published output and its category sample")
    parser.add_argument(
        "--recategorize",
        action="store_true",
        help="with --outputs and no --live: re-derive the category rows from the recorded observations",
    )
    parser.add_argument("--instruments", action="store_true", help="mutation-test the claim-bearing checks")
    parser.add_argument(
        "--projects",
        action="store_true",
        help="read every project's committed acceptance receipt into the ledger",
    )
    parser.add_argument(
        "--claimed-status-only",
        action="store_true",
        help="with --projects: refresh claimed_status only; never re-probe project verdicts",
    )
    parser.add_argument("--screens", action="store_true", help="emit one browser card per screen claim")
    parser.add_argument(
        "--screens-record-only",
        action="store_true",
        help="with --screens: re-record from an existing screens.json, no browser",
    )
    parser.add_argument(
        "--live",
        action="store_true",
        help="probe the deployed site; with --record-runs, fetch each run's log with gh",
    )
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
    parser.add_argument(
        "--remediate-screens",
        action="store_true",
        help="stamp the remediation issue on every non-PROVEN screen row (#2997: the feed's link)",
    )
    parser.add_argument(
        "--screen-issue",
        default="2997",
        help="with --remediate-screens: the owning unit every non-PROVEN screen row names",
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

    if args.intake_missing_outputs:
        index = None
        if args.outputs_file and args.outputs_file.exists():
            index = parse_outputs(read(args.outputs_file))
        elif OUTPUTS_INDEX.exists():
            index = parse_outputs(read(OUTPUTS_INDEX))
        if not index:
            print("claims: intake — no published outputs index; nothing recorded")
            return
        added = intake_missing_outputs(ledger, index)
        if added:
            write_ledger(ledger)
        named_ids = ", ".join(row["id"] for row in added[:5]) + (" …" if len(added) > 5 else "")
        print(
            f"claims: intake recorded {len(added)} derived UNPROVEN row(s) for published "
            "outputs absent from the ledger"
            + (f": {named_ids}" if added else "")
        )
        return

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

    if args.record_runs and not args.writes:
        raise SystemExit("--record-runs needs --writes")

    if args.writes:
        path = args.bindings or BINDINGS
        document = load_bindings(path)
        if args.record_runs:
            if not args.record_runs.exists():
                raise ClaimError(f"{args.record_runs} does not exist; nothing to record")
            try:
                runs = json.loads(read(args.record_runs))
            except json.JSONDecodeError as error:
                raise ClaimError(f"{args.record_runs} is not JSON: {error}")
            if not isinstance(runs, dict):
                raise ClaimError(f"{args.record_runs} is not a JSON object")
            log_source = None
            if args.live:
                cache: dict[str, str | None] = {}

                def fetch(run_id: str) -> str | None:
                    if run_id not in cache:
                        code, output = run(
                            ["gh", "run", "view", str(run_id), "--log"], ROOT, timeout=900
                        )
                        cache[run_id] = output if code == 0 and output.strip() else None
                    return cache[run_id]

                log_source = fetch
            elif args.run_log_dir is not None:
                def fixture_log(run_id: str) -> str | None:
                    path = args.run_log_dir / f"{run_id}.log"
                    return read(path) if path.is_file() else None

                log_source = fixture_log
            proven, failed, ignored, failures = record_runs(
                ledger, runs, document, ROOT, args.record_runs, log_source=log_source
            )
            if failures:
                for failure in failures:
                    print(f"claims: FAIL {failure}", file=sys.stderr)
                sys.exit(1)
            write_ledger(ledger)
            print(
                f"claims: write runs recorded — {proven} PROVEN, {failed} FALSE, "
                f"{ignored} run(s) outside the bindings"
            )
            return
        failures, stats = check_writes(ledger, document, ROOT)
        if failures:
            for failure in failures:
                print(f"claims: FAIL {failure}", file=sys.stderr)
            sys.exit(1)
        classes = ", ".join(f"{name} {count}" for name, count in sorted(stats["classes"].items()))
        print(
            f"claims: writes {stats['claims']} ({classes}); bound {stats['bound']}, "
            f"residual {stats['residual']}, unbound {stats['unbound']}; every target resolves"
        )
        return

    if args.remediate_category:
        if not args.issue:
            raise SystemExit("--remediate-category needs --issue #N")
        target = args.issue if args.issue.startswith("#") else f"#{args.issue}"
        category = args.remediate_category
        linked = 0
        for row in ledger["rows"]:
            if row["verdict"] != "FALSE":
                continue
            if category != "*" and (row.get("category") or "") != category:
                continue
            row["remediation_issue"] = target
            linked += 1
        if not linked:
            raise SystemExit(f"--remediate-category {category}: no FALSE row in that category")
        write_ledger(ledger)
        print(f"claims: {linked} FALSE row(s) of {category} -> remediation {target}")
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

    if args.remediate_residuals:
        # #2997: every non-PROVEN action row names its owning unit in the studio claims feed. The
        # two typed-503 rows stay HONEST-EMPTY (an honest absence, not a gap) and are left alone;
        # a PROVEN row is never stamped (it has no remediation). Idempotent: a second run is a no-op.
        issue = args.residual_issue if str(args.residual_issue).startswith("#") else f"#{args.residual_issue}"
        stamped = 0
        for row in ledger["rows"]:
            if row.get("kind") != "action":
                continue
            if row.get("verdict") not in ("UNPROVEN", "MISSING"):
                continue
            if row.get("remediation_issue") != issue:
                row["remediation_issue"] = issue
                stamped += 1
        write_ledger(ledger)
        remaining = sum(
            1
            for row in ledger["rows"]
            if row.get("kind") == "action"
            and row.get("verdict") in ("UNPROVEN", "MISSING")
            and row.get("remediation_issue") != issue
        )
        print(f"claims: remediated {stamped} non-PROVEN action row(s) -> {issue}; {remaining} left")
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

    if args.outputs and args.recategorize and not args.live:
        changed = recategorize_outputs(ledger)
        write_ledger(ledger)
        print(f"claims: re-derived {changed} category rows from the recorded observations")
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
        added, unproven = refresh_project_claims(
            ledger, ROOT, probe=not args.claimed_status_only
        )
        written = sum(1 for row in ledger["rows"] if row["kind"] == "project")
        write_ledger(ledger)
        if args.claimed_status_only:
            print(
                f"claims: project claimed_status refreshed for {written} rows ({added} added); "
                "verdicts untouched"
            )
        else:
            print(
                f"claims: project probe read {written} receipts ({added} added); "
                f"{unproven} unproven"
            )
        return

    if args.remediate_screens:
        # #2997: every non-PROVEN screen row names its open owning unit in the studio claims feed;
        # PROVEN rows carry no remediation. Idempotent and reason-preserving (unlike a record-only
        # replay, it never touches evidence or the measured reason).
        issue = args.screen_issue if str(args.screen_issue).startswith("#") else f"#{args.screen_issue}"
        stamped = 0
        for row in ledger["rows"]:
            if row.get("kind") != "screen" or row.get("verdict") == "PROVEN":
                continue
            if row.get("remediation_issue") != issue:
                row["remediation_issue"] = issue
                stamped += 1
        write_ledger(ledger)
        remaining = sum(
            1
            for row in ledger["rows"]
            if row.get("kind") == "screen"
            and row.get("verdict") != "PROVEN"
            and row.get("remediation_issue") != issue
        )
        print(f"claims: remediated {stamped} non-PROVEN screen row(s) -> {issue}; {remaining} left")
        return

    if args.screens:
        if args.screens_record_only:
            evidence_file = args.screens_out / "screens.json"
            if not evidence_file.exists():
                raise ClaimError(f"{evidence_file} does not exist; run the browser probe first")
            evidence = json.loads(read(evidence_file))
            failures = record_screens(ledger, evidence, evidence_file, record_only=True)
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
        # A PROVEN write claim carries the revision, the test and the run id. The sweep's measured
        # effect is the offline class source; when the bindings file exists, its names widen the
        # set so a row re-recorded by --record cannot lose the class with its evidence.
        write_rows = {row["id"]: effect for row, effect in write_claim_rows(ledger)}
        document: dict | None = None
        if BINDINGS.exists():
            try:
                document = load_bindings(BINDINGS)
            except ClaimError:
                document = {}
            for section in ("bindings", "residuals"):
                named = document.get(section)
                if isinstance(named, dict):
                    for name in named:
                        write_rows.setdefault(f"action:{name}", "write")
            # A live probe is proven by its scratch-tenant receipt, not by a test run, so the
            # run's revision/test/run-id rule does not apply to it; its receipt is validated by
            # the `--writes` gate.
            live_probes = document.get("live_probes")
            if isinstance(live_probes, dict):
                for name in live_probes:
                    write_rows.pop(f"action:{name}", None)
        failures = check_rows(
            ledger,
            staleness=args.staleness,
            write_rows=write_rows,
            root=ROOT,
            bindings=document,
            require_snapshot=not args.allow_absent_snapshot,
        )
        # #2549: a silent prune is not an internal inconsistency. The published index is the
        # source of the output claim set; when it is available (the design pack, or
        # `--outputs-file`), a ledger that omits a published output is refused by id.
        check_index = None
        if args.outputs_file and args.outputs_file.exists():
            check_index = parse_outputs(read(args.outputs_file))
        elif OUTPUTS_INDEX.exists():
            check_index = parse_outputs(read(OUTPUTS_INDEX))
        if check_index:
            missing = missing_published_outputs(ledger, check_index)
            if missing:
                named = ", ".join(missing[:5]) + (" …" if len(missing) > 5 else "")
                failures.append(
                    f"{len(missing)} published output(s) have no claim row: {named}; run "
                    "--intake-missing-outputs (or --build) with the published index"
                )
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
        if args.bindings and not args.bindings.exists():
            raise ClaimError(f"{args.bindings} does not exist")
        path = args.bindings or BINDINGS
        if not path.exists():
            print()
            print(f"writes: residual set unavailable — {path.relative_to(ROOT)} is absent")
            return
        report = residual_report(ledger, load_bindings(path))
        classes = ", ".join(
            f"{name} {count}" for name, count in sorted(report["by_class"].items())
        )
        print()
        print(
            f"writes: {report['claims']} claims; bound {report['bound']}, residual "
            f"{report['residuals']}, unbound {report['unbound']}"
        )
        print(f"residual by class: {classes or 'none'}")
        owners = ", ".join(
            f"{name} {count}" for name, count in sorted(report["by_owner"].items())
        )
        print(f"residual by owner: {owners or 'none'}")
        for (effect, reason), count in sorted(report["by_reason"].items()):
            print(f"residual {effect:12} {count:4}  {reason}")
        if report["unmeasured"]:
            print(f"residual naming no ledger action claim: {report['unmeasured']}")
        print(f"writes: residuals reported PROVEN: {len(report['proven'])}")
        if report["proven"]:
            for row_id in report["proven"]:
                print(
                    f"claims: FAIL {row_id}: a residual is reported as PROVEN", file=sys.stderr
                )
            sys.exit(1)
        # #2496: a residual is an owned gap. One without an owner or a review date is refused.
        if report["unowned"]:
            for row_id in report["unowned"]:
                print(
                    f"claims: FAIL {row_id}: a residual has no owner or review date",
                    file=sys.stderr,
                )
            sys.exit(1)
        return

    parser.print_help()


if __name__ == "__main__":
    try:
        main()
    except ClaimError as error:
        print(f"claims: {error}", file=sys.stderr)
        sys.exit(1)
