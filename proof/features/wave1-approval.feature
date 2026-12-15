# source: conveyor#2422

Feature: the approval decision proved over the extracted Rust

  @verify=WAVE1-APPROVAL
  Scenario: reject resolves, approve needs the quorum and a resolved gate is refused
    Given the ApprovalStatus and DecisionKind types extracted by Aeneas
    When the generated statement quantifies over pending and non-pending gates, both decision families and every quorum count
    Then a reject or rework resolves the gate at any count
    And an approve or delegate resolves it exactly when the tally reaches the required count
    And a decision on a non-pending gate is refused without changing it
