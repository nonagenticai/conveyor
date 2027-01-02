#!/usr/bin/env python3
"""Derive the rework register from one snapshot. The only producer of `rework.json`.

The register lists every open conformance gap as a rework package. It is a build output, so it
must describe the snapshot it sits beside. This script regenerates the standards findings from
that snapshot, applies `conformance_rules.py`, merges the checked-in findings ledgers and deep
reviews, removes private values, checks the result with the reader's own rules
(`rework_register.validate`) and only then writes it. `derivation` in the register holds a
digest of the inputs and one of the content, so a reader sees a changed register and `--ensure`
sees changed inputs.

It reports and never stops a build (owner decision 2026-12-31). With `--out` and `--ensure`, the two
modes that builds and publishes use, any failure writes a register that says "not calculated" with
the reason, and the exit is 0. `--check` and the closure factories, which import `publish_beside`,
still get the error.

Known limits:
- The findings of `check-registers.py` are NOT an input: that checker was archived in
  conveyor#4353. Its benefits-map findings are here as `benefit_profile_incomplete` and a missing
  ADR row as `adr_rows_complete`. Its risk and issue findings, and an ADR row whose content hash
  is not its source file's (`adr_content_mismatch`), are in no package. The pack build's ADR
  carry repairs that hash before it derives; a register of raw live rows does not show it.
- Three rules compare a waiver or reassessment date with today. A date that passes changes no
  input, so `--ensure` keeps the register until an input changes.
- A rule may ask whether a file that a record names exists. That file is not in the digest.

Usage:
    python3 scripts/derive_rework_register.py --snapshot DIR --out FILE
        Always derive. `DIR/../docs` holds the output pages (override with --outputs-dir).
        --gaps-out also writes the gap report; its `baseline` lists what the accepted baseline
        tolerates no longer or not yet.
    python3 scripts/derive_rework_register.py --ensure
        Keep the installed pack's register when it is valid for the installed snapshot and its
        inputs are unchanged; else derive and install it, with its ledger copy.
    python3 scripts/derive_rework_register.py --check KEY
        Derive and exit 1 while the package KEY is open. A key that no input knows also exits 1.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import signal
import subprocess
import sys
import tempfile
import warnings
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
import conformance_rules as rules  # noqa: E402
import private_refs  # noqa: E402
from rework_register import (  # noqa: E402
    RegisterError,
    announce,
    content_digest,
    for_a_build,
    gaps_not_calculated,
    is_not_calculated,
    load,
    not_calculated,
    read_register,
    snapshot_identity,
    tracked_input_view,
    validate,
)

ROOT = Path(__file__).resolve().parents[1]
# A real derivation takes seconds. A rule that never ends would stop a build as surely as an error.
SECONDS = int(os.environ.get("REWORK_REGISTER_SECONDS") or 300)
PACK_LABEL = "docs/design/data"
PACK = ROOT / PACK_LABEL
LEDGER = ROOT / "docs/evidence/rework-register.json"
BASELINE = ROOT / "docs/evidence/conformance-baseline.json"
V1_FINDINGS = ROOT / "docs/evidence/v1-conformance-findings.json"
GAP_REPORT = ROOT / "docs/evidence/conformance-gap-register.json"
DEEP_REVIEWS = tuple(
    ROOT / f"docs/evidence/record-{wave}/deep-review-findings.json" for wave in ("w3", "w4", "w5")
)
SNAPSHOT_SOURCE = ROOT / "crates/pack/src/snapshot.rs"
# Every mask of `redact_string` in crates/pack/src/snapshot.rs, in its order, with its
# replacement. The patterns are read from that source; `snapshot_patterns` refuses to run when
# the source and this table differ, so a mask added, dropped or changed there cannot be missed.
MASKS: dict[str, str | dict[str, str]] = {
    "DATABASE_URL": r"\1[redacted]",
    "BEARER": "Bearer [redacted-token]",
    "EMAIL": "***@redacted",
    "TOKEN": "[redacted-token]",
    "PRIVATE_KEY": "[redacted-key]",
    "IP": "[redacted-ip]",
    "HOME_PATH": "[redacted-path]",
    "INTERNAL_HOST": r".example.com\1",
    "PRIVATE_REPO": "gitops-production",
    "DEPLOY_KEY": "deploy-key",
    "DEPLOY_HOST": "deploy-host",
    "TAILNET": "tailnet",
    # The node names stand in one Python file only, which the public-tree guard allows.
    "NODE": {
        pattern.pattern[2:-2]: role
        for pattern, role in private_refs.PATTERNS if re.fullmatch(r"\\b\w+\\b", pattern.pattern)
    },
}
# One pattern static, whole: nothing but an inline raw string is read, and never past its `});`.
PATTERN_STATIC = re.compile(
    r'static (\w+)_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new\(\|\| \{'
    r'\s*regex::Regex::new\(\s*r(#*)"((?:(?!"\2).)*)"\2,?\s*\)\s*\.expect\("[^"]*"\)\s*\}\);',
    re.S,
)
MASK_STEP = re.compile(r"(\w+)_PATTERN\s*\.replace_all\(\s*&?\w+,\s*(.*?)\);\n(?=    \S)", re.S)

# What a register is derived from, for `--ensure`. Repository files first; a test records the
# files the rules open and fails when one is not named here.
REPOSITORY_INPUTS = (
    "scripts/derive_rework_register.py",
    "scripts/conformance_rules.py",
    "scripts/rework_register.py",
    "scripts/private_refs.py",
    "scripts/generate-standards.py",
    "scripts/seed-adr-register.py",
    "scripts/tranche_exit_gate.py",
    "scripts/ci/branch_model.py",
    "scripts/ci/issue_contract.py",
    "scripts/ci/sequencing.py",
    "scripts/ci/verify_route_rules.py",
    "scripts/ci/work_package_lineage.py",
    "crates/pack/src/snapshot.rs",
    "governance/conformance.json",
    "seed/*.json",
    "acceptance/programme/*.toml",
    "docs/SPEC_V2.md",
    "docs/decisions/*.md",
    "docs/evidence/conformance-baseline.json",
    "docs/evidence/v1-conformance-findings.json",
    "docs/evidence/record-w[345]/deep-review-findings.json",
    "docs/evidence/rework-apply.json",
    "docs/evidence/rework/*.json",
)
# Files the build writes FROM the register, or rehashes after it: they are not its inputs.
SNAPSHOT_OUTPUTS = {"manifest.json", "rework.json", "standards.json"}


def snapshot_patterns() -> dict[str, re.Pattern[str]]:
    """The snapshot's own masks, or an error: a mask that cannot be read exactly is never guessed."""
    text = SNAPSHOT_SOURCE.read_text(encoding="utf-8")

    def refuse(reason: str) -> RegisterError:
        return RegisterError(f"{SNAPSHOT_SOURCE}: {reason}")

    patterns: dict[str, re.Pattern[str]] = {}
    for declared in re.finditer(r"\bstatic (\w+)_PATTERN\b", text):
        name = declared.group(1)
        static = PATTERN_STATIC.match(text, declared.start())
        if static is None:
            raise refuse(f"{name}_PATTERN is not one inline raw-string pattern")
        try:
            # A Rust-only construct is an error or a warning in Python; neither is accepted.
            with warnings.catch_warnings():
                warnings.simplefilter("error")
                patterns[name] = re.compile(static.group(3))
        except (re.error, Warning) as error:
            raise refuse(f"{name}_PATTERN does not read the same in Python: {error}") from error
    if set(patterns) != set(MASKS):
        raise refuse(
            f"the masks differ from MASKS in {Path(__file__).name}: only in Rust "
            f"{sorted(set(patterns) - set(MASKS))}, only in MASKS {sorted(set(MASKS) - set(patterns))}"
        )
    body = re.search(r"^fn redact_string\(.*?^\}", text, re.S | re.M)
    if body is None:
        raise refuse("no redact_string function")
    steps = {name: rust_replacement(source) for name, source in MASK_STEP.findall(body.group(0))}
    if body.group(0).count(".replace") != len(steps):
        raise refuse("redact_string has a replacement step that cannot be read")
    if list(steps.items()) != list(MASKS.items()):
        raise refuse(
            f"redact_string applies {list(steps.items())}, MASKS has {list(MASKS.items())}"
        )
    return {name: patterns[name] for name in MASKS}


def rust_replacement(source: str) -> str | dict[str, str] | None:
    """A Rust replacement as Python writes it: a string literal, or a `match` of literals."""
    literal = re.fullmatch(r'"([^"\\]*)"', source.strip())
    if literal:
        return re.sub(r"\$(?:\{(\d)\}|(\d))", lambda m: rf"\{m.group(1) or m.group(2)}",
                      literal.group(1))
    return dict(re.findall(r'"(\w+)" => "([^"]+)"', source)) or None


def mask(value: Any, patterns: dict[str, re.Pattern[str]]) -> Any:
    if isinstance(value, str):
        for name, replacement in MASKS.items():
            if isinstance(replacement, dict):
                value = patterns[name].sub(lambda hit: replacement[hit.group(1)], value)
            else:
                value = patterns[name].sub(replacement, value)
        return value
    if isinstance(value, list):
        return [mask(item, patterns) for item in value]
    if isinstance(value, dict):
        return {key: mask(item, patterns) for key, item in value.items()}
    return value


def leaks(text: str, patterns: dict[str, re.Pattern[str]]) -> dict[str, int]:
    """Private values left in the text, as counts. A value is never printed."""
    checks = dict(patterns)
    checks.update(
        (f"private_refs[{index}]", pattern)
        for index, (pattern, _) in enumerate(private_refs.PATTERNS)
    )
    counts = {
        # A mask such as `postgres://[redacted]` still matches its own pattern: not a leak.
        name: sum("[redacted" not in hit.group(0) for hit in pattern.finditer(text))
        for name, pattern in checks.items()
    }
    return {name: count for name, count in counts.items() if count}


def published(register: dict[str, Any]) -> str:
    """The register's public text: redacted, masked and proved free of private values."""
    patterns = snapshot_patterns()
    text = (
        json.dumps(
            mask(private_refs.redact(register), patterns),
            indent=2, sort_keys=True, ensure_ascii=False,
        )
        + "\n"
    )
    left = leaks(text, patterns)
    if left:
        raise RegisterError(f"private values are left in the register (pattern: count): {left}")
    return text


def standards_findings(
    snapshot: Path, outputs_dir: Path, gaps: Path | None, out: Path
) -> list[dict[str, Any]]:
    """The findings of THIS snapshot; the installed ledger belongs to the previous one."""
    command = [
        sys.executable, str(ROOT / "scripts/generate-standards.py"),
        "--snapshot", str(snapshot), "--outputs-dir", str(outputs_dir),
        *(("--gaps", str(gaps)) if gaps else ()),
        "--findings-out", str(out),
    ]
    run = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)
    if run.returncode != 0:
        # Whole: a cut before the masks can split a private value so that no mask knows it.
        output = run.stderr.strip() or run.stdout.strip()
        raise RegisterError(f"the standards findings failed (exit {run.returncode}): {output}")
    findings = rules.read_json(out).get("findings")
    if not isinstance(findings, list):
        raise RegisterError("the standards generator wrote no findings list")
    return findings


def input_digests(snapshot: Path, outputs_dir: Path) -> dict[str, str]:
    """What this register is derived from: the repository's files and the snapshot's rows."""

    def digest(files: dict[str, Path]) -> str:
        total = hashlib.sha256()
        for name, path in sorted(files.items()):
            total.update(f"{name}\0{hashlib.sha256(path.read_bytes()).hexdigest()}\n".encode())
        return total.hexdigest()

    repository = {
        path.relative_to(ROOT).as_posix(): path
        for pattern in REPOSITORY_INPUTS for path in ROOT.glob(pattern) if path.is_file()
    }
    rows = {
        f"data/{path.name}": path
        for path in Path(snapshot).glob("*.json") if path.name not in SNAPSHOT_OUTPUTS
    }
    pages = {
        f"docs/{path.name}": path
        for pattern in ("outputs.js", "*.html") for path in Path(outputs_dir).glob(pattern)
    }
    return {"repository": digest(repository), "snapshot": digest({**rows, **pages})}


def derive(
    snapshot: Path,
    outputs_dir: Path | None = None,
    label: str = PACK_LABEL,
    issues: Path | None = None,
) -> tuple[dict[str, Any], dict[str, Any], set[str]]:
    """One snapshot's register, its gap report, and every package key the inputs know."""
    snapshot = Path(snapshot).resolve()
    outputs_dir = Path(outputs_dir).resolve() if outputs_dir else snapshot.parent / "docs"
    identity = snapshot_identity(snapshot)
    with tempfile.TemporaryDirectory(prefix="rework-register-") as name:
        work = Path(name)
        view = tracked_input_view(snapshot, work)
        inputs = input_digests(view, outputs_dir)
        try:
            standard = rules.read_json(ROOT / "governance/conformance.json")
            rules.standard_checks(standard, ROOT / "seed")
            dataset = rules.load_dataset(
                view, ROOT / "seed", standard, ROOT, outputs_dir / "outputs.js"
            )
            if issues is not None:
                dataset.issues = rules.read_json(issues)
            gaps = rules.Audit(dataset, standard).run()
            report = {
                "version": 1,
                "snapshot": {**identity, "tenant": dataset.manifest.get("tenant"), "path": label},
                "counts": {
                    severity: sum(gap["severity"] == severity for gap in gaps)
                    for severity in rules.SEVERITY_ORDER
                },
                "excluded_test_projects": dataset.excluded_test_projects,
                "gaps": gaps,
            }
            gap_report = work / "gaps.json"
            gap_report.write_text(json.dumps(report), encoding="utf-8")
            findings = [
                *rules.read_json(V1_FINDINGS).get("findings", []),
                *standards_findings(view, outputs_dir, gap_report, work / "findings.json"),
            ]
            for path in DEEP_REVIEWS:
                findings.extend(rules.deep_review_findings(path, dataset.output_standard))
            baseline = rules.read_json(BASELINE)
            report["baseline"] = rules.baseline_report(gaps, baseline)
            register = rules.build_register(
                gaps, baseline, {"findings": findings}, standard, dataset, label
            )
        except SystemExit as error:  # the rules stop with a message; keep it
            raise RegisterError(str(error)) from error
    register = json.loads(published(register))
    report = json.loads(published(report))
    # Last, over the masked text: the snapshot masks again on publish and must change nothing.
    # Every project the rules judged. One that has no package here has no open gap; a project that
    # is not named was not judged, and the reader refuses to call it clean.
    excluded = sorted(str(row["key"]) for row in dataset.excluded_test_projects if row.get("key"))
    register["covers"] = {
        "projects": sorted(str(key) for key in dataset.by_key), "excluded": excluded,
    }
    # "The audit ran and found 0" is an answer; an empty list without this marker is not.
    register["audit"] = {"ran": True, "found": len(register["packages"])}
    register["derivation"] = {"inputs": inputs}
    register["derivation"]["content"] = content_digest(register)
    validate(register, identity, "the derived register")
    known = {str(package["key"]) for package in register["packages"]}
    known.update(
        f"{entry['rule']}:{entry['subject']}"
        for entry in baseline.get("entries", [])
        if entry.get("rule") and entry.get("subject")
    )
    for finding in findings:
        owner = finding.get("owner_project") or finding.get("project") or finding.get("scope")
        if finding.get("id") and owner:
            known.add(f"{finding['id']}:{owner}")
    return register, report, known


def write(document: dict[str, Any], *targets: Path) -> None:
    """Write whole files or nothing: a stopped run must not leave half a register."""
    text = json.dumps(document, indent=2, sort_keys=True, ensure_ascii=False) + "\n"
    for target in targets:
        target.parent.mkdir(parents=True, exist_ok=True)
        partial = target.with_name(f".{target.name}.partial")
        partial.write_text(text, encoding="utf-8")
        os.replace(partial, target)


def write_beside(register: dict[str, Any], snapshot: Path) -> None:
    """Install a register in its snapshot; a manifest that lists the file follows its bytes."""
    target = Path(snapshot) / "rework.json"
    write(register, target)
    path = Path(snapshot) / "manifest.json"
    manifest = rules.read_json(path)
    raw = target.read_bytes()
    for entry in manifest.get("files") or []:
        if entry.get("path") == target.name:
            entry.update(sha256=hashlib.sha256(raw).hexdigest(), bytes=len(raw))
            write(manifest, path)


def publish_beside(snapshot: Path) -> None:
    """Derive a fresh live snapshot's register into its own directory, for its readers."""
    register, _, _ = derive(snapshot)
    write_beside(register, snapshot)


def gaps_match(register: dict[str, Any]) -> bool:
    """The gap report beside a kept register is a calculated one of the same snapshot."""
    try:
        report = load(GAP_REPORT)
    except RegisterError:
        return False
    snapshot = report.get("snapshot")
    return isinstance(report.get("gaps"), list) and isinstance(snapshot, dict) and all(
        snapshot.get(name) == register[name] for name in ("git_sha", "generated_at")
    )


def keep_installed() -> str:
    """For the publisher: the bundle's own register stays as it was checked.

    A bundle without one is refused. A register made here would reach the public pack without the
    check, and it would stop every later publish of the same bundle.

    `check-pack-publication.py` counts the register and compares each bundle with the published
    pack. A register that the publisher derived again, because main had other rules or another seed,
    would differ from the bundle's, and the next publish of the same bundle would stop. So the
    register changes with a bundle only. Its gap report is no file of a bundle, so it is derived.
    """
    path = PACK / "rework.json"
    register = for_a_build(load(path), PACK, path)
    if is_not_calculated(register):
        write(gaps_not_calculated(register), GAP_REPORT)
        announce(register, "derive_rework_register")
        what = "a register that is not calculated"
    else:
        if not gaps_match(register):
            try:
                write(derive(PACK)[1], GAP_REPORT)
            except Exception as error:  # the rules stop no publication
                write(gaps_not_calculated(not_calculated(PACK, public_reason(error))), GAP_REPORT)
        what = describe(register)
    write(register, LEDGER)
    return f"kept with its bundle: {what}"


def ensure() -> str:
    """The installed pack carries its own snapshot's register, and the ledger is its copy."""
    try:
        register = read_register(PACK)
        recorded = (register.get("derivation") or {}).get("inputs")
        current = input_digests(PACK, PACK.parent / "docs")
        if recorded != current:
            changed = [name for name in current if (recorded or {}).get(name) != current[name]]
            raise RegisterError(
                f"its inputs changed ({', '.join(changed)})" if recorded
                else "it does not record its inputs"
            )
        if not gaps_match(register):
            raise RegisterError("its gap report is missing or not this snapshot's")
        outcome = "kept"
    except RegisterError as error:
        print(f"derive_rework_register: deriving, because {public_reason(error)}", file=sys.stderr)
        register, report, _ = derive(PACK)
        write(report, GAP_REPORT)
        write_beside(register, PACK)
        outcome = "derived"
    if not (PACK / "rework.json").is_file():
        write_beside(register, PACK)
    write(register, LEDGER)
    return f"{outcome} {describe(register)}"


# An error can carry any text, not only record text: these are masked in a reason beside MASKS.
CREDENTIAL = re.compile(
    r"""(?i)((?:password|passwd|secret|token|api[_-]?key)["']?\s*[:=]\s*)["']?[^\s"',;]+"""
    r"""|\bsk-[a-z0-9_-]{8,}"""
)


def public_reason(error: BaseException) -> str:
    """Why there is no register, safe to publish: masked like the register, or withheld."""
    known = isinstance(error, (RegisterError, SystemExit))
    text = str(error) if known else f"{type(error).__name__}: {error}"
    text = " ".join(text.replace(f"{ROOT}/", "").split()) or type(error).__name__
    text = CREDENTIAL.sub(lambda match: f"{match[1] or ''}[redacted]", text)
    try:
        masked = str(json.loads(published({"reason": text}))["reason"])
        # The start names the step that failed, the end of an output names the error.
        return masked if len(masked) <= 400 else f"{masked[:150]} ... {masked[-245:]}"
    except Exception:
        return (
            "the cause is withheld, because the masks for private values could not be applied to "
            "it; `python3 scripts/derive_rework_register.py --check any` shows it"
        )


def report_only(error: BaseException, args: argparse.Namespace) -> int:
    """No register for this build. Write that, show why, and let the build go on."""
    register = not_calculated(args.snapshot, public_reason(error))
    if args.ensure or args.out.resolve() == (args.snapshot / "rework.json").resolve():
        write_beside(register, args.snapshot)
    else:
        write(register, args.out)
    if args.ensure:
        write(register, LEDGER)
    gaps = GAP_REPORT if args.ensure else args.gaps_out
    if gaps:
        write(gaps_not_calculated(register), gaps)
    announce(register, "derive_rework_register")
    return 0


def too_long(*_: object) -> None:
    raise RegisterError(f"the derivation did not finish in {SECONDS} seconds")


def describe(register: dict[str, Any]) -> str:
    return (
        f"{register['summary']['packages']} package(s) {register['summary'].get('by_severity')} "
        f"for snapshot {register['git_sha'][:10]} of {register['generated_at']}"
    )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--snapshot", type=Path, default=PACK)
    parser.add_argument("--outputs-dir", type=Path, default=None)
    parser.add_argument("--issues", type=Path, default=None,
                        help="a newer issue registry than the one the snapshot embeds")
    parser.add_argument("--gaps-out", type=Path, default=None,
                        help="with --out: also write the gap report the register groups")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--out", type=Path)
    mode.add_argument("--ensure", action="store_true")
    mode.add_argument("--check", metavar="KEY")
    parser.add_argument("--keep", action="store_true",
                        help="with --ensure: a bundle's own register stays, also with other inputs")
    args = parser.parse_args(argv)
    if args.ensure and (args.snapshot != PACK or args.outputs_dir or args.issues):
        parser.error("--ensure works on the installed pack only")
    if not args.check:
        signal.signal(signal.SIGALRM, too_long)
        signal.alarm(SECONDS)
    if args.keep:
        if not args.ensure:
            parser.error("--keep works with --ensure only")
        try:
            print(f"derive_rework_register: {keep_installed()}")
        except RegisterError as error:
            print(
                "derive_rework_register: REFUSED, the bundle has no register of its own "
                f"({public_reason(error)}); push a new bundle with publish-data.sh --data-only",
                file=sys.stderr,
            )
            return 1
        return 0
    try:
        if args.ensure:
            print(f"derive_rework_register: {ensure()}")
            return 0
        register, report, known = derive(args.snapshot, args.outputs_dir, issues=args.issues)
        if args.out:
            if args.out.resolve() == (args.snapshot / "rework.json").resolve():
                write_beside(register, args.snapshot)
            else:
                write(register, args.out)
            if args.gaps_out:
                write(report, args.gaps_out)
            print(f"derive_rework_register: wrote {describe(register)}")
            return 0
    except (Exception, SystemExit) as error:
        signal.alarm(0)
        if not args.check:
            return report_only(error, args)
        if not isinstance(error, RegisterError):
            raise
        print(f"derive_rework_register: {error}", file=sys.stderr)
        return 2
    finally:
        signal.alarm(0)
    if args.check in {package["key"] for package in register["packages"]}:
        print(f"derive_rework_register: {args.check} is still open", file=sys.stderr)
        return 1
    if args.check not in known:
        print(
            f"derive_rework_register: {args.check} matches no package, finding or baseline "
            "entry; an unknown key is not cleared",
            file=sys.stderr,
        )
        return 1
    print(f"derive_rework_register: {args.check} is cleared")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
