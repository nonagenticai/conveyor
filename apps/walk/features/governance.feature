Feature: the walk's governance routes are grounded

  @route=/architecture
  Scenario: /architecture mounts its destination
    Given I open "{{WALK_ORIGIN}}/architecture"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/copilot
  Scenario: /copilot mounts its destination
    Given I open "{{WALK_ORIGIN}}/copilot"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/design/adm
  Scenario: /design/adm mounts its destination
    Given I open "{{WALK_ORIGIN}}/design/adm"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/design/models
  Scenario: /design/models mounts its destination
    Given I open "{{WALK_ORIGIN}}/design/models"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/design/models/:model_id
  Scenario: /design/models/:model_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/design/models/model-demo"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/design/requirements
  Scenario: /design/requirements mounts its destination
    Given I open "{{WALK_ORIGIN}}/design/requirements"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/design/requirements/:id
  Scenario: /design/requirements/:id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/design/requirements/requirement-demo"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/governance
  Scenario: /governance mounts the web-only governance and compliance disposition
    Given I open "{{WALK_ORIGIN}}/governance"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/documents
  Scenario: /documents mounts its destination
    Given I open "{{WALK_ORIGIN}}/documents"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/review
  Scenario: /review mounts its destination
    Given I open "{{WALK_ORIGIN}}/review"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"
  @route=/modes
  Scenario: /modes mounts its destination
    Given I open "{{WALK_ORIGIN}}/modes"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/audit
  Scenario: /audit mounts its destination
    Given I open "{{WALK_ORIGIN}}/audit"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/data
  Scenario: /data mounts its destination
    Given I open "{{WALK_ORIGIN}}/data"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/sales
  Scenario: /sales mounts its destination
    Given I open "{{WALK_ORIGIN}}/sales"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/marketing
  Scenario: /marketing mounts its destination
    Given I open "{{WALK_ORIGIN}}/marketing"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/content
  Scenario: /content mounts its destination
    Given I open "{{WALK_ORIGIN}}/content"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/strategy/business-model-canvas
  Scenario: /strategy/business-model-canvas mounts its destination
    Given I open "{{WALK_ORIGIN}}/strategy/business-model-canvas"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/strategy/operating-model
  Scenario: /strategy/operating-model mounts its destination
    Given I open "{{WALK_ORIGIN}}/strategy/operating-model"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/strategy/go-to-market
  Scenario: /strategy/go-to-market mounts its destination
    Given I open "{{WALK_ORIGIN}}/strategy/go-to-market"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"
