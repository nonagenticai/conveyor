# source: conveyor#2579

Feature: WIP admission proved over the extracted Rust

  @verify=WAVE2-WIP
  Scenario: admission slots are uncapped when unlimited and never exceed the cap
    Given the WIP slot function extracted by Aeneas from crates/proof-core
    When the generated statement quantifies over every cap and busy count
    Then an uncapped lane admits without a limit
    And a capped lane admits max(0, cap - busy) slots and never exceeds its cap
