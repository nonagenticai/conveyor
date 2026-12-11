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
  * `--summary` prints the truth table by kind and verdict;
  * `--actions --live` runs the Tier-A reachability sweep against the deployed API;
  * `--outputs --live` reads the published output index and probes the governance pages;
  * `--projects` reads each project's committed acceptance receipt
    (`docs/evidence/rework/<KEY>.json`) and records its verdict;
  * `--screens` emits one job card per screen claim for a browser agent;
  * `--self-test` runs the pure rules on fixtures (no file, no network).

A Tier-A action probe proves reach, never behaviour: `422` and `403` are recorded as not proven,
`200` with no rows is `HONEST-EMPTY`, and only a round trip on the scratch tenant (`--record` with
its evidence) earns `PROVEN`. Nothing here guesses what a row would say.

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
                "probe": "run scripts/verify-project.py — the project's acceptance manifest "
                "(acceptance/programme/<KEY>.toml) executed against the committed snapshot; the "
                "committed receipt docs/evidence/rework/<KEY>.json is read by --projects and must "
                "be green, every check pass, and generated within the 30-day window",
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
        key = row.get("subject") or row["id"].split(":", 1)[1]
        relative = pathlib.PurePosixPath("docs", "evidence", "rework", f"{key}.json")
        receipt_path = root / relative
        row["verified_by"] = "verify-project.py (acceptance manifest)"
        row["remediation_issue"] = None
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
           recorded_at: str | None = None) -> dict:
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
        "the output gate rules and the approvals page envelope"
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
    print("verify-claims: self-test OK — verdict rules, staleness, evidence, the project receipt "
          "and the Tier-A classes")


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
    parser.add_argument(
        "--recorded-at",
        help="with --record: the probe's ISO timestamp (default: the evidence's generated_at, "
        "else now)",
    )
    parser.add_argument("--actions", action="store_true", help="Tier-A sweep over the served actions")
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
            args.recorded_at,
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
        table: dict[str, dict[str, int]] = {}
        for row in ledger["rows"]:
            kind = row["kind"]
            table.setdefault(kind, {verdict: 0 for verdict in VERDICTS})
            table[kind][row["verdict"]] += 1
        print("kind".ljust(18) + "".join(verdict.ljust(14) for verdict in VERDICTS))
        for kind in sorted(table):
            print(kind.ljust(18) + "".join(str(table[kind][v]).ljust(14) for v in VERDICTS))
        return

    parser.print_help()


if __name__ == "__main__":
    try:
        main()
    except ClaimError as error:
        print(f"claims: {error}", file=sys.stderr)
        sys.exit(1)
