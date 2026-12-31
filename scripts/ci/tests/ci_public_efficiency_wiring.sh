#!/usr/bin/env bash
# #3332 — offline wiring checks for the CI cost changes:
#   * the PR-path design-pack jobs (design-precheck/design-pack-build/design-data/design-pack)
#     are absent after conveyor#4578; the pack is still materialised by build_pack in the
#     image/release path (scripts/ci/design-pack.sh);
#   * the pinned cargo-nextest tarball is downloaded once by checks-build and downloaded by
#     each shard as the `nextest-bin` artifact, with checksum verification kept on both sides;
#   * proof.yml carries the pinned rust-cache before its first cargo step.
#
# @verify=GATEFIX.13.1 design-pack PR jobs absent, nextest downloaded once, proof rust-cache precedes cargo
#
# Reads the workflow files only; no network, no compilation, seconds.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

for arg in "$@"; do
  case "$arg" in
    GATEFIX.13.1) ;;
    *) echo "ci_public_efficiency_wiring: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

WF=.github/workflows/ci-public.yml
PROOF=.github/workflows/proof.yml

python3 -I - "$WF" "$PROOF" <<'PY'
import re
import sys
from pathlib import Path

wf_path, proof_path = sys.argv[1], sys.argv[2]
wf = Path(wf_path).read_text(encoding="utf-8")
lines = wf.splitlines()
proof = Path(proof_path).read_text(encoding="utf-8")


def job_block(name: str) -> str:
    start = next((i for i, line in enumerate(lines) if line.rstrip() == f"  {name}:"), None)
    if start is None:
        raise SystemExit(f"FAIL: no {name} job")
    end = next(
        (
            i
            for i in range(start + 1, len(lines))
            if re.match(r"^  \S", lines[i]) and not lines[i].startswith("    ")
        ),
        len(lines),
    )
    return "\n".join(lines[start:end])


def active(block: str) -> str:
    return "\n".join(line for line in block.splitlines() if not line.lstrip().startswith("#"))


problems: list[str] = []


def check(condition: bool, message: str) -> None:
    if not condition:
        problems.append(message)


checks_build = job_block("checks-build")
shard = job_block("checks-shard")

# ── 1. the PR-path design-pack jobs are gone; build_pack remains the one materialisation ──────
for name in ("design-precheck", "design-pack-build", "design-data", "design-pack"):
    try:
        job_block(name)
    except SystemExit:
        continue
    problems.append(f"ci-public.yml still defines the removed design job {name}")
pack_script = Path("scripts/ci/design-pack.sh").read_text(encoding="utf-8")
check("build_pack() {" in pack_script, "design-pack.sh lost build_pack()")
check("CORE=(" in pack_script and "--core)" in pack_script, "design-pack.sh lacks the CORE list/--core mode")

# ── 2. nextest tarball downloaded once, consumed by the shards ────────────────────────────────
SHA = "b0959bc64232974224cf9fb22c915845398c0e8668fa7831eb5b43fb1eef781f"
TARBALL = "cargo-nextest-0.9.150-x86_64-unknown-linux-gnu.tar.gz"
check("nextest-bin" in active(checks_build) and "actions/upload-artifact@" in active(checks_build),
      "checks-build does not upload the nextest-bin artifact")
check("github.com/nextest-rs/nextest/releases" in active(checks_build) and SHA in active(checks_build),
      "checks-build lost its pinned nextest download or checksum")
check("actions/download-artifact@" in active(shard) and "nextest-bin" in active(shard),
      "checks-shard does not download the nextest-bin artifact")
check("nextest-rs/nextest/releases" not in active(shard),
      "checks-shard still downloads nextest from the upstream release")
check(TARBALL in active(shard) and SHA in active(shard),
      "checks-shard lost its pinned nextest checksum verification")

# ── 3. proof.yml rust-cache ───────────────────────────────────────────────────────────────────
PINNED = "Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0"
check(PINNED in proof, "proof.yml lacks the pinned rust-cache action")
proof_active = active(proof)
cache_at = proof_active.find(PINNED)
first_cargo = proof_active.find("run: cargo ")
check(cache_at != -1 and first_cargo != -1 and cache_at < first_cargo,
      "proof.yml rust-cache does not precede the first cargo step")

if problems:
    for problem in problems:
        print("FAIL:", problem)
    raise SystemExit(1)
print("ok: #3332 design jobs absent, nextest artifact and proof rust-cache wiring")
print("ok: GATEFIX.13.1 design-pack PR jobs absent, nextest downloaded once, proof rust-cache precedes cargo")
PY
