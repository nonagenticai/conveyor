# source: conveyor#2579

Feature: the effect ceiling proved over the extracted Rust

  @verify=WAVE2-EFFECT
  Scenario: the effect order is ranked and a binding ceiling narrows only
    Given the Effect type and rank extracted by Aeneas from crates/proof-core
    When the generated statement quantifies over every ceiling and requested effect pair
    Then rank orders read < write < publish < send < spend < destructive
    And a binding ceiling permits exactly the requests at or below its rank
