Feature: the walk's portfolio routes are grounded

  @route=/
  Scenario: / mounts its destination
    Given I open "{{WALK_ORIGIN}}/"
    When I click ".button"
    Then I expect the page to have a ".palette-results" element
    And I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/board/:board_id
  Scenario: /board/:board_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/board/board-demo"
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/boards
  Scenario: /boards mounts its destination
    Given I open "{{WALK_ORIGIN}}/boards"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/card/:card_id
  Scenario: /card/:card_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/card/card-demo"
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/decisions
  Scenario: /decisions mounts its destination
    Given I open "{{WALK_ORIGIN}}/decisions"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/execution
  Scenario: /execution mounts its destination
    Given I open "{{WALK_ORIGIN}}/execution"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/meetings
  Scenario: /meetings mounts its destination
    Given I open "{{WALK_ORIGIN}}/meetings"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/meetings/:id
  Scenario: /meetings/:id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/meetings/meeting-demo"
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/plan
  Scenario: /plan mounts its destination
    Given I open "{{WALK_ORIGIN}}/plan"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/portfolio
  Scenario: /portfolio mounts its destination
    Given I open "{{WALK_ORIGIN}}/portfolio"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/portfolio/:programme_id
  Scenario: /portfolio/:programme_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/portfolio/programme-demo"
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/programme
  Scenario: /programme mounts its destination
    Given I open "{{WALK_ORIGIN}}/programme"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/runs
  Scenario: /runs mounts its destination
    Given I open "{{WALK_ORIGIN}}/runs"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/runs/:run_id
  Scenario: /runs/:run_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/runs/run-demo"
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/validation
  Scenario: /validation mounts its destination
    Given I open "{{WALK_ORIGIN}}/validation"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/proofs
  Scenario: /proofs mounts its destination
    Given I open "{{WALK_ORIGIN}}/proofs"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/outputs
  Scenario: /outputs mounts its destination
    Given I open "{{WALK_ORIGIN}}/outputs"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/risks
  Scenario: /risks mounts the web-only risk dashboard disposition
    Given I open "{{WALK_ORIGIN}}/risks"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/projects
  Scenario: /projects mounts its destination
    Given I open "{{WALK_ORIGIN}}/projects"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/projects/:project_id
  Scenario: /projects/:project_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/projects/project-demo"
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/projects/:project_id/wp/:card_id
  Scenario: /projects/:project_id/wp/:card_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/projects/project-demo/wp/card-demo"
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"
