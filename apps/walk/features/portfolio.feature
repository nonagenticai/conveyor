Feature: the walk's portfolio routes are grounded

  @route=/
  Scenario: / mounts its destination
    Given I open "{{WALK_ORIGIN}}/"
    And I wait for "h1" within 20000 ms
    And I wait for "[data-reads=settled]" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    When I click ".button"
    Then I expect the page to have a ".palette-results" element
    And I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/board/:board_id
  Scenario: /board/:board_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/board/board-demo"
    And I wait for "h1" within 20000 ms
    And I wait for "[data-reads=settled]" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/boards
  Scenario: /boards mounts its destination
    Given I open "{{WALK_ORIGIN}}/boards"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/card/:card_id
  Scenario: /card/:card_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/card/card-demo"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/decisions
  Scenario: /decisions mounts its destination
    Given I open "{{WALK_ORIGIN}}/decisions"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/execution
  Scenario: /execution mounts its destination
    Given I open "{{WALK_ORIGIN}}/execution"
    And I wait for "h1" within 20000 ms
    And I wait for "[data-reads=settled]" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/meetings
  Scenario: /meetings mounts its destination
    Given I open "{{WALK_ORIGIN}}/meetings"
    And I wait for "h1" within 20000 ms
    And I wait for "[data-reads=settled]" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/meetings/:id
  Scenario: /meetings/:id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/meetings/meeting-demo"
    And I wait for "h1" within 20000 ms
    And I wait for "[data-reads=settled]" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/plan
  Scenario: /plan mounts its destination
    Given I open "{{WALK_ORIGIN}}/plan"
    And I wait for "h1" within 20000 ms
    And I wait for "[data-reads=settled]" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/portfolio
  Scenario: /portfolio mounts its destination
    Given I open "{{WALK_ORIGIN}}/portfolio"
    And I wait for "h1" within 20000 ms
    And I wait for "[data-reads=settled]" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/portfolio/:programme_id
  Scenario: /portfolio/:programme_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/portfolio/programme-demo"
    And I wait for "h1" within 20000 ms
    And I wait for "[data-reads=settled]" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/programme
  Scenario: /programme mounts its destination
    Given I open "{{WALK_ORIGIN}}/programme"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/runs
  Scenario: /runs mounts its destination
    Given I open "{{WALK_ORIGIN}}/runs"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/runs/:run_id
  Scenario: /runs/:run_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/runs/run-demo"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/validation
  Scenario: /validation mounts its destination
    Given I open "{{WALK_ORIGIN}}/validation"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/proofs
  Scenario: /proofs mounts its destination
    Given I open "{{WALK_ORIGIN}}/proofs"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/outputs
  Scenario: /outputs mounts its destination
    Given I open "{{WALK_ORIGIN}}/outputs"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/risks
  Scenario: /risks mounts the web-only risk dashboard disposition
    Given I open "{{WALK_ORIGIN}}/risks"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/projects
  Scenario: /projects mounts its destination
    Given I open "{{WALK_ORIGIN}}/projects"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/projects/:project_id
  Scenario: /projects/:project_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/projects/project-demo"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/projects/:project_id/wp/:card_id
  Scenario: /projects/:project_id/wp/:card_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/projects/project-demo/wp/card-demo"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"
