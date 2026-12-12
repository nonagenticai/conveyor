# source: conveyor#2311
# body-sha256: df056e78c47b7697e37e8d5f1709b350a4154b8c290e33c350898b55548d0066

Feature: the delivery order the scenario asserts, proved over the code

  @verify=PROOF-ORDER
  Scenario: every prerequisite of a delivery step is an earlier step
    Given the eight steps of the delivery path in Step::ALL order
    When the theorem quantifies over every step and its extracted requires list
    Then every prerequisite appears earlier in ALL and lake build exits 0
