Feature: the walk's procedures routes are grounded

  @route=/authoring
  Scenario: /authoring mounts its destination
    Given I open "{{WALK_ORIGIN}}/authoring"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/build/process-map
  Scenario: /build/process-map mounts its destination
    Given I open "{{WALK_ORIGIN}}/build/process-map"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/build/process-map/:map_id
  Scenario: /build/process-map/:map_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/build/process-map/map-demo"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/build/processes
  Scenario: /build/processes mounts its destination
    Given I open "{{WALK_ORIGIN}}/build/processes"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/build/processes/:process_id
  Scenario: /build/processes/:process_id mounts its detail view
    Given I open "{{WALK_ORIGIN}}/build/processes/process-demo"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/procedures
  Scenario: /procedures mounts its destination
    Given I open "{{WALK_ORIGIN}}/procedures"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/studio
  Scenario: /studio mounts its destination
    Given I open "{{WALK_ORIGIN}}/studio"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/studio/:tool
  Scenario: /studio/:tool mounts its detail view
    Given I open "{{WALK_ORIGIN}}/studio/voice"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect not to see "No walk destination for"

  @route=/studio/edit/:card_id
  Scenario: /studio/edit/:card_id mounts the web-only editor disposition
    Given I open "{{WALK_ORIGIN}}/studio/edit/00000000-0000-4000-8000-000000000174"
    And I wait for "h1" within 20000 ms
    And I expect the page to have a ".hud-actions" element
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"
