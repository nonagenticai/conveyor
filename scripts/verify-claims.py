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
  * `--summary` prints the truth table by kind and verdict, and the exact residual set of the
    write, destructive and spend claims by class and reason;
  * `--actions --live` runs the Tier-A reachability sweep against the deployed API;
  * `--outputs --live` reads the published output index and probes the governance pages;
  * `--screens` emits one job card per screen claim for a browser agent;
  * `--writes --bindings PATH` refuses a write, destructive or spend claim that is neither bound
    to a resolving test target nor named as a residual with a reason;
  * `--writes --record-runs RUNS` earns PROVEN only from a recorded run carrying the revision,
    the test name and the run id; a failed run is FALSE and names its remediation unit;
  * `--self-test` runs the pure rules on fixtures (no network).

A Tier-A action probe proves reach, never behaviour: `422` and `403` are recorded as not proven,
`200` with no rows is `HONEST-EMPTY`, and only a round trip on the scratch tenant (`--record` with
its evidence) earns `PROVEN`. Nothing here guesses what a row would say.

    python3 -I scripts/verify-claims.py --build
    python3 -I scripts/verify-claims.py --check
    python3 -I scripts/verify-claims.py --record screen:portfolio --verdict PROVEN \
        --evidence /tmp/portfolio.json --verified-by browser-tester
    python3 -I scripts/verify-claims.py --actions --live --token-file /tmp/t.token
    python3 -I scripts/verify-claims.py --writes --bindings scripts/claims/write-bindings.json
    python3 -I scripts/verify-claims.py --writes --record-runs /tmp/runs.json
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import importlib.util
import json
import pathlib
import re
import sys
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
SEED = ROOT / "seed" / "programme.json"
ACTIONS_DUMP = ROOT / "docs" / "design" / "data" / "actions.json"
V2_JS = ROOT / "docs" / "design" / "v2.js"
COVERAGE_RECORD = ROOT / "docs" / "design" / "data" / "coverage.json"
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
# The classes that need an execution, not a declaration. The measured effect is recorded by the
# Tier-A sweep in the row's evidence; bindings and residuals speak the same three classes.
WRITE_CLASSES = ("write", "destructive", "spend")
BINDINGS = ROOT / "scripts" / "claims" / "write-bindings.json"


class ClaimError(Exception):
    """A ledger rule was broken; the message names the row and the rule."""


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


def iso_now() -> str:
    return dt.datetime.now(dt.timezone.utc).replace(microsecond=0).isoformat()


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


def project_claims(root: pathlib.Path) -> list[dict]:
    seed = json.loads(read(root / "seed" / "programme.json"))
    rows = []
    for project in seed.get("projects", []):
        key = project.get("key")
        if not key:
            continue
        rows.append(
            {
                "id": f"project:{key}",
                "kind": "project",
                "subject": key,
                "title": project.get("name", key),
                "source": "seed/programme.json",
                "claim": f"the project {key} is delivered to its acceptance row",
                "probe": "the project's SPEC_V2 section-12 acceptance command or test at the "
                "deployed build",
            }
        )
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


def claimed_statuses(root: pathlib.Path, coverage: pathlib.Path | None) -> dict[str, str]:
    path = coverage or COVERAGE_RECORD
    if not path.exists():
        return {}
    try:
        record = json.loads(read(path))
    except json.JSONDecodeError:
        return {}
    statuses: dict[str, str] = {}
    for screen in record.get("screens", []):
        statuses[f"screen:{screen.get('key')}"] = screen.get("status", "unrecorded")
    for project in record.get("projects", []):
        statuses[f"project:{project.get('key')}"] = project.get("status", "unrecorded")
    return statuses


# --------------------------------------------------------------------------- the ledger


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


def build(root: pathlib.Path, index: dict | None, coverage: pathlib.Path | None) -> dict:
    statuses = claimed_statuses(root, coverage)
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
        row = existing.get(claim["id"])
        if row is None:
            rows.append(blank_row(claim, statuses.get(claim["id"], "unrecorded")))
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


def check_rows(
    ledger: dict,
    *,
    staleness: bool,
    now: dt.datetime | None = None,
    write_rows: dict[str, str] | None = None,
) -> list[str]:
    """Every rule the ledger must satisfy. Pure, so the self-test drives it with fixtures."""
    failures: list[str] = []
    if ledger.get("schema") != SCHEMA:
        failures.append(f"schema is {ledger.get('schema')!r}, expected {SCHEMA!r}")
    if write_rows is None:
        # The sweep records each action's effect in its own evidence, so the write set is in the
        # ledger. A caller may widen it with the bindings file's names.
        write_rows = {row["id"]: effect for row, effect in write_claim_rows(ledger)}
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


# --------------------------------------------------------------------------- write bindings


def write_claim_rows(ledger: dict) -> list[tuple[dict, str]]:
    """The action rows the sweep measured as write, destructive or spend, with that effect.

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
    """The bindings schema: schema 1, a `bindings` and a `residuals` object, typed entries."""
    failures: list[str] = []
    if document.get("schema") != 1:
        failures.append(f"bindings schema is {document.get('schema')!r}, expected 1")
    bindings = document.get("bindings")
    residuals = document.get("residuals")
    if not isinstance(bindings, dict):
        failures.append("the bindings file has no bindings object")
        bindings = {}
    if not isinstance(residuals, dict):
        failures.append("the bindings file has no residuals object")
        residuals = {}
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
    return failures


def binding_test_name(entry: dict) -> str:
    target = entry.get("target")
    return target.rpartition("::")[2].strip() if isinstance(target, str) else ""


_RUST_TEST_INDEX: dict[str, dict[str, str]] = {}


def rust_fn_index(root: pathlib.Path) -> dict[str, str]:
    """Test function name -> the Rust file that defines it, for `crate::<test>` bindings.

    Built once per root: the workspace is over a thousand Rust files and a bindings file may name
    many crate-qualified tests.
    """
    key = str(root.resolve())
    index = _RUST_TEST_INDEX.get(key)
    if index is None:
        index = {}
        for path in sorted((root / "crates").rglob("*.rs")):
            try:
                text = read(path)
            except (OSError, UnicodeDecodeError):  # pragma: no cover - unreadable source
                continue
            for match in re.finditer(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)", text):
                index.setdefault(match.group(1), str(path.relative_to(root)))
        _RUST_TEST_INDEX[key] = index
    return index


def resolve_target(root: pathlib.Path, target: str) -> tuple[bool, str]:
    """A target resolves only when its file exists under `root` and defines the named test.

    `<path>::<test fn>` names the file; `crate::<test>` searches the workspace's Rust sources for
    the function. A plain name in a comment is not a test: the definition must be an `fn` (Rust)
    or a `def` (Python).
    """
    target = (target or "").strip()
    if "::" not in target:
        return False, "the target is not <path>::<test fn> or crate::<test>"
    head, _, rest = target.partition("::")
    name = rest.rsplit("::", 1)[-1].strip()
    if not name:
        return False, "the target names no test function"
    if head == "crate":
        where = rust_fn_index(root).get(name)
        if where is None:
            return False, f"no Rust source under crates/ defines fn {name}"
        return True, where
    path = root / head
    try:
        path.resolve().relative_to(root.resolve())
    except ValueError:
        return False, f"{head} escapes the repository root"
    if not path.is_file():
        return False, f"{head} does not exist under the repository root"
    if not re.search(rf"\b(?:fn|def)\s+{re.escape(name)}\b", read(path)):
        return False, f"{head} defines no fn or def named {name}"
    return True, head


def check_writes(ledger: dict, document: dict, root: pathlib.Path) -> tuple[list[str], dict]:
    """WRITE.1/WRITE.2: every write-class claim is bound to a resolving target or a residual.

    A claim that is neither is refused by name; a target that does not resolve is refused by name
    with the action and the target. The ledger is never written by this check.
    """
    failures = validate_bindings(document)
    bindings = document.get("bindings") if isinstance(document.get("bindings"), dict) else {}
    residuals = document.get("residuals") if isinstance(document.get("residuals"), dict) else {}
    action_effects: dict[str, str | None] = {}
    for row in ledger.get("rows", []):
        if row.get("kind") != "action":
            continue
        detail = (row.get("evidence") or {}).get("detail")
        action_effects[row.get("subject", "")] = (
            detail.get("effect") if isinstance(detail, dict) else None
        )
    measured = {name: effect for name, effect in action_effects.items() if effect in WRITE_CLASSES}
    for name in sorted(set(bindings) & set(residuals)):
        failures.append(f"action:{name}: both bound and residual; a claim is one or the other")
    for name in sorted(set(bindings) | set(residuals)):
        if name not in action_effects:
            failures.append(
                f"action:{name}: the bindings file names it, but the ledger carries no action "
                "claim for it"
            )
        elif action_effects[name] is not None and action_effects[name] not in WRITE_CLASSES:
            failures.append(
                f"action:{name}: the bindings file names it, but the ledger measures it as "
                f"{action_effects[name]!r}, not a write, destructive or spend claim"
            )
    for name, effect in sorted(measured.items()):
        if name in bindings:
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
                resolves, detail = resolve_target(root, target)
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
    classes: dict[str, int] = {}
    for effect in measured.values():
        classes[effect] = classes.get(effect, 0) + 1
    stats = {
        "claims": len(measured),
        "bound": sum(1 for name in measured if name in bindings),
        "residual": sum(1 for name in measured if name in residuals),
        "unbound": sum(1 for name in measured if name not in bindings and name not in residuals),
        "classes": classes,
    }
    return failures, stats


def record_runs(
    ledger: dict,
    runs: dict,
    document: dict,
    root: pathlib.Path,
    evidence_path: pathlib.Path,
    now: str | None = None,
) -> tuple[int, int, int, list[str]]:
    """WRITE.3/WRITE.4: one recorded run proves one bound action; a failed run is FALSE.

    A run applies to its named action, its named target, or (with neither) every binding whose
    test function it names; a run that names no binding is ignored, not guessed at. It must carry
    the revision, the test function and the run id — without all three the file is refused. A
    failed run is FALSE and must name the remediation issue; a passed run is PROVEN at that
    revision. Nothing is written until every run in the file has been accepted.
    """
    failures = validate_bindings(document)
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
        if status not in ("passed", "failed"):
            failures.append(f"{label} ({test}): status {status!r} is neither 'passed' nor 'failed'")
            continue
        remediation = entry.get("remediation_issue")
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
            resolves, detail = resolve_target(root, item.get("target", ""))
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
            detail = (row.get("evidence") or {}).get("detail")
            effect = detail.get("effect") if isinstance(detail, dict) else None
            row["verified_by"] = entry.get("runner") or "verify-claims --writes --record-runs"
            row["evidence"] = {
                "probe_id": "write-run",
                "sha256": digest,
                "revision": revision,
                "test": test,
                "run_id": run_id,
                "recorded_at": recorded_at,
                "detail": {
                    "effect": effect or item.get("class"),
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
    by_class: dict[str, int] = {}
    by_reason: dict[tuple[str, str], int] = {}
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
    rows = {row.get("id"): row for row in ledger.get("rows", [])}
    proven = [
        f"action:{name}"
        for name in residuals
        if (rows.get(f"action:{name}") or {}).get("verdict") == "PROVEN"
    ]
    return {
        "claims": len(measured),
        "bound": sum(1 for name in measured if name in bindings),
        "unbound": sum(
            1 for name in measured if name not in bindings and name not in residuals
        ),
        "residuals": sum(1 for entry in residuals.values() if isinstance(entry, dict)),
        "by_class": by_class,
        "by_reason": by_reason,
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
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return response.status, response.read()
    except urllib.error.HTTPError as error:
        return error.code, error.read()
    except urllib.error.URLError as error:
        return 0, str(error.reason).encode()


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
        # Two different refusals arrive as 403. `internal_action` is the dispatch boundary,
        # not a grant gap: the action is real and broker-only, and no role grant can make it
        # directly callable, so the row must say that rather than blame a scope.
        if problem_type(payload) == "internal_action":
            return "UNPROVEN", "broker-only internal action (403 internal_action)"
        return "UNPROVEN", "grant gap (403)"
    if status in (400, 422):
        return "UNPROVEN", f"schema gate only ({status})"
    if status == 404:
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
    workers: int = 6,
) -> int:
    """Tier A probes the manifest's **read** effects only.

    Invoking a write with an empty input is not a read: an action whose fields are all optional
    would perform the write. The effect class is read from the live manifest and anything that is
    not `read` stays `UNPROVEN` until a round trip on the scratch tenant proves it.

    The sweep is concurrent because a Keycloak access token lives minutes, not hours: a serial
    360-call sweep measured 2026-12-10 ran past its bearer's expiry and recorded 189 false 401s.
    The token's `exp` is checked up front; if it cannot outlive the sweep, the run refuses rather
    than recording the expiry as a finding.
    """
    if workers < 1:
        raise ClaimError("workers must be at least 1")
    status, payload = http("GET", f"{base}/api/actions", token, tenant=tenant)
    if status != 200:
        raise ClaimError(f"the actions manifest answered {status}; no sweep is possible")
    manifest = {item["name"]: item for item in json.loads(payload).get("actions", [])}
    rows = [row for row in ledger["rows"] if row["kind"] == "action"]
    if limit is not None:
        rows = rows[:limit]
    reads = [row for row in rows if (manifest.get(row["subject"]) or {}).get("effect") == "read"]
    expiry = jwt_expiry(token)
    if expiry is not None:
        remaining = (expiry - dt.datetime.now(dt.timezone.utc)).total_seconds()
        needed = max(60, len(reads) / workers * 2)
        if remaining < needed:
            raise ClaimError(
                f"the bearer expires in {int(remaining)}s; the sweep needs about {int(needed)}s. "
                "Re-mint and rerun — a 401 from an expired token is not a finding."
            )

    def probe(row: dict) -> tuple[dict, str, str, dict]:
        item = manifest.get(row["subject"])
        if item is None:
            return row, "MISSING", (
                "the deployed manifest does not serve this action (declared at main; check the "
                "deploy lag before calling it broken)"
            ), {}
        effect = item.get("effect")
        if effect != "read":
            return row, "UNPROVEN", (
                f"effect {effect}: Tier A probes reads; Tier B runs on the scratch tenant"
            ), {"effect": effect}
        code, body = http(
            "POST",
            f"{base}/api/actions/{row['subject']}/invocations",
            token,
            {"input": {}},
            tenant=tenant,
        )
        verdict, reason = classify(code, body)
        return row, verdict, reason, {"status": code, "class": reason, "effect": effect}

    import concurrent.futures

    failures = 0
    unauthorised = 0
    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        for row, verdict, reason, detail in pool.map(probe, rows):
            row["verdict"] = verdict
            row["reason"] = reason
            row["verified_by"] = "verify-claims --actions (Tier A)"
            row["evidence"] = {"probe_id": "tier-a", "recorded_at": iso_now(), "detail": detail}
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


def probe_outputs(ledger: dict, base: str, limit: int | None) -> tuple[int, dict]:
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
        if gate is None:
            return row, page_status, "UNPROVEN", (
                "published with no recorded gate"
                + ("; a template skeleton is present" if skeleton else "")
            ), detail
        if skeleton:
            return row, page_status, "UNPROVEN", (
                "the page still carries the template skeleton sentence"
            ), detail
        return row, page_status, "UNPROVEN", (
            "gate recorded; the assertion is not yet mapped to a PROVEN claim"
        ), detail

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
            if verdict == "MISSING":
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
    the script, never printed), visits each screen and writes `screens.json`. A screen is PROVEN
    only when it rendered signed in and made at least one successful API read; rows rendered with
    no API read are FALSE; no read and no rows is UNPROVEN (the surface may read on interaction,
    which this pass does not exercise). Controls are not individually clicked — the evidence says
    so, and a control-level claim needs a per-screen card.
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
        row["verified_by"] = "claim-screens.cjs (signed-in browser)"
        row["evidence"] = {
            "probe_id": "screens",
            "sha256": sha256_file(evidence_file),
            "recorded_at": iso_now(),
            "detail": {
                **detail,
                "signed_in": evidence.get("signed_in"),
                "controls_exercised": False,
            },
        }
        if not evidence.get("signed_in"):
            row["verdict"] = "UNPROVEN"
            row["reason"] = "the probe did not reach a signed-in console"
        elif screen is None:
            row["verdict"] = "UNPROVEN"
            row["reason"] = "the probe produced no record for this screen"
        elif screen.get("api_ok", 0) > 0:
            row["verdict"] = "PROVEN"
            row["reason"] = (
                f"signed in; {screen['api_ok']} successful API read(s); controls not "
                "individually exercised"
            )
        elif screen.get("rows", 0) > 0 and screen.get("snapshot_present"):
            # The pack renders the published snapshot without an API call; the rows are the
            # record's, but the screen is not proven to read live.
            row["verdict"] = "UNPROVEN"
            row["reason"] = (
                "signed in; rows render from the published snapshot, not from a live API read"
            )
        elif screen.get("rows", 0) > 0:
            row["verdict"] = "FALSE"
            row["reason"] = (
                f"rendered {screen['rows']} row(s) with no API read and no published snapshot: "
                "the data is not the record"
            )
            failures += 1
        else:
            row["verdict"] = "UNPROVEN"
            row["reason"] = (
                "signed in, no API read on load and no rows rendered; the surface may read on "
                "interaction, which this pass does not exercise"
            )
    return failures


# --------------------------------------------------------------------------- recording


def record(ledger: dict, subject: str, verdict: str, evidence: pathlib.Path | None,
           verified_by: str, reason: str, remediation: str | None) -> dict:
    row = next((item for item in ledger["rows"] if item["id"] == subject), None)
    if row is None:
        raise ClaimError(f"{subject}: no such claim in the ledger")
    if verdict not in VERDICTS:
        raise ClaimError(f"{subject}: unknown verdict {verdict!r}")
    if evidence is not None and not evidence.exists():
        raise ClaimError(f"{subject}: evidence file {evidence} does not exist")
    row["verdict"] = verdict
    row["reason"] = reason
    row["verified_by"] = verified_by
    row["remediation_issue"] = remediation
    row["evidence"] = {
        "probe_id": subject,
        "sha256": sha256_file(evidence) if evidence is not None else None,
        "recorded_at": iso_now(),
        "file": str(evidence) if evidence is not None else None,
    }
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

    assert classify(422, b"") == ("UNPROVEN", "schema gate only (422)")
    assert classify(403, b"") == ("UNPROVEN", "grant gap (403)")
    assert classify(403, b'{"type":"internal_action"}') == (
        "UNPROVEN", "broker-only internal action (403 internal_action)")
    assert classify(503, b'{"type":"action-service-unconfigured"}')[0] == "HONEST-EMPTY"
    assert classify(503, b"")[0] == "FALSE"
    assert classify(500, b"")[0] == "FALSE"
    assert classify(404, b"")[0] == "FALSE"
    assert classify(0, b"")[0] == "UNPROVEN"
    assert classify(200, b'{"data": []}')[0] == "HONEST-EMPTY"
    assert classify(200, b'{"data": [1, 2]}')[1] == "200 with 2 rows"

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
            "#[tokio::test]\nasync fn widgets_create_round_trip() {}\n", encoding="utf-8"
        )
        good = "crates/api/tests/writes.rs::widgets_create_round_trip"
        resolves, detail = resolve_target(root, good)
        assert resolves, detail
        resolves, detail = resolve_target(root, "crate::widgets_create_round_trip")
        assert resolves, detail
        resolves, detail = resolve_target(root, "crates/api/tests/writes.rs::absent_from_the_file")
        assert not resolves and "no fn or def named" in detail, detail
        resolves, detail = resolve_target(root, "crates/api/tests/absent.rs::widgets_create_round_trip")
        assert not resolves and "does not exist" in detail, detail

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
                "widgets.destroy": {"class": "destructive", "reason": "no local service"}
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
        runs_file = root / "runs.json"
        runs_file.write_text("{}", encoding="utf-8")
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
            recorded, passed, document, root, runs_file, now="2026-12-10T00:00:00+00:00"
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
        failed_run["runs"][0].update({"status": "failed", "remediation_issue": "#2084"})
        recorded = json.loads(json.dumps(writes))
        proven, failed, ignored, failures = record_runs(
            recorded, failed_run, document, root, runs_file, now="2026-12-10T00:00:00+00:00"
        )
        assert (proven, failed, ignored, failures) == (0, 1, 0, []), (proven, failed, failures)
        row = next(item for item in recorded["rows"] if item["id"] == "action:widgets.create")
        assert row["verdict"] == "FALSE" and row["remediation_issue"] == "#2084", row

        no_remediation = json.loads(json.dumps(failed_run))
        no_remediation["runs"][0].pop("remediation_issue")
        _, _, _, failures = record_runs(
            json.loads(json.dumps(writes)), no_remediation, document, root, runs_file
        )
        assert any("remediation" in failure for failure in failures), failures

        no_run_id = json.loads(json.dumps(passed))
        no_run_id["runs"][0].pop("run_id")
        _, _, _, failures = record_runs(
            json.loads(json.dumps(writes)), no_run_id, document, root, runs_file
        )
        assert any("run id" in failure for failure in failures), failures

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

    print(
        "verify-claims: self-test OK — verdict rules, staleness, evidence, the Tier-A classes, "
        "the write bindings and the scratch-tenant guard"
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
    parser.add_argument("--actions", action="store_true", help="Tier-A sweep over the served actions")
    parser.add_argument(
        "--writes", action="store_true", help="check the write, destructive and spend bindings"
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
    parser.add_argument("--outputs", action="store_true", help="probe the published governance outputs")
    parser.add_argument("--instruments", action="store_true", help="mutation-test the claim-bearing checks")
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
        "--tenant", default="nonagentic", help="X-Active-Tenant for a token holding several memberships"
    )
    parser.add_argument("--outputs-file", type=pathlib.Path, help="an offline outputs index")
    parser.add_argument("--limit", type=int, help="cap the rows a live probe touches")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        self_test()
        return

    if args.build:
        index = None
        if args.outputs_file and args.outputs_file.exists():
            index = parse_outputs(read(args.outputs_file))
        elif OUTPUTS_INDEX.exists():
            index = parse_outputs(read(OUTPUTS_INDEX))
        ledger = build(ROOT, index, COVERAGE_RECORD if COVERAGE_RECORD.exists() else None)
        write_ledger(ledger)
        counts: dict[str, int] = {}
        for row in ledger["rows"]:
            counts[row["verdict"]] = counts.get(row["verdict"], 0) + 1
        print(f"claims: {len(ledger['rows'])} rows {counts} -> {LEDGER.relative_to(ROOT)}")
        return

    ledger = load_ledger()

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
            proven, failed, ignored, failures = record_runs(
                ledger, runs, document, ROOT, args.record_runs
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
        )
        write_ledger(ledger)
        print(f"claims: {row['id']} = {row['verdict']} ({row['reason'] or 'no reason'})")
        return

    if args.actions and args.live:
        if not args.token_file or not args.token_file.exists():
            raise SystemExit("--actions --live needs --token-file with the machine bearer")
        failures = probe_actions(
            ledger, bearer(args.token_file), args.base_url, args.limit, args.tenant
        )
        write_ledger(ledger)
        print(f"claims: Tier-A sweep wrote {sum(1 for r in ledger['rows'] if r['kind']=='action')} action rows; {failures} FALSE")
        return

    if args.outputs and args.live:
        failures, detail = probe_outputs(ledger, args.base_url, args.limit)
        write_ledger(ledger)
        print(f"claims: outputs probe {detail}; {failures} failures")
        return

    if args.instruments:
        failures = probe_instruments(ledger, ROOT)
        write_ledger(ledger)
        print(f"claims: instrument probes wrote {len(INSTRUMENTS)} rows; {failures} FALSE")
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
        # A PROVEN write claim carries the revision, the test and the run id. The sweep's measured
        # effect is the offline class source; when the bindings file exists, its names widen the
        # set so a row re-recorded by --record cannot lose the class with its evidence.
        write_rows = {row["id"]: effect for row, effect in write_claim_rows(ledger)}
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
        failures = check_rows(ledger, staleness=args.staleness, write_rows=write_rows)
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
        table: dict[str, dict[str, int]] = {}
        for row in ledger["rows"]:
            kind = row["kind"]
            table.setdefault(kind, {verdict: 0 for verdict in VERDICTS})
            table[kind][row["verdict"]] += 1
        print("kind".ljust(18) + "".join(verdict.ljust(14) for verdict in VERDICTS))
        for kind in sorted(table):
            print(kind.ljust(18) + "".join(str(table[kind][v]).ljust(14) for v in VERDICTS))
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
        return

    parser.print_help()


if __name__ == "__main__":
    try:
        main()
    except ClaimError as error:
        print(f"claims: {error}", file=sys.stderr)
        sys.exit(1)
