## Goal

A synthetic unit that is only partly ready, so the parser reports the gaps as empty fields.

## Parts and acceptance criteria

### P1 — the only part

Requirement: parse what is there.

```gherkin
Feature: a partial feature

  Scenario: a scenario with no tag
    Given no verification tag
    When the parser runs
    Then the key is empty
```

Verify: `true` — P1.1

## Definition of ready

- [ ] **Independent** — the unit lands without another unit's files; a real ordering is a typed dependency.
- [ ] **Small** — one fixture.

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `@verify=P9.9` | — | `true` |
