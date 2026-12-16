# source: conveyor#2780

Feature: the coding action surface proved over the extracted Rust

  @verify=CODING-SURFACE
  @verify=CONV.COD.3
  Scenario: every coding action maps to its documented route, method and write class
    Given CodingAction extracted by Aeneas from crates/proof-core
    When the generated statement quantifies over every action
    Then every action's method equals the documented method table
    And every action's path equals the documented route table
    And every action's write class equals the documented set
