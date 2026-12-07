# The captured web-scraper contract

The capture comes from the reference service, never from this crate. A lock regenerated from the
rewrite cannot fail for the reason `--check-lock` exists.

| path | what it is |
|---|---|
| `webscraper/openapi.lock.json` | the OpenAPI 3.1 document the reference serves (6 paths, 6 operations) |
| `webscraper/manifest.json` | provenance: capture time, source commit, operation and schema counts; `dropped` is empty |
| `fixtures/` | 12 synthetic pages, served by any static file server |
| `cases.txt` | the capture cases: `name\|METHOD\|path\|body`, `{BASE}` = the fixture base URL |
| `webscraper/golden/` | one request/response pair per case, 19 of them |

Regenerate, never hand-edit:

```sh
# the reference service, locally, with auth off and only the fixture host allowed past its SSRF guard
PYTHONPATH=src ENABLE_AUTH=false ENVIRONMENT=development ENABLE_DOCS=true PORT=19119 \
  SSRF_ALLOWED_HOSTS='["127.0.0.1"]' .venv/bin/uvicorn main:app --host 127.0.0.1 --port 19119
python3 -m http.server 18900 --bind 127.0.0.1 --directory contract/fixtures

contract/capture.sh --live http://127.0.0.1:19119 --source-commit <sha>
contract/capture-goldens.sh --live http://127.0.0.1:19119 --fixtures http://127.0.0.1:18900
```

No service address is stored in the tree; URLs are supplied at capture time.

## What the reference actually returns

Measured from the goldens, because it decides how much of this is portable:

- **`text_content` is Markdown, not plain text.** Headings (`#`, `##`), lists (`- item`), tables
  (`| Name | Value |` with a `|---|---|` separator row), and links rendered as
  `[text](absolute-url)` — relative hrefs are resolved against the page URL.
- **`markdown_content`** is the same rendering applied to the whole page rather than the extracted
  body.
- **`links[]`** is `{text, url, rel, type, score}`; `type` is `internal`/`external` and `score` is the
  reference's own link-scoring heuristic (e.g. `0.98`, `1.0`).
- **`images[]`** is `{src, alt, title, width, height, srcset, content_base64, mime_type, byte_size}`
  with `src` absolutised.
- **`extracted_data`** is the CSS-schema records (`baseSelector` + per-field `selector`).
- The SSRF guard refuses loopback/private/link-local targets with a `400` `HTTP_400` error, which is
  captured as the `blocked_address` golden.

## The declared surface (every request field, and what happens to it)

A field either has the effect below or is refused `422` **naming the field** — no field is
silently ignored. The refusal message starts with the field name and states the missing backend.

| field | served effect |
|---|---|
| `url`, `urls`, `timeout`, `user_agent`, `headers`, `cookies`, `link_query`, `sort_links_by_score`, `extraction_schema` | implemented (see the parity goldens) |
| `scraper_type` = `httpx`/`auto` | implemented (`HttpxScraper`) |
| `scraper_type` = `playwright`/`scrapy`/`curl_cffi` | refused by name |
| `javascript_enabled`, `stealth`, `virtual_scroll`, `screenshot`, `wait_for_selector`, `wait_until` | refused by name (browser backend absent) |
| `viewport_width` / `viewport_height` at their defaults (1920 × 1080) | accepted (no render to size) |
| `viewport_width` / `viewport_height` otherwise | refused by name: only a browser render is affected |
| `no_cache` | **always effectively true**: the service has no cache; every fetch is live. Accepted with either value |
| `delay` | bulk: the interval between fetches, clamped to 0–10 s. `scrape/url` makes one request, so there is no interval to delay |
| `follow_links`, `max_depth` > 1, `allowed_domains` | refused by name (crawl tier C-1 not built) |
| `download_images` | refused by name (image bytes need the document store, tier D-3) |
| `auth_config` | refused by name (needs a credential store and a browser login) |

Two answers carry a stable machine code instead of `HTTP_<status>`:

| condition | answer |
|---|---|
| an `extraction_schema` whose base or field selector is invalid, or whose base selector yields no records | `422` with `error.code = "schema_error"`, naming the selector — never an empty array |
| a response body past the cap | `413` with `error.code = "payload_too_large"`; the body is not buffered to measure it |

**Response-size cap.** `MAX_RESPONSE_BYTES`, default **8 MiB** (8 × 1024 × 1024). The read stops at
the cap; `Content-Length` is not trusted.

## Deviations (declared, not silently ignored)

| capability | state in `apps/research` | why |
|---|---|---|
| `scraper_type` = `playwright` / `scrapy` / `curl_cffi` | refused **by name** (`422`, the field is named in the error) | these need a JS engine, a crawl engine and a Chrome TLS/JA3 stack; none has a Rust equivalent in this workspace |
| `javascript_enabled`, `stealth`, `virtual_scroll`, `screenshot`, `wait_for_selector`, `wait_until` | refused by name for the same reason | every one of them forces the browser backend |
| `text_content` rendering | **the BeautifulSoup boilerplate-strip baseline is ported verbatim; trafilatura is not** | trafilatura has no Rust counterpart. The baseline is deterministic and portable: remove `script/style/noscript/nav/header/footer/aside/form`, drop consent/dialog containers by class/id/role/aria, linearise tables, normalise whitespace. The reference itself falls back to this baseline whenever the primary extractor retains less than `MIN_RATIO` of it |

The parity test compares each text field exactly where the baseline won in the reference, and inside
a declared similarity bound elsewhere — the bound and the reason live with the test, never as a
silent pass.

---

# The discovery contract (`contract/discovery/`)

`openapi.lock.json` is the **declared** document of the discovery service
(`conveyor-research-discovery`, `:8810`). Unlike the webscraper's lock it is not a capture — the
service is new, so there is no reference to capture from. It is authored with the service, and
`conveyor-research-discovery --check-lock` refuses a route the document does not carry, or an
operation the router does not serve.

## Sources and what they implement

| adapter | search | references | citations | auth (all optional) |
|---|---|---|---|---|
| `semantic_scholar` | yes | yes | yes | `SEMANTIC_SCHOLAR_API_KEY` → `x-api-key` |
| `arxiv` | yes | no | no | — |
| `pubmed` | yes | yes | yes | `PUBMED_API_KEY` → `api_key` |
| `europe_pmc` | yes | yes | yes | — |
| `crossref` | yes | yes | **no** | `CROSSREF_MAILTO` → `mailto` |
| `openalex` | yes | yes | yes | `OPENALEX_MAILTO` → `mailto` |
| `core` | yes | no | no | `CORE_API_KEY` → `Authorization: Bearer` |
| `openlibrary` | yes | no | no | — |
| `google_books` | yes | no | no | `GOOGLE_BOOKS_API_KEY` → `key` |

A route that needs a capability the named source lacks answers **`422 source_lacks_graph`**, never
`[]`: an empty list would claim the paper cites nothing. Cross-Ref exposes references but not citing
works, so its `citations` is `false` rather than a lie.

## The rules that hold across adapters

- **Identifiers are normalised when a work is built**, not at query time: DOI lowercased with the
  `https://doi.org/` prefix stripped, arXiv version suffix stripped, OpenAlex short id uppercased.
  Two sources that know one DOI under different spellings are one work.
- **Dedupe is transitive** — a DOI from one source and an arXiv id from another join through a third
  source that knows both.
- **A source failure is never an empty result.** Every failure is a row in `sources_failed`; the
  other sources still answer. The circuit breaker opens after five consecutive failures and
  half-opens 60 s later.
- **No database, no embeddings**: every answer is live. The citation graph this unit exposes is the
  one the sources publish; the persistent graph and the conveyor scoring rubric are separate units.

Deployment configuration is `DISCOVERY_<SOURCE>_URL` (per adapter, defaulting to the public base
URL) plus the keys above; `PORT` defaults to 8810.

## The graph store (`discovery-migrations/`)

The discovery service owns a second database, for the citation graph only. Its migrations live in
`apps/research/discovery-migrations/` — not `apps/research/migrations/`, which is the media
service's schema: one service = one database = one role.

| table | purpose |
|---|---|
| `discovery_work` | one work per tenant and normalised id; the payload is the serialised `Work` |
| `discovery_edge` | `citing → cited`, per source, with `observed_at` refreshed on re-observation |
| `discovery_snowball_job` | one traversal run; `expires_at` is 30 days from start |

All three carry `tenant_id` with `ENABLE` + `FORCE` row-level security, and the policy reads
`app.tenant_id` through `discovery_current_tenant()`. Every store query opens a transaction and
sets the tenant with `set_config('app.tenant_id', $1, true)` — the transaction-local form, which is
what survives PgBouncer's transaction pooling. A connection with no tenant set reads nothing.

`POST /api/discovery/snowball` walks the stored edges breadth-first (depth ≤ 3, ≤ 500 works) and
asks upstream only for a frontier node whose edges are not stored; the answer is the recursive-CTE
traversal over the graph, so a partially failed run still returns what it learned. Edges and works
are kept forever; job rows expire. The service never scores anything — conveyor owns the rubric.

Configuration: `DATABASE_URL` (absent is supported: the live routes answer and the snowball refuses
`503 store_unconfigured`), `DB_MAX_CONNECTIONS` (default 5).
