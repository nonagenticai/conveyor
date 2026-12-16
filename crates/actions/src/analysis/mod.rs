#![forbid(unsafe_code)]
//! `analyse.*` — the workspace analysis library, exposed as invocable actions.
//!
//! The arithmetic and the checks live in `crates/analysis`, which is a pure library: it opens no
//! connection, mints no id and reads no clock. This module is the persistence adapter and nothing
//! more — it loads a document's verified bytes through the existing `documents` path, hands them
//! to the library with the page's URL, and returns the report.
//!
//! `analyse.site` is `effect = read` and `idempotent = true`: it writes no row and emits no event,
//! so a replay returns the same report and the engine's idempotency claim is not needed to make
//! that true. Its optional crawl inputs (`sitemap_crawl`, `sitemap`, `competitor_urls`) expand the
//! sitemap and named pages through the `webscraper` service inside the allow-list; with no new
//! input the action still reads only the stored document. `analyse.assess` can spend via its
//! optional `include_llm` model leg, so it declares `effect = spend` and the `model:write` scope.

pub mod actions;
pub mod app;
pub mod assess;
pub mod brand;
pub mod brand_extract;
pub mod content;
pub mod critique;
pub mod frames;
pub mod icp;
pub mod inspect;
pub mod ocr;
pub mod report;
pub mod video;
pub mod vision;
