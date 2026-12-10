Feature: the walk's utilities routes are grounded

  @route=/approvals
  Scenario: /approvals mounts its destination
    Given I open "{{WALK_ORIGIN}}/approvals"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/feedback
  Scenario: /feedback mounts its destination
    Given I open "{{WALK_ORIGIN}}/feedback"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/platform
  Scenario: /platform mounts its destination
    Given I open "{{WALK_ORIGIN}}/platform"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/search
  Scenario: /search mounts its destination
    Given I open "{{WALK_ORIGIN}}/search"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/settings/admin
  Scenario: /settings/admin mounts its destination
    Given I open "{{WALK_ORIGIN}}/settings/admin"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/settings/inference
  Scenario: /settings/inference mounts its destination
    Given I open "{{WALK_ORIGIN}}/settings/inference"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/settings/members
  Scenario: /settings/members mounts its destination
    Given I open "{{WALK_ORIGIN}}/settings/members"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/settings/roles
  Scenario: /settings/roles mounts its destination
    Given I open "{{WALK_ORIGIN}}/settings/roles"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/settings/services
  Scenario: /settings/services mounts its destination
    Given I open "{{WALK_ORIGIN}}/settings/services"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"
