#!/usr/bin/env bash
# Pins the compile-once archive contract that replaced the package-partitioned shard build
# (#2546/#2635 retired by #1893).
#
# Measured 2026-12-14, run 49219288642: every `checks-shard` job compiled the whole workspace
# (~844 test executables, ~117 GB into `target`). #2546 via #2635 split whole packages and
# targets across four shards; #1893 replaces that with one `checks-build` archive compile fanned
# out to eight shards, each consuming the archive with its runtime-balanced shard-plan filter
# list (#3374). No shard invokes `scripts/ci/shard_packages.py`, selects packages, compiles the
# workspace, or falls back to `--partition count:N/8`.
#
# Offline and seconds: the workflow file is parsed directly, no network, no compilation.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WORKFLOW=.github/workflows/ci-public.yml

python3 - "$WORKFLOW" <<'PY'
import re
import sys
from pathlib import Path


def fail(message: str) -> "NoReturn":
    print(f"FAIL: {message}", file=sys.stderr)
    raise SystemExit(1)


workflow = Path(sys.argv[1]).read_text(encoding="utf-8")
lines = workflow.splitlines()


def job_block(name: str) -> list[str]:
    starts = [i for i, line in enumerate(lines) if line.rstrip() == f"  {name}:"]
    if len(starts) != 1:
        fail(f"expected one `{name}:` job, found {len(starts)}")
    start = starts[0]
    end = next(
        (
            i
            for i in range(start + 1, len(lines))
            if re.match(r"^  \S", lines[i]) and not lines[i].startswith("    ")
        ),
        len(lines),
    )
    return lines[start:end]


def active(block: list[str]) -> str:
    return "\n".join(line for line in block if not line.lstrip().startswith("#"))


build = active(job_block("checks-build"))
shard = active(job_block("checks-shard"))
doc = active(job_block("checks-doc"))
shard_exec = "\n".join(
    line for line in shard.splitlines() if not line.strip().startswith("- name:")
)


def gaps(build_text: str, shard_text: str, shard_exec_text: str, doc_text: str,
         workflow_text: str) -> list[str]:
    out: list[str] = []
    if "shard_packages.py" in workflow_text or "shard_packages" in workflow_text:
        out.append("the workflow still invokes the retired package-partitioned shard splitter")
    if "nextest archive --locked --profile ci" not in build_text:
        out.append("checks-build does not run `cargo nextest archive --locked --profile ci`")
    if "--archive-file nextest-archive.tar.zst" not in build_text:
        out.append("checks-build does not write the nextest archive")
    if "name: nextest-archive" not in build_text or "retention-days: 1" not in build_text:
        out.append("checks-build does not upload the archive once with one-day retention")
    if "actions/download-artifact@" not in shard_text or "name: nextest-archive" not in shard_text:
        out.append("checks-shard does not download the nextest archive")
    if "--archive-file" not in shard_text:
        out.append("checks-shard does not run nextest against the archive")
    if 'mkdir -p "$RUNNER_TEMP/nextest-archive-extract"' not in shard_text:
        out.append("checks-shard does not create its archive extraction directory")
    if 'ln -s "$RUNNER_TEMP/nextest-archive-extract/target" "$GITHUB_WORKSPACE/target"' not in shard_text:
        out.append("checks-shard does not link the workspace target to the extracted target")
    if "scripts/ci/shard_plan.py" not in build_text or "name: shard-plan" not in build_text:
        out.append("checks-build does not generate and upload the balanced shard plan")
    if "name: shard-plan" not in shard_text:
        out.append("checks-shard does not download the balanced shard plan")
    if "scripts/ci/shard_plan.py --plan" not in shard_text:
        out.append("checks-shard does not consume the balanced shard plan")
    if '-E "$filter_expr"' not in shard_text:
        out.append("checks-shard does not pass its balanced filter list to nextest")
    if "count:${SHARD}" in shard_text or "count:N/8" in shard_text or any(
        "--partition" in line and "shard_s3_profile.py" not in line
        for line in shard_text.splitlines()
    ):
        out.append("checks-shard still falls back to a count partition")
    if "shard_packages" in shard_text or "--packages" in shard_text:
        out.append("checks-shard still generates package-partitioned arguments")
    if re.search(r"\bcargo\s+(?:build|test|nextest|clippy|fmt|audit|run)\b", shard_exec_text):
        out.append("checks-shard still invokes a compiling cargo command")
    if "nextest archive" in shard_exec_text or "--locked" in shard_exec_text:
        out.append("checks-shard still runs a cargo compile/archive step")
    if "--doc" in shard_text:
        out.append("checks-shard still carries a doctest step")
    if "cargo test --doc --locked" not in doc_text:
        out.append("checks-doc does not run `cargo test --doc --locked`")
    return out


problems = gaps(build, shard, shard_exec, doc, workflow)
if problems:
    for problem in problems:
        print(f"FAIL: {problem}", file=sys.stderr)
    raise SystemExit(1)
print("ok: the workflow compiles once into an archive and eight shards consume it with the balanced shard plan")
print("ok: no job invokes scripts/ci/shard_packages.py, compiles in a shard, keeps a shard doctest, or falls back to count:N/8")


# Mutation controls: each mutant removes exactly what one case asserts.
mutants = {
    "the retired package splitter restored": workflow.replace(
        "bash scripts/ci/tests/ci_shard_contract.sh",
        "python3 scripts/ci/shard_packages.py --shard 1 --of 4",
    ),
    "the archive build removed": workflow.replace(
        "nextest archive --locked", "nextest list"
    ),
    "the archive download removed": workflow.replace(
        "name: nextest-archive\n          path: ${{ runner.temp }}",
        "name: other-archive\n          path: ${{ runner.temp }}",
    ),
    "count:N/8 fallback restored": workflow.replace(
        '            -E "$filter_expr" \\\n',
        '            -E "$filter_expr" \\\n            --partition "count:${SHARD}/8" \\\n',
        1,
    ),
    "balanced shard plan download removed": workflow.replace(
        "      - name: download the runtime-balanced shard plan\n"
        "        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2\n"
        "        with:\n"
        "          name: shard-plan\n",
        "      - name: skipped download\n",
        1,
    ),
    "a shard compile restored": workflow.replace(
        '"$RUNNER_TEMP/cargo-nextest" nextest run --profile ci',
        '"$RUNNER_TEMP/cargo-nextest" nextest run --profile ci --locked && cargo build --locked',
    ),
    "a shard doctest restored": workflow.replace(
        "      - name: upload this shard's JUnit results",
        "      - name: cargo test --doc\n        run: cargo test --doc --locked\n\n"
        "      - name: upload this shard's JUnit results",
        1,
    ),
    "the archive extraction directory removed": workflow.replace(
        '          mkdir -p "$RUNNER_TEMP/nextest-archive-extract"\n', ""
    ),
    "the compile-time target link removed": workflow.replace(
        '          ln -s "$RUNNER_TEMP/nextest-archive-extract/target" "$GITHUB_WORKSPACE/target"\n',
        "",
    ),
}
for name, mutant in mutants.items():
    if mutant == workflow:
        fail(f"mutation anchor missing: {name}")
    mutated_lines = mutant.splitlines()

    def mutated_job(job: str) -> str:
        starts = [i for i, line in enumerate(mutated_lines) if line.rstrip() == f"  {job}:"]
        start = starts[0]
        end = next(
            (
                i
                for i in range(start + 1, len(mutated_lines))
                if re.match(r"^  \S", mutated_lines[i])
                and not mutated_lines[i].startswith("    ")
            ),
            len(mutated_lines),
        )
        return active(mutated_lines[start:end])

    mb = mutated_job("checks-build")
    ms = mutated_job("checks-shard")
    md = mutated_job("checks-doc")
    m_exec = "\n".join(
        line for line in ms.splitlines() if not line.strip().startswith("- name:")
    )
    if not gaps(mb, ms, m_exec, md, mutant):
        fail(f"mutation control was not refused: {name}")
print("ok: every mutation control refuses the removed assertion")
PY
