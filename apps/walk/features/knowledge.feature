Feature: the walk's knowledge routes are grounded

  @route=/knowledge
  Scenario: /knowledge mounts its destination
    Given I open "{{WALK_ORIGIN}}/knowledge"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/knowledge/memory
  Scenario: /knowledge/memory mounts its destination
    Given I open "{{WALK_ORIGIN}}/knowledge/memory"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/knowledge/sources
  Scenario: /knowledge/sources mounts its destination
    Given I open "{{WALK_ORIGIN}}/knowledge/sources"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/storyboards
  Scenario: /storyboards mounts its destination
    Given I open "{{WALK_ORIGIN}}/storyboards"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/storyboards/:id
  Scenario: /storyboards/:id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/storyboards/storyboard-demo"
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"
