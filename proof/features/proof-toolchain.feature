# source: conveyor#2311
# body-sha256: df056e78c47b7697e37e8d5f1709b350a4154b8c290e33c350898b55548d0066

Feature: a reproducible Rust-to-Lean extraction toolchain

  @verify=PROOF-TOOLCHAIN
  Scenario: the proof workspace builds from a clean checkout
    Given a host with Docker and no Lean, OCaml or Aeneas installed
    When proof/scripts/build.sh builds the pinned image and runs lake build
    Then the build exits 0 and prints the pinned Charon, Aeneas and Lean versions
