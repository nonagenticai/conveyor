#!/usr/bin/env bash
# @verify=CSURF.4 — the coding-surface Lean obligation exists, is generated and is proved.
# @verify=CODPROOF.LEAN — the extraction and generated proof artefacts contain all 29 actions.
#
# The full `lake build` + axiom check run in `.github/workflows/proof.yml` (paths: proof/**,
# crates/proof-core/**) and locally through `bash proof/scripts/check.sh`. This bounded gate
# checks the proof artefacts committed at the head are complete and in lockstep.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 -I - <<'PY'
import re
from pathlib import Path

root = Path(".")
feature = (root / "proof/features/coding-surface.feature").read_text()
assert "@verify=CODING-SURFACE" in feature, "feature lacks @verify=CODING-SURFACE"
for step in (
    "CodingAction extracted by Aeneas from crates/proof-core",
    "the generated statement quantifies over every action",
    "every action's method equals the documented method table",
    "every action's path equals the documented route table",
    "every action's write class equals the documented set",
):
    assert step in feature, f"feature lacks step: {step}"

vocab = (root / "proof/vocabulary.toml").read_text()
assert 'verify = "CODING-SURFACE"' in vocab, "vocabulary lacks the CODING-SURFACE obligation"
assert 'theorem = "coding_surface"' in vocab, "vocabulary lacks theorem coding_surface"
assert 'name = "conveyor_proof_core.CodingAction.path"' in vocab, "vocabulary lacks the link"

extracted = (root / "proof/extracted/ProofCore.lean").read_text()
block = re.search(r"inductive CodingAction where\n((?:\| .*\n)+)", extracted)
assert block, "extracted ProofCore.lean lacks inductive CodingAction"
constructors = re.findall(r"^\| (\w+) : CodingAction$", block.group(1), re.M)
assert len(constructors) == 29, f"expected 29 CodingAction constructors, got {len(constructors)}"
for constructor in (
    "JobsArtifacts",
    "GithubCall",
    "CapabilitiesGet",
    "WorkspacesGraph",
    "WorkspacesDiagrams",
    "WorkspacesArchitecture",
    "WorkspacesTraceability",
    "WorkspacesImpact",
):
    assert constructor in constructors, f"extracted CodingAction lacks {constructor}"

spec = (root / "proof/generated/Spec.lean").read_text()
assert "def CodingSurface" in spec, "generated Spec.lean lacks CodingSurface"
assert "#check" in spec and "CodingAction.path" in spec, "generated Spec.lean lacks the CodingAction #check"

proof = (root / "proof/Proof.lean").read_text()
assert "theorem coding_surface : CodingSurface := by" in proof, "Proof.lean lacks coding_surface"
for forbidden in ("sorry", "admit", "native_decide", "bv_decide"):
    assert not re.search(rf"\b{forbidden}\b", proof), f"Proof.lean carries forbidden token {forbidden}"

manifest = (root / "proof/generated/manifest.json").read_text()
assert "CODING-SURFACE" in manifest, "generated manifest lacks CODING-SURFACE"
print("coding-surface proof artefacts: OK")
PY

echo "ok: CSURF.4"
echo "ok: CODPROOF.LEAN the extraction and generated proof artefacts contain 29 CodingAction constructors including JobsArtifacts"
