# source: conveyor#2422

Feature: the run lifecycle proved over the extracted Rust

  @verify=WAVE1-RUN-STATUS
  Scenario: a terminal run accepts no transition and the accepted pairs are exactly the documented table
    Given RunStatus extracted by Aeneas from crates/proof-core
    When the generated statement quantifies over every ordered pair of run statuses
    Then no terminal status transitions to any status
    And the accepted pairs are exactly the documented data-arch 3.2 table
