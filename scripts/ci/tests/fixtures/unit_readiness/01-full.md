## Goal

Exercise the detail parser with a complete synthetic unit.

## Programme

| Field | Value |
|---|---|
| Tranche | `0` |
| Brief | `docs/plans/P0-programme-definition.md` |
| ADM phase/plateau | `Preliminary` |
| Benefits | `enabling — no direct benefit` |

## User story

As a fixture author, I want a synthetic unit body, so that the detail parser has a known answer.

## Parts and acceptance criteria

### P1 — the first part

Requirement: parse it.

```gherkin
Feature: a fixture feature

  @verify=P1.1
  Scenario: the first scenario
    Given a synthetic body
    When the parser runs
    Then the story is read
    And the steps are grouped
```

Verify: `true` — P1.1

### P2 — the second part

Requirement: parse it too.

```gherkin
Feature: a second fixture feature

  @verify=P2.1
  Scenario: the second scenario
    Given a second part
    When the parser runs
    Then two scenarios are read

  @verify=P2.2
  Scenario: the third scenario
    Given a third criterion
    When the parser runs
    Then the DoD has three rows
```

Verify: `true` — P2.1
Verify: `true` — P2.2

## Definition of ready

- [x] **Independent** — the fixture names its own file.
- [x] **Negotiable** — the outcome is fixed; the wording is settled here.
- [x] **Valuable** — the fixture exercises the parser.
- [x] **Estimable** — the baseline is this file.
- [x] **Small** — one fixture.
- [x] **Testable** — every scenario carries a key.

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `@verify=P1.1` | read at the fixture | `true` |
| `@verify=P2.1` | read at the fixture | `true` |
| `@verify=P2.2` | to fill | `true` |
