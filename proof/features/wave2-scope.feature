# source: conveyor#2579

Feature: the scope authorisation table proved over the extracted Rust

  @verify=WAVE2-SCOPE
  Scenario: every scope is granted to exactly the roles the documented rule names
    Given Role, Scope and granted_to extracted by Aeneas from crates/proof-core
    When the generated statement quantifies over every scope and role pair
    Then reads are open to viewer, member and admin
    And writes follow the documented role rule with its eval, studio and lessons exceptions
