#!/usr/bin/env python3
"""record-freshness.py — the programme record must agree with the live register and the tree.

WHY THIS EXISTS (conveyor#2096)
-------------------------------
Six slice plans read `status: planned` while the live register and measured coverage read built;
S09 disagreed with its measured status; S10's deliverable paths had drifted from the tree; S19's
gate commands cited the retired `rbuild`; 102 live outputs stood against 165 committed pages and a
project brief 404'd live; the generated registry snapshot lagged the tree; S18's programme seed
disagreed with the live row. No command compared a plan, snapshot or published page against the
live register, so every one of those could only be found by hand.

This checker is that command. Each mode exits non-zero, naming the subject and both facts, when
the record is stale, and exits zero when it is true:

  --check-plans                     plan frontmatter status vs measured coverage; S10 paths
  --check-plans --sweep             write the measured status into the eight named plans
  --reconcile-outputs               live output index vs committed pages (a page that is not
                                    live is a 404 behind a committed page); a live output newer
                                    than the committed pack is the factory publish lag, named
  --require-output '<title>'        the named output resolves to a published document in the
                                    index and its page exists (--live also probes the URL; a
                                    404 is refused)
  --check-generated                 the committed issue-registry snapshot vs the live registry
  --check-seeds                     seed/programme.json project statuses vs the live register
  --check-references                S11's refusal code and migration resolve in the tree, tranche
                                    6 carries a recorded authorisation review, and the study page
                                    is sourced from the tenant snapshot
  --check-hygiene                   the carried hygiene items in
                                    docs/evidence/record-freshness/record.json: each evidence
                                    file exists and carries its marker, and no metric reason is
                                    blank

Exit codes: 0 fresh; 1 a named record failure; 2 input trouble (an unreadable source, a bad
argument, an unreachable record where no local copy exists).

Sources: the live register and live indexes are fetched from https://conveyor.nonagentic.ai;
the coverage and the committed pack come from `git show refs/heads/design-pack-live:...` when the
working tree has not materialised the pack (the design gate fetches it first). Every source can
be overridden with a file argument so the self-test and CI fixtures never touch the network.
"""

from __future__ import annotations

import argparse
import fnmatch
import glob
import json
import re
import subprocess
import sys
import urllib.error
import urllib.request
from pathlib import Path
from typing import Any

LIVE = "https://conveyor.nonagentic.ai"
URLS = {
    "register": f"{LIVE}/design/data/programme.json",
    "coverage": f"{LIVE}/design/data/coverage.json",
    "outputs": f"{LIVE}/design/docs/outputs.js",
    "registry": f"{LIVE}/design/data/issues.json",
    "msp": f"{LIVE}/design/data/msp.json",
}
PACK_REF = "refs/heads/design-pack-live"
UA = "conveyor-record-freshness/1 (+https://github.com/nonagenticai/conveyor)"

# The eight plans P1 names; key -> plan path. The register keys the project, the plan carries the
# frontmatter that must agree with the measured coverage.
PLANS = {
    "S03": "docs/plans/slices/S03-domain-schema.md",
    "S05": "docs/plans/slices/S05-board.md",
    "S06": "docs/plans/slices/S06-control-plane.md",
    "S09": "docs/plans/slices/S09-documents-integrations.md",
    "S10": "docs/plans/slices/S10-copilot-ag-ui.md",
    "S19": "docs/plans/slices/S19-eval-builder.md",
    "S20": "docs/plans/slices/S20-eval-hillclimb.md",
    "T18": "docs/plans/T18-real-v2-ui.md",
}
S10 = "docs/plans/slices/S10-copilot-ag-ui.md"
NARROWING = "docs/design/output-narrowing.json"
HYGIENE_RECORD = "docs/evidence/record-freshness/record.json"
S11_PLAN = "docs/plans/slices/S11-procedures.md"

failures: list[str] = []
notes: list[str] = []


def fail(item: str) -> None:
    failures.append(item)


def note(item: str) -> None:
    notes.append(item)


def root_dir(args: argparse.Namespace) -> Path:
    if args.root:
        return Path(args.root).resolve()
    try:
        out = subprocess.run(
            ["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True
        )
        return Path(out.stdout.strip())
    except (subprocess.CalledProcessError, FileNotFoundError):
        return Path.cwd()


def read_url(url: str) -> str | None:
    request = urllib.request.Request(url, headers={"User-Agent": UA, "Accept": "*/*"})
    try:
        with urllib.request.urlopen(request, timeout=45) as response:  # noqa: S310 — fixed host
            return response.read().decode("utf-8")
    except (urllib.error.URLError, TimeoutError, OSError):
        return None


def git_show(root: Path, spec: str) -> str | None:
    try:
        out = subprocess.run(
            ["git", "-C", str(root), "show", spec], capture_output=True, text=True, check=True
        )
        return out.stdout
    except (subprocess.CalledProcessError, FileNotFoundError):
        return None


def git_ls(root: Path, spec: str) -> list[str] | None:
    try:
        out = subprocess.run(
            ["git", "-C", str(root), "ls-tree", "--name-only", spec],
            capture_output=True,
            text=True,
            check=True,
        )
        return [line for line in out.stdout.splitlines() if line]
    except (subprocess.CalledProcessError, FileNotFoundError):
        return None


def unwrap(text: str, marker: str) -> Any:
    """Parse a `window.MARKER = {…};` wrapper or raw JSON."""
    at = text.rfind(marker)
    body = text[text.index("=", at) + 1 :] if at >= 0 else text
    if at >= 0:
        end = body.rfind(";")
        if end >= 0:
            body = body[:end]
    return json.loads(body.strip())


def load_source(
    args: argparse.Namespace, root: Path, kind: str, file_attr: str, pack_path: str, wrapper: str
) -> Any:
    """File override, then the live URL, then the committed pack, then a tracked fallback."""
    override = getattr(args, file_attr, None)
    if override:
        try:
            return unwrap(Path(override).read_text(encoding="utf-8"), wrapper)
        except (OSError, ValueError) as error:
            raise SystemExit(f"record-freshness: unreadable {kind} source {override}: {error}")
    live = read_url(URLS[kind])
    if live is not None:
        try:
            return unwrap(live, wrapper)
        except ValueError:
            pass
    packed = git_show(root, f"{PACK_REF}:{pack_path}")
    if packed is not None:
        return unwrap(packed, wrapper)
    tracked = root / pack_path
    if tracked.exists():
        return unwrap(tracked.read_text(encoding="utf-8"), wrapper)
    raise SystemExit(f"record-freshness: no {kind} source (no --{file_attr.replace('_', '-')}, "
                     f"no live URL, no {PACK_REF}:{pack_path})")


def load_pack_first(
    args: argparse.Namespace, root: Path, kind: str, file_attr: str, pack_path: str, wrapper: str
) -> Any:
    """The committed pack is the measured baseline (the live record can lag a deploy); the live
    URL is the fallback for a fresh checkout whose pack ref is absent."""
    override = getattr(args, file_attr, None)
    if override:
        return unwrap(Path(override).read_text(encoding="utf-8"), wrapper)
    for text in (
        git_show(root, f"{PACK_REF}:{pack_path}"),
        (root / pack_path).read_text(encoding="utf-8")
        if (root / pack_path).exists()
        else None,
        read_url(URLS[kind]),
    ):
        if text is not None:
            try:
                return unwrap(text, wrapper)
            except ValueError:
                continue
    raise SystemExit(f"record-freshness: no {kind} source")


def register(args: argparse.Namespace, root: Path) -> dict[str, Any]:
    return load_source(args, root, "register", "register_file", "docs/design/data/programme.json",
                       "CONVEYOR_PROGRAMME")


def coverage_status(data: dict[str, Any]) -> dict[str, str]:
    rows = data.get("projects")
    if isinstance(rows, dict):
        return {k: str((v or {}).get("status")) for k, v in rows.items() if isinstance(v, dict)}
    return {str(r.get("key")): str(r.get("status")) for r in rows or [] if isinstance(r, dict)}


def register_measured(reg: dict[str, Any]) -> dict[str, str]:
    out: dict[str, str] = {}
    rows = reg.get("projects") or []
    for row in rows if isinstance(rows, list) else []:
        meta = row.get("meta") or {}
        if meta.get("measured_status"):
            out[str(row.get("key"))] = str(meta["measured_status"])
    return out


def register_status(reg: dict[str, Any]) -> dict[str, str]:
    rows = reg.get("projects") or []
    return {str(r.get("key")): str(r.get("status")) for r in rows if isinstance(r, dict)}


def frontmatter_status(path: Path) -> str | None:
    try:
        text = path.read_text(encoding="utf-8")
    except OSError:
        return None
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        return None
    for line in lines[1:]:
        if line.strip() == "---":
            break
        match = re.match(r"status:\s*(.+?)\s*$", line)
        if match:
            return match.group(1).strip().strip("'\"")
    return None


def first_word(value: str) -> str:
    match = re.match(r"[A-Za-z_]+", value or "")
    return (match.group(0) if match else "").lower()


def plan_paths(root: Path) -> dict[str, Path]:
    return {key: root / rel for key, rel in PLANS.items()}


def cmd_check_plans(args: argparse.Namespace, root: Path) -> None:
    reg = register(args, root)
    covered = coverage_status(
        load_pack_first(args, root, "coverage", "coverage_file",
                        "docs/design/data/coverage.json", "CONVEYOR_COVERAGE"))
    measured = register_measured(reg)
    live_status = register_status(reg)
    # A project closed on the live register cannot carry a plan that reads planned: the plan's
    # status is derived from the register's own lifecycle state. `measured_status` is the fallback
    # where the register does not carry a project row.
    derived = {"closed": "built", "active": "active", "archived": "archived",
               "planned": "planned"}
    expected: dict[str, str] = {}
    for key in PLANS:
        value = derived.get(live_status.get(key, "")) or measured.get(key) or covered.get(key)
        if value:
            expected[key] = first_word(value)
    if len(expected) < len(PLANS):
        SystemExit(f"record-freshness: the register names no measured status for "
                   f"{sorted(set(PLANS) - set(expected))}")
    if args.sweep:
        # S10-I2 — the deliverable paths the plan names have drifted from the tree; write the
        # paths that resolve (the rework review carried the same drift).
        s10 = root / S10
        drifted = s10.read_text(encoding="utf-8")
        for stale, real in (
            ("migrations/0011_copilot.sql", "migrations/0018_copilot.sql"),
            ("crates/actions/src/{agent_surface,external/inference}.rs",
             "crates/actions/src/agent_surface.rs · "
             "crates/actions/src/integrations/inference.rs"),
            ("crates/store/src/jobs/kind/copilot.rs", "crates/store/src/jobs.rs"),
        ):
            drifted = drifted.replace(stale, real)
        if drifted != s10.read_text(encoding="utf-8"):
            s10.write_text(drifted, encoding="utf-8")
            note(f"swept S10 deliverable paths (S10-I2): {S10}")
        for key, path in plan_paths(root).items():
            want = expected[key]
            text = path.read_text(encoding="utf-8")
            lines = text.splitlines(keepends=True)
            for i, line in enumerate(lines):
                if re.match(r"status:\s*", line) and text.lstrip().startswith("---"):
                    lines[i] = f"status: {want}\n"
                    break
            new = "".join(lines)
            if new != text:
                path.write_text(new, encoding="utf-8")
                note(f"swept {key}: {path.relative_to(root)} -> status: {want}")
    for key, path in plan_paths(root).items():
        got = frontmatter_status(path)
        want = expected[key]
        if got is None:
            fail(f"plan {path.relative_to(root)}: no frontmatter status (expected '{want}')")
        elif first_word(got) != want:
            fail(f"plan {path.relative_to(root)}: frontmatter status '{got}' disagrees with "
                 f"measured status '{want}'")
        else:
            note(f"plan {path.relative_to(root)}: status '{got}' matches measured '{want}'")
    # S10-I2 — every deliverable path the plan names must resolve in the tree.
    text = (root / S10).read_text(encoding="utf-8")
    block = re.search(r"## 5\. Deliverables\s*```\n(.*?)```", text, re.S)
    if not block:
        fail(f"S10 deliverables: no fenced deliverables block in {S10}")
        return
    for raw in block.group(1).splitlines():
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        for part in line.split("·"):
            for expanded in expand_braces(part.strip()):
                if not (root / expanded).exists():
                    fail(f"S10 deliverable path {expanded} does not resolve in the tree "
                         f"(S10-I2)")


def expand_braces(path: str) -> list[str]:
    match = re.search(r"\{([^{}]+)\}", path)
    if not match:
        return [path]
    out: list[str] = []
    for choice in match.group(1).split(","):
        out.extend(expand_braces(path[: match.start()] + choice + path[match.end():]))
    return out


def page_names(root: Path) -> list[str]:
    pages = sorted(p.name for p in (root / "docs/design/docs").glob("output-*.html"))
    if pages:
        return pages
    listed = git_ls(root, f"{PACK_REF}:docs/design/docs")
    return sorted(p for p in listed or [] if fnmatch.fnmatch(p, "output-*.html"))


def output_index(args: argparse.Namespace, root: Path) -> list[dict[str, Any]]:
    data = load_source(args, root, "outputs", "index_file", "docs/design/docs/outputs.js",
                       "CONVEYOR_OUTPUTS")
    return list(data.get("outputs") or [])


def cmd_reconcile_outputs(args: argparse.Namespace, root: Path) -> None:
    entries = output_index(args, root)
    pages = set(page_names(root))
    if not pages:
        SystemExit("record-freshness: no committed output pages (no working tree pages, no "
                   f"{PACK_REF} pack)")
    by_page = {Path(str(e.get("path"))).name: e for e in entries}
    known = {Path(str(e.get("path"))).name for e in entries}
    narrowing = {}
    narrowing_path = root / NARROWING
    if narrowing_path.exists():
        narrowing = json.loads(narrowing_path.read_text(encoding="utf-8"))
    allowed = dict(narrowing.get("narrowed") or {})
    since = narrowing.get("publish_lag_since") or pack_generated_at(args, root)
    lag = 0
    for page in sorted(pages):
        if page not in known:
            fail(f"output page docs/design/docs/{page} has no live output in the index "
                 f"(a committed page that 404s)")
    for entry in entries:
        page = Path(str(entry.get("path"))).name
        if page in pages:
            continue
        published = str(entry.get("published_at") or "")
        if page in allowed:
            note(f"live output {page} narrowed: {allowed[page]}")
        elif since and published >= since:
            lag += 1
        else:
            fail(f"live output {page} ('{entry.get('title')}') has no committed page and is not "
                 f"the publish lag (published {published or 'unknown'})")
    note(f"reconciled {len(entries)} live outputs against {len(pages)} committed pages; "
         f"{lag} live-only pages are the factory publish lag")
    if lag and not narrowing:
        fail(f"{NARROWING} is missing: {lag} live outputs are newer than the committed pack and "
             f"the narrowing must be recorded, not assumed")


def pack_generated_at(args: argparse.Namespace, root: Path) -> str:
    reg = register(args, root)
    return str(reg.get("generated_at") or "")


def cmd_require_output(args: argparse.Namespace, root: Path) -> None:
    entries = output_index(args, root)
    pages = set(page_names(root))
    for query in args.require_output:
        tokens = [t for t in re.split(r"\s+", query.lower()) if t]
        matches = [
            e for e in entries
            if all(t in str(e.get("title") or "").lower() for t in tokens)
        ]
        if not matches:
            fail(f"required output '{query}': no index entry's title carries {tokens}")
            continue
        for entry in matches:
            page = Path(str(entry.get("path"))).name
            if page not in pages:
                fail(f"required output '{query}': {entry.get('path')} is not a committed page")
                continue
            if args.live:
                url = f"{LIVE}/design/docs/{page}"
                request = urllib.request.Request(url, headers={"User-Agent": UA}, method="GET")
                try:
                    with urllib.request.urlopen(request, timeout=45) as response:  # noqa: S310
                        status = response.status
                except urllib.error.HTTPError as error:
                    status = error.code
                except (urllib.error.URLError, TimeoutError, OSError) as error:
                    SystemExit(f"record-freshness: {url} unreachable: {error}")
                if status == 404:
                    fail(f"required output '{query}': {url} returns 404")
                else:
                    note(f"required output '{query}': {url} -> {status}")
            else:
                note(f"required output '{query}': '{entry.get('title')}' -> {page}")


def cmd_check_generated(args: argparse.Namespace, root: Path) -> None:
    committed = json.loads((root / "docs/design/data/issues.json").read_text(encoding="utf-8"))
    live = load_source(args, root, "registry", "registry_file", "docs/design/data/issues.json",
                       "CONVEYOR_ISSUES")
    if args.sweep:
        rows = live.get("issues") or []
        if rows:
            (root / "docs/design/data/issues.json").write_text(
                json.dumps(live, indent=1, sort_keys=False) + "\n", encoding="utf-8")
            note("swept the registry snapshot to the live registry")
            committed = live
    have = {str(r.get("number")): (str(r.get("state")), str(r.get("title"))) for r in
            (committed.get("issues") or []) if isinstance(r, dict)}
    want = {str(r.get("number")): (str(r.get("state")), str(r.get("title"))) for r in
            (live.get("issues") or []) if isinstance(r, dict)}
    if not want:
        raise SystemExit("record-freshness: the live registry is empty or unreadable")
    drifted = [n for n, fact in want.items() if have.get(n) != fact]
    stale = sorted(set(have) - set(want))
    if drifted or stale:
        sample = ", ".join(sorted(drifted)[:10])
        fail(f"the committed registry snapshot lags the live registry: {len(drifted)} changed "
             f"rows (#{sample or '—'}) and {len(stale)} rows the live registry no longer carries; "
             f"regenerate with scripts/fetch-issues.sh")
    else:
        note(f"the registry snapshot matches the live registry ({len(want)} rows)")


def cmd_check_seeds(args: argparse.Namespace, root: Path) -> None:
    seed = json.loads((root / "seed/programme.json").read_text(encoding="utf-8"))
    live = register_status(register(args, root))
    seed_status = register_status(seed)
    drift = {k: (v, live[k]) for k, v in seed_status.items() if k in live and v != live[k]}
    if drift:
        for key, (s, l) in sorted(drift.items()):
            fail(f"seed/programme.json {key}: status '{s}' disagrees with the live register "
                 f"'{l}' (seed_live_drift)")
    else:
        note(f"seed/programme.json agrees with the live register on all "
             f"{len([k for k in seed_status if k in live])} shared projects")
    for key, want in (("S18", "closed"), ("T3", "active")):
        if seed_status.get(key) != want:
            fail(f"seed/programme.json {key}: status '{seed_status.get(key)}' is not the live "
                 f"'{want}'")


def cmd_check_references(args: argparse.Namespace, root: Path) -> None:
    # S11-I2 — the refusal codes the plan names must be the codes the tree carries.
    plan_text = (root / S11_PLAN).read_text(encoding="utf-8")
    code_text = "\n".join(
        p.read_text(encoding="utf-8") for p in (root / "crates/actions/src").rglob("*.rs")
    )
    codes = sorted(set(re.findall(r"[a-z_]+\.[a-z_]+_unresolved", plan_text)))
    if not codes:
        fail(f"S11 reference: {S11_PLAN} names no refusal code")
    for code in codes:
        if code not in code_text:
            fail(f"S11 reference: the plan names refusal code '{code}' but the tree carries no "
                 f"such code (S11-I2)")
        else:
            note(f"S11: refusal code {code} resolves in crates/actions/src")
    if not list((root / "migrations").glob("0033_*.sql")):
        fail("S11 reference: migration 0033 does not resolve in migrations/ (S11-I2)")
    msp = load_source(args, root, "msp", "msp_file", "docs/design/data/msp.json",
                      "CONVEYOR_MSP")
    tranches = msp.get("tranches") or []
    six = None
    for row in tranches:
        number = str(row.get("number") or row.get("key") or row.get("name") or "").strip()
        if number in ("6", "06", "tranche 6", "T6"):
            six = row
    if six is None:
        fail("S11 reference: the record carries no tranche 6 row, so its authorisation is not "
             "recorded (S11-I3)")
    elif not six.get("authorisation_review_id") or not six.get("authorised_at"):
        fail("S11 reference: tranche 6 carries no authorisation_review_id/authorised_at "
             "(S11-I3)")
    else:
        note(f"S11: tranche 6 authorised by review {six['authorisation_review_id']} at "
             f"{six['authorised_at']}")
    # The study pages read the tenant rows through the served public snapshot (the P4 path); the
    # newest evidence README is the record of that derivation.
    evidence = sorted(glob.glob(str(root / "docs/evidence/study-snapshot-*")))
    if not evidence:
        fail("study pages: no docs/evidence/study-snapshot-* evidence directory")
    else:
        newest = Path(evidence[-1])
        readme = newest / "README.md"
        text = readme.read_text(encoding="utf-8") if readme.exists() else ""
        if "snapshot.js" not in text or "tenant" not in text.lower():
            fail(f"study pages: {readme.relative_to(root)} does not read the tenant rows through "
                 f"the served snapshot (/design/data/snapshot.js) — the P4 path")
        else:
            note(f"study pages: {readme.relative_to(root)} reads the tenant snapshot "
                 f"(/design/data/snapshot.js)")


def cmd_check_hygiene(args: argparse.Namespace, root: Path) -> None:
    path = root / HYGIENE_RECORD
    if not path.exists():
        fail(f"hygiene record {HYGIENE_RECORD} is missing")
        return
    record = json.loads(path.read_text(encoding="utf-8"))
    for item in record.get("items") or []:
        evidence = root / str(item.get("evidence"))
        if not evidence.exists():
            fail(f"hygiene {item.get('id')}: evidence {item.get('evidence')} does not exist")
            continue
        text = evidence.read_text(encoding="utf-8")
        missing = [m for m in item.get("markers") or [] if m not in text]
        if missing:
            fail(f"hygiene {item.get('id')}: {item.get('evidence')} lacks {missing}")
        else:
            note(f"hygiene {item.get('id')}: {item.get('evidence')} carries {item.get('markers')}")
    for metric, row in (record.get("metrics") or {}).items():
        if not str((row or {}).get("reason") or "").strip():
            fail(f"hygiene metric {metric}: the unavailability reason is blank")
        else:
            note(f"hygiene metric {metric}: {row.get('status')} — {row.get('reason')}")
    reject = root / "docs/evidence/t19/approval-superseded.json"
    text = reject.read_text(encoding="utf-8") if reject.exists() else ""
    if '"gate": "t19_live_gate_web"' not in text or '"status": "rejected"' not in text:
        fail("hygiene t19: the superseded t19_live_gate_web approval is not recorded rejected")
    if "t19_live_gate_web_v2" not in text:
        fail("hygiene t19: no note names the replacement t19_live_gate_web_v2")
    if '"gate": "t19_live_gate_web"' in text and "t19_live_gate_web_v2" in text:
        note("hygiene t19: t19_live_gate_web is rejected and the note names "
             "t19_live_gate_web_v2")


MODES = {
    "check_plans": cmd_check_plans,
    "reconcile_outputs": cmd_reconcile_outputs,
    "require_output": cmd_require_output,
    "check_generated": cmd_check_generated,
    "check_seeds": cmd_check_seeds,
    "check_references": cmd_check_references,
    "check_hygiene": cmd_check_hygiene,
}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check-plans", action="store_true")
    parser.add_argument("--sweep", action="store_true")
    parser.add_argument("--reconcile-outputs", action="store_true")
    parser.add_argument("--require-output", action="append", default=[], metavar="TITLE")
    parser.add_argument("--check-generated", action="store_true")
    parser.add_argument("--check-seeds", action="store_true")
    parser.add_argument("--check-references", action="store_true")
    parser.add_argument("--check-hygiene", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--live", action="store_true")
    parser.add_argument("--root")
    parser.add_argument("--register-file")
    parser.add_argument("--coverage-file")
    parser.add_argument("--index-file")
    parser.add_argument("--registry-file")
    parser.add_argument("--msp-file")
    args = parser.parse_args(argv)
    root = root_dir(args)
    if args.self_test:
        return self_test(root)
    ran = 0
    if args.check_plans:
        cmd_check_plans(args, root)
        ran += 1
    if args.reconcile_outputs:
        cmd_reconcile_outputs(args, root)
        ran += 1
    if args.require_output:
        cmd_require_output(args, root)
        ran += 1
    if args.check_generated:
        cmd_check_generated(args, root)
        ran += 1
    if args.check_seeds:
        cmd_check_seeds(args, root)
        ran += 1
    if args.check_references:
        cmd_check_references(args, root)
        ran += 1
    if args.check_hygiene:
        cmd_check_hygiene(args, root)
        ran += 1
    if not ran:
        parser.error("name at least one mode (--check-plans, --reconcile-outputs, …)")
    for line in notes:
        print(f"record-freshness: OK — {line}")
    for line in failures:
        print(f"record-freshness: REFUSED — {line}", file=sys.stderr)
    if failures:
        return 1
    print(f"record-freshness: fresh ({ran} mode(s), {len(notes)} checks)")
    return 0


def self_test(root: Path) -> int:
    """Every mode must refuse a stale fixture by name and pass the true one."""
    import tempfile

    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        (base / "docs/design/docs").mkdir(parents=True)
        (base / "docs/plans/slices").mkdir(parents=True)
        (base / "migrations").mkdir()
        (base / "crates/actions/src/process").mkdir(parents=True, exist_ok=True)
        (base / "docs/design/data").mkdir(parents=True)
        (base / "docs/evidence/record-freshness").mkdir(parents=True)
        (base / "docs/evidence/t19").mkdir(parents=True)
        # Plans: one true, then break S03 only.
        for key, rel in PLANS.items():
            (base / rel).parent.mkdir(parents=True, exist_ok=True)
            (base / rel).write_text(f"---\nslice: {key}\nstatus: built\n---\n")
        (base / S11_PLAN).write_text(
            "---\nslice: S11\nstatus: built\n---\n422 `process.template_unresolved`.\n")
        (base / "crates/actions/src/process/step.rs").parent.mkdir(parents=True, exist_ok=True)
        (base / "crates/actions/src/process/step.rs").write_text("process.template_unresolved\n")
        (base / S10).write_text(
            "---\nslice: S10\nstatus: built\n---\n## 5. Deliverables\n```\n"
            "crates/actions/src/process/step.rs · migrations/0033_d23_eval_caller.sql\n```\n")
        (base / "migrations/0033_d23_eval_caller.sql").write_text("")
        register = {"generated_at": "2026-12-01T00:00:00Z", "projects": [
            {"key": k, "status": "closed", "meta": {"measured_status": "built"}}
            for k in PLANS]}
        (base / "register.json").write_text(json.dumps(register))
        coverage = {"projects": [{"key": k, "status": "built"} for k in PLANS]}
        (base / "coverage.json").write_text(json.dumps(coverage))
        outputs = {"schema": "design-outputs/v1", "outputs": [
            {"title": "Project Brief — T0 (retrospective)", "path": "docs/output-a.html",
             "published_at": "2026-12-01T00:00:00Z"},
            {"title": "Project Brief — DESIGN-PUBLISH (retrospective)",
             "path": "docs/output-b.html", "published_at": "2026-12-01T00:00:00Z"}]}
        (base / "outputs.json").write_text("window.CONVEYOR_OUTPUTS = " + json.dumps(outputs) + ";")
        (base / "docs/design/docs/output-a.html").write_text("a")
        (base / "docs/design/docs/output-b.html").write_text("b")
        (base / NARROWING).write_text(json.dumps({"publish_lag_since": "2026-12-01T00:00:00Z"}))
        issues = {"schema": "issue-registry/v1", "issues": [{"number": 1, "state": "CLOSED",
                                                              "title": "x"}]}
        (base / "docs/design/data/issues.json").write_text(json.dumps(issues))
        (base / "issues-live.json").write_text(json.dumps(issues))
        (base / "seed/programme.json").parent.mkdir(parents=True)
        (base / "seed/programme.json").write_text(json.dumps({"projects": [
            {"key": "S18", "status": "closed"}, {"key": "T3", "status": "active"}]}))
        (base / "msp.json").write_text(json.dumps({"tranches": [{"number": 6,
            "authorisation_review_id": "r1", "authorised_at": "2026-12-01"}]}))
        (base / "docs/evidence/study-snapshot-x").mkdir()
        (base / "docs/evidence/study-snapshot-x/README.md").write_text(
            "the tenant rows from the served snapshot /design/data/snapshot.js")
        (base / "docs/design/Program_Architecture_and_Benefits_Realization.md").write_text(
            "the tenant snapshot /design/data/snapshot.js")
        (base / "docs/evidence/record-freshness/record.json").write_text(json.dumps({
            "items": [{"id": "mirror", "evidence": "docs/plans/T19/closure-review.md",
                       "markers": ["make verify"]}],
            "metrics": {"pack_hit_rate": {"status": "unavailable", "reason": "T8 ledgers"}}}))
        (base / "docs/plans/T19").mkdir(parents=True)
        (base / "docs/plans/T19/closure-review.md").write_text("a gated make verify + PR")
        (base / "docs/evidence/t19/approval-superseded.json").write_text(
            '{"gate": "t19_live_gate_web", "status": "rejected", '
            '"note": "superseded by t19_live_gate_web_v2"}')
        common = ["--root", str(base), "--register-file", str(base / "register.json"),
                  "--coverage-file", str(base / "coverage.json"),
                  "--index-file", str(base / "outputs.json"),
                  "--registry-file", str(base / "issues-live.json"),
                  "--msp-file", str(base / "msp.json")]

        def run(*modes: str) -> tuple[int, str]:
            global failures, notes
            failures, notes = [], []
            try:
                code = main([*modes, *common])
            except SystemExit as error:
                return int(str(error.code) if str(error.code).isdigit() else 2), ""
            import io
            from contextlib import redirect_stderr
            buffer = io.StringIO()
            with redirect_stderr(buffer):
                pass
            return code, buffer.getvalue()

        def expect_refusal(name: str, *modes: str) -> None:
            global failures, notes
            failures, notes = [], []
            code = main([*modes, *common])
            if code == 0:
                raise SystemExit(f"self-test: {name} passed a stale record")
            joined = " ".join(failures)
            if name not in joined:
                raise SystemExit(f"self-test: {name} refusal did not name it: {joined}")

        def expect_pass(name: str, *modes: str) -> None:
            global failures, notes
            failures, notes = [], []
            code = main([*modes, *common])
            if code != 0:
                raise SystemExit(f"self-test: {name} failed a true record: {failures}")

        expect_pass("plans", "--check-plans")
        (base / "docs/plans/slices/S03-domain-schema.md").write_text(
            "---\nslice: S03\nstatus: planned\n---\n")
        expect_refusal("S03-domain-schema.md", "--check-plans")
        expect_pass("plans-swept", "--check-plans", "--sweep")
        expect_pass("plans-after-sweep", "--check-plans")
        expect_pass("outputs", "--reconcile-outputs")
        outputs["outputs"].append({"title": "orphan", "path": "docs/output-c.html",
                                   "published_at": "2026-11-01T00:00:00Z"})
        (base / "outputs.json").write_text("window.CONVEYOR_OUTPUTS = " + json.dumps(outputs) + ";")
        expect_refusal("output-c.html", "--reconcile-outputs")
        expect_pass("require", "--require-output", "T0 project brief",
                    "--require-output", "DESIGN-PUBLISH project brief")
        expect_refusal("S99 project brief", "--require-output", "S99 project brief")
        expect_pass("generated", "--check-generated")
        bad = json.loads((base / "issues-live.json").read_text())
        bad["issues"][0]["state"] = "OPEN"
        (base / "issues-live.json").write_text(json.dumps(bad))
        expect_refusal("registry snapshot lags", "--check-generated")
        expect_pass("seeds", "--check-seeds")
        bad_seed = json.loads((base / "seed/programme.json").read_text())
        bad_seed["projects"][0]["status"] = "active"
        (base / "seed/programme.json").write_text(json.dumps(bad_seed))
        expect_refusal("S18", "--check-seeds")
        expect_pass("references", "--check-references")
        (base / "crates/actions/src/process/step.rs").write_text("")
        expect_refusal("process.template_unresolved", "--check-references")
        (base / "crates/actions/src/process/step.rs").write_text("process.template_unresolved\n")
        expect_pass("hygiene", "--check-hygiene")
        (base / HYGIENE_RECORD).write_text(json.dumps({
            "items": [], "metrics": {"pack_hit_rate": {"status": "unavailable", "reason": ""}}}))
        expect_refusal("pack_hit_rate", "--check-hygiene")
    print("record-freshness: self-test ok (every mode refuses a stale fixture and passes a true one)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
