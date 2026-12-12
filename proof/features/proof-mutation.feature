# source: conveyor#2311
# body-sha256: df056e78c47b7697e37e8d5f1709b350a4154b8c290e33c350898b55548d0066

Feature: the proof is falsifiable by a change to the code

  @verify=PROOF-MUTATION
  Scenario: a removed prerequisite turns the proof red
    Given Deploy requires Merge and RollbackPlan in the extracted code
    When proof/scripts/mutation-check.sh removes RollbackPlan and rebuilds
    Then the build fails, and restoring the source turns it green
