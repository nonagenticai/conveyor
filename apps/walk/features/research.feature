Feature: the walk's research routes are grounded

  @route=/research/protocols
  Scenario: /research/protocols mounts its destination
    Given I open "{{WALK_ORIGIN}}/research/protocols"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/research/corpus
  Scenario: /research/corpus mounts its destination
    Given I open "{{WALK_ORIGIN}}/research/corpus"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/research/screening
  Scenario: /research/screening mounts its destination
    Given I open "{{WALK_ORIGIN}}/research/screening"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/research/evidence
  Scenario: /research/evidence mounts its destination
    Given I open "{{WALK_ORIGIN}}/research/evidence"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/research/analysis
  Scenario: /research/analysis mounts its destination
    Given I open "{{WALK_ORIGIN}}/research/analysis"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/research/outputs
  Scenario: /research/outputs mounts its destination
    Given I open "{{WALK_ORIGIN}}/research/outputs"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"

  @route=/research/business
  Scenario: /research/business mounts its destination
    Given I open "{{WALK_ORIGIN}}/research/business"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
    And I expect not to see "No walk destination for"
