#!/usr/bin/env python3
"""Fixtures for scripts/ci/rust_inputs.py and the `classify` block that uses it (#4588).

The classify step is taken from ci-public.yml and run as it is, in a throwaway repository, once as
a pull request and once as a merge group. The jobs that compile are found by the command they run,
never by job name, so the fixture holds before and after `checks-fast` is split.

`CI_WORKFLOW=<file>` runs the same fixtures against another copy of the workflow.

@verify=rust-compiled-inputs.1
"""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SCRIPT = ROOT / "scripts/ci/rust_inputs.py"
WORKFLOW = Path(os.environ.get("CI_WORKFLOW", ROOT / ".github/workflows/ci-public.yml"))
COMPILES = re.compile(r"cargo clippy|nextest archive|nextest run|cargo test --doc|served-spec-lock\.sh --binary")
SOURCE = {
    "Cargo.toml": '[workspace]\nmembers = ["crates/*"]\n',
    "crates/a/Cargo.toml": '[package]\nname = "a"\n',
    "crates/a/build.rs": 'fn main() { println!("cargo::rerun-if-changed=../../docs/table.json"); }\n',
    "crates/a/src/lib.rs": '// include_str!("../../../docs/commented.md")\n'
    'const P: &str = include_str!("prompts/agent.md");\n'
    'const S: &str = include_str!(\n    "../../../seed/programme.json"\n);\n'
    'const D: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/data.json"));\n',
    "crates/a/src/prompts/agent.md": "prompt\n",
    "seed/programme.json": "{}\n",
    "docs/data.json": "{}\n",
    "docs/table.json": "{}\n",
    "docs/commented.md": "x\n",
    "docs/plain.md": "x\n",
    "crates/a/src/plain.rs": "pub fn plain() -> u8 {\n    7\n}\n",
    "docs/evidence/claims.json": "{}\n",
}
GATE_SCRIPTS = ("gate-affected.sh", "preflight_verdict.py", "gate-stamp.sh", "pr_admission.py")
failures: list[str] = []


def check(name: str, ok: bool, detail: object = "") -> None:
    print(f"{'PASS' if ok else 'FAIL'}: {name}" + ("" if ok else f" — {detail}"))
    if not ok:
        failures.append(name)


def jobs() -> dict[str, str]:
    text = WORKFLOW.read_text(encoding="utf-8").split("\njobs:\n", 1)[1]
    parts = re.split(r"(?m)^  ([\w-]+):\n", text)
    return dict(zip(parts[1::2], parts[2::2]))


def step_script(job: str, marker: str) -> str:
    """The `run: |` body that contains `marker`."""
    lines = job.split("\n")
    for index, line in enumerate(lines):
        opened = re.match(r"( *)run: \|\s*$", line)
        if not opened:
            continue
        indent = len(opened.group(1))
        body = []
        for row in lines[index + 1:]:
            if row.strip() and len(row) - len(row.lstrip()) <= indent:
                break
            body.append(row[indent + 2:])
        if marker in "\n".join(body):
            return "\n".join(body)
    raise SystemExit(f"rust_inputs fixture: no step contains {marker!r}")


def git(repo: Path, *args: str) -> str:
    identity = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false",
                "-c", "core.hooksPath=/dev/null"]
    return subprocess.run(["git", "-C", str(repo), *identity, *args],
                          check=True, capture_output=True, text=True).stdout.strip()


def make_repo(base: Path) -> Path:
    repo = base / "repo"
    repo.mkdir()
    for name, text in SOURCE.items():
        (repo / name).parent.mkdir(parents=True, exist_ok=True)
        (repo / name).write_text(text, encoding="utf-8")
    shutil.copytree(ROOT / "scripts/ci", repo / "scripts/ci",
                    ignore=shutil.ignore_patterns("tests", "__pycache__"))
    git(repo, "init", "-q", "-b", "main")
    git(repo, "config", "diff.renames", "true")  # git's default, whatever the host's config says
    git(repo, "add", "-A")
    git(repo, "commit", "-qm", "base")
    git(repo, "update-ref", "refs/remotes/origin/main", "HEAD")
    return repo


def classify(repo: Path, script: str, event: str, edit) -> dict[str, str]:
    git(repo, "checkout", "-q", "-B", "work", "origin/main")
    edit(repo)
    git(repo, "add", "-A")
    git(repo, "commit", "-qm", "change")
    base, head = git(repo, "rev-parse", "origin/main"), git(repo, "rev-parse", "HEAD")
    output = repo.parent / "output"
    output.write_text("", encoding="utf-8")
    env = {**os.environ, "GITHUB_OUTPUT": str(output), "EVENT_NAME": event, "EVENT_ACTION": "opened",
           "PR_BASE": base, "PR_HEAD": head, "PUSH_BEFORE": base, "PUSH_HEAD": head, "MQ_BASE": base,
           "MQ_BASE_REF": "refs/heads/main", "MQ_HEAD": head, "PYTHONDONTWRITEBYTECODE": "1"}
    done = subprocess.run(["bash", "-c", script], cwd=repo, env=env, capture_output=True, text=True, check=False)
    if done.returncode != 0:
        return {"error": done.stderr[-400:]}
    rows = output.read_text(encoding="utf-8").splitlines()
    return dict(row.split("=", 1) for row in rows if "=" in row)


def write(*names: str):
    def edit(repo: Path) -> None:
        for name in names:
            (repo / name).write_text('{"changed": 1}\n', encoding="utf-8")
    return edit


def move_prompt(repo: Path) -> None:
    git(repo, "mv", "crates/a/src/prompts/agent.md", "docs/moved.md")


def move_source(repo: Path) -> None:
    git(repo, "mv", "crates/a/src/plain.rs", "docs/plain.rs")


def move_evidence(repo: Path) -> None:
    git(repo, "mv", "docs/evidence/claims.json", "docs/evidence/moved.json")


def flags(got: dict[str, str]) -> tuple[str | None, str | None]:
    return got.get("docs_only"), got.get("generated_only")


def classification(repo: Path) -> None:
    script = step_script(jobs()["classify"], "docs_only=false")
    prompt = "crates/a/src/prompts/agent.md"
    # name, edit, (docs_only, generated_only)
    cases = [
        ("a prompt compiled into src", write(prompt), ("false", "false")),
        ("a compiled prompt moved into docs/", move_prompt, ("false", "false")),
        ("a Rust file moved into docs/", move_source, ("false", "false")),
        ("a generated file moved", move_evidence, ("true", "false")),
        ("seed/programme.json", write("seed/programme.json"), ("false", "false")),
        ("a manifest-relative docs input", write("docs/data.json"), ("false", "false")),
        ("a build script's docs input", write("docs/table.json"), ("false", "false")),
        ("plain docs mixed with one input", write("docs/plain.md", "docs/data.json"), ("false", "false")),
        ("a pure docs change", write("docs/plain.md"), ("true", "false")),
        ("a docs file named only in a comment", write("docs/commented.md"), ("true", "false")),
        ("the registry refresh's evidence", write("docs/evidence/claims.json"), ("true", "true")),
    ]
    # The gate's own scripts, each alone, keep the job that runs gate_affected_scope.sh.
    cases += [(name, write(f"scripts/ci/{name}"), ("false", "false")) for name in GATE_SCRIPTS]
    good = git(repo, "rev-parse", "origin/main")
    for event in ("pull_request", "merge_group"):
        for name, edit, expected in cases:
            got = classify(repo, script, event, edit)
            check(f"{event}: {name} -> docs_only={expected[0]} generated_only={expected[1]}",
                  flags(got) == expected, got)
            if event == "merge_group":
                plan = "docs-only" if expected[0] == "true" else "full"
                check(f"merge_group: {name} -> shard plan {plan}", got.get("shard_plan") == plan, got)
        # A script that cannot answer must cost the fast path, never grant it.
        git(repo, "checkout", "-q", "-B", "broken", good)
        (repo / "scripts/ci/rust_inputs.py").write_text("raise SystemExit(2)\n", encoding="utf-8")
        git(repo, "commit", "-qam", "broken")
        git(repo, "update-ref", "refs/remotes/origin/main", "HEAD")
        got = classify(repo, script, event, write("docs/plain.md"))
        check(f"{event}: a script failure loses the fast path", flags(got) == ("false", "false"), got)
        git(repo, "update-ref", "refs/remotes/origin/main", good)
    # Without the block the same prompt change is skipped, so the cases above can fail.
    mutant = script.replace('if [ "$rust_input" != "false" ]; then', "if false; then")
    got = classify(repo, mutant, "pull_request", write(prompt))
    check("mutation control: without the block the prompt is docs-only",
          mutant != script and got.get("docs_only") == "true", got)
    mutant = script.replace("git diff --name-only --no-renames", "git diff --name-only")
    got = classify(repo, mutant, "pull_request", move_source)
    check("mutation control: with only the new path of a move, the Rust file is docs-only",
          mutant != script and got.get("docs_only") == "true", got)
    # A short-circuited call gives no answer, so the pure docs case above would lose the fast path.
    call = "$(python3 scripts/ci/rust_inputs.py"
    mutant = script.replace(call, call.replace("$(", "$(true || "))
    got = classify(repo, mutant, "pull_request", write("docs/plain.md"))
    check("mutation control: a short-circuited script turns the pure docs case red",
          mutant != script and flags(got) == ("false", "false"), got)


def runs(job: str, event: str, docs: str, generated: str) -> bool:
    """The job's own `if:`, evaluated for one event with every needed job green."""
    expression = re.search(r"(?m)^    if: \$\{\{ (.*) \}\}$", job)
    if not expression:
        return True
    text = re.sub(r"!(?!=)", " not ", expression.group(1).replace("&&", " and ").replace("||", " or "))
    values = {"docs_only": docs, "generated_only": generated, "static_only": "false",
              "merge_proven": "false"}
    text = re.sub(r"needs\.classify\.outputs\.(\w+)", lambda match: repr(values[match.group(1)]), text)
    text = re.sub(r"needs\.[\w-]+\.result", "'success'", text)
    for name, value in (("always()", "True"), ("github.event.repository.private", "False"),
                        ("github.event_name", repr(event)), ("github.event.action", "'opened'"),
                        ("github.ref", "'refs/heads/x'")):
        text = text.replace(name, value)
    return bool(eval(text, {"__builtins__": {}}))  # our own workflow's expression


def verdict(found: list[str]) -> None:
    job = jobs()["checks"]
    script = step_script(job, "docs-only PR: the code gates were skipped")
    names = dict(re.findall(r"(\w+): \$\{\{ needs\.([\w-]+)\.result \}\}", job))

    def checks(event: str, skipped: str | None) -> int:
        env = {**os.environ, **{key: "success" for key in names}, "DOCS_ONLY": "false",
               "GENERATED_ONLY": "false", "MERGE_PROVEN": "false", "EVENT_NAME": event,
               "SHARD_PLAN": "full", "SHARD_OF": "8"}
        env.update({key: "skipped" for key, needed in names.items() if needed == skipped})
        return subprocess.run(["bash", "-c", script], env=env, capture_output=True, check=False).returncode

    for event in ("pull_request", "merge_group"):
        check(f"{event}: `checks` passes when every job passed", checks(event, None) == 0)
    for name in found:
        check(f"`checks` reads {name}", name in names.values(), sorted(names.values()))
        # On the queue the shards are read by checks-merge, whose own success `checks` requires.
        if name != "checks-shard":
            check(f"merge_group: {name} skipped with both flags off is red", checks("merge_group", name) != 0)
        # `checks-fast` is a required context itself, and `checks` accepts its skip on a PR.
        if name != "checks-fast":
            check(f"pull_request: {name} skipped with both flags off is red", checks("pull_request", name) != 0)


def main() -> int:
    code = {name: re.sub(r"(?m)^\s*(?:#|- name:).*$", "", body) for name, body in jobs().items()}
    # checks-build-cache only warms the cache on a push to main.
    found = [name for name, body in code.items() if COMPILES.search(body) and name != "checks-build-cache"]
    commands = {match for name in found for match in COMPILES.findall(code[name])}
    check("the jobs found cover clippy, the archive, the shards, doctests and the lock",
          len(commands) == 5, (found, commands))
    for name in found:
        for event in ("pull_request", "merge_group"):
            check(f"{event}: {name} runs with both flags off", runs(code[name], event, "false", "false"))
            check(f"{event}: {name} skips a pure docs diff", not runs(code[name], event, "true", "false"))
    verdict(found)
    # The fixture that runs the gate end to end is called by a job, not through a script's list. The
    # classification cases below show that a change to any one gate script keeps that job.
    wired = [name for name, body in code.items()
             if re.search(r"(?m)^\s+(?:run: )?bash scripts/ci/tests/gate_affected_scope\.sh$", body)]
    check("one job runs gate_affected_scope.sh directly", len(wired) == 1, wired)
    for name in wired:
        step = next(part for part in re.split(r"(?m)^      - ", jobs()[name])
                    if "bash scripts/ci/tests/gate_affected_scope.sh" in part)
        check("its step has no condition of its own", not re.search(r"(?m)^        if:", step), step)
        check("`checks` reads that job", re.search(rf"needs\.{name}\.result", jobs()["checks"]) is not None)
        for event in ("pull_request", "merge_group"):
            check(f"{event}: {name} runs for a gate script", runs(code[name], event, "false", "false"))

    def script(root: Path) -> subprocess.CompletedProcess:
        return subprocess.run([sys.executable, str(SCRIPT), "--check", "--root", str(root)],
                              capture_output=True, text=True, check=False)

    real = script(ROOT)
    check("every include form in this tree is resolved", real.returncode == 0, real.stderr)
    with tempfile.TemporaryDirectory(prefix="rust-inputs.") as folder:
        repo = make_repo(Path(folder))
        classification(repo)
        (repo / "crates/a/src/lib.rs").write_text(
            "macro_rules! m { ($p:expr) => { include_str!($p) } }\n", encoding="utf-8")
        odd = script(repo)
        check("an include whose path is not a literal is refused", odd.returncode == 2, odd.stderr)
    print(f"rust_inputs: {f'{len(failures)} FAILED' if failures else 'all passed'}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
