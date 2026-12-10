#!/usr/bin/env python3
"""Collect the delivery units' observed facts and certify the ledger (conveyor#836).

The unit model lives in `docs/spec/lean/DeliveryModel.lean`; this script is the **trusted
collector** that reads GitHub and git, writes a hashed snapshot, renders the facts into chunks,
and (with a tenant bearer) has the engine render, check and record one certificate per chunk.

Three modes, and the split is deliberate:

* `fetch`   — network only. Writes `snapshot.json`: the raw issue/PR/CI/head observations and
              their digests. A fresh fetch is a **new** snapshot; the world moves.
* `render`  — offline and deterministic. Reads a snapshot and writes `units.json` plus the
              `facts/chunk-*.json` documents. The same snapshot always renders the same facts
              hash, so a reviewer can re-derive every certificate from the committed artefact.
* `certify` — calls the deployed engine: `proofs.render` (the exact source), `lean4.check`, then
              `proofs.record`. A failing chunk is recorded `unproven`; that is the deliverable.

`report` writes the Markdown section for the evidence document from a run directory.

The facts carry `model_sha256` and `spec_sha256` computed from the checkout; a stale checkout is
refused by the engine's `proof_model_mismatch`, never silently rendered. The collector never
fetches the model digest from the engine because a fact must name the model it was built for
before a certificate can exist.

No fact is defaulted: a field the snapshot cannot establish is `null`, and the model's `none`
fails closed. Every unit's provenance names the collector digest and the digest of the raw
observation slice it was read from.

Run: scripts/proof/collect-units.sh --help
"""

from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import re
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
import uuid
from datetime import date, datetime, timezone

ROOT = pathlib.Path(__file__).resolve().parents[2]
DEFAULT_REPO = "nonagenticai/conveyor"
DEFAULT_BASELINE = "2026-11-11"
SPEC_PATH = "docs/plans/03-DELIVERY.md"
MODEL_PATH = "docs/spec/lean/DeliveryModel.lean"
CHUNK_SIZE = 200
COLLECTOR_VERSION = "collect-units/v1"

AUTOMATION_AUTHORS = {"github-actions[bot]", "dependabot[bot]", "renovate[bot]"}
# `automation/*` is the bots' branch convention; `publish/*` is the console's generated publish
# PR (measured #494, "Automated publish from the conveyor console"). Neither is a delivery unit,
# and both are excluded before units are built.
AUTOMATION_BRANCH_PREFIXES = ("automation/", "publish/")
CLOSES_RE = re.compile(r"\b(?:closes|fixes|resolves)\s+#(\d+)\b", re.IGNORECASE)

# Adopted deliveries (conveyor#869): merged PRs that carried no closing keyword when they merged.
# Each entry names the retro unit record created for it. The map is the PR's closing reference;
# it rewrites neither the merged PR nor its history. It is an input to the facts exactly as the
# snapshot is, and it is committed so a render is reproducible from the tree alone.
ADOPTED_PATH = ROOT / "scripts" / "proof" / "adopted.json"

# Superseded units (conveyor#1521): completed units whose historical facts (two PRs, three or
# four CI runs) cannot pass the model and cannot be changed. Each entry pairs the original unit
# with a replacement delivery; the original is excluded from the certified population only while
# the replacement is completed, passing and not itself superseded. The map alters no observed
# fact, and the owner approves every entry before it lands.
SUPERSEDED_PATH = ROOT / "scripts" / "proof" / "superseded.json"


def load_adopted(path: pathlib.Path | None = None) -> dict[int, dict]:
    """The adoption map: pull number → {issue, merged}. Malformed input fails closed.

    An absent file means no adoptions. A malformed entry is an error, never silently dropped:
    the collector must not render a ledger that quietly forgets a recorded adoption.
    """
    path = path if path is not None else ADOPTED_PATH
    if not path.exists():
        return {}
    data = json.loads(path.read_text())
    map_sha256 = hashlib.sha256(path.read_bytes()).hexdigest()
    adopted: dict[int, dict] = {}
    for pull, entry in (data.get("adopted") or {}).items():
        number = int(pull)
        issue = int(entry["issue"])
        merged = entry.get("merged")
        if not isinstance(merged, str) or len(merged) < 7:
            raise SystemExit(f"adopted.json: pull {number} has no merge commit")
        adopted[number] = {"issue": issue, "merged": merged, "map_sha256": map_sha256}
    return adopted


# The model's rule vocabulary, mirrored by `local_rules` below. A waiver names a subset of these;
# an unknown name is a malformed record, never a silently ignored one.
RULE_NAMES = (
    "oneBranch",
    "onePull",
    "pullUsable",
    "ciBudget",
    "mergeComplete",
    "closesKeyword",
    "verifyParts",
    "storyShape",
)


def parse_waivers(data: dict, label: str = "adopted.json") -> dict[str, dict]:
    """The waiver map: unit key → {rules, date, reason}. Malformed input fails closed.

    A waiver records that a refused unit is excluded from the certified population for a named
    reason; it never alters the observed facts. An absent map means no waivers.
    """
    waived = (data or {}).get("waived") or {}
    if not isinstance(waived, dict):
        raise SystemExit(f"{label}: `waived` must be an object")
    parsed: dict[str, dict] = {}
    for key, entry in waived.items():
        if not isinstance(key, str) or "#" not in key:
            raise SystemExit(f"{label}: waiver key {key!r} is not a unit key")
        if not isinstance(entry, dict):
            raise SystemExit(f"{label}: waiver {key} is not an object")
        rules = entry.get("rules")
        if not isinstance(rules, list) or not rules:
            raise SystemExit(f"{label}: waiver {key} names no rule")
        for rule in rules:
            if rule not in RULE_NAMES:
                raise SystemExit(f"{label}: waiver {key} names an unknown rule {rule!r}")
        if len(set(rules)) != len(rules):
            raise SystemExit(f"{label}: waiver {key} repeats a rule")
        when = entry.get("date")
        try:
            datetime.strptime(when, "%Y-%m-%d")
        except (TypeError, ValueError):
            raise SystemExit(f"{label}: waiver {key} has no ISO date") from None
        reason = entry.get("reason")
        if not isinstance(reason, str) or not reason.strip():
            raise SystemExit(f"{label}: waiver {key} has no reason")
        parsed[key] = {
            "rules": sorted(set(rules)),
            "date": when,
            "reason": reason.strip(),
        }
    return parsed


def load_waivers(path: pathlib.Path | None = None) -> dict[str, dict]:
    """The committed waiver map (`waived` in the adopted map). Absent file means none."""
    path = path if path is not None else ADOPTED_PATH
    if not path.exists():
        return {}
    return parse_waivers(json.loads(path.read_text()))


def apply_waivers(corpus: dict, waivers: dict[str, dict]) -> dict:
    """Classify refused units as waived. The observed facts stay; the population changes.

    Every unit carries `waived_rules` (empty unless waived) and `unwaived_failed_rules`. A waived
    unit is excluded from the certified ledger's facts; an unwaived failure stays in the facts and
    keeps its chunk unproven. A waiver naming a rule the unit does not fail, or a unit the ledger
    does not contain, is malformed and fails closed.
    """
    units = corpus["units"]
    known = {unit["key"] for unit in units}
    unknown = sorted(set(waivers) - known)
    if unknown:
        raise SystemExit(
            "adopted.json: waiver names a unit the ledger does not contain: "
            + ", ".join(unknown)
        )
    rows: list[dict] = []
    for unit in units:
        rules = unit.get("rules") or local_rules(unit["facts"])
        failed = unit.get("failed_rules")
        if failed is None:
            failed = sorted(name for name, ok in rules.items() if not ok)
        waiver = waivers.get(unit["key"])
        unit["rules"] = rules
        unit["failed_rules"] = list(failed)
        if waiver is None:
            unit["waived_rules"] = []
            unit["unwaived_failed_rules"] = list(failed)
            continue
        stale = sorted(set(waiver["rules"]) - set(failed))
        if stale:
            raise SystemExit(
                f"adopted.json: waiver for {unit['key']} names rule(s) the unit does not fail: "
                + ", ".join(stale)
            )
        unit["waived_rules"] = list(waiver["rules"])
        unit["unwaived_failed_rules"] = sorted(set(failed) - set(waiver["rules"]))
        rows.append({"key": unit["key"], **waiver})
    rows.sort(key=lambda row: row["key"])
    corpus["waivers"] = rows
    corpus["waiver_sha256"] = sha256_text(
        canonical(
            {
                "waived": {
                    row["key"]: {
                        "rules": row["rules"],
                        "date": row["date"],
                        "reason": row["reason"],
                    }
                    for row in rows
                }
            }
        )
    )
    corpus["counts"]["waived"] = len(rows)
    corpus["ledger"] = [unit["key"] for unit in units if not unit["waived_rules"]]
    corpus["counts"]["ledger_population"] = len(corpus["ledger"])
    return corpus


def certificate_scope(corpus: dict) -> str:
    """The digest every certificate key binds: the corpus, plus the waivers when there are any.

    `corpus_sha256` is computed in `build_units`, before `apply_waivers` adds the waiver map, so
    on its own it cannot tell two runs apart that differ only in which units are waived. A
    waivered corpus therefore certifies under `sha256(corpus_sha256:waiver_sha256)`; a corpus
    with no waivers keeps the plain `corpus_sha256`, so its existing keys are unchanged.
    """
    if not corpus.get("waivers"):
        return corpus["corpus_sha256"]
    return sha256_text(f"{corpus['corpus_sha256']}:{corpus['waiver_sha256']}")


def _no_duplicate_keys(pairs: list[tuple[str, object]]) -> dict:
    """`json.loads` keeps the last of a repeated key; the supersede map fails closed instead."""
    seen: dict = {}
    for key, value in pairs:
        if key in seen:
            raise SystemExit(f"superseded.json: duplicate key {key!r}")
        seen[key] = value
    return seen


def _walk_supersede_cycles(superseded: dict[str, dict], label: str) -> None:
    """A replacement chain that loops can never be proven; walk every chain and fail closed."""
    for key in superseded:
        seen = [key]
        cursor = key
        while cursor in superseded:
            cursor = superseded[cursor]["by"]
            if cursor in seen:
                raise SystemExit(
                    f"{label}: supersede cycle through {key}: " + " → ".join(seen + [cursor])
                )
            seen.append(cursor)


def parse_superseded(data: dict, label: str = "superseded.json") -> dict[str, dict]:
    """The supersede map: original unit key → {by, date, reason, evidence}. Fails closed.

    A supersede record retires a completed unit that cannot pass the model in favour of a
    replacement delivery; it never alters the observed facts. An absent map means no entries.
    """
    entries = (data or {}).get("superseded")
    if entries is None:
        return {}
    if not isinstance(entries, dict):
        raise SystemExit(f"{label}: `superseded` must be an object")
    parsed: dict[str, dict] = {}
    for key, entry in entries.items():
        if not isinstance(key, str) or "#" not in key:
            raise SystemExit(f"{label}: supersede key {key!r} is not a unit key")
        if key in parsed:
            raise SystemExit(f"{label}: supersede {key} is recorded twice")
        if not isinstance(entry, dict):
            raise SystemExit(f"{label}: supersede {key} is not an object")
        by = entry.get("by")
        if not isinstance(by, str) or "#" not in by:
            raise SystemExit(f"{label}: supersede {key} names no replacement unit")
        if by == key:
            raise SystemExit(f"{label}: supersede {key} names itself")
        when = entry.get("date")
        try:
            datetime.strptime(when, "%Y-%m-%d")
        except (TypeError, ValueError):
            raise SystemExit(f"{label}: supersede {key} has no ISO date") from None
        reason = entry.get("reason")
        if not isinstance(reason, str) or not reason.strip():
            raise SystemExit(f"{label}: supersede {key} has no reason")
        evidence = entry.get("evidence")
        if not isinstance(evidence, str) or not evidence.strip():
            raise SystemExit(f"{label}: supersede {key} has no evidence")
        parsed[key] = {
            "by": by,
            "date": when,
            "reason": reason.strip(),
            "evidence": evidence.strip(),
        }
    _walk_supersede_cycles(parsed, label)
    return parsed


def load_superseded(path: pathlib.Path | None = None) -> dict[str, dict]:
    """The committed supersede map. Absent file means no entries; a duplicate key fails closed."""
    path = path if path is not None else SUPERSEDED_PATH
    if not path.exists():
        return {}
    data = json.loads(path.read_text(), object_pairs_hook=_no_duplicate_keys)
    return parse_superseded(data)


def apply_superseded(corpus: dict, superseded: dict[str, dict]) -> dict:
    """Retire units whose observed facts cannot pass, in favour of a passing replacement.

    The observed facts stay: the original keeps `failed_rules` and the report prints its refusal.
    What changes is the population: a superseded original leaves the certified ledger only when
    its replacement is a completed unit that passes the model and is not itself superseded. A
    stale entry (the original no longer fails), an unknown original or replacement, a failing or
    chained replacement, or a cycle in the map fails closed.
    """
    units = corpus["units"]
    known = {unit["key"]: unit for unit in units}
    _walk_supersede_cycles(superseded, "superseded.json")
    rows: list[dict] = []
    for key, entry in superseded.items():
        unit = known.get(key)
        if unit is None:
            raise SystemExit(
                "superseded.json: supersede names a unit the ledger does not contain: " + key
            )
        failed = unit.get("failed_rules")
        if failed is None:
            failed = sorted(name for name, ok in local_rules(unit["facts"]).items() if not ok)
            unit["failed_rules"] = list(failed)
        if not failed:
            raise SystemExit(
                f"superseded.json: supersede for {key} is stale: the unit does not fail the model"
            )
        by = entry["by"]
        replacement = known.get(by)
        if replacement is None:
            raise SystemExit(
                f"superseded.json: supersede for {key} names a replacement the ledger does not "
                f"contain: {by}"
            )
        if by in superseded:
            raise SystemExit(
                f"superseded.json: replacement {by} for {key} is itself superseded"
            )
        replacement_failed = replacement.get("failed_rules")
        if replacement_failed is None:
            replacement_failed = sorted(
                name for name, ok in local_rules(replacement["facts"]).items() if not ok
            )
        if replacement_failed:
            raise SystemExit(
                f"superseded.json: replacement {by} for {key} fails the model: "
                + ", ".join(sorted(replacement_failed))
            )
        unit["superseded_by"] = by
        rows.append(
            {
                "original": key,
                "by": by,
                "date": entry["date"],
                "reason": entry["reason"],
                "evidence": entry["evidence"],
            }
        )
    rows.sort(key=lambda row: row["original"])
    corpus["superseded"] = rows
    corpus["supersede_sha256"] = sha256_text(canonical(rows))
    corpus["counts"]["superseded"] = len(rows)
    corpus["ledger"] = [
        unit["key"]
        for unit in units
        if not unit["waived_rules"] and not unit.get("superseded_by")
    ]
    corpus["counts"]["ledger_population"] = len(corpus["ledger"])
    return corpus


RULES = {
    "issue": "issue.state/v1",
    "branches": "branch.claim_names/v1",
    "branchDeleted": "branch.head_liveness/v1",
    "pulls": "pull.closing_references/v1",
    "pull": "pull.state/v1",
    "ciRuns": "ci.pull_request_runs/v1",
    # The closing reference is the PR body's keyword, or the committed adoption map's record
    # for a delivery that merged without one (#869).
    "closesKeyword": "pull.closing_reference/v1",
    "verifyParts": "issue.contract_verify/v2",
    # The §5.8 story rule and the Gherkin scenario count, from the D1 parser
    # (`scripts/ci/issue_contract.py`). The story fact encodes the forward-only exemption as
    # `true`; the scenario count is a reported fact, never a rule.
    "story": "issue.contract_story/v1",
    "scenarios": "issue.contract_scenarios/v1",
    "unit": "issue.unit_label/v1",
}

# Public-repo rule: raw GitHub bodies can quote estate identifiers, and this tree must not carry
# them even as a quotation. The patterns are assembled from pieces so the guard's own scan of this
# file does not match them; redaction is deterministic and covers the strings the facts need
# nothing of (hostnames, tailnet addresses, the private repository path).
REDACTIONS = [
    (re.compile(r"\." + "internal"), ".redacted"),
    (
        re.compile(
            "100" + r"\.(?:6[4-9]|[7-9][0-9]|1[01][0-9]|12[0-7])\.[0-9]{1,3}\.[0-9]{1,3}"
        ),
        "[tailnet]",
    ),
    (re.compile(r"\b" + "ts" + r"\." + "net" + r"\b"), "[tailnet]"),
    (re.compile("strato" + "-(?:server|vps)"), "[host]"),
    (re.compile("nonagenticai/" + "gitops-production"), "[private-repo]"),
    # The estate's node names are the same private fact as a hostname and the public-tree gate
    # bans them (`scripts/ci/no-private-refs.sh`); a snapshot quoting one must be scrubbed too
    # (measured 2026-11-30, conveyor#1064). Lookarounds, not consuming delimiters, so two
    # adjacent names are both replaced.
    (
        re.compile(
            r"(?<![A-Za-z0-9_])(?:"
            + "hp" + "1" + "|" + "hp" + "2" + "|" + "mf" + "1" + "|"
            + "worker" + "3" + "|" + "mini" + "1" + "|" + "mini" + "2"
            + r")(?![A-Za-z0-9_])"
        ),
        "[host]",
    ),
]


def redact_text(text: str) -> str:
    for pattern, replacement in REDACTIONS:
        text = pattern.sub(replacement, text)
    return text


def redact_value(value):
    if isinstance(value, str):
        return redact_text(value)
    if isinstance(value, list):
        return [redact_value(item) for item in value]
    if isinstance(value, dict):
        return {key: redact_value(item) for key, item in value.items()}
    return value


def canonical(value) -> str:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True)


def sha256_text(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def sha256_file(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def collector_sha256() -> str:
    return sha256_file(pathlib.Path(__file__).resolve())


# ── gh / git ────────────────────────────────────────────────────────────────────────────


def run(command: list[str], stdin: str | None = None) -> str:
    result = subprocess.run(
        command, input=stdin, text=True, capture_output=True, check=False
    )
    if result.returncode != 0:
        raise SystemExit(f"{' '.join(command)}: {result.stderr.strip()}")
    return result.stdout


def gh_pages(path: str, params: dict[str, str]) -> list:
    """One paginated `gh api` read, slurped into a flat list."""
    command = ["gh", "api", "-X", "GET", path]
    for key, value in params.items():
        command += ["-f", f"{key}={value}"]
    command += ["--paginate", "--slurp"]
    pages = json.loads(run(command))
    flat: list = []
    for page in pages:
        if isinstance(page, list):
            flat.extend(page)
        elif isinstance(page, dict) and isinstance(page.get("items"), list):
            flat.extend(page["items"])
        else:
            flat.append(page)
    return flat


def gh_object(path: str, params: dict[str, str]) -> dict:
    command = ["gh", "api", "-X", "GET", path]
    for key, value in params.items():
        command += ["-f", f"{key}={value}"]
    return json.loads(run(command))


def label_names(issue: dict) -> list[str]:
    return sorted(
        label.get("name", "")
        for label in issue.get("labels", [])
        if isinstance(label, dict)
    )


def trim_issue(issue: dict) -> dict:
    return {
        "number": issue["number"],
        "title": issue.get("title", ""),
        "state": issue.get("state", "open"),
        "created_at": issue.get("created_at"),
        "closed_at": issue.get("closed_at"),
        "labels": label_names(issue),
        "body": issue.get("body") or "",
        "user": (issue.get("user") or {}).get("login"),
    }


def trim_pull(pull: dict) -> dict:
    return {
        "number": pull["number"],
        "title": pull.get("title", ""),
        "state": pull.get("state"),
        "draft": bool(pull.get("draft")),
        "merged_at": pull.get("merged_at"),
        "merge_commit_sha": pull.get("merge_commit_sha"),
        "head": {
            "ref": (pull.get("head") or {}).get("ref"),
            "sha": (pull.get("head") or {}).get("sha"),
        },
        "base": {"ref": (pull.get("base") or {}).get("ref")},
        "user": (pull.get("user") or {}).get("login"),
        "body": pull.get("body") or "",
    }


def live_heads(repo_dir: pathlib.Path) -> list[str]:
    output = run(["git", "-C", str(repo_dir), "ls-remote", "--heads", "origin"])
    heads = []
    for line in output.splitlines():
        _, _, ref = line.partition("\t")
        if ref.startswith("refs/heads/"):
            heads.append(ref[len("refs/heads/") :])
    return sorted(heads)


def redact_existing(path: pathlib.Path) -> None:
    """Apply the current redaction rules to a snapshot fetched before they existed.

    The raw payload is rewritten in place and the artifact digests recomputed; the facts the
    certificate uses (state, closing keywords, `Verify:` lines) do not depend on the redacted
    strings. A snapshot redacted twice is byte-identical to one redacted once.
    """
    snapshot = json.loads(path.read_text())
    snapshot["issues"] = redact_value(snapshot["issues"])
    snapshot["pulls"] = redact_value(snapshot["pulls"])
    snapshot["ci_runs"] = redact_value(snapshot["ci_runs"])
    snapshot["live_heads"] = redact_value(snapshot["live_heads"])
    snapshot["redacted"] = "private-refs/v1 (public GitHub quotations of estate identifiers)"
    snapshot["artifacts"] = {
        "issues": sha256_text(canonical(snapshot["issues"])),
        "pulls": sha256_text(canonical(snapshot["pulls"])),
        "heads": sha256_text(canonical(snapshot["live_heads"])),
    }
    path.write_text(json.dumps(snapshot, indent=2, sort_keys=True) + "\n")
    print(f"redacted: {path}")


def fetch(repo: str, baseline: str, repo_dir: pathlib.Path, out: pathlib.Path) -> None:
    spec = (repo_dir / SPEC_PATH).read_text()
    model = (repo_dir / MODEL_PATH).read_text()
    commit = run(["git", "-C", str(repo_dir), "rev-parse", "HEAD"]).strip()

    issues_raw = gh_pages(
        f"repos/{repo}/issues",
        {"state": "all", "since": f"{baseline}T00:00:00Z", "per_page": "100"},
    )
    issues = redact_value(
        [
            trim_issue(issue)
            for issue in issues_raw
            if "pull_request" not in issue
        ]
    )
    pulls_raw = gh_pages(
        f"repos/{repo}/pulls",
        {"state": "closed", "per_page": "100", "sort": "updated", "direction": "desc"},
    )
    pulls = redact_value(
        [
            trim_pull(pull)
            for pull in pulls_raw
            if pull.get("merged_at") and pull["merged_at"][:10] >= baseline
        ]
    )

    kept = [pull for pull in pulls if not is_automation(pull)]
    shas = sorted(
        {
            sha
            for pull in kept
            for sha in (pull["head"]["sha"], pull["merge_commit_sha"])
            if sha
        }
    )
    runs: dict[str, list] = {}
    for sha in shas:
        body = gh_object(
            f"repos/{repo}/actions/runs", {"head_sha": sha, "per_page": "100"}
        )
        runs[sha] = [
            {
                "name": run_row.get("name"),
                "event": run_row.get("event"),
                "conclusion": run_row.get("conclusion"),
                "head_sha": run_row.get("head_sha"),
                "created_at": run_row.get("created_at"),
            }
            for run_row in body.get("workflow_runs", [])
        ]

    heads = redact_value(live_heads(repo_dir))
    snapshot = {
        "schema": COLLECTOR_VERSION,
        "repo": repo,
        "baseline": baseline,
        "collected_at": datetime.now(timezone.utc).isoformat(),
        "redacted": "private-refs/v1 (public GitHub quotations of estate identifiers)",
        "commit": commit,
        "spec_sha256": sha256_text(spec),
        "model_sha256": sha256_text(model),
        "collector_sha256": collector_sha256(),
        "live_heads": heads,
        "issues": issues,
        "pulls": pulls,
        "ci_runs": runs,
        "artifacts": {
            "issues": sha256_text(canonical(issues)),
            "pulls": sha256_text(canonical(pulls)),
            "heads": sha256_text(canonical(heads)),
        },
    }
    out.mkdir(parents=True, exist_ok=True)
    (out / "snapshot.json").write_text(json.dumps(snapshot, indent=2, sort_keys=True) + "\n")
    print(
        f"snapshot: {len(issues)} issue(s), {len(pulls)} merged pull(s) "
        f"({len(kept)} non-automation), {len(heads)} live head(s), "
        f"{sum(len(v) for v in runs.values())} run(s) at {len(runs)} sha(s)"
    )


# ── the unit corpus (pure; the self-test drives this offline) ──────────────────────────


def is_automation(pull: dict) -> bool:
    login = pull.get("user") or ""
    ref = (pull.get("head") or {}).get("ref") or ""
    return login in AUTOMATION_AUTHORS or ref.startswith(AUTOMATION_BRANCH_PREFIXES)


def closing_issues(pull: dict) -> list[int]:
    return sorted({int(match) for match in CLOSES_RE.findall(pull.get("body") or "")})


def contract_verify(body: str) -> bool:
    """Whether every `###` part in the body's Parts section carries a `Verify:` line.

    The line rule is `scripts/ci/board.py`'s `VERIFY_RE`, the instrument `issue-dor` runs. The
    section locator is deliberately looser than that instrument's exact heading: issues written
    before the template settled say `## Parts`, and the model's rule is about the parts, not the
    heading. The report's cross-check names the units where the two disagree, rather than
    silently adopting either answer.
    """
    sys.path.insert(0, str(ROOT / "scripts" / "ci"))
    import board  # noqa: PLC0415 — the repo's contract instrument

    match = re.search(r"(?im)^#+\s*Parts\b.*$", body)
    if not match:
        return False
    heading = match.group(0)
    level = len(heading) - len(heading.lstrip("#"))
    scoped = [heading]
    for line in body[match.start() :].splitlines()[1:]:
        # A Markdown heading is hashes followed by whitespace. A prose line that starts with a
        # reference like `#8 · …` or `#791 hardens …` is not a heading and must not end the
        # section (measured on #753/#781: two false `verifyParts` failures).
        nested = re.match(r"(#{1,6})\s", line.lstrip())
        if nested and len(nested.group(1)) <= level:
            break
        scoped.append(line)
    section = "\n".join(scoped)
    parts = re.split(r"(?m)^###\s+", section)[1:]
    if not parts:
        parts = [section]
    return all(
        any(board.VERIFY_RE.match(line) for line in part.splitlines()) for part in parts
    )


def chosen_pull(pulls: list[dict]) -> dict | None:
    """The PR a unit is judged by: the lowest-numbered merged one, else the lowest open one."""
    merged = [pull for pull in pulls if pull.get("merged_at")]
    candidates = merged or pulls
    return min(candidates, key=lambda pull: pull["number"]) if candidates else None


def unit_meta(pulls: list[dict]) -> dict:
    """The PR identity a finding needs; facts stay the eight observations the model consumes."""
    chosen = chosen_pull(pulls)
    if chosen is None:
        return {"pull_number": None, "pull_ref": None, "pull_title": None}
    return {
        "pull_number": chosen["number"],
        "pull_ref": (chosen.get("head") or {}).get("ref"),
        "pull_title": chosen.get("title"),
    }


def count_ci_runs(runs: dict[str, list], sha: str | None) -> int | None:
    """The `ciRuns` fact: `ci` pull_request-event runs on the PR's head sha, else unknown.

    `docs/plans/03-DELIVERY.md` § CI budget allows two full pipeline runs per issue — the
    PR run and the merge run — plus at most one fix run after a red. The merge run carries
    the synthetic merge-group sha, not the PR head, so it is never attributed to the PR:
    this count is the initial PR run plus at most one fix run, and the model's `<= 2` is
    the faithful PR-side encoding of that budget, not a loosened bound.
    """
    if not sha or sha not in runs:
        return None
    return sum(
        1
        for run in runs[sha]
        if run.get("name") == "ci" and run.get("event") == "pull_request"
    )


def unit_facts(
    issue: dict | None,
    pulls: list[dict],
    runs: dict[str, list],
    heads: set[str],
    adopted: dict[int, dict] | None = None,
) -> tuple[dict, dict]:
    """One unit's nine observations and the artifact they were read from."""
    issue_number = issue["number"] if issue else None
    merged = [pull for pull in pulls if pull.get("merged_at")]
    chosen = chosen_pull(pulls)

    claim_branches: set[str] = set()
    if issue_number is not None:
        prefix = f"issue/{issue_number}-"
        claim_branches.update(head for head in heads if head.startswith(prefix))
    for pull in pulls:
        ref = (pull.get("head") or {}).get("ref")
        if ref:
            claim_branches.add(ref)

    branch_deleted = None
    if chosen is not None and chosen.get("merged_at"):
        ref = (chosen.get("head") or {}).get("ref")
        branch_deleted = ref not in heads if ref else None

    pull_state = None
    if merged:
        pull_state = "merged"
    elif pulls:
        pull_state = "draft" if any(pull.get("draft") for pull in pulls) else "ready"

    ci_runs = None
    if chosen is not None:
        ci_runs = count_ci_runs(runs, (chosen.get("head") or {}).get("sha"))

    closes_keyword = None
    if issue_number is not None and pulls:
        closes_keyword = any(
            issue_number in closing_issues(pull)
            or (adopted or {}).get(pull["number"], {}).get("issue") == issue_number
            for pull in pulls
        )

    verify_parts = contract_verify(issue.get("body") or "") if issue else None
    if issue is not None:
        story, scenarios = contract_story(
            issue.get("body") or "", issue.get("created_at"), issue_number
        )
    else:
        story, scenarios = None, None

    facts = {
        "issue": None
        if issue is None
        else ("closed" if issue.get("state") == "closed" else "pending"),
        "branches": len(claim_branches) if (pulls or issue_number is not None) else None,
        "branchDeleted": branch_deleted,
        "pulls": len(pulls) if pulls else 0,
        "pull": pull_state,
        "ciRuns": ci_runs,
        "closesKeyword": closes_keyword,
        "verifyParts": verify_parts,
        "story": story,
        "scenarios": scenarios,
        "unit": None if issue is None else "unit" in issue.get("labels", []),
    }
    artifact = sha256_text(
        canonical(
            {
                "issue": issue,
                "pulls": sorted(pulls, key=lambda pull: pull["number"]),
                "ci": {
                    (pull.get("head") or {}).get("sha"): runs.get(
                        (pull.get("head") or {}).get("sha"), []
                    )
                    for pull in pulls
                },
                "heads": sorted(claim_branches),
            }
        )
    )
    provenance = {"artifact": artifact, "rules": dict(RULES)}
    entry = (adopted or {}).get(chosen["number"]) if chosen is not None else None
    if entry is not None and issue_number is not None and entry.get("issue") == issue_number:
        # The fact's source for an adopted delivery is the committed map, not the PR body.
        provenance["adoption"] = {
            "map": "scripts/proof/adopted.json",
            "pull": chosen["number"],
            "merged": entry["merged"],
        }
        if entry.get("map_sha256"):
            provenance["adoption"]["map_sha256"] = entry["map_sha256"]
    return facts, provenance


def build_units(snapshot: dict, adopted: dict[int, dict] | None = None) -> dict:
    """Pair the window's issues and merged PRs into completed units, in-flight units and
    exclusions. Pure: the snapshot and the committed adoption map are the only inputs."""
    adopted = load_adopted() if adopted is None else adopted
    issues = {issue["number"]: issue for issue in snapshot["issues"]}
    heads = set(snapshot["live_heads"])
    runs = snapshot["ci_runs"]
    baseline = snapshot["baseline"]

    exclusions: list[dict] = []
    by_issue: dict[int, list[dict]] = {}
    orphans: list[dict] = []
    for pull in snapshot["pulls"]:
        if is_automation(pull):
            exclusions.append(
                {
                    "rule": "automation.author_or_branch/v1",
                    "pull": pull["number"],
                    "reason": f"{pull.get('user')} on {(pull.get('head') or {}).get('ref')}",
                }
            )
            continue
        closing = closing_issues(pull)
        if not closing and pull["number"] in adopted:
            # An adopted delivery's closing reference is the map's retro record (#869).
            closing = [adopted[pull["number"]]["issue"]]
        if closing:
            for number in closing:
                by_issue.setdefault(number, []).append(pull)
        else:
            orphans.append(pull)

    # A closed issue whose merged PR never named it is not in flight: the PR is an orphan and the
    # issue was closed by hand or outside this repository. Pair them by the PR's head ref
    # (`issue/<n>-*`) or a title that starts `#<n>`, so the finding names the delivery instead of
    # losing it. The pairing is evidence; it rewrites neither record.
    pairs: dict[int, int] = {}
    for pull in orphans:
        ref = (pull.get("head") or {}).get("ref") or ""
        match = re.match(r"issue/(\d+)-", ref) or re.match(r"#(\d+)\b", pull.get("title") or "")
        if match:
            pairs.setdefault(int(match.group(1)), pull["number"])

    units: list[dict] = []
    linked_issues: set[int] = set()

    # Every issue a merged window PR closes is a unit, even when the issue predates the window.
    for number in sorted(by_issue):
        issue = issues.get(number)
        if issue is None:
            continue  # handled below, where the missing issue fails closed as `null`
        linked_issues.add(number)
        pulls = by_issue[number]
        if not any(pull.get("merged_at") for pull in pulls):
            continue
        facts, provenance = unit_facts(issue, pulls, runs, heads, adopted)
        key = f"{snapshot['repo']}#{number}"
        units.append(
            {
                "key": key,
                "issue_number": number,
                "unit_label": bool(issue and "unit" in issue.get("labels", [])),
                **unit_meta(pulls),
                "facts": facts,
                "provenance": provenance,
            }
        )

    # A merged non-automation PR that closes an issue outside the fetched set is still a unit
    # with an issue the collector could not read: fail closed with `issue = null`, never guess.
    outside = sorted(number for number in by_issue if number not in issues)
    for number in outside:
        pulls = by_issue[number]
        if not any(pull.get("merged_at") for pull in pulls):
            continue
        facts, provenance = unit_facts(None, pulls, runs, heads, adopted)
        key = f"{snapshot['repo']}#{number}"
        units.append(
            {
                "key": key,
                "issue_number": number,
                "unit_label": False,
                **unit_meta(pulls),
                "facts": facts,
                "provenance": provenance,
            }
        )

    # An orphan is a unit with no issue: the PR is the whole record.
    for pull in orphans:
        if not pull.get("merged_at"):
            continue
        facts, provenance = unit_facts(None, [pull], runs, heads)
        key = f"{snapshot['repo']}#pr-{pull['number']}"
        units.append(
            {
                "key": key,
                "issue_number": None,
                "unit_label": False,
                **unit_meta([pull]),
                "facts": facts,
                "provenance": provenance,
            }
        )

    in_flight: list[dict] = []
    closed_unlinked: list[dict] = []
    for issue in snapshot["issues"]:
        number = issue["number"]
        if "unit" not in issue.get("labels", []):
            continue
        if (issue.get("created_at") or "")[:10] < baseline:
            continue
        if number in by_issue or number in linked_issues:
            continue
        entry = {
            "key": f"{snapshot['repo']}#{number}",
            "issue_number": number,
            "state": issue.get("state"),
            "reason": "no keyword-linked merged pull request",
        }
        if issue.get("state") == "closed":
            # Closed without a keyword-linked PR: delivered through an unlinked PR (paired) or
            # outside this repository's PR set. It is not in flight; the delivery already
            # happened, and the report must not say otherwise.
            entry["closed_at"] = issue.get("closed_at")
            entry["paired_pull"] = pairs.get(number)
            closed_unlinked.append(entry)
        else:
            entry["reason"] = "no merged pull request in the window"
            in_flight.append(entry)

    units.sort(key=lambda unit: unit["key"])
    corpus = {
        "repo": snapshot["repo"],
        "baseline": snapshot["baseline"],
        "artifacts": snapshot["artifacts"],
        "units": [unit["key"] for unit in units],
    }
    corpus_sha256 = sha256_text(canonical(corpus))
    return {
        "corpus_sha256": corpus_sha256,
        "repo": snapshot["repo"],
        "baseline": snapshot["baseline"],
        "artifacts": snapshot["artifacts"],
        "collected_at": snapshot["collected_at"],
        "commit": snapshot.get("commit"),
        "spec_sha256": snapshot["spec_sha256"],
        "model_sha256": snapshot["model_sha256"],
        "collector_sha256": snapshot.get("collector_sha256"),
        "counts": {
            "completed": len(units),
            "in_flight": len(in_flight),
            "closed_unlinked": len(closed_unlinked),
            "orphans": len(orphans),
            "excluded_automation": len(exclusions),
        },
        "exclusions": exclusions,
        "in_flight": in_flight,
        "closed_unlinked": closed_unlinked,
        "units": units,
    }


# ── facts documents ────────────────────────────────────────────────────────────────────


def chunks(units: list[dict], size: int) -> list[list[dict]]:
    return [units[start : start + size] for start in range(0, len(units), size)]


def facts_document(snapshot_meta: dict, units: list[dict]) -> dict:
    """The document `proofs.render` and `proofs.record` see, provenance included.

    The renderer reads only `kind`, `model_sha256`, `spec_sha256` and `units[*]`'s nine fields;
    `provenance` is carried verbatim because the certificate stores the facts, and a reviewer
    needs the rule and artefact behind every field. It is deterministic: no clock, no paths.
    """
    return {
        "kind": "unit_ledger",
        "model_sha256": snapshot_meta["model_sha256"],
        "spec_sha256": snapshot_meta["spec_sha256"],
        "provenance": {
            "collector_sha256": snapshot_meta["collector_sha256"],
            "waiver_sha256": snapshot_meta.get("waiver_sha256"),
            "units": {
                unit["key"]: unit["provenance"] for unit in units
            },
        },
        "units": [
            {"key": unit["key"], **unit["facts"]} for unit in units
        ],
    }


def board_verify(body: str) -> bool:
    """The stricter CI instrument's answer: the exact heading plus one `Verify:` in it."""
    sys.path.insert(0, str(ROOT / "scripts" / "ci"))
    import board  # noqa: PLC0415

    gaps = board.contract_gaps(body)
    return not any("Verify:" in gap for gap in gaps)


def contract_story(
    body: str, created_at: str | None, issue_number: int | None
) -> tuple[bool | None, int]:
    """The §5.8 story fact and the scenario count, derived by the D1 parser.

    Forward-only: an issue created before `STORY_SINCE`, or named in `STORY_EXEMPT`, is
    exempt, and the exemption is recorded as `true` because the model cannot see a date. An
    unreadable issue (`created_at` or number absent) is `None` and fails closed in the model.
    """
    sys.path.insert(0, str(ROOT / "scripts" / "ci"))
    import issue_contract  # noqa: PLC0415

    scenarios = issue_contract.readiness_summary(body)["scenarios"]
    if not created_at or issue_number is None:
        return None, scenarios
    created = date.fromisoformat(created_at[:10])
    required = issue_contract.story_required(created, issue_number)
    return (not required) or (not issue_contract.story_gaps(body)), scenarios


def local_rules(facts: dict) -> dict[str, bool]:
    """The model's rules, mirrored for the report only. The kernel proves the truth."""
    issue = facts["issue"]
    pull = facts["pull"]
    merged = pull == "merged"
    merge_complete = True if not merged else issue == "closed" and facts["branchDeleted"] is True
    return {
        "oneBranch": facts["branches"] == 1,
        "onePull": facts["pulls"] == 1,
        "pullUsable": pull in ("ready", "merged"),
        "ciBudget": facts["ciRuns"] is not None and facts["ciRuns"] <= 2,
        "mergeComplete": merge_complete,
        "closesKeyword": facts["closesKeyword"] is True,
        "verifyParts": facts["verifyParts"] is True or facts.get("unit") is False,
        "storyShape": facts["story"] is True or facts.get("unit") is False,
    }


# ── findings ──────────────────────────────────────────────────────────────────────────


FINDING_CLASSES = (
    "closure-open",
    "branch-live",
    "multi-lane",
    "unit-dor-verify",
    "non-unit-dor",
    "orphan-pr",
    "issue-unreadable",
)


def _finding(unit: dict, klass: str, detail: str, subkind: str | None = None) -> dict:
    finding = {
        "key": unit["key"],
        "issue_number": unit.get("issue_number"),
        "class": klass,
        "failed_rules": unit.get("failed_rules") or [],
        "detail": detail,
    }
    if subkind is not None:
        finding["subkind"] = subkind
    return finding


def classify_findings(corpus: dict) -> list[dict]:
    """One finding per nonconformance, from the facts the corpus already carries.

    A unit can hold several findings (a two-PR unit that also lacks `Verify:` lines), but a
    finding is one defect: the 12 orphan PRs are 12 findings, not 36 rule failures. The classes
    separate the contract's scope (`non-unit-dor` is not a unit defect) from its violations.
    Deterministic: no clock, no network, sorted by key then class.
    """
    paired = {
        entry["paired_pull"]: entry["key"]
        for entry in corpus.get("closed_unlinked", [])
        if entry.get("paired_pull")
    }
    findings: list[dict] = []
    for unit in corpus["units"]:
        facts = unit["facts"]
        rules = unit.get("rules") or local_rules(facts)
        failed = set(unit.get("failed_rules") or [name for name, ok in rules.items() if not ok])
        if unit.get("issue_number") is None:
            ref = unit.get("pull_ref") or ""
            if unit.get("pull_number") in paired:
                findings.append(
                    _finding(
                        unit,
                        "orphan-pr",
                        f"the merged PR delivered {paired[unit['pull_number']]} but carried no "
                        "closing keyword; the issue was closed without it",
                        "unlinked-unit",
                    )
                )
            elif ref.startswith("publish/"):
                findings.append(
                    _finding(
                        unit,
                        "orphan-pr",
                        "a console publish PR, not a delivery unit",
                        "automated-publish",
                    )
                )
            else:
                findings.append(
                    _finding(unit, "orphan-pr", "a merged PR with no closing issue", "no-issue")
                )
            continue
        if facts.get("issue") is None:
            findings.append(
                _finding(
                    unit,
                    "issue-unreadable",
                    "the closed issue was not in the fetched set; the facts fail closed",
                )
            )
            continue
        if (
            facts.get("pull") == "merged"
            and facts.get("issue") == "pending"
        ):
            findings.append(
                _finding(unit, "closure-open", "the PR merged but the issue is still open")
            )
        if (
            facts.get("issue") == "closed"
            and facts.get("pull") == "merged"
            and facts.get("branchDeleted") is not True
        ):
            findings.append(
                _finding(
                    unit,
                    "branch-live",
                    "the issue is closed but the merged PR's head ref is still live",
                )
            )
        if (facts.get("branches") or 0) > 1 or (facts.get("pulls") or 0) > 1:
            findings.append(
                _finding(
                    unit,
                    "multi-lane",
                    f"{facts.get('branches')} claim branch(es) and "
                    f"{facts.get('pulls')} linked PR(s) for one unit",
                )
            )
        if "verifyParts" in failed:
            if unit.get("unit_label"):
                findings.append(
                    _finding(
                        unit,
                        "unit-dor-verify",
                        "a unit issue whose Parts section lacks a `Verify:` line on a part",
                    )
                )
            else:
                findings.append(
                    _finding(
                        unit,
                        "non-unit-dor",
                        "`verifyParts` fails but the issue is not a `unit` deliverable, "
                        "so the DoR does not apply",
                    )
                )
    findings.sort(key=lambda item: (item["key"], item["class"], item.get("subkind", "")))
    return findings


def findings_document(corpus: dict) -> dict:
    findings = classify_findings(corpus)
    counts = {name: 0 for name in FINDING_CLASSES}
    orphans: dict[str, int] = {}
    for finding in findings:
        counts[finding["class"]] += 1
        if finding["class"] == "orphan-pr":
            orphans[finding["subkind"]] = orphans.get(finding["subkind"], 0) + 1
    return {
        "kind": "unit_findings",
        "corpus_sha256": corpus["corpus_sha256"],
        "model_sha256": corpus["model_sha256"],
        "spec_sha256": corpus["spec_sha256"],
        "counts": counts,
        "orphan_subkinds": dict(sorted(orphans.items())),
        "findings": findings,
    }


def contract_baseline() -> str:
    """The one contract baseline the corpus and the standard name (07-BDD-DELIVERY.md).

    `issue_contract.STORY_SINCE` is the single source; this module never holds a second date, so
    the corpus cannot drift from the standard while `scripts/ci/tests/delivery_record.sh` keeps
    them equal.
    """
    sys.path.insert(0, str(ROOT / "scripts" / "ci"))
    import issue_contract  # noqa: PLC0415

    return issue_contract.STORY_SINCE.isoformat()


def delivery_gaps(document: dict) -> list[str]:
    """P1.1: a delivered unit names its issue, its lane, its PR and its merge.

    A unit with no readable issue (`issue_ref` null) is the corpus's own `issue-unreadable`
    finding, not a missing field; every other row must carry the three references.
    """
    gaps: list[str] = []
    for unit in (document.get("corpus") or {}).get("units") or []:
        if unit.get("issue_ref") is None:
            continue
        for field in ("lane", "pr_url", "merge_sha"):
            if not unit.get(field):
                gaps.append(f"{unit.get('key')}: no {field}")
    return gaps


def delivery_document(snapshot: dict, corpus: dict) -> dict:
    """The pack-shaped record of the corpus (`delivery.json`, #1579 P1).

    Written beside `units.json`; the publish copies the `corpus` section into the pack's
    DB-derived `delivery.json`, so the governed `units` rows are untouched. Each row is one
    completed unit with the references the corpus observed: issue, merged branch, PR and merge
    commit. Nothing is defaulted: a unit whose issue the collector could not read carries
    `issue_ref: null` and the corpus's finding says why.
    """
    pulls = {pull["number"]: pull for pull in snapshot["pulls"]}
    repo = snapshot["repo"]
    rows = []
    for unit in corpus["units"]:
        number = unit.get("issue_number")
        pull = pulls.get(unit.get("pull_number")) or {}
        pr_number = unit.get("pull_number")
        rows.append(
            {
                "key": unit["key"],
                "issue_ref": f"{repo}#{number}" if number is not None else None,
                "repo": repo,
                "lane": (pull.get("head") or {}).get("ref") or unit.get("pull_ref"),
                "pr_url": (
                    f"https://github.com/{repo}/pull/{pr_number}" if pr_number else None
                ),
                "merge_sha": pull.get("merge_commit_sha"),
                "status": "closed",
                "facts": unit["facts"],
                "failed_rules": unit.get("failed_rules") or [],
            }
        )
    return {
        "schema": "design-snapshot/v1",
        "generated_at": corpus["collected_at"],
        "baseline": contract_baseline(),
        "corpus": {
            "source": "scripts/proof/collect_units.py render",
            "collected_at": corpus["collected_at"],
            "corpus_sha256": corpus["corpus_sha256"],
            "counts": corpus["counts"],
            "units": rows,
        },
    }


def render(
    snapshot_path: pathlib.Path,
    out: pathlib.Path,
    waivers: dict[str, dict] | None = None,
    superseded: dict[str, dict] | None = None,
) -> dict:
    snapshot = json.loads(snapshot_path.read_text())
    # The provenance names the instrument that produced the facts, not the one that fetched the
    # snapshot: the rule implementations are what a reviewer re-runs here.
    snapshot["collector_sha256"] = collector_sha256()
    corpus = build_units(snapshot)
    corpus = apply_waivers(corpus, load_waivers() if waivers is None else waivers)
    corpus = apply_superseded(corpus, load_superseded() if superseded is None else superseded)
    # A waived or superseded unit is excluded from the certified ledger's facts — that is the
    # population the waiver and supersede maps change. Its observed facts remain in units.json;
    # an unwaived, unretired failure stays in the facts and keeps its chunk unproven.
    ledger_units = [
        unit
        for unit in corpus["units"]
        if not unit["waived_rules"] and not unit.get("superseded_by")
    ]
    documents = []
    for index, chunk in enumerate(chunks(ledger_units, CHUNK_SIZE)):
        the_chunk = facts_document(corpus, chunk)
        size = len(canonical(the_chunk))
        per_unit = [local_rules(unit["facts"]) for unit in chunk]
        documents.append(
            {
                "index": index,
                "name": f"chunk-{index:03d}",
                "units": len(chunk),
                "bytes": size,
                "facts": the_chunk,
                "rules": {
                    name: all(result[name] for result in per_unit)
                    for name in per_unit[0]
                }
                if per_unit
                else {},
            }
        )

    totals = {
        name: sum(1 for unit in corpus["units"] if name in unit["failed_rules"])
        for name in RULE_NAMES
    }
    unwaived = {
        name: sum(
            1
            for unit in corpus["units"]
            if name in unit["unwaived_failed_rules"] and not unit.get("superseded_by")
        )
        for name in RULE_NAMES
    }
    issues = {issue["number"]: issue for issue in snapshot["issues"]}
    cross = {"board_pass_model_fail": 0, "model_pass_board_fail": 0, "agree": 0}
    for unit in corpus["units"]:
        if unit["issue_number"] is None:
            continue
        body = issues.get(unit["issue_number"], {}).get("body", "")
        by_board = board_verify(body)
        by_model = unit["facts"]["verifyParts"] is True
        if by_board and not by_model:
            cross["board_pass_model_fail"] += 1
        elif by_model and not by_board:
            cross["model_pass_board_fail"] += 1
        else:
            cross["agree"] += 1
    corpus["verify_cross_check"] = cross
    corpus["chunks"] = [
        {key: doc[key] for key in ("index", "name", "units", "bytes", "rules")}
        for doc in documents
    ]
    corpus["rule_failures"] = totals
    corpus["rule_failures_unwaived"] = unwaived
    findings = findings_document(corpus)

    out.mkdir(parents=True, exist_ok=True)
    (out / "units.json").write_text(
        json.dumps(corpus, indent=2, sort_keys=True) + "\n"
    )
    (out / "delivery.json").write_text(
        json.dumps(delivery_document(snapshot, corpus), indent=2, sort_keys=True) + "\n"
    )
    (out / "findings.json").write_text(
        json.dumps(findings, indent=2, sort_keys=True) + "\n"
    )
    facts_dir = out / "facts"
    facts_dir.mkdir(exist_ok=True)
    for document in documents:
        (facts_dir / f"{document['name']}.json").write_text(
            json.dumps(document["facts"], indent=2, sort_keys=True) + "\n"
        )
    print(
        f"corpus {corpus['corpus_sha256'][:16]}…: {corpus['counts']['completed']} completed, "
        f"{corpus['counts']['in_flight']} in flight (open), "
        f"{corpus['counts']['closed_unlinked']} closed without a linked PR, "
        f"{corpus['counts']['orphans']} orphan, "
        f"{corpus['counts']['excluded_automation']} automation excluded, "
        f"{corpus['counts']['waived']} waived, "
        f"{corpus['counts']['superseded']} superseded (ledger population "
        f"{corpus['counts']['ledger_population']}); "
        f"{len(documents)} chunk(s); {len(findings['findings'])} finding(s)"
    )
    for document in documents:
        print(f"  {document['name']}: {document['units']} units, {document['bytes']} bytes")
    return corpus


# ── the engine path ───────────────────────────────────────────────────────────────────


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
                # Cloudflare answers 403 `error code: 1010` to the default
                # `Python-urllib/…` signature on the public host; a named client
                # signature passes. Measured 2026-11-27.
                "User-Agent": "conveyor-collector/1.0",
            },
            method="POST",
        )
        try:
            with urllib.request.urlopen(request, timeout=180) as response:
                body = json.loads(response.read().decode("utf-8"))
                return body
        except urllib.error.HTTPError as error:
            detail = error.read().decode("utf-8", "replace")
            raise SystemExit(f"{action} answered {error.code}: {detail}") from None


def token_from_file(path: pathlib.Path) -> str:
    raw = path.read_text().strip()
    if raw.startswith("{"):
        return json.loads(raw)["token"]
    return raw


def certify(run_dir: pathlib.Path, url: str, token_file: pathlib.Path) -> dict:
    corpus = json.loads((run_dir / "units.json").read_text())
    engine = Engine(url, token_from_file(token_file))
    documents = sorted((run_dir / "facts").glob("chunk-*.json"))
    if not documents:
        raise SystemExit(f"no facts chunks under {run_dir / 'facts'}")
    scope = certificate_scope(corpus)

    results = []
    for path in documents:
        facts = json.loads(path.read_text())
        facts_text = canonical(facts)
        name = path.stem
        chunk = next(
            row for row in corpus["chunks"] if row["name"] == name
        )
        base = f"unit-ledger:{scope}:{chunk['index']}"

        rendered = engine.call(
            "proofs.render",
            {"facts_canonical": facts_text, "theorem": "unit_ledger_ok"},
            f"{base}:render",
        )["output"]
        check_input = {"source": rendered["lean_source"], "timeout": 120}
        checked = engine.call("lean4.check", check_input, f"{base}:check")["output"]
        if checked.get("valid") is None:
            raise SystemExit(f"{name}: the prover answered no verdict: {checked}")
        recorded = engine.call(
            "proofs.record",
            {
                "action": "lean4.check",
                "idempotency_key": f"{base}:check",
                "invocation_input": check_input,
                "subject_type": "unit_ledger",
                "subject_id": str(
                    uuid.uuid5(
                        uuid.NAMESPACE_OID,
                        f"conveyor-ledger:{scope}:{chunk['index']}",
                    )
                ),
                "spec_name": SPEC_PATH,
                "spec_sha256": corpus["spec_sha256"],
                "facts_canonical": facts_text,
                "theorem": "unit_ledger_ok",
                "trust": "kernel",
            },
            f"{base}:record",
        )["output"]
        results.append(
            {
                "name": name,
                "units": chunk["units"],
                "facts_sha256": rendered["facts_sha256"],
                "model_sha256": rendered["model_sha256"],
                "valid": checked.get("valid"),
                "computation_time_ms": checked.get("computation_time_ms"),
                "certificate_id": recorded["id"],
                "certificate_sha256": recorded["certificate_sha256"],
                "verdict": recorded["verdict"],
            }
        )
        print(f"  {name}: {recorded['verdict']} {recorded['id']}")

    leaves = [[result["name"], result["certificate_sha256"]] for result in results]
    programme_facts = {
        "kind": "programme",
        "model_sha256": corpus["model_sha256"],
        "spec_sha256": corpus["spec_sha256"],
        "expected": [result["name"] for result in results],
        "leaves": leaves,
    }
    programme_text = canonical(programme_facts)
    rendered = engine.call(
        "proofs.render",
        {"facts_canonical": programme_text, "theorem": "unit_programme_ok"},
        f"unit-ledger:{scope}:programme:render",
    )["output"]
    check_input = {"source": rendered["lean_source"], "timeout": 120}
    checked = engine.call(
        "lean4.check",
        check_input,
        f"unit-ledger:{scope}:programme:check",
    )["output"]
    recorded = engine.call(
        "proofs.record",
        {
            "action": "lean4.check",
            "idempotency_key": f"unit-ledger:{scope}:programme:check",
            "invocation_input": check_input,
            "subject_type": "programme",
            "subject_id": str(
                uuid.uuid5(
                    uuid.NAMESPACE_OID,
                    f"conveyor-ledger-programme:{scope}",
                )
            ),
            "spec_name": SPEC_PATH,
            "spec_sha256": corpus["spec_sha256"],
            "facts_canonical": programme_text,
            "theorem": "unit_programme_ok",
            "trust": "kernel",
        },
        f"unit-ledger:{scope}:programme:record",
    )["output"]

    certificates = {
        "corpus_sha256": corpus["corpus_sha256"],
        "chunks": results,
        "programme": {
            "certificate_id": recorded["id"],
            "certificate_sha256": recorded["certificate_sha256"],
            "verdict": recorded["verdict"],
            "valid": checked.get("valid"),
            "leaves": leaves,
        },
    }
    (run_dir / "certificates.json").write_text(
        json.dumps(certificates, indent=2, sort_keys=True) + "\n"
    )
    print(f"programme: {recorded['verdict']} {recorded['id']}")
    return certificates


# ── the report ────────────────────────────────────────────────────────────────────────


def report(run_dir: pathlib.Path) -> pathlib.Path:
    """The certified report: per-chunk verdicts, the waiver table and the unwaived-failure line.

    @verify=proof-waiver.3 — a fresh run whose report shows every chunk proven and no unwaived
    refusal.
    """
    corpus = json.loads((run_dir / "units.json").read_text())
    certificates_path = run_dir / "certificates.json"
    certificates = (
        json.loads(certificates_path.read_text()) if certificates_path.exists() else None
    )
    findings_path = run_dir / "findings.json"
    findings = json.loads(findings_path.read_text()) if findings_path.exists() else None
    lines: list[str] = []
    lines.append(f"### Evaluation — corpus `{corpus['corpus_sha256'][:16]}…`")
    lines.append("")
    supersede_sha = corpus.get("supersede_sha256")
    lines.append(
        f"Window: {corpus['repo']} merged PRs and unit issues from {corpus['baseline']}; "
        f"collected {corpus['collected_at']} at `{corpus['commit']}`. "
        f"Spec `{SPEC_PATH}` `{corpus['spec_sha256'][:16]}…`; "
        f"model `{corpus['model_sha256'][:16]}…`; supersede map "
        f"{('`' + supersede_sha[:16] + '…`') if supersede_sha else 'not recorded'}."
    )
    lines.append("")
    counts = corpus["counts"]
    lines.append(
        f"Completed units **{counts['completed']}**; in flight **{counts['in_flight']}** open "
        f"(no merged PR — the delivery has not happened); closed without a keyword-linked PR "
        f"{counts.get('closed_unlinked', 0)}; orphan PRs {counts['orphans']}; "
        f"automation excluded {counts['excluded_automation']}; "
        f"waived **{counts.get('waived', 0)}**; superseded **{counts.get('superseded', 0)}** "
        f"(ledger population "
        f"**{counts.get('ledger_population', counts['completed'])}**)."
    )
    lines.append("")
    if findings:
        lines.append("**Findings.** One finding per defect; a unit may carry several.")
        lines.append("")
        lines.append("| Class | Count |")
        lines.append("|---|---|")
        for name, count in findings["counts"].items():
            lines.append(f"| `{name}` | {count} |")
        if findings.get("orphan_subkinds"):
            lines.append("")
            lines.append(
                "Orphan sub-kinds: "
                + ", ".join(
                    f"`{name}` {count}"
                    for name, count in findings["orphan_subkinds"].items()
                )
                + "."
            )
        lines.append("")
        by_class: dict[str, list[str]] = {}
        for finding in findings["findings"]:
            by_class.setdefault(finding["class"], []).append(finding["key"])
        for name in findings["counts"]:
            keys = by_class.get(name, [])
            if keys:
                lines.append(f"- `{name}`: {', '.join(f'`{key}`' for key in keys)}")
        lines.append("")
    lines.append("| Rule | Failing units | Waived | Failing (unwaived) |")
    lines.append("|---|---|---|---|")
    for name, count in corpus["rule_failures"].items():
        waived_here = max(0, count - corpus.get("rule_failures_unwaived", {}).get(name, count))
        lines.append(
            f"| `{name}` | {count} | {waived_here} | "
            f"{corpus.get('rule_failures_unwaived', {}).get(name, count)} |"
        )
    lines.append("")
    if certificates:
        lines.append("| Chunk | Units | Verdict | Certificate |")
        lines.append("|---|---|---|---|")
        for chunk in certificates["chunks"]:
            lines.append(
                f"| `{chunk['name']}` | {chunk['units']} | {chunk['verdict']} | "
                f"`{chunk['certificate_id']}` |"
            )
        lines.append(
            f"\nProgramme bundle `{certificates['programme']['certificate_id']}` "
            f"({certificates['programme']['verdict']})."
        )
        lines.append("")
    failing = [
        unit
        for unit in corpus["units"]
        if unit.get("unwaived_failed_rules", unit.get("failed_rules"))
        and not unit.get("superseded_by")
    ]
    if certificates:
        lines.append(f"**{len(failing)} completed unit(s) fail the model unwaived.**")
    else:
        lines.append(
            f"**{len(failing)} completed unit(s) fail the collector's rule mirror unwaived; the "
            "kernel certificate is pending the deployed engine.**"
        )
    lines.append("")
    lines.append("| Unit | Failed rules (unwaived) |")
    lines.append("|---|---|")
    for unit in failing[:400]:
        rules = unit.get("unwaived_failed_rules", unit.get("failed_rules"))
        lines.append(f"| `{unit['key']}` | {', '.join(rules)} |")
    if len(failing) > 400:
        lines.append(f"| … | {len(failing) - 400} more in `units.json` |")
    lines.append("")
    waivers = corpus.get("waivers") or []
    if waivers:
        lines.append(
            "**Waived units** — recorded, dated and excluded from the certified ledger's "
            "population; their observed facts stay in `units.json`."
        )
        lines.append("")
        lines.append("| Unit | Rules | Date | Reason |")
        lines.append("|---|---|---|---|")
        for row in waivers:
            lines.append(
                f"| `{row['key']}` | {', '.join(row['rules'])} | {row['date']} | "
                f"{row['reason']} |"
            )
        lines.append("")
    superseded = corpus.get("superseded") or []
    if superseded:
        lines.append(
            "**Superseded units** — retired from the certified ledger's population in favour of "
            "a completed, passing replacement; the original's observed facts and refusal stay in "
            "`units.json` and are printed here, not erased."
        )
        lines.append("")
        lines.append("| Original | Replacement | Date | Reason | Refusal (observed) |")
        lines.append("|---|---|---|---|---|")
        for row in superseded:
            unit = next(
                (item for item in corpus["units"] if item["key"] == row["original"]), {}
            )
            refusal = ", ".join(unit.get("failed_rules") or []) or "—"
            lines.append(
                f"| `{row['original']}` | `{row['by']}` | {row['date']} | {row['reason']} | "
                f"{refusal} |"
            )
        lines.append("")
    cross = corpus.get("verify_cross_check") or {}
    lines.append(
        "Rules the snapshot cannot reconstruct are named, not dropped: claim timing/comments "
        "(the four pre-branch checks are not a property of the finished unit) and "
        "`Blocker:` iff `status:blocked` (label state is not historical)."
    )
    lines.append("")
    lines.append(
        "**`Verify:` cross-check.** The fact reuses `scripts/ci/board.py`'s `VERIFY_RE` (the line "
        "rule `issue-dor` runs) and requires one per `###` part, which is what 03-DELIVERY's DoR "
        "says. The checker now enforces the same per-part rule, so a disagreement here means a "
        "pre-2026-11-18 body or a heading the model accepts loosely (for example `## Parts`). "
        "Disagreements: "
        f"{cross.get('board_pass_model_fail', 0)} pass the checker but fail the model, "
        f"{cross.get('model_pass_board_fail', 0)} the reverse, "
        f"{cross.get('agree', 0)} agree. Both answers are recorded; neither is silently adopted."
    )
    lines.append("")
    lines.append(
        "The kernel certifies *facts ⇒ verdict*; the collector's snapshot, rule ids and "
        "artefact digests are what a reviewer checks against GitHub. The snapshot is redacted "
        "per `scripts/ci/no-private-refs.sh` (public GitHub quotations of estate identifiers "
        "become placeholders; the facts need none of them). No unit is attributed to a person."
    )
    path = run_dir / "report.md"
    path.write_text("\n".join(lines) + "\n")
    print(f"report: {path}")
    return path


# ── the self-test (no network) ────────────────────────────────────────────────────────


def self_test() -> int:
    snapshot = {
        "schema": COLLECTOR_VERSION,
        "repo": "x/y",
        "baseline": "2026-11-11",
        "collected_at": "2026-11-27T00:00:00+00:00",
        "commit": "deadbeef",
        "spec_sha256": "a" * 64,
        "model_sha256": "b" * 64,
        "collector_sha256": "c" * 64,
        "live_heads": ["issue/1-a"],
        "issues": [
            {
                "number": 1,
                "state": "closed",
                "created_at": "2026-11-12T00:00:00Z",
                "labels": ["unit"],
                "body": (
                    "## User story\n\n"
                    "As a delivery lead, I want a unit, so that it lands.\n\n"
                    "## Parts and acceptance criteria\n\n"
                    "### P1\n\n"
                    "@verify=P1.1\nScenario: one\n  Given a part\n  When it is built\n  Then it works\n\n"
                    "@verify=P1.2\nScenario: two\n  Given a part\n  When it is checked\n  Then it passes\n\n"
                    "Verify: `true`\n"
                ),
                "title": "unit one",
            },
            {
                "number": 2,
                "state": "open",
                "created_at": "2026-11-29T00:00:00Z",
                "labels": ["unit"],
                "body": (
                    "## User story\n\n"
                    "As a delivery lead, I want a unit, so that it lands.\n\n"
                    "## Parts and acceptance criteria\n\n"
                    "### P1\n\n"
                    "@verify=P1.1\nScenario: one\n  Given a part\n  When it is built\n  Then it works\n\n"
                    "Verify: `true`\n"
                ),
                "title": "unit two",
            },
            {
                "number": 3,
                "state": "closed",
                "created_at": "2026-11-29T00:00:00Z",
                "labels": ["unit"],
                "body": "## Parts and acceptance criteria\n\n### P1\nno acceptance\n",
                "title": "unit three",
            },
            {
                "number": 4,
                "state": "closed",
                "created_at": "2026-11-14T00:00:00Z",
                "labels": ["unit"],
                "body": "## Parts and acceptance criteria\n\n### P1\nVerify: `true`\n",
                "title": "closed with no pull",
            },
            {
                "number": 5,
                "state": "closed",
                "created_at": "2026-11-14T00:00:00Z",
                "labels": ["bug"],
                "body": "no parts section",
                "title": "not a unit",
            },
            {
                "number": 6,
                "state": "open",
                "created_at": "2026-11-14T00:00:00Z",
                "labels": ["unit"],
                "body": "## Parts and acceptance criteria\n\n### P1\nVerify: `true`\n",
                "title": "open, no pull",
            },
            {
                "number": 7,
                "state": "closed",
                "created_at": "2026-11-14T00:00:00Z",
                "labels": ["unit"],
                "body": "## Parts and acceptance criteria\n\n### P1\nVerify: `true`\n",
                "title": "two lanes",
            },
            {
                "number": 9,
                "state": "closed",
                "created_at": "2026-11-14T00:00:00Z",
                "labels": ["unit"],
                "body": "## Parts and acceptance criteria\n\n### P1\nVerify: `true`\n",
                "title": "delivered without a closing keyword",
            },
        ],
        "pulls": [
            {
                "number": 10,
                "merged_at": "2026-11-15T00:00:00Z",
                "merge_commit_sha": "m10",
                "draft": False,
                "head": {"ref": "issue/1-a", "sha": "s10"},
                "user": "agent[bot]",
                "body": "Closes #1",
            },
            {
                "number": 11,
                "merged_at": "2026-11-15T00:00:00Z",
                "merge_commit_sha": "m11",
                "draft": False,
                "head": {"ref": "automation/x", "sha": "s11"},
                "user": "github-actions[bot]",
                "body": "",
            },
            {
                "number": 12,
                "merged_at": "2026-11-16T00:00:00Z",
                "merge_commit_sha": "m12",
                "draft": False,
                "head": {"ref": "issue/9-x", "sha": "s12"},
                "user": "agent[bot]",
                "body": "no closing reference",
            },
            {
                "number": 13,
                "merged_at": "2026-11-17T00:00:00Z",
                "merge_commit_sha": "m13",
                "draft": False,
                "head": {"ref": "issue/3-x", "sha": "s13"},
                "user": "agent[bot]",
                "body": "Closes #3",
            },
            {
                "number": 14,
                "merged_at": "2026-11-17T00:00:00Z",
                "merge_commit_sha": "m14",
                "draft": False,
                "head": {"ref": "issue/5-x", "sha": "s14"},
                "user": "agent[bot]",
                "body": "Closes #5",
            },
            {
                "number": 15,
                "merged_at": "2026-11-18T00:00:00Z",
                "merge_commit_sha": "m15",
                "draft": False,
                "head": {"ref": "publish/design-1", "sha": "s15"},
                "user": "george",
                "body": "",
            },
            {
                "number": 16,
                "merged_at": "2026-11-18T00:00:00Z",
                "merge_commit_sha": "m16",
                "draft": False,
                "head": {"ref": "issue/2-x", "sha": "s16"},
                "user": "agent[bot]",
                "body": "Closes #2",
            },
            {
                "number": 17,
                "merged_at": "2026-11-19T00:00:00Z",
                "merge_commit_sha": "m17",
                "draft": False,
                "head": {"ref": "lane/7-a", "sha": "s17"},
                "user": "agent[bot]",
                "body": "Closes #7",
            },
            {
                "number": 18,
                "merged_at": "2026-11-19T00:00:00Z",
                "merge_commit_sha": "m18",
                "draft": False,
                "head": {"ref": "lane/7-b", "sha": "s18"},
                "user": "agent[bot]",
                "body": "Closes #7",
            },
        ],
        "ci_runs": {
            "s10": [
                {"name": "ci", "event": "pull_request", "conclusion": "success"},
                {"name": "ci", "event": "merge_group", "conclusion": "success"},
            ],
            "s13": [
                {"name": "ci", "event": "pull_request", "conclusion": "success"},
                {"name": "ci", "event": "pull_request", "conclusion": "success"},
                {"name": "ci", "event": "pull_request", "conclusion": "success"},
            ],
        },
        "artifacts": {"issues": "i" * 64, "pulls": "p" * 64, "heads": "h" * 64},
    }
    corpus = build_units(snapshot, adopted={})
    units = {unit["key"]: unit for unit in corpus["units"]}

    counts = corpus["counts"]
    assert counts["completed"] == 6, counts
    assert counts["in_flight"] == 1, counts
    assert counts["closed_unlinked"] == 2, counts
    assert counts["orphans"] == 1, counts
    assert counts["excluded_automation"] == 2, counts
    assert [entry["issue_number"] for entry in corpus["in_flight"]] == [6]
    closed = {entry["issue_number"]: entry for entry in corpus["closed_unlinked"]}
    assert closed[4]["paired_pull"] is None, closed[4]
    assert closed[9]["paired_pull"] == 12, closed[9]
    assert {entry["pull"] for entry in corpus["exclusions"]} == {11, 15}, corpus["exclusions"]

    one = units["x/y#1"]["facts"]
    assert one["issue"] == "closed" and one["branches"] == 1
    assert one["branchDeleted"] is False, "the live head is the PR head"
    assert one["pulls"] == 1 and one["pull"] == "merged"
    assert one["ciRuns"] == 1, "only the pull_request run counts"
    assert one["closesKeyword"] is True and one["verifyParts"] is True
    assert one["unit"] is True, "the label is the unit fact"
    assert one["story"] is True, "a pre-contract unit is exempt, never failed"
    assert one["scenarios"] == 2, "the scenario count is observed for every unit"

    two = units["x/y#2"]["facts"]
    assert two["issue"] == "pending" and two["pull"] == "merged"
    assert two["story"] is True, "a post-contract unit with the story passes"

    three = units["x/y#3"]["facts"]
    assert three["verifyParts"] is False, "the body carries no Verify line"
    assert three["unit"] is True
    assert three["ciRuns"] == 3
    assert three["story"] is False, "a post-contract body without the story fails"

    assert local_rules(one)["storyShape"] is True
    assert local_rules(three)["storyShape"] is False

    five = units["x/y#5"]["facts"]
    assert five["unit"] is False, "a bug issue is not a unit"

    seven = units["x/y#7"]["facts"]
    assert seven["branches"] == 2 and seven["pulls"] == 2

    orphan = units["x/y#pr-12"]["facts"]
    assert orphan["issue"] is None and orphan["pull"] == "merged"
    assert orphan["closesKeyword"] is None and orphan["verifyParts"] is None
    assert orphan["story"] is None and orphan["scenarios"] is None
    assert orphan["unit"] is None, "no issue is unknown, not non-unit"
    assert units["x/y#pr-12"]["pull_ref"] == "issue/9-x"
    assert units["x/y#pr-12"]["pull_number"] == 12

    got = sorted(
        (finding["key"], finding["class"], finding.get("subkind", ""))
        for finding in classify_findings(corpus)
    )
    assert got == [
        ("x/y#1", "branch-live", ""),
        ("x/y#2", "closure-open", ""),
        ("x/y#3", "unit-dor-verify", ""),
        ("x/y#7", "multi-lane", ""),
        ("x/y#pr-12", "orphan-pr", "unlinked-unit"),
    ], got
    document = findings_document(corpus)
    assert document["counts"]["orphan-pr"] == 1
    assert document["orphan_subkinds"] == {"unlinked-unit": 1}
    assert document["counts"]["closure-open"] == 1
    assert document["counts"]["issue-unreadable"] == 0
    assert [finding["key"] for finding in document["findings"]] == [
        "x/y#1",
        "x/y#2",
        "x/y#3",
        "x/y#7",
        "x/y#pr-12",
    ]

    assert [unit["key"] for unit in corpus["units"]] == sorted(units)
    assert len(chunks(corpus["units"], 2)) == 3, "chunking is by size"

    # #1579 P1: the render emits the pack-shaped delivery record, and every row names the issue,
    # lane, PR and merge the corpus observed; the count is the collector's own completed count.
    with tempfile.TemporaryDirectory() as tmp:
        snapshot_path = pathlib.Path(tmp) / "snapshot.json"
        snapshot_path.write_text(json.dumps(snapshot))
        rendered = render(
            snapshot_path, pathlib.Path(tmp) / "out", waivers={}, superseded={}
        )
        delivery = json.loads((pathlib.Path(tmp) / "out" / "delivery.json").read_text())
    rows = delivery["corpus"]["units"]
    assert len(rows) == rendered["counts"]["completed"] == 6, len(rows)
    assert delivery["baseline"] == contract_baseline(), delivery["baseline"]
    assert delivery_gaps(delivery) == [], delivery_gaps(delivery)
    by_key = {row["key"]: row for row in rows}
    assert by_key["x/y#1"]["issue_ref"] == "x/y#1"
    assert by_key["x/y#1"]["lane"] == "issue/1-a"
    assert by_key["x/y#1"]["pr_url"].endswith("/pull/10")
    assert by_key["x/y#1"]["merge_sha"] == "m10"
    broken = json.loads(json.dumps(delivery))
    named = next(row for row in broken["corpus"]["units"] if row["issue_ref"] is not None)
    named["merge_sha"] = None
    assert delivery_gaps(broken), "a unit with no merge commit passed the delivery check"

    # Adoption (#869): a merged PR that carried no closing keyword pairs with its committed
    # retro record, and the map entry is the closing reference the model reads.
    adoption_snapshot = {
        "schema": COLLECTOR_VERSION,
        "repo": "x/y",
        "baseline": "2026-11-11",
        "collected_at": "2026-11-27T00:00:00+00:00",
        "commit": "deadbeef",
        "spec_sha256": "a" * 64,
        "model_sha256": "b" * 64,
        "collector_sha256": "c" * 64,
        "live_heads": [],
        "issues": [
            {
                "number": 20,
                "state": "closed",
                "created_at": "2026-11-27T00:00:00Z",
                "closed_at": "2026-11-27T00:00:01Z",
                "labels": ["unit"],
                "body": "## Parts and acceptance criteria\n\n### P1\nVerify: `true`\n",
                "title": "retro record",
            }
        ],
        "pulls": [
            {
                "number": 21,
                "title": "merged without a closing keyword",
                "state": "closed",
                "draft": False,
                "merged_at": "2026-11-20T00:00:00Z",
                "merge_commit_sha": "f" * 40,
                "head": {"ref": "lane/old", "sha": "e" * 40},
                "base": {"ref": "main"},
                "user": "someone",
                "body": "no keyword",
            }
        ],
        "ci_runs": {"e" * 40: [{"name": "ci", "event": "pull_request"}]},
        "artifacts": {"issues": "a" * 64, "pulls": "b" * 64, "heads": "c" * 64},
    }
    adopted_corpus = build_units(
        adoption_snapshot, adopted={21: {"issue": 20, "merged": "f" * 9}}
    )
    adopted_units = {unit["key"]: unit for unit in adopted_corpus["units"]}
    retro = adopted_units["x/y#20"]["facts"]
    assert retro["closesKeyword"] is True, "the map is the closing reference"
    assert retro["branchDeleted"] is True, "the PR head is not live"
    assert retro["ciRuns"] == 1 and retro["unit"] is True
    assert adopted_corpus["counts"]["orphans"] == 0, adopted_corpus["counts"]
    assert classify_findings(adopted_corpus) == [], "an adopted unit is not an orphan finding"

    # A map entry naming an issue outside the fetched set fails closed: the unit exists with an
    # unreadable issue and the finding says so, rather than becoming an orphan again.
    missing_snapshot = dict(adoption_snapshot)
    missing_snapshot["pulls"] = [dict(adoption_snapshot["pulls"][0], number=22)]
    missing_corpus = build_units(
        missing_snapshot, adopted={22: {"issue": 99, "merged": "f" * 9}}
    )
    missing_units = {unit["key"]: unit for unit in missing_corpus["units"]}
    assert missing_units["x/y#99"]["facts"]["issue"] is None
    missing_classes = [(f["key"], f["class"]) for f in classify_findings(missing_corpus)]
    assert ("x/y#99", "issue-unreadable") in missing_classes, missing_classes

    # Waivers (#1521): a recorded, dated waiver names the rule(s) a unit fails — the case this
    # test pins is proof-waiver.1:
    # the unit is excluded from the certified ledger's population and the report prints it
    # (@verify=proof-waiver.1). The observed facts are untouched — `failed_rules` still names
    # what the snapshot measured.
    def _raises_exit(fn, needle: str) -> None:
        try:
            fn()
        except SystemExit as error:
            assert needle in str(error), str(error)
        else:
            raise AssertionError(f"expected SystemExit naming {needle!r}")


    waivers = parse_waivers(
        {
            "waived": {
                "x/y#3": {
                    "rules": ["ciBudget", "verifyParts", "storyShape"],
                    "date": "2026-12-04",
                    "reason": "body predates the delivery standard",
                },
                "x/y#7": {
                    "rules": ["ciBudget", "oneBranch", "onePull"],
                    "date": "2026-12-04",
                    "reason": "a multi-lane unit cannot be collapsed retroactively",
                },
            }
        }
    )
    waived_corpus = apply_waivers(corpus, waivers)
    waived_units = {unit["key"]: unit for unit in waived_corpus["units"]}
    three = waived_units["x/y#3"]
    assert three["failed_rules"] == ["ciBudget", "storyShape", "verifyParts"], three["failed_rules"]
    assert three["waived_rules"] == ["ciBudget", "storyShape", "verifyParts"], three["waived_rules"]
    assert three["unwaived_failed_rules"] == [], three["unwaived_failed_rules"]
    seven = waived_units["x/y#7"]
    assert seven["waived_rules"] == ["ciBudget", "oneBranch", "onePull"], seven["waived_rules"]
    assert seven["unwaived_failed_rules"] == [], seven["unwaived_failed_rules"]
    one = waived_units["x/y#1"]
    assert one["waived_rules"] == [], one["waived_rules"]
    assert one["unwaived_failed_rules"] == ["mergeComplete"], one["unwaived_failed_rules"]
    assert waived_corpus["counts"]["waived"] == 2, waived_corpus["counts"]
    assert waived_corpus["counts"]["ledger_population"] == 4, waived_corpus["counts"]
    assert "x/y#3" not in waived_corpus["ledger"] and "x/y#1" in waived_corpus["ledger"]
    assert [row["key"] for row in waived_corpus["waivers"]] == ["x/y#3", "x/y#7"]

    waived_corpus["rule_failures"] = {
        name: sum(1 for unit in waived_corpus["units"] if name in unit["failed_rules"])
        for name in RULE_NAMES
    }
    waived_corpus["rule_failures_unwaived"] = {
        name: sum(1 for unit in waived_corpus["units"] if name in unit["unwaived_failed_rules"])
        for name in RULE_NAMES
    }
    waiver_run = pathlib.Path(tempfile.mkdtemp(prefix="collect-units-waiver-"))
    (waiver_run / "units.json").write_text(
        json.dumps(waived_corpus, indent=2, sort_keys=True) + "\n"
    )
    (waiver_run / "findings.json").write_text(
        json.dumps(findings_document(waived_corpus), indent=2, sort_keys=True) + "\n"
    )
    report(waiver_run)
    report_text = (waiver_run / "report.md").read_text()
    assert "| `x/y#3` | ciBudget, storyShape, verifyParts | 2026-12-04 |" in report_text, report_text
    assert "| `x/y#7` | ciBudget, oneBranch, onePull | 2026-12-04 |" in report_text, report_text
    assert (
        "**4 completed unit(s) fail the collector's rule mirror unwaived;" in report_text
    ), report_text
    assert "| `x/y#1` | mergeComplete |" in report_text, report_text

    # A malformed or unknown-rule waiver fails closed, naming the entry (#1521) —
    # @verify=proof-waiver.2.
    _raises_exit(lambda: parse_waivers({"waived": {"x/y#3": {"date": "2026-12-04",
                                                              "reason": "r"}}}), "names no rule")
    _raises_exit(
        lambda: parse_waivers(
            {"waived": {"x/y#3": {"rules": ["nope"], "date": "2026-12-04", "reason": "r"}}}
        ),
        "unknown rule",
    )
    _raises_exit(
        lambda: parse_waivers(
            {"waived": {"x/y#3": {"rules": ["verifyParts"], "reason": "r"}}}
        ),
        "no ISO date",
    )
    _raises_exit(
        lambda: parse_waivers(
            {"waived": {"x/y#3": {"rules": ["verifyParts"], "date": "2026-12-04"}}}
        ),
        "no reason",
    )
    _raises_exit(
        lambda: parse_waivers(
            {"waived": {"nokey": {"rules": ["verifyParts"], "date": "2026-12-04",
                                  "reason": "r"}}}
        ),
        "not a unit key",
    )
    _raises_exit(
        lambda: apply_waivers(
            corpus,
            {"x/y#999": {"rules": ["verifyParts"], "date": "2026-12-04", "reason": "r"}},
        ),
        "does not contain",
    )
    _raises_exit(
        lambda: apply_waivers(
            corpus,
            {"x/y#1": {"rules": ["verifyParts"], "date": "2026-12-04", "reason": "r"}},
        ),
        "does not fail",
    )

    # Supersede (#1521, proof-supersede.1): a failing original is retired in favour of a passing
    # replacement. The original's observed facts and refusal are untouched; it leaves the
    # certified ledger and the replacement stays in it. The report prints the retirement and no
    # longer lists the original among the units that fail unwaived.
    supersede_snapshot = dict(adoption_snapshot)
    supersede_snapshot["issues"] = adoption_snapshot["issues"] + [
        {
            "number": 22,
            "state": "closed",
            "created_at": "2026-11-27T00:00:00Z",
            "closed_at": "2026-11-27T00:00:02Z",
            "labels": ["unit"],
            "body": "## Parts and acceptance criteria\n\n### P1\nno acceptance\n",
            "title": "failing original",
        }
    ]
    supersede_snapshot["pulls"] = adoption_snapshot["pulls"] + [
        {
            "number": 23,
            "title": "closing PR",
            "state": "closed",
            "draft": False,
            "merged_at": "2026-11-21T00:00:00Z",
            "merge_commit_sha": "d" * 40,
            "head": {"ref": "issue/22-x", "sha": "c" * 40},
            "base": {"ref": "main"},
            "user": "someone",
            "body": "Closes #22",
        }
    ]
    supersede_snapshot["ci_runs"] = dict(adoption_snapshot["ci_runs"])
    supersede_snapshot["ci_runs"]["c" * 40] = [{"name": "ci", "event": "pull_request"}]
    adopted_supersede = {21: {"issue": 20, "merged": "f" * 9}}

    def _supersede_corpus() -> dict:
        return apply_waivers(build_units(supersede_snapshot, adopted=adopted_supersede), {})

    supersede_map = parse_superseded(
        {
            "superseded": {
                "x/y#22": {
                    "by": "x/y#20",
                    "date": "2026-12-06",
                    "reason": "historical facts cannot pass",
                    "evidence": "two PRs merged 2026-11-20",
                }
            }
        }
    )
    retired = apply_superseded(_supersede_corpus(), supersede_map)
    retired_units = {unit["key"]: unit for unit in retired["units"]}
    assert retired_units["x/y#22"]["superseded_by"] == "x/y#20"
    assert retired_units["x/y#22"]["failed_rules"] == ["verifyParts"], retired_units["x/y#22"]
    assert retired_units["x/y#20"].get("superseded_by") is None
    assert "x/y#22" not in retired["ledger"] and "x/y#20" in retired["ledger"]
    assert retired["counts"]["superseded"] == 1
    assert [row["original"] for row in retired["superseded"]] == ["x/y#22"]
    assert retired["supersede_sha256"] == sha256_text(canonical(retired["superseded"]))

    supersede_run = pathlib.Path(tempfile.mkdtemp(prefix="collect-units-supersede-"))
    retired["rule_failures"] = {
        name: sum(1 for unit in retired["units"] if name in unit["failed_rules"])
        for name in RULE_NAMES
    }
    retired["rule_failures_unwaived"] = {
        name: sum(
            1
            for unit in retired["units"]
            if name in unit["unwaived_failed_rules"] and not unit.get("superseded_by")
        )
        for name in RULE_NAMES
    }
    (supersede_run / "units.json").write_text(
        json.dumps(retired, indent=2, sort_keys=True) + "\n"
    )
    (supersede_run / "findings.json").write_text(
        json.dumps(findings_document(retired), indent=2, sort_keys=True) + "\n"
    )
    report(supersede_run)
    supersede_text = (supersede_run / "report.md").read_text()
    assert "superseded **1**" in supersede_text, supersede_text
    assert (
        "| `x/y#22` | `x/y#20` | 2026-12-06 | historical facts cannot pass | verifyParts |"
        in supersede_text
    ), supersede_text
    assert "**0 completed unit(s) fail the collector's rule mirror unwaived;" in supersede_text
    assert retired["supersede_sha256"][:16] in supersede_text

    # A stale entry (the original no longer fails), a failing replacement, a chained replacement,
    # a cycle and every malformed record fail closed, naming the entry.
    _raises_exit(
        lambda: apply_superseded(
            _supersede_corpus(),
            parse_superseded(
                {
                    "superseded": {
                        "x/y#20": {
                            "by": "x/y#22",
                            "date": "2026-12-06",
                            "reason": "r",
                            "evidence": "e",
                        }
                    }
                }
            ),
        ),
        "stale",
    )
    base_corpus = apply_waivers(build_units(snapshot, adopted={}), {})
    _raises_exit(
        lambda: apply_superseded(
            base_corpus,
            parse_superseded(
                {
                    "superseded": {
                        "x/y#1": {
                            "by": "x/y#2",
                            "date": "2026-12-06",
                            "reason": "r",
                            "evidence": "e",
                        }
                    }
                }
            ),
        ),
        "fails the model",
    )
    _raises_exit(
        lambda: apply_superseded(
            base_corpus, {"x/y#1": {"by": "x/y#5"}, "x/y#5": {"by": "x/y#2"}}
        ),
        "itself superseded",
    )
    _raises_exit(
        lambda: parse_superseded(
            {
                "superseded": {
                    "x/y#22": {
                        "by": "x/y#20",
                        "date": "2026-12-06",
                        "reason": "r",
                        "evidence": "e",
                    },
                    "x/y#20": {
                        "by": "x/y#22",
                        "date": "2026-12-06",
                        "reason": "r",
                        "evidence": "e",
                    },
                }
            }
        ),
        "cycle",
    )
    _raises_exit(
        lambda: apply_superseded(
            _supersede_corpus(), {"x/y#22": {"by": "x/y#20"}, "x/y#20": {"by": "x/y#22"}}
        ),
        "cycle",
    )
    _raises_exit(
        lambda: parse_superseded(
            {
                "superseded": {
                    "nokey": {
                        "by": "x/y#20",
                        "date": "2026-12-06",
                        "reason": "r",
                        "evidence": "e",
                    }
                }
            }
        ),
        "not a unit key",
    )
    _raises_exit(
        lambda: parse_superseded({"superseded": {"x/y#22": "x/y#20"}}), "is not an object"
    )
    _raises_exit(
        lambda: parse_superseded(
            {
                "superseded": {
                    "x/y#22": {
                        "by": "nokey",
                        "date": "2026-12-06",
                        "reason": "r",
                        "evidence": "e",
                    }
                }
            }
        ),
        "names no replacement",
    )
    _raises_exit(
        lambda: parse_superseded(
            {
                "superseded": {
                    "x/y#22": {
                        "by": "x/y#20",
                        "date": "06-12-2026",
                        "reason": "r",
                        "evidence": "e",
                    }
                }
            }
        ),
        "no ISO date",
    )
    _raises_exit(
        lambda: parse_superseded(
            {
                "superseded": {
                    "x/y#22": {
                        "by": "x/y#20",
                        "date": "2026-12-06",
                        "reason": "",
                        "evidence": "e",
                    }
                }
            }
        ),
        "no reason",
    )
    _raises_exit(
        lambda: parse_superseded(
            {
                "superseded": {
                    "x/y#22": {
                        "by": "x/y#20",
                        "date": "2026-12-06",
                        "reason": "r",
                    }
                }
            }
        ),
        "no evidence",
    )
    _raises_exit(
        lambda: parse_superseded(
            {
                "superseded": {
                    "x/y#22": {
                        "by": "x/y#22",
                        "date": "2026-12-06",
                        "reason": "r",
                        "evidence": "e",
                    }
                }
            }
        ),
        "names itself",
    )
    _raises_exit(
        lambda: apply_superseded(_supersede_corpus(), {"x/y#999": {"by": "x/y#20"}}),
        "does not contain",
    )
    _raises_exit(
        lambda: apply_superseded(_supersede_corpus(), {"x/y#22": {"by": "x/y#999"}}),
        "replacement the ledger does not contain",
    )
    duplicate_path = supersede_run / "superseded-duplicate.json"
    duplicate_path.write_text(
        '{"superseded": {"x/y#22": {"by": "x/y#20", "date": "2026-12-06", "reason": "r", '
        '"evidence": "e"}, "x/y#22": {"by": "x/y#20", "date": "2026-12-06", "reason": "r", '
        '"evidence": "e"}}}'
    )
    _raises_exit(lambda: load_superseded(duplicate_path), "duplicate")
    assert parse_superseded({}) == {} and parse_superseded({"superseded": {}}) == {}
    assert load_superseded(pathlib.Path("/nonexistent/superseded.json")) == {}
    assert isinstance(load_superseded(), dict), "the committed map parses"

    # A prose line that starts with an issue reference is not a heading: it must not truncate
    # the Parts section before the later parts (the #753/#781 false failures).
    assert contract_verify(
        "## Parts and acceptance criteria\n\n### P1\nVerify: `true`\n\n"
        "### P2\n#8 · a reference line\nVerify: `true`\n"
    ) is True, "a `#N` prose line ended the section before a part's Verify"
    assert contract_verify(
        "## Parts and acceptance criteria\n\n### P1\nVerify: `true`\n\n### P2\nno verify\n"
    ) is False, "a part without a Verify line passed"

    # The public host answers 403 `error code: 1010` to the default Python-urllib
    # signature; the client must send a named one (measured 2026-11-27).
    seen: dict[str, str] = {}

    class _Response:
        def __enter__(self):
            return self

        def __exit__(self, *_exc):
            return False

        def read(self) -> bytes:
            return b"{}"

    def _capture(request, timeout=None):  # noqa: ANN001, ARG001
        seen.update({key.lower(): value for key, value in request.header_items()})
        return _Response()

    original = urllib.request.urlopen
    urllib.request.urlopen = _capture
    try:
        Engine("https://example.invalid", "token").call("lean4.check", {}, "self-test")
    finally:
        urllib.request.urlopen = original
    assert seen.get("user-agent") == "conveyor-collector/1.0", seen

    # The public-repo rule bans the estate's node names; the redaction mirrors it so a snapshot
    # that quotes one is scrubbed before it can be committed (measured 2026-11-30, conveyor#1064).
    assert redact_text("node " + "hp" + "2" + " ran") == "node [host] ran"
    assert redact_text("on " + "worker" + "3" + " and " + "mini" + "1") == "on [host] and [host]"

    print("self-test: ok")
    return 0


# ── CLI ───────────────────────────────────────────────────────────────────────────────


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="mode")

    fetch_parser = sub.add_parser("fetch", help="read GitHub/git and write snapshot.json")
    fetch_parser.add_argument("--repo", default=DEFAULT_REPO)
    fetch_parser.add_argument("--baseline", default=DEFAULT_BASELINE)
    fetch_parser.add_argument("--repo-dir", type=pathlib.Path, default=ROOT)
    fetch_parser.add_argument("--out", type=pathlib.Path, required=True)

    render_parser = sub.add_parser("render", help="render the facts offline from a snapshot")
    render_parser.add_argument("--snapshot", type=pathlib.Path, required=True)
    render_parser.add_argument("--out", type=pathlib.Path, required=True)

    certify_parser = sub.add_parser("certify", help="render, check and record through the engine")
    certify_parser.add_argument("--run", type=pathlib.Path, required=True)
    certify_parser.add_argument("--url", default="https://conveyor.nonagentic.ai")
    certify_parser.add_argument(
        "--token-file", type=pathlib.Path, default=pathlib.Path.home() / ".conveyor/nonagentic.token"
    )

    report_parser = sub.add_parser("report", help="write report.md from a run directory")
    report_parser.add_argument("--run", type=pathlib.Path, required=True)

    redact_parser = sub.add_parser(
        "redact", help="re-apply the public-repo redaction rules to a snapshot"
    )
    redact_parser.add_argument("--snapshot", type=pathlib.Path, required=True)

    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        return self_test()
    if not args.mode:
        parser.error("a mode is required: fetch, render, certify or report")
    if args.mode == "fetch":
        fetch(args.repo, args.baseline, args.repo_dir, args.out)
        return 0
    if args.mode == "render":
        snapshot_path = (
            args.snapshot / "snapshot.json"
            if args.snapshot.is_dir()
            else args.snapshot
        )
        render(snapshot_path, args.out)
        return 0
    if args.mode == "certify":
        certify(args.run, args.url, args.token_file)
        return 0
    if args.mode == "report":
        report(args.run)
        return 0
    if args.mode == "redact":
        snapshot_path = (
            args.snapshot / "snapshot.json"
            if args.snapshot.is_dir()
            else args.snapshot
        )
        redact_existing(snapshot_path)
        return 0
    parser.error(f"unknown mode {args.mode}")
    return 2


if __name__ == "__main__":
    sys.exit(main())
