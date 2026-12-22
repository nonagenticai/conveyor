Feature: The T18 development surfaces

  @route=/repositories
  Scenario: /repositories mounts its destination
    Given I open "{{WALK_ORIGIN}}/repositories"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/development
  Scenario: /development mounts its destination
    Given I open "{{WALK_ORIGIN}}/development"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/issues
  Scenario: /issues mounts its destination
    Given I open "{{WALK_ORIGIN}}/issues"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"
