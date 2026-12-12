# source: conveyor#2311
# body-sha256: df056e78c47b7697e37e8d5f1709b350a4154b8c290e33c350898b55548d0066

Feature: the proof is linked to the shipped function, not a copy of it

  @verify=PROOF-LINK
  Scenario: a renamed decision function breaks the proof build
    Given the extracted definition and a #check ascription in proof/lean/Spec.lean
    When the function is renamed in crates/proof-core
    Then lake build fails on the ascription instead of passing silently
