#!/usr/bin/env python3
"""scenario_runs — execute a project's declared `@verify` scenarios and write the
`scenario-runs/v1` receipt `scripts/verify-project.py:check_scenario_runs` reads.

Before this producer the verifier read `docs/evidence/rework/<KEY>/scenario-runs.json` while no
producer existed: the three receipts (T2, T13, T16) were hand-written and their commands were
offline anchor checks, not executed tests. This command closes that gap: it takes the manifest's
`[[scenario]]` rows (`acceptance/programme/<KEY>.toml`), executes each scenario's declared
repository command at HEAD, and writes the receipt in the shape the verifier accepts.

    scenario_runs.py --project T0
    scenario_runs.py --project FIXTURE --root /tmp/fixture --scenario SRP.1
    scenario_runs.py --project T0 --issue-body /tmp/issue.md      # Verify: lines as the fallback

Command resolution per `[[scenario]]` row: the row's own `command` field first; when it is absent
and `--issue-body` names the file, the issue body's `Verify:` command for that id (the same
`issue_contract.scenario_verify_commands` binding the DoR gate and the attester use). A command
must be a repository script the verifier can bind: a `bash scripts/ci/tests/<file>.sh [filter]`
harness or a repository script (`python3 -I scripts/...`, `bash scripts/...`, `node
docs/design/scripts/...`). Anything else is refused before a receipt is written.

A scenario passes when its command exits 0 — and, for a harness, when it also printed an `ok:
<id>` line for the scenario's id (the same rule `scenario_attest.run_harness` applies: a harness
that prints `ok:` and then exits non-zero has not proved its scenario). Every run is recorded in
the receipt with its real exit code; a failing scenario is recorded `failed` and the command
exits 1 (the receipt is still written — the failure is evidence, not a reason to hide it).
Refusals (no command, unknown scenario, non-repository command, missing script, stale/missing
snapshot or source sha, escaping receipt path) exit 2 and write nothing.

The receipt binds the tree at HEAD: `scenario_files` carries `sha256:<hex>` for the acceptance
manifest, every script the manifest's `[[check]]`/`[[scenario]]` command rows invoke, every
script the recorded runs invoke — the set `verify-project._scenario_files_problems` requires —
and the helpers of those scripts that `verify-project._bind_scripts` finds: whole paths and
imports at any depth, and script names to depth 2. The verifier requires each of them and checks
the digest of every listed entry, so a change to a bound helper makes the receipt stale.

LIMIT: the receipt does not cover every helper. One that is named only at depth 3 or deeper, and
that did not start while the scenarios ran, is not bound. Each run prints how many there are;
`--list-unbound` prints their names.

While the scenarios run, every repository script that starts is logged (`Trace`). One outside the
bound set is refused, and nothing is written, until a proof script names its whole path. The log
never adds a file to the receipt by itself: the receipt depends on the committed files alone, so a
recording on macOS and one on a Linux runner bind the same files. A log without the scenario
scripts themselves means that the logging does not work here, and is refused too.
`source_sha` is `git rev-parse HEAD` unless `--source-sha` names it. The
`snapshot.git_sha` is the installed design-data manifest's `git_sha`
(`docs/design/data/manifest.json`) unless `--snapshot-sha` names it.

Exit: 0 every selected scenario passed; 1 a scenario failed (receipt written); 2 refused
(nothing written).
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import importlib.util
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import scenario_attest as attest  # noqa: E402 — the strict command parsers and the minimal env

SCHEMA = "scenario-runs/v1"
VERIFY_ID_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._:/-]*$")
GIT_SHA_RE = re.compile(r"^[0-9a-f]{40}$")
KEY_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]*$")
DEFAULT_TIMEOUT = 600
MAX_TIMEOUT = 3600


class Refusal(Exception):
    """A configuration or provenance problem: exit 2, write nothing."""


def _verify_id(value) -> str:
    text = str(value or "").strip().strip("`")
    if re.search(r"^@verify\s*[=:]", text, flags=re.IGNORECASE):
        text = re.split(r"[=:]", text, maxsplit=1)[1].strip()
    return text.strip()


def _manifest_rows(manifest: dict, manifest_relative: str) -> list[dict]:
    """The manifest's `[[scenario]]` rows: id, the row's own command, and any row problem."""
    rows: list[dict] = []
    seen: set[str] = set()
    for index, raw in enumerate(manifest.get("scenario") or [], start=1):
        if not isinstance(raw, dict):
            raise Refusal(f"{manifest_relative}: [[scenario]] row {index} is not a table")
        identifier = _verify_id(
            raw.get("id") or raw.get("verify") or raw.get("tag") or raw.get("key")
        )
        if not identifier:
            raise Refusal(
                f"{manifest_relative}: [[scenario]] row {index} declares no @verify id "
                "(expected `id` or `verify`)"
            )
        if not VERIFY_ID_RE.fullmatch(identifier):
            raise Refusal(
                f"{manifest_relative}: scenario id {identifier!r} is not a valid @verify id"
            )
        if identifier in seen:
            raise Refusal(f"{manifest_relative}: two [[scenario]] rows declare {identifier!r}")
        seen.add(identifier)
        command = raw.get("command")
        rows.append(
            {
                "id": identifier,
                "command": command.strip() if isinstance(command, str) and command.strip() else "",
            }
        )
    return rows


def _issue_commands(path: Path) -> dict[str, str]:
    """The issue body's `@verify` id → `Verify:` command binding (the DoR gate's parser)."""
    import issue_contract  # noqa: PLC0415 — only needed with --issue-body

    try:
        body = path.read_text(encoding="utf-8")
    except OSError as error:
        raise Refusal(f"the issue body {path} is unreadable: {error}") from error
    return issue_contract.scenario_verify_commands(body)


def _command_kind(command: str, root: Path) -> tuple[str, list[str], Path]:
    """('harness'|'script', argv, path) for a repository scenario command, or refuse."""
    argv, path, _name, harness_error = attest._parse_harness(command, root)
    if argv is not None and path is not None:
        if not path.is_file():
            raise Refusal(f"the harness {path.relative_to(root).as_posix()} does not exist at HEAD")
        return "harness", argv, path
    argv, path, rel, script_error = attest._parse_script(command, root)
    if argv is not None and path is not None:
        if not path.is_file():
            raise Refusal(f"the scenario script {rel} does not exist at HEAD")
        return "script", argv, path
    raise Refusal(
        "the command is not a repository scenario command the verifier can bind "
        f"({harness_error}; {script_error})"
    )


def _live_read_opt_in() -> dict[str, str]:
    """The one caller variable a scenario command receives: the operator's live-read opt-in.

    The scenario environment is otherwise minimal, so without this a deliberate
    `CONVEYOR_LIVE_READ=1 scenario_runs.py --project P0` could not record its live scenario.
    `scenario_attest.py`, which CI runs, does not forward it.
    """
    value = os.environ.get("CONVEYOR_LIVE_READ")
    return {"CONVEYOR_LIVE_READ": value} if value else {}


class Trace:
    """The repository scripts that really start while the scenarios run, each with its caller.

    bash reports itself through BASH_ENV, python3 and node through a wrapper first in PATH.
    The log does not cover every way to start a script: it checks the bound set, it does not
    replace it.
    """

    BASH = (
        'if [ -f "$0" ]; then printf \'%s\\t%s\\t%s\\n\' "$PWD" "$0" "${SCENARIO_CALLER:-}" '
        '>>"$SCENARIO_TRACE"; case "$0" in /*) SCENARIO_CALLER="$0" ;; '
        '*) SCENARIO_CALLER="$PWD/$0" ;; esac; export SCENARIO_CALLER; fi\n'
    )

    def __init__(self, root: Path, folder: Path) -> None:
        self.root, self.log = root, folder / "log"
        self.log.touch()
        (folder / "bash-env").write_text(self.BASH, encoding="utf-8")
        shims = folder / "bin"
        shims.mkdir()
        for name in ("python3", "node"):
            real = shutil.which(name)
            if real:
                (shims / name).write_text(
                    "#!/bin/sh\n"
                    'for a in "$@"; do case "$a" in -c|-m|-) break ;; -*) ;; *)\n'
                    'printf \'%s\\t%s\\t%s\\n\' "$PWD" "$a" "${SCENARIO_CALLER:-}" >>"$SCENARIO_TRACE"\n'
                    'case "$a" in /*) SCENARIO_CALLER="$a" ;; *) SCENARIO_CALLER="$PWD/$a" ;; esac\n'
                    "export SCENARIO_CALLER; break ;; esac; done\n"
                    f'exec {shlex.quote(real)} "$@"\n',
                    encoding="utf-8",
                )
                (shims / name).chmod(0o755)
        self.environment = {
            "BASH_ENV": str(folder / "bash-env"),
            "SCENARIO_TRACE": str(self.log),
            "PATH": f"{shims}{os.pathsep}{os.environ.get('PATH', '/usr/bin:/bin')}",
        }

    def _relative(self, folder: str, name: str) -> str:
        """The repository path of a started file, or "" when it is not in the repository."""
        path = Path(folder, name).resolve() if name else self.root
        return (
            path.relative_to(self.root).as_posix()
            if path.is_file() and path.is_relative_to(self.root)
            else ""
        )

    def started(self) -> dict[str, str]:
        """Repository script → a repository shell script that started it, or ""."""
        result: dict[str, str] = {}
        for line in self.log.read_text(encoding="utf-8", errors="replace").splitlines():
            parts = line.split("\t")
            script = self._relative(parts[0], parts[1]) if len(parts) == 3 else ""
            if script:
                caller = self._relative("/", parts[2])
                result[script] = result.get(script) or (
                    caller if caller.endswith((".sh", ".bash")) else ""
                )
        return result


def _run(
    argv: list[str], root: Path, timeout: int, trace: Trace | None = None
) -> tuple[int, str, str]:
    """Run one validated argv bounded from `root`, never through a shell."""
    try:
        proc = subprocess.run(
            list(argv),
            cwd=str(root),
            capture_output=True,
            text=True,
            timeout=timeout,
            check=False,
            env=attest._exec_env(
                {**_live_read_opt_in(), **(trace.environment if trace else {})}
            ),
        )
    except subprocess.TimeoutExpired:
        return 124, "", f"timed out after {timeout}s"
    except (OSError, subprocess.SubprocessError) as error:
        return 127, "", f"could not run: {error}"
    stderr = [line for line in (proc.stderr or "").splitlines() if line.strip()]
    return proc.returncode, proc.stdout or "", stderr[-1] if stderr else ""


def _execute(
    identifier: str, command: str, root: Path, timeout: int, trace: Trace | None = None
) -> dict:
    """Run one scenario's command and return its receipt run row."""
    try:
        kind, argv, _path = _command_kind(command, root)
    except Refusal as refusal:
        raise Refusal(f"scenario {identifier}: {refusal}") from refusal
    code, stdout, note = _run(argv, root, timeout, trace)
    if kind == "harness":
        rows: list[tuple[str, bool, str]] = []
        for line in stdout.splitlines():
            match = attest.ID_LINE_RE.match(line)
            if match:
                rows.append(
                    (match.group("id"), line.lstrip().startswith("ok:"), line.strip())
                )
        hits = [
            (good, text)
            for line_id, good, text in rows
            if attest._harness_id_matches(line_id, identifier)
        ]
        if hits and not any(good for good, _text in hits):
            passed, detail = False, next(text for good, text in hits if not good)
        elif not hits:
            passed, detail = False, (
                f"the harness exited {code} without naming it" + (f": {note}" if note else "")
            )
        elif code != 0:
            passed, detail = False, (
                f"the harness exited {code} after naming it" + (f": {note}" if note else "")
            )
        else:
            passed, detail = True, hits[0][1]
    else:
        passed = code == 0
        detail = "passed (exit 0)" if passed else f"the script exited {code}" + (
            f": {note}" if note else ""
        )
    run = {
        "id": identifier,
        "status": "passed" if passed else "failed",
        "exit": code,
        "command": command,
        "scenario_keys": [identifier],
    }
    if not passed:
        run["detail"] = detail
    return run


def _load_verify_project(root: Path):
    """The verifier module itself: its script-path extractors are the binding's one source.

    `scripts/verify-project.py` is hyphenated (not importable by name), so it is loaded from its
    file the way its own fixture harness loads it.
    """
    source = root / "scripts" / "verify-project.py"
    if not source.is_file():
        raise Refusal(f"the verifier {source} does not exist: cannot derive the scenario_files set")
    spec = importlib.util.spec_from_file_location("verify_project_reader", source)
    if spec is None or spec.loader is None:
        raise Refusal(f"the verifier {source} cannot be loaded")
    module = importlib.util.module_from_spec(spec)
    try:
        spec.loader.exec_module(module)
    except Exception as error:  # noqa: BLE001 — a broken verifier is a refusal, not a traceback
        raise Refusal(f"the verifier {source} failed to load: {error}") from error
    return module


def _digest(path: Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def _scenario_files(
    root: Path,
    manifest: dict,
    manifest_relative: str,
    runs: list[dict],
    started: dict[str, str] | None = None,
) -> dict[str, str]:
    """The HEAD content binding: the manifest, the command scripts and the helpers bound."""
    reader = _load_verify_project(root)
    required = [manifest_relative, *_command_scripts(reader, manifest, runs)]
    files: dict[str, str] = {}
    for relative in required:
        target = (root / relative).resolve()
        try:
            target.relative_to(root)
        except ValueError as error:
            raise Refusal(f"scenario file {relative} escapes the repository root") from error
        if not target.is_file():
            raise Refusal(
                f"required scenario file {relative} does not exist at HEAD "
                "(the verifier refuses a receipt whose scenario_files omits it)"
            )
        files[relative] = _digest(target)
    helpers, unclear, _unbound = reader._bind_scripts(root, required)  # noqa: SLF001
    if unclear:
        raise Refusal("; ".join(unclear))
    for relative in helpers:
        files[relative] = _digest(root / relative)
    if started is not None:
        silent = [
            script
            for run in runs
            for script in reader._command_script_paths(run["command"])  # noqa: SLF001
            if script not in started
        ]
        if silent:
            raise Refusal(f"the log of started scripts lacks {silent[0]}: helpers cannot be checked")
        missed = [
            f"{caller or 'a scenario'} started {relative}"
            for relative, caller in sorted(started.items())
            if relative not in files
        ]
        if missed:
            raise Refusal(
                f"{len(missed)} started script(s) that no scenario script declares: "
                f"{'; '.join(missed)}. Write the whole path of each in the script that starts it "
                "(a dispatch-table row), not a path put together at run time"
            )
    return files


def _command_scripts(reader, manifest: dict, runs: list[dict]) -> list[str]:
    """The scripts that the manifest's command rows and the recorded runs invoke."""
    scripts = [script for script, _source in reader._manifest_command_scripts(manifest)]  # noqa: SLF001
    for run in runs:
        scripts += reader._command_script_paths(run["command"])  # noqa: SLF001
    return list(dict.fromkeys(scripts))


def _unbound_helpers(root: Path, manifest: dict, runs: list[dict]) -> list[str]:
    """Scripts named only at depth 3 or deeper: the receipt does not bind them."""
    reader = _load_verify_project(root)
    return reader._bind_scripts(  # noqa: SLF001
        root, _command_scripts(reader, manifest, runs), deeper=True
    )[2]


def _snapshot_sha(root: Path, override: str | None) -> str:
    if override:
        value = override.strip()
    else:
        manifest = root / "docs" / "design" / "data" / "manifest.json"
        if not manifest.is_file():
            raise Refusal(
                "no design-data manifest at docs/design/data/manifest.json to take the snapshot "
                "git_sha from; pass --snapshot-sha"
            )
        try:
            document = json.loads(manifest.read_text(encoding="utf-8"))
        except (OSError, UnicodeDecodeError, json.JSONDecodeError) as error:
            raise Refusal(f"the design-data manifest is unreadable: {error}") from error
        value = str(document.get("git_sha") or "").strip() if isinstance(document, dict) else ""
    if not GIT_SHA_RE.fullmatch(value):
        raise Refusal(
            f"the snapshot git_sha {value!r} is not a 40-hex commit sha "
            "(pass --snapshot-sha or fix docs/design/data/manifest.json)"
        )
    return value


def _source_sha(root: Path, override: str | None) -> str:
    if override:
        value = override.strip()
    else:
        proc = subprocess.run(
            ["git", "-C", str(root), "rev-parse", "HEAD"],
            capture_output=True,
            text=True,
            check=False,
        )
        if proc.returncode != 0:
            raise Refusal(
                "cannot read HEAD (git rev-parse HEAD failed): pass --source-sha; a receipt "
                "records the 40-hex source commit whose tree ran the scenarios"
            )
        value = (proc.stdout or "").strip()
    if not GIT_SHA_RE.fullmatch(value):
        raise Refusal(f"the source sha {value!r} is not a 40-hex commit sha")
    return value


def _select(rows: list[dict], requested: list[str], manifest_relative: str) -> list[dict]:
    if not requested:
        return rows
    declared = {row["id"]: row for row in rows}
    selected: list[dict] = []
    for raw in requested:
        identifier = _verify_id(raw)
        if identifier not in declared:
            known = ", ".join(row["id"] for row in rows) or "none declared"
            raise Refusal(
                f"scenario {identifier!r} is not declared by {manifest_relative} "
                f"(declared: {known})"
            )
        if declared[identifier] not in selected:
            selected.append(declared[identifier])
    return selected


def produce(args: argparse.Namespace) -> int:
    root = Path(args.root or Path.cwd()).resolve()
    key = (args.project or "").strip()
    if not KEY_RE.fullmatch(key):
        raise Refusal(f"project key {key!r} is not a project key (e.g. T0, FIXTURE)")
    manifest_relative = (
        args.manifest or f"acceptance/programme/{key}.toml"
    ).strip()
    manifest_path = (root / manifest_relative).resolve()
    try:
        manifest_path.relative_to(root)
    except ValueError as error:
        raise Refusal(f"manifest path {manifest_relative} escapes the repository root") from error
    if not manifest_path.is_file():
        raise Refusal(f"the acceptance manifest {manifest_relative} does not exist under {root}")
    try:
        manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
        raise Refusal(f"the acceptance manifest {manifest_relative} is unreadable: {error}") from error

    rows = _manifest_rows(manifest, manifest_relative)
    issue_commands: dict[str, str] = {}
    if args.issue_body:
        issue_commands = _issue_commands(Path(args.issue_body).resolve())
    for row in rows:
        if not row["command"] and row["id"] in issue_commands:
            row["command"] = issue_commands[row["id"]].strip()

    requested: list[str] = []
    for item in args.scenario or []:
        requested.extend(part for part in item.split(",") if part.strip())
    selected = _select(rows, requested, manifest_relative)
    if not selected:
        raise Refusal(
            f"{manifest_relative} declares no [[scenario]] rows: nothing to run "
            "(add a [[scenario]] row per @verify id with its repository `command`)"
        )

    timeout = args.timeout or DEFAULT_TIMEOUT
    if timeout < 1 or timeout > MAX_TIMEOUT:
        raise Refusal(f"timeout {timeout}s is outside 1..={MAX_TIMEOUT}s")

    runs: list[dict] = []
    with tempfile.TemporaryDirectory(prefix="scenario-trace-") as folder:
        trace = Trace(root, Path(folder))
        for row in selected:
            identifier = row["id"]
            if not row["command"]:
                raise Refusal(
                    f"scenario {identifier} in {manifest_relative} declares no command: add "
                    '`command = "..."` to its [[scenario]] row or pass --issue-body with a '
                    "`Verify:` line for it"
                )
            try:
                runs.append(_execute(identifier, row["command"], root, timeout, trace))
            except Refusal as refusal:
                raise Refusal(f"{refusal} (scenario {identifier}, {manifest_relative})") from refusal
        started = trace.started()

    snapshot_sha = _snapshot_sha(root, args.snapshot_sha)
    source_sha = _source_sha(root, args.source_sha)
    scenario_files = _scenario_files(root, manifest, manifest_relative, runs, started)

    receipt_relative = (
        args.receipt or f"docs/evidence/rework/{key}/scenario-runs.json"
    ).strip()
    receipt_path = Path(receipt_relative)
    if receipt_path.is_absolute() or ".." in receipt_path.parts:
        raise Refusal(f"receipt path {receipt_relative} must be tree-relative")
    receipt_path = (root / receipt_path).resolve()
    try:
        receipt_path.relative_to(root)
    except ValueError as error:
        raise Refusal(f"receipt path {receipt_relative} escapes the repository root") from error

    document = {
        "schema": SCHEMA,
        "project": key,
        "snapshot": {"git_sha": snapshot_sha},
        "runs": runs,
        "recorded_at": datetime.datetime.now(datetime.timezone.utc).strftime(
            "%Y-%m-%dT%H:%M:%SZ"
        ),
        "source_sha": source_sha,
        "scenario_files": scenario_files,
    }
    text = json.dumps(document, indent=2) + "\n"
    unbound = [f for f in _unbound_helpers(root, manifest, runs) if f not in scenario_files]
    if args.dry_run:
        sys.stdout.write(text)
    else:
        receipt_path.parent.mkdir(parents=True, exist_ok=True)
        tmp = receipt_path.with_name(receipt_path.name + f".tmp.{os.getpid()}")
        tmp.write_text(text, encoding="utf-8")
        os.replace(tmp, receipt_path)
        print(f"scenario_runs: wrote {receipt_path.relative_to(root).as_posix()}")
    passed = [run for run in runs if run["status"] == "passed"]
    failed = [run for run in runs if run["status"] != "passed"]
    print(
        f"scenario_runs: {len(passed)} passed, {len(failed)} failed of {len(runs)} "
        f"scenario(s) at source {source_sha[:12]} for {key}",
        file=sys.stderr if args.dry_run else sys.stdout,
    )
    print(
        f"scenario_runs: {len(scenario_files)} files bound; NOT bound: {len(unbound)} helper "
        "script(s) named only at depth 3 or deeper that did not start"
        + ("" if args.list_unbound or not unbound else " (names: --list-unbound)"),
        file=sys.stderr if args.dry_run else sys.stdout,
    )
    if args.list_unbound:
        for name in unbound:
            print(f"scenario_runs: not bound: {name}", file=sys.stderr if args.dry_run else sys.stdout)
    for run in failed:
        print(
            f"scenario_runs: FAILED {run['id']} (exit {run['exit']}): "
            f"{run.get('detail', '')}",
            file=sys.stderr,
        )
    return 0 if not failed else 1


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="scenario_runs.py",
        description=(
            "Execute a project's declared @verify scenarios at HEAD and write the "
            "scenario-runs/v1 receipt verify-project.py:check_scenario_runs reads."
        ),
    )
    parser.add_argument("--project", required=True, help="project key (e.g. T0, FIXTURE)")
    parser.add_argument("--root", default=None, help="repository root (default: cwd)")
    parser.add_argument(
        "--manifest",
        default=None,
        help="acceptance manifest, tree-relative (default: acceptance/programme/<KEY>.toml)",
    )
    parser.add_argument(
        "--receipt",
        default=None,
        help="receipt path, tree-relative (default: docs/evidence/rework/<KEY>/scenario-runs.json)",
    )
    parser.add_argument(
        "--scenario",
        action="append",
        default=None,
        metavar="ID[,ID]",
        help="run only these @verify ids (repeatable; default: every declared [[scenario]])",
    )
    parser.add_argument(
        "--issue-body",
        default=None,
        help="issue body file: its `Verify:` lines supply a scenario's command when the row has none",
    )
    parser.add_argument(
        "--snapshot-sha",
        default=None,
        help="design-data snapshot git_sha (default: docs/design/data/manifest.json git_sha)",
    )
    parser.add_argument(
        "--source-sha",
        default=None,
        help="40-hex source commit sha (default: git rev-parse HEAD)",
    )
    parser.add_argument(
        "--timeout",
        type=int,
        default=DEFAULT_TIMEOUT,
        help=f"per-scenario timeout in seconds (default {DEFAULT_TIMEOUT}, max {MAX_TIMEOUT})",
    )
    parser.add_argument(
        "--list-unbound",
        action="store_true",
        help="also print the names of the helpers the receipt does not bind",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="print the receipt to stdout and write nothing",
    )
    args = parser.parse_args(argv)
    try:
        return produce(args)
    except Refusal as refusal:
        print(f"scenario_runs: refused: {refusal}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
