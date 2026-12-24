# B03 — Research and evidence acquisition

## Context

This plan owns BLOG-SPEC §4 (citation discipline) and §5 (evidence discipline), and the research
half of §15 step 2 ("Research, before any prose"). Its job is to make evidence acquisition a conveyor
capability instead of a researcher's hand-run Python script: six active tool groups — seven active operations plus the retired book query —
declared as builtin Rust actions, each with one `ActionSpec`, so a research card can gather a dossier
under the same tenancy, scope, timeout and provenance rules as every other conveyor action.

The two rules the area exists to enforce: every borrowed idea is a paraphrase with a chapter and a
page from the edition actually opened, and every claim about conveyor resolves to a dated artefact.
An unobtainable source is recorded as an `open_question`, never replaced with a substitute. Research
and writing stay separate actions on purpose — the evidence is produced first, machine-checked, and
only then is prose authored from it.

## Current state

The behaviour lives in one Python CLI, `nonagentic_homepage/scripts/research.py` at the blog-discovery
worktree, with five subcommands: `web`, `media`, `book`, `papers`, `ledger`. It writes captured
pages, transcripts and query hits under `docs/blog/research/<slug>/<kind>/` and validates a dossier
with `check_dossier` (`research.py:347`).

- `book` (`research.py:262`) posts to strata-rag `POST /api/query` with `Authorization: Bearer`,
  `X-Tenant-Id`, a `leaf_ids` books store and optional `source_ids`, and prints hits carrying
  `page_start` / `page_end` (`research.py:285-305`). It refuses a `--source` that `books.toml` marks
  anything other than `done` (`research.py:252-274`).
- `media` (`research.py:216`) posts `POST /api/search` and fetches `GET /api/items/{id}/transcript`
  from media-discovery behind a licence bearer (`research.py:224-248`).
- `web` (`research.py:179`) posts `POST /api/scrape/url` with `scraper_type: auto`, writes the page
  text as `.md`, records title and links, and fails when static capture returns no text (a JS-only
  page).
- `papers` (`research.py:309`) fails closed: with `RESEARCH_LITERATURE_URL` unset it raises
  `Unavailable` and exits 2 rather than returning an empty list.
- `ledger` (`research.py:435`) delegates to `check_dossier`.

What conveyor has today, measured at the inception baseline:

- `crates/actions/src/integrations/github.rs` is the GitHub transport: `GitHub::new`,
  `branch_head` (`:298`), `commit_tree` (`:319`), `tree` (`:337`), `create_blob`, `create_tree`,
  `create_commit`, `create_ref`, `open_pull`, `list_pulls` (`:513`). It is a write-capable client; it
  exposes no single read-only "file at a ref" operation.
- `crates/actions/src/integrations/research.rs` already declares the generic webscraper reads
  `webscraper.scrape_url` (`:234`) and `webscraper.scrape_bulk` (`:245`) as `ActionKind::External`,
  no auth, output passed through unchanged. They fetch a page; they do not store evidence as a
  document, and they do not produce a typed `unavailable`.
- `crates/actions/src/integrations/media_discovery.rs` exists and, by the header comment in
  `research.rs:9-20`, declares the media binary. That comment records two facts: since #688 the media
  service accepts the licence bearer in `X-Tenant-Id` or `Authorization`, which the engine sends; and
  the by-id operations (`GET /api/items/{id}/transcript`) cannot yet be declared because
  `HandlerRef` has no path templating and a GET carries no body — those stay provenance `DROP` until
  the service serves body-carrying POST reads (#1674).
- `crates/actions/src/integrations/strata.rs` exists as the generic strata integration.
- `crates/actions/src/spec.rs:912` defines `ActionSpec`; `crates/actions/src/registry.rs:199`
  builds the registry from `inventory::iter::<ActionRegistration>()`, and `registry.rs:261`
  (`assert_registry_consistent`) validates it. `Registry::permitted` (`registry.rs:151`) filters by
  role.
- `migrations/0055_tool_platform.sql` is the tool-platform schema.

Absent today: no `research.*` action exists; there is no book query that returns page spans through a
tenant header, no media transcript read that satisfies the handler contract, no papers seam, no
web-capture that stores a Markdown document with a typed `unavailable`, and no GitHub
artifact lookup for PR/file/commit/branch state. The Python CLI is the only implementation, and it
is not a conveyor action.

## Target design

A new action module `crates/actions/src/integrations/research_evidence.rs` declares the research
family, registered by `inventory::submit! { ActionRegistration::new(...) }` exactly as
`research.rs:242` does. Each operation is one `ActionSpec` (`spec.rs:912`), `version: 1`,
`effect: Effect::Read`, `scopes: &[Scope::IntegrationsRead]`, `idempotent: true`, with a closed input
schema (`#[serde(deny_unknown_fields)]`) and a typed output that distinguishes an evidence result
from a typed `unavailable`.

| Action | Kind / handler | Input | Output | Failure semantics |
|---|---|---|---|---|
| `research.repo_snapshot` | Internal — GitHub transport | repo, ref, path globs over the registers and templates | resolved commit sha + `{path, blob_sha}` entries | typed `unavailable` on missing ref or auth |
| `research.repo_read` | Internal — GitHub transport | repo, commit sha, path | path, blob sha, content, content hash | typed `not_found`; refused outside the allow-list |
| `research.book_query` | Retired (owner ruling 2026-12-07) | query, `source_ids`, `leaf_ids`, `top_k` | never `found`; typed `unavailable` naming the retirement | registered for wire compatibility and fails closed; never queries the shelf; absent from the researcher tool surface |
| `research.media_search` | External-with-bearer if the live header contract allows, otherwise internal | query, limit | media items | typed `unavailable` on missing token / 401 |
| `research.media_transcript` | Internal, or deferred behind #1674 | item id | transcript text | typed `unavailable`, never a fabricated transcript |
| `research.papers_search` | Internal — literature provider | query | literature hits | typed `unavailable` when the provider URL is empty — never an empty result |
| `research.web_capture` | Internal composite over `webscraper.scrape_url` + documents | url | document id, title, links, word count | typed `unavailable` for a JS-only page or empty text |
| `research.artifact_lookup` | Internal — GitHub transport | repo, kind (`pr`/`file`/`commit`/`branch`), ref | state, sha, `merged_at`, check runs | typed `not_found`; never invents a state |

Design decisions:

- **Pinned refs.** `repo_snapshot` resolves a branch to a sha with `branch_head` and lists the tree;
  `repo_read` reads at the sha, never at a mutable branch, so a dossier names the exact bytes it was
  produced from. The allow-list is the documented public `docs/` subtree (which includes the six
  registers `docs/blog/sources.toml`, `docs/blog/books.toml`, `docs/blog/taxonomy.json`,
  `docs/blog/templates/article.html`, `docs/blog/BACKLOG.md` and `docs/blog/role-map.md`); paths are
  safe repository-relative paths, traversal is refused, and `repo_snapshot` applies the same
  allow-list to caller patterns. Tenant-scoped GitHub tokens remain the only credential.
- **Book query is retired.** By the owner ruling of 2026-12-07, book claims cite captured published
  secondary sources instead of the shelf. `research.book_query` stays registered and returns a typed
  `unavailable` naming the retirement without contacting strata-rag, and it is absent from the
  researcher tool surface (R07); researchers capture secondary sources with `research.web_capture`.
- **Media.** `media_search` is external-with-bearer only if the live service header contract keeps
  accepting the engine's bearer (#688); otherwise it is internal. `media_transcript` is an internal
  read or a typed `unavailable` until #1674 lands body-carrying POST reads or `HandlerRef` gains path
  templating. It must never be declared as an external GET against a templated path that cannot be
  expressed.
- **Papers fails closed.** An empty `RESEARCH_LITERATURE_URL` yields a typed `unavailable` that the
  dossier records as an `open_question`; it is never an empty result that a writer could read as
  "no literature exists".
- **Web capture stores evidence.** `web_capture` calls the existing external scrape operation, writes
  the Markdown through the documents subsystem, and returns the document id, title and links. A
  page that yields no static text is a typed `unavailable`, not a failed capture that a researcher
  retries with different arguments.
- **Artifact lookup is the §5 backbone.** One call returns the state a claim needs: PR open/merged
  with `merged_at`, a file at a commit, a commit or branch head, and check runs.

## Critical assessment

The value of this area is in what it refuses, not in what it wraps.

- **No book, media or papers integration exists as a conveyor research action today.** The strata
  and media modules are generic integrations; none of them returns a dossier-shaped hit, and the
  Python CLI is still the only thing that produces page spans. The brief's estimate of "seven tools"
  is six active tool groups (seven active operations plus the retired book query); the two second reads (`repo_read`, `media_transcript`) are
  where most of the risk sits, because both need engine capability the `HandlerRef` does not yet have.
- **The webscraper toolkit is still draft.** The raw `webscraper.scrape_url` / `scrape_bulk` actions
  exist (`research.rs:234-253`), but the research toolkit that composes them into evidence capture —
  store Markdown as a document, return id/title/links, fail a JS-only page as typed `unavailable` —
  does not. Wrapping the existing passthrough is not the same as the B03 contract.
- **The Github transport is write-shaped.** `github.rs` has the head/tree/pull calls the reads need,
  but no read-only blob-content method and no check-runs read. `artifact_lookup` therefore needs a
  small transport addition; it must not reuse the write path to read.
- **Rejected: shelling out to `scripts/research.py`.** The CLI writes files and reads
  `~/.config/research/env`; that is a developer machine contract, not a tenant-scoped action. The
  conveyor action must take its tenant, bearer and provider URL from configuration, not from a
  researcher's home directory.
- **Rejected: external handlers for tenant-scoped reads.** Any read that needs `X-Tenant-Id` is
  internal. Declaring it external would either drop the header or let a caller supply it.
- **Rejected: a substitute source.** A blog post summarising a book is not the book; a secondary
  source must be labelled as one in the text. The tools must make the substitute path unavailable
  rather than convenient.
- **Rejected: a repository document as a source capture.** A conveyor code path is an artefact
  (`kind = repo_path`), never a source id or a captured secondary source; `research.web_capture`
  of a GitHub blob/raw/tree/edit URL, raw host URL or repository path is refused by compose,
  merge and publish (`source_capture_invalid`). A retired book source cites a captured published
  secondary source by its own section heading or capture URL, never by a repository-path section.
- **A short external capture does not back conveyor implementation.** When the captured source
  body does not mention conveyor, a source claim asserting conveyor implementation or design is
  refused `claim_exceeds_capture`; the conveyor detail belongs to the repository design record as
  a conveyor claim. Research compose attributes repository-path claims to conveyor claims, promotes
  an artefact-only `repo_path` claim into `conveyor_claims` deterministically (or refuses a
  missing non-repo claim `artefact_claim_unresolved` naming the artefact and claim), and drops
  process-leak open questions (spec paths, truncation or document-read notes) before merge. The
  researcher prompt names `claims` (captured external source), `conveyor_claims` (repository or
  conveyor design), and the requirement that every artefact claim matches one of them by exact
  text.
- **The shelf's completeness is unresolved.** The strata shelf is private, and a 393-page PDF ingest
  was OOM-killed. That is an open question about capacity and coverage, not a proven defect of the
  integration and not a licence to cite a summary instead. The action reports what the shelf returns;
  the dossier records a missing edition as `open_question`.

## Tools and engine changes

Owned by B03 (each is one `ActionSpec` in `crates/actions/src/integrations/research_evidence.rs`):

1. `research.repo_snapshot` — internal; GitHub `branch_head` + `tree`.
2. `research.repo_read` — internal; GitHub blob read at a pinned sha (transport method added).
3. `research.book_query` — retired (owner ruling 2026-12-07); registered fail-closed action returns typed `unavailable` (`book_query retired`) and never queries strata-rag.
4. `research.media_search` — external-with-bearer if the live contract allows, else internal;
   media-discovery `POST /api/search`.
5. `research.media_transcript` — internal, or typed `unavailable` until #1674.
6. `research.papers_search` — internal; typed `unavailable` on an empty provider URL.
7. `research.web_capture` — internal composite; `webscraper.scrape_url` + documents store.
8. `research.artifact_lookup` — internal; GitHub PR/file/commit/branch state, sha, `merged_at`,
   check runs.

Shared engine changes are requested through **B08**, not restated here:

- a typed action outcome that carries `unavailable { reason }` / `not_found` distinct from a success
  with an empty collection, so a caller cannot read "unavailable" as "nothing exists";
- `HandlerRef` path templating or a body-carrying POST read, to unblock `media_transcript` (#1674);
- a documents-store hook an internal action can call to persist captured Markdown.

Registration follows `crates/actions/src/registry.rs`: `inventory::submit!` per spec,
`assert_registry_consistent` must stay green, and `migrations/0055_tool_platform.sql` is the schema
the toolkit registration lands on. Dossier persistence and ledger validation are **B04**'s data
model; this area produces evidence, it does not own the dossier table.

## Acceptance criteria

```gherkin
Feature: Research and evidence acquisition as builtin conveyor actions
  The research family gathers a dossier as tenant-scoped, provenance-carrying actions.

  @verify=B03.1
  Scenario: A snapshot pins the registers and templates to one commit
    Given a repository and a branch holding the blog registers and templates
    When research.repo_snapshot is invoked for that branch
    Then the result names the resolved commit sha and a blob sha for every matched path
    And a branch that cannot be resolved returns a typed unavailable, not an empty snapshot

  @verify=B03.2
  Scenario: A file is read at a pinned sha, never at a moving branch
    Given a repository, a commit sha and a path under the docs allow-list
    When research.repo_read is invoked
    Then the result carries the content, its blob sha and a content hash
    And a path outside docs/ or with traversal segments is refused, and a missing path is a typed not-found

  @verify=B03.3
  Scenario: The retired book query fails closed
    Given the retired research.book_query action
    When it is invoked with a question
    Then the result is a typed unavailable naming book_query retired
    And no book shelf request is made

  @verify=B03.4
  Scenario: Media search returns items or a typed unavailability
    Given the media service and its licence bearer
    When research.media_search is invoked with a query
    Then the result is the service's item list
    And a missing token or a 401 is a typed unavailable, not an empty result

  @verify=B03.5
  Scenario: A transcript is returned, or its absence is typed
    Given a media item id
    When research.media_transcript is invoked
    Then the transcript text is returned when the handler contract can express the read
    And otherwise the result is a typed unavailable, never a fabricated transcript

  @verify=B03.6
  Scenario: Papers fail closed when the literature provider is absent
    Given RESEARCH_LITERATURE_URL is empty
    When research.papers_search is invoked with a query
    Then the result is a typed unavailable naming the missing provider
    And the result is never an empty list that reads as "no literature exists"

  @verify=B03.7
  Scenario: A static page is stored as a Markdown evidence document
    Given a URL that serves static content
    When research.web_capture is invoked
    Then the captured Markdown is stored as a document and the result returns its id, title and links
    And a page that yields no static text is a typed unavailable, not a retry loop

  @verify=B03.8
  Scenario: An artefact lookup returns the state a claim needs
    Given a repository and a pull request, file, commit or branch reference
    When research.artifact_lookup is invoked
    Then the result carries the state, the sha, merged_at for a pull request, and its check runs
    And an unknown reference is a typed not-found rather than an invented state
```

Verify: B03.1 — `cargo nextest -p conveyor-actions --test research_evidence b03_1_repo_snapshot_pins`
Verify: B03.2 — `cargo nextest -p conveyor-actions --test research_evidence b03_2_repo_read_pins_sha`
Verify: B03.3 — `cargo nextest -p conveyor-actions --test research_evidence b03_3_book_query_returns_retired_unavailable`
Verify: B03.4 — `cargo nextest -p conveyor-actions --test research_evidence b03_4_media_search_unavailable`
Verify: B03.5 — `cargo nextest -p conveyor-actions --test research_evidence b03_5_media_transcript_typed`
Verify: B03.6 — `cargo nextest -p conveyor-actions --test research_evidence b03_6_papers_fail_closed`
Verify: B03.7 — `cargo nextest -p conveyor-actions --test research_evidence b03_7_web_capture_document`
Verify: B03.8 — `cargo nextest -p conveyor-actions --test research_evidence b03_8_artifact_lookup_state`

## Reuse sources

- `nonagentic_homepage/scripts/research.py:262` `book` — retired by the owner ruling of 2026-12-07; kept only as the historical page-span shape.
- `nonagentic_homepage/scripts/research.py:216` `media` — the search then transcript endpoint
  sequence reused for `research.media_search` and `research.media_transcript`.
- `nonagentic_homepage/scripts/research.py:179` `web` — the static-capture-then-store flow reused by
  `research.web_capture`.
- `nonagentic_homepage/scripts/research.py:347` `check_dossier` — the ledger discipline the evidence
  must satisfy (`ledger`, `:435`, delegates to it).
- `crates/actions/src/integrations/github.rs:298` `branch_head` and `:337` `tree` — reused directly
  by `research.repo_snapshot` to resolve a branch to a sha and list it.
- `crates/actions/src/integrations/research.rs:234` `webscraper.scrape_url` / `:245`
  `webscraper.scrape_bulk` — reused as the fetch primitive under `research.web_capture`.
- `crates/actions/src/spec.rs:912` `ActionSpec` and `crates/actions/src/registry.rs:199` / `:261`
  (`assert_registry_consistent`) — the registration pattern each new spec follows.
- `migrations/0055_tool_platform.sql` — the tool-platform schema the toolkit registration lands on.

## Build vs reuse

| Need | Decision | Why |
|---|---|---|
| Book query with page spans | Reuse the `research.py:262` contract; build an internal action | `HandlerRef::External` cannot set `X-Tenant-Id`, so the tenant must come from the caller's tenancy |
| Web evidence capture | Reuse `webscraper.scrape_url`; build a composite | The raw passthrough stores no Markdown document and produces no typed `unavailable` |
| Repo snapshot | Reuse `github.rs` `branch_head` + `tree` | The transport already exposes both reads |
| Repo read at a sha | Reuse the transport; build one read-only blob method | `github.rs` has no file-at-ref read and is write-shaped, so the write path must not be reused to read |
| Media search | Reuse the #688 bearer contract; external only while it holds, else internal | The engine already sends the bearer in `X-Tenant-Id` or `Authorization` |
| Media transcript | Build as typed `unavailable` until #1674 | `HandlerRef` has no path templating and a GET carries no body |
| Papers search | Build internal, fail closed | No provider exists in conveyor; an empty result would read as "no literature" |

## Risks

- **`media_transcript` blocked on #1674** — effect: the read cannot be declared today; mitigation:
  ship a typed `unavailable` and let the scenario assert the refusal, switching to the read when B08
  lands templating or a body-carrying POST read.
- **Private shelf coverage and a 393-page PDF OOM** — effect: a cited edition may be missing;
  mitigation: record it as an `open_question`, never cite a summary substitute.
- **Write-shaped GitHub transport** — effect: a naive read piggybacks the `create_*` / `open_pull`
  path; mitigation: a small read-only blob addition reviewed in the module, not a reuse of the
  write path to read.
- **Media header contract is open** — effect: `media_search` may be declared with the wrong kind;
  mitigation: confirm against the live service and fall back to internal.
- **Empty versus unavailable** — effect: a caller reads "nothing exists" as fact; mitigation: typed
  `unavailable` / `not_found` distinct from an empty collection, and papers fail closed.

## Dependencies

- **B01** — programme and delivery model; supplies the unit, project and card the research action runs
  in.
- **B04** — dossier and evidence data model; owns the dossier table and ledger validation this area
  feeds. B03 produces evidence; B04 persists and checks it.
- **B08** — engine enablers; owns the typed `unavailable` outcome, `HandlerRef` templating / POST read
  (#1674) and the documents hook.
- Unit issue **#1711** (inception) and rollup **#1709**.

## Out of scope

- Writing article prose. Research and writing are separate steps; B05 owns authoring.
- The dossier schema, its persistence and the `ledger` check — B04 and B06.
- Publishing and retrieval verification — B07.
- A literature provider implementation: B03 consumes `RESEARCH_LITERATURE_URL`; the provider is
  another lane's work.
- Rendering figures or sourcing images — B09 §11.

## Open questions

- **Does the live media header contract still admit an external bearer?** The `research.rs:9-20`
  comment says it does since #688; the design keeps `media_search` external only while that holds and
  otherwise internal. Confirm against the live service before declaring the kind.
- **When does #1674 land?** `media_transcript` is blocked on path templating or a body-carrying POST
  read. Until then it is a typed `unavailable`, and the scenario asserts the refusal rather than the
  transcript.
- **Is the private book shelf complete for the editions the corpus cites?** The shelf is private and a
  393-page PDF ingest was OOM-killed; whether the required editions are ingestable within the current
  memory envelope is unresolved. Record a missing edition as `open_question`; do not treat the shelf
  as complete, and do not treat the OOM as proof the integration is broken.
- **Which GitHub read backs `repo_read`?** The transport today has `tree` and `commit_tree` but no
  single read-only blob-content method; adding one is a small transport change whose exact shape
  belongs to the module review.
