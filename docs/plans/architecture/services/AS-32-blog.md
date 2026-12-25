---
document: architecture/services/AS-32-blog
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: BLOG-PROGRAMME
---

# AS-32 — Blog

Layer: application · Capability: **C-10** Marketing · Business service: **BS-10** · Provider:
`apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

> **Catalogue status.** Delivered service id in `service-catalogue.md` §3.1 (44 delivered, 0
> deferred in §3.2); its `blog.*` family
> (38 actions) is served in `docs/design/data/actions.json` (version 1), and the acceptance tests
> named below exist in `crates/actions/tests/`. Delivery project: BLOG-PROGRAMME.

## Action family

| Action | Effect |
|---|---|
| `blog.commission_check`, `blog.start`, `blog.claim_map`, `blog.claims_query`, `blog.rq` | commission a register row into one project, card, brief document and run |
| `blog.research_plan`, `blog.research_compose`, `blog.dossier_slice`, `blog.dossier_merge`, `blog.dossier_export`, `blog.dossier_validate` | plan, compose, merge and validate the research dossier |
| `blog.beat_slices`, `blog.framings_plan`, `blog.cores_compose`, `blog.contract_build`, `blog.contract_check`, `blog.check_shape`, `blog.check`, `blog.index_check`, `blog.split_refuse` | outline, contract and offline checks |
| `blog.vocabulary_load`, `blog.vocabulary_fetch`, `blog.spec_bundle`, `blog.manifest_parse`, `blog.metrics` | vocabulary, spec bundle, manifest and metrics |
| `blog.render`, `blog.og_render` | render the article HTML and its Open Graph card |
| `blog.review_plan`, `blog.review_target`, `blog.review_converge`, `blog.review_fix`, `blog.review_certify`, `blog.review_recheck`, `blog.check_merge_plan` | review, revise, converge and certify an article |
| `blog.publish`, `blog.pr_status`, `blog.verify_start`, `blog.verify_retrieval` | one-PR publication, PR status and post-merge retrieval verification |

## User story

As a **blog editor (BLOG-PROGRAMME accountable seat)**, I want **a commissioned blog row to run
through research, review, render and one-PR publication with retrieval verification**, so that
**an article is a receipted, citation-checked artefact published through one governed pull
request**.

## Gherkin acceptance

```gherkin
Feature: Blog
  # source: capability-model.md §5.3 (AS-32); action family blog.*

  @verify=svc-32.1
  Scenario: starting a commissioned row writes one brief and replays idempotently
    Given a commissioned blog register row with no active claim signal
    When blog.start is invoked for that row and slug
    Then one project, card, brief document and run are written
    And a replay returns the same ids with outcome replayed

  @verify=svc-32.2
  Scenario: a draft renders into the article shape and refuses an unregistered citation
    Given an authored draft with all seven beats and a claim contract
    When blog.render is invoked
    Then one text/html article document is stored with one section per beat in fixed order
    And an unregistered citation is refused with citation_unregistered

  @verify=svc-32.3
  Scenario: publication opens one branch, one commit and one pull request, never a merge
    Given a certified dossier and a publish plan within the artefact set
    When blog.publish is invoked with a repository credential
    Then exactly one branch, one commit and one pull request are opened
    And no merge call is made and the commit is signed off by the transport identity

  @verify=svc-32.4
  Scenario: retrieval verification refuses an unmerged pull request
    Given a blog pull request that is not merged
    When blog.verify_retrieval is invoked for it
    Then the call is refused with a 409 pr_not_merged
    And a still-running resync reports unverified, never a pass
```

## Verification

| @verify | Verify |
|---|---|
| `svc-32.1` | `cargo test -p conveyor-actions --test integration blog_start` |
| `svc-32.2` | `cargo test -p conveyor-actions --test integration blog_render` |
| `svc-32.3` | `cargo test -p conveyor-actions --test integration blog_publish` |
| `svc-32.4` | `cargo test -p conveyor-actions --test integration blog_verify_retrieval` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | the `blog.*` family owns its register, dossier and review actions; it composes documents, runs and the GitHub transport without editing AS-10 or AS-36 rows |
| **Negotiable** | the outcome (a citation-checked article published through one pull request) is fixed; slice and review tooling settle at delivery |
| **Valuable** | realises C-10's blog path (BS-10) and carries BLOG-PROGRAMME's article production seam |
| **Estimable** | 38 `blog.*` actions are in `docs/design/data/actions.json`; `crates/actions/tests/blog_start.rs`, `blog_render.rs`, `blog_publish.rs` and `blog_verify_retrieval.rs` already exist |
| **Small** | one action family, one service document, one issue |
| **Testable** | four scenarios, each with an existing integration module |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-32.1` | one project, card, brief document and run; replay returns the same ids | `cargo test -p conveyor-actions --test integration blog_start` |
| `svc-32.2` | seven fixed-order sections in a stored text/html document; unregistered citation refused | `cargo test -p conveyor-actions --test integration blog_render` |
| `svc-32.3` | one branch, one commit, one PR, no merge, DCO sign-off | `cargo test -p conveyor-actions --test integration blog_publish` |
| `svc-32.4` | 409 `pr_not_merged`; running resync returns unverified | `cargo test -p conveyor-actions --test integration blog_verify_retrieval` |

Invariant proved: **INV-SVC-2** (typed actions only), **INV-SVC-6** (no completion without
evidence) and **INV-SVC-4** (fail closed on an unreadable claim signal).

## Sources

- [`capability-model.md`](../capability-model.md) §5.3 (AS-32), §6
- [`service-catalogue.md`](../service-catalogue.md) §3.1 (delivered service id AS-32; §3.2 defers 0)
- `docs/design/data/actions.json` (38 `blog.*` actions)
- `crates/actions/tests/blog_start.rs`, `blog_render.rs`, `blog_publish.rs`,
  `blog_verify_retrieval.rs`
