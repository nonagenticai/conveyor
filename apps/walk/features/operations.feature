Feature: the walk's operations routes are grounded

  @route=/operations
  Scenario: /operations mounts its destination
    Given I open "{{WALK_ORIGIN}}/operations"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/halt
  Scenario: /halt mounts its destination
    Given I open "{{WALK_ORIGIN}}/halt"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"
