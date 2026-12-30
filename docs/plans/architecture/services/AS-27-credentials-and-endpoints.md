---
document: architecture/services/AS-27-credentials-and-endpoints
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: S09, M5T, T13, T15
---

# AS-27 — Credentials and endpoints

Layer: application · Capability: **C-08** Tool governance · Business service: **BS-08** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

## Action family

| Action | Effect |
|---|---|
| `secrets.create`, `secrets.get`, `secrets.list`, `secrets.rotate`, `secrets.delete` | the tenant's sealed, write-only secret lifecycle |
| `service_endpoint.set`, `service_endpoint.get`, `service_endpoint.list`, `service_endpoint.delete` | the tenant's canonical service endpoint registration: destination, provider, format, model and sealed token |
| `service_endpoint.test` | probe one service's destination through its format adapter and token header |

| Effect | Actions |
|---|---|
| `read` | `secrets.get`, `secrets.list`, `service_endpoint.get`, `service_endpoint.list`, `service_endpoint.test` |
| `write` | `secrets.create`, `service_endpoint.delete`, `service_endpoint.set` |
| `destructive` | `secrets.delete`, `secrets.rotate` |

## User story

As a **tenant admin**, I want **secrets kept write-only and each canonical service endpoint
registered, probed and resolved per tenant with no silent fallback**, so that **a credential is
never revealed and an unconfigured service fails closed instead of guessing a default**.

## Gherkin acceptance

```gherkin
Feature: Credentials and endpoints
  # source: capability-model.md §5.2 (AS-27); action families secrets.*, service_endpoint.*

  @verify=svc-27.1
  Scenario: a secret is written, read and rotated without ever being returned
    Given an authorised caller in a tenant scope
    When secrets.create, secrets.get, secrets.list and secrets.rotate are invoked
    Then the responses carry metadata only and never the plaintext or ciphertext
    And the stored row is sealed and another tenant's read is a 404

  @verify=svc-27.2
  Scenario: only a tenant admin registers a service endpoint and its credential
    Given a tenant admin and a member in the same tenant
    When service_endpoint.set registers a canonical service with destination, provider, api_format, model and token
    Then the admin's write reads back token_present without the token
    And the member's write is refused and leaves the row untouched

  @verify=svc-27.3
  Scenario: an unset model endpoint is a typed refusal with no fallback
    Given a tenant with no registered llm_medium endpoint
    When an action that needs the model is invoked
    Then the call returns 503 unconfigured
    And no request reaches any platform-default environment destination

  @verify=svc-27.4
  Scenario: a service probe follows the format contract and refuses unsafe destinations
    Given a registered service endpoint for a supported format
    When service_endpoint.test is invoked
    Then the probe calls the format's path with the format's token header
    And loopback, link-local and metadata destinations are refused before any socket opens
```

## Verification

| @verify | Verify |
|---|---|
| `svc-27.1` | `cargo test -p conveyor-api --test integration secrets_never_revealed` |
| `svc-27.2` | `cargo test -p conveyor-actions --test integration service_endpoint_registration` |
| `svc-27.3` | `cargo test -p conveyor-actions --test integration service_endpoint_truthfulness` |
| `svc-27.4` | `cargo test -p conveyor-actions --test integration service_endpoint_probe` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | the secret and endpoint rows are owned here; callers resolve a service row through this family without holding the credential |
| **Negotiable** | the outcome (write-only secrets, tenant-scoped canonical endpoints, fail-closed resolution) is fixed; the per-service field catalogue settles at delivery |
| **Valuable** | realises C-08; AS-25's broker, AS-28's authoring and AS-41's knowledge query depend on the resolved endpoint or credential alias |
| **Estimable** | the `secrets.*` and `service_endpoint.*` families are in `actions.json`; the API and action test files exist |
| **Small** | two adjacent families of the same capability, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-27.1` | metadata-only responses, sealed row, cross-tenant 404 | `cargo test -p conveyor-api --test integration secrets_never_revealed` |
| `svc-27.2` | `token_present` true, no token leak, member write refused | `cargo test -p conveyor-actions --test integration service_endpoint_registration` |
| `svc-27.3` | 503 `unconfigured`, zero platform-default requests | `cargo test -p conveyor-actions --test integration service_endpoint_truthfulness` |
| `svc-27.4` | format path and token header used; unsafe destination refused pre-socket | `cargo test -p conveyor-actions --test integration service_endpoint_probe` |

Invariant proved: **INV-SVC-3** (every read and write is tenant-scoped) and **INV-SVC-4** (fail
closed on missing configuration before the first upstream call).
