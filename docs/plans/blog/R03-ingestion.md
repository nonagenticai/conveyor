# R03 — Typed research ingestion

Unit: #1941. Programme rollup: #1940. Baseline: `main@6a5199d1b4fea99af0d1515156b5977184a55908`, measured 2026-12-09. Depends on B03 and B04.

## Context

R03 owns the typed interface between research capture and the dossier. BLOG-SPEC §4 requires a citation to rest on a captured source with a locator, and a claim drawn from a book to be secondary evidence. Today `blog.dossier_merge` accepts a dossier document or inline TOML and trusts whatever an agent wrote. R03 makes the research reference typed on `blog.dossier_merge`: a captured source is required, a locator is required, and a book claim needs `kind = secondary`.

## Current state

- `blog.dossier_merge` accepts a dossier as a document or inline TOML (`crates/actions/src/blog/mod.rs:222-263`); nothing builds a typed reference from a `research.*` result — the agent writes the TOML by hand.
- The research evidence actions exist (`crates/actions/src/integrations/research_evidence.rs:4,16,73,87`): `research.web_capture`, `research.repo_read`, `research.repo_snapshot`; `research.book_query` stays registered but is retired and fails closed (owner ruling 2026-12-07).
- The merge therefore accepts a citation whose captured source is missing, whose locator is missing, or whose book claim is not secondary, because nothing at the seam checks those §4 rules.

## Target design

A typed research reference on `blog.dossier_merge`.

- **Captured source required.** A reference carries the captured source id (or document) the claim rests on; a reference without one is refused.
- **Locator required.** A reference carries a locator (chapter and/or pages); a reference without one is refused.
- **Book claims are secondary.** A claim drawn from a book requires `kind = secondary` (§4); a direct book reference (`kind = "book"`) is refused with `secondary_source_required`.
- **Only `kind = "secondary"` is accepted.** Any research reference whose `kind` is not `secondary` (`primary`, an empty kind, or a value outside the closed set) is refused with the 422 code `source_kind_invalid`, which names the kind.
- **Content-addressed dossier id.** The stored merged dossier's document id is UUIDv5 over the tenant and the canonical TOML's sha256, so two identical merges store one row and return the same `document_id`; a merge whose id already exists returns it without inserting.
- **Built, not hand-written.** The reference is built from a `research.*` result, so the TOML is produced by the action rather than typed by an agent.

Refusals: missing captured source, missing locator, a direct book reference (`secondary_source_required`), any `kind` other than `secondary` (`source_kind_invalid`), a repository-document capture (`source_capture_invalid`, any GitHub blob/raw/tree/edit or raw-host URL, or a repository path), and any source with only conveyor repository-path claims (`source_misattributed`, regardless of its registry kind or whether the vocabulary is supplied).

## Critical assessment

- The merge already accepts documents; the gap is that nothing validates their shape. R03 adds validation at the seam instead of trusting the agent.
- Building the reference from a `research.*` result removes a class of hand-written TOML defects; it does not verify that the captured source actually supports the claim, which stays a review concern (B06).
- Requiring a locator for every reference is a deliberate cost: a claim with no page is refused even if it is true, because §4 asks for a locator, not a plausible sentence.
- `kind = secondary` for book claims is the §4 rule; R03 enforces it structurally rather than as prose instruction.
- The research actions are reads (except `research.web_capture`, which writes a capture); R03 consumes their results and adds no network call.

## Tools and engine changes

| Artefact | Kind | Input → output |
|---|---|---|
| typed research reference | change on `blog.dossier_merge` (to create) | `research.*` result → a reference with source id, locator and kind |
| `blog.dossier_merge` validation | change (`crates/actions/src/blog/mod.rs:222-263`) | refuses missing source, missing locator, non-secondary book claim |
| `crates/actions/tests/blog_ingestion.rs` | test (to create) | the four acceptance scenarios |

No new research action; the existing `research.*` actions are reused.

## Acceptance criteria

```gherkin
Feature: blog.dossier_merge ingests a typed research reference

  @verify=R03.1
  Scenario: A complete reference is accepted
    Given a research result with a captured source, a locator and a kind
    When blog.dossier_merge builds the reference
    Then the reference carries the captured source id, the locator and the kind
    Verify: crates/actions/tests/blog_ingestion.rs::complete_reference_accepted asserts all three fields on the built reference.

  @verify=R03.2
  Scenario: A missing captured source is refused
    Given a reference with no captured source
    When blog.dossier_merge validates it
    Then it is refused with a stable code
    Verify: crates/actions/tests/blog_ingestion.rs::missing_capture_refused asserts the typed refusal.

  @verify=R03.3
  Scenario: A missing locator is refused
    Given a reference with a captured source but no locator
    When blog.dossier_merge validates it
    Then it is refused with a stable code
    Verify: crates/actions/tests/blog_ingestion.rs::missing_locator_refused asserts the typed refusal.

  @verify=R03.4
  Scenario: A book claim must be secondary
    Given a claim drawn from a book whose kind is not secondary
    When blog.dossier_merge validates it
    Then it is refused with a stable code
    And a book claim whose kind is secondary is accepted
    Verify: crates/actions/tests/blog_ingestion.rs::book_claim_requires_secondary asserts the refusal for a non-secondary kind and acceptance for secondary.
```

Verify R03.1: `crates/actions/tests/blog_ingestion.rs::complete_reference_accepted` (to create)
Verify R03.2: `crates/actions/tests/blog_ingestion.rs::missing_capture_refused` (to create)
Verify R03.3: `crates/actions/tests/blog_ingestion.rs::missing_locator_refused` (to create)
Verify R03.4: `crates/actions/tests/blog_ingestion.rs::book_claim_requires_secondary` (to create)

## Dependencies

| Edge | Type | What R03 needs |
|---|---|---|
| B03 | hard | the `research.*` result shape (capture id, locator fields) that the reference is built from |
| B04 | hard | the dossier data model the reference lands in |
| B06 | downstream | review consumes the typed references; it does not re-validate the §4 shape |
| #1941 | unit | this plan is a slice of the phase-2 delivery unit |

## Out of scope

- Acquiring new evidence or adding a research action (B03).
- Judging whether a source supports a claim (B06 review).
- The dossier schema beyond the reference fields (B04).
- Any online verification of a captured source.

## Open questions

1. **Locator shape.** Is a locator a free string, or a typed `{chapter, pages}` the reference validates?
2. **Existing dossiers.** Do hand-written TOML dossiers need a migration to the typed reference, or does the seam refuse them and force a rebuild?
3. **Kind enumeration.** Where does the `kind` enumeration live, so `secondary` is one value of a closed set rather than a free string?
