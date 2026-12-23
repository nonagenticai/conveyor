#!/usr/bin/env bash
# #3332 — offline wiring checks for the CI cost changes:
#   * the design pack is built once in design-pack-build and consumed by design-data /
#     design-surfaces through the `design-pack` artifact + DESIGN_PACK_PREBUILT=1;
#   * the pinned cargo-nextest tarball is downloaded once by checks-build and downloaded by
#     each shard as the `nextest-bin` artifact, with checksum verification kept on both sides;
#   * proof.yml carries the pinned rust-cache before its first cargo step.
#
# @verify=GATEFIX.13.1 design pack built once and consumed via artifact, nextest downloaded once, proof rust-cache precedes cargo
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


build = job_block("design-pack-build")
data = job_block("design-data")
surfaces = job_block("design-surfaces")
checks_build = job_block("checks-build")
shard = job_block("checks-shard")

# ── 1. design pack built once ─────────────────────────────────────────────────────────────────
check("source scripts/ci/design-pack.sh; build_pack" in active(build),
      "design-pack-build does not call design-pack.sh's build_pack")
check("actions/upload-artifact@" in active(build) and "name: design-pack" in active(build),
      "design-pack-build does not upload the design-pack artifact")
check('PACK_DATA_PIN: "1"' in active(build),
      "design-pack-build is not in pin mode (#3463)")
check(
    "needs.classify.outputs.design_needed" in build and "needs.classify.outputs.merge_proven" in build,
    "design-pack-build lost the design_needed/merge_proven skip gate",
)
for name, block in (("design-data", data), ("design-surfaces", surfaces)):
    check("needs: [classify, design-pack-build]" in block,
          f"{name} does not depend on design-pack-build")
    check("actions/download-artifact@" in active(block) and "name: design-pack" in active(block),
          f"{name} does not download the design-pack artifact")
    check('DESIGN_PACK_PREBUILT: "1"' in active(block),
          f"{name} does not set DESIGN_PACK_PREBUILT=1")
    check("install-tool.sh pandoc" not in active(block),
          f"{name} still installs pandoc")
    check("PACK_DATA_PIN" not in active(block) and "PACK_BASE_SHA" not in active(block),
          f"{name} still carries pin-build environment")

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
print("ok: #3332 design-pack build-once, nextest artifact and proof rust-cache wiring")
print("ok: GATEFIX.13.1 design pack built once and consumed via artifact, nextest downloaded once, proof rust-cache precedes cargo")
PY
