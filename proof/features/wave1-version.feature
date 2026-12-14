# source: conveyor#2422

Feature: the applied-version tolerance proved over the extracted Rust

  @verify=WAVE1-VERSION
  Scenario: every declared case is decided and the table agrees with the function
    Given AppliedVersionCase extracted by Aeneas from crates/proof-core
    When the generated statement quantifies over every case
    Then each case is decided in case order
    And the rule table's tolerated column equals the function for every case
