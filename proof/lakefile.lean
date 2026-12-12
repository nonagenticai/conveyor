import Lake
open Lake DSL

-- The Aeneas Lean backend sources (pinned in the image at
-- /opt/aeneas/backends/lean) are copied into ./aeneas-lean by
-- proof/scripts/check.sh, on the host bind mount. This keeps mathlib's
-- checkout, cache and build artifacts on the host disk instead of the 36.6 GB
-- Docker Desktop VM.
require aeneas from "aeneas-lean"

package «conveyor_proof» where

-- `ProofCore` is the Aeneas-generated translation of `crates/proof-core`
-- (proof/extracted/ProofCore.lean). Its source directory is `extracted/`, so
-- the module is imported as `ProofCore` while the generated file stays beside
-- the `.llbc` it came from. It is a default target, so a plain `lake build`
-- elaborates the extracted definition the theorem is stated over.
@[default_target]
lean_lib «Proof» where
  roots := #[`Proof]

@[default_target]
lean_lib «ProofExtracted» where
  srcDir := "extracted"
  roots := #[`ProofCore]
