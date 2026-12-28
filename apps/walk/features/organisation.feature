Feature: the walk's organisation routes are grounded

  @route=/agents
  Scenario: /agents mounts its destination
    Given I open "{{WALK_ORIGIN}}/agents"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/jobs
  Scenario: /jobs mounts its destination
    Given I open "{{WALK_ORIGIN}}/jobs"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/organisation
  Scenario: /organisation mounts its destination
    Given I open "{{WALK_ORIGIN}}/organisation"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/organisation/chart
  Scenario: /organisation/chart mounts its destination
    Given I open "{{WALK_ORIGIN}}/organisation/chart"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/organisation/positions/:id
  Scenario: /organisation/positions/:id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/organisation/positions/position-demo"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/organisation/raci
  Scenario: /organisation/raci mounts its destination
    Given I open "{{WALK_ORIGIN}}/organisation/raci"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/project-types
  Scenario: /project-types mounts its destination
    Given I open "{{WALK_ORIGIN}}/project-types"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/tools
  Scenario: /tools mounts its destination
    Given I open "{{WALK_ORIGIN}}/tools"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"
