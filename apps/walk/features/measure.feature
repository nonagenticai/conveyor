Feature: the walk's measure routes are grounded

  @route=/evals
  Scenario: /evals mounts its destination
    Given I open "{{WALK_ORIGIN}}/evals"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/evals/:eval_id
  Scenario: /evals/:eval_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/evals/0195f4d0-0000-7000-8000-000000000001"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/evals/:eval_id/:tab
  Scenario: /evals/:eval_id/:tab mounts its detail view
    Given I open "{{WALK_ORIGIN}}/evals/0195f4d0-0000-7000-8000-000000000001/cases"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/evals/benchmarks
  Scenario: /evals/benchmarks mounts its destination
    Given I open "{{WALK_ORIGIN}}/evals/benchmarks"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/evals/benchmarks/run/:run_id
  Scenario: /evals/benchmarks/run/:run_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/evals/benchmarks/run/0195f4c0-0000-7000-8000-000000000001"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/evals/improvement
  Scenario: /evals/improvement mounts its destination
    Given I open "{{WALK_ORIGIN}}/evals/improvement"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/improve
  Scenario: /improve mounts its destination
    Given I open "{{WALK_ORIGIN}}/improve"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/measure
  Scenario: /measure mounts its destination
    Given I open "{{WALK_ORIGIN}}/measure"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/measure/prompt-audit
  Scenario: /measure/prompt-audit mounts its destination
    Given I open "{{WALK_ORIGIN}}/measure/prompt-audit"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/measure/usage
  Scenario: /measure/usage mounts its destination
    Given I open "{{WALK_ORIGIN}}/measure/usage"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/metering
  Scenario: /metering mounts its destination
    Given I open "{{WALK_ORIGIN}}/metering"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/recipes
  Scenario: /recipes mounts its destination
    Given I open "{{WALK_ORIGIN}}/recipes"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"
  @route=/spend
  Scenario: /spend mounts its destination
    Given I open "{{WALK_ORIGIN}}/spend"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"
