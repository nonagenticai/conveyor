//! @verify=B07.1 — `blog.og_render` stores a 1200×630 PNG document.
//!
//! Then: the action stores one PNG document and reports `width = 1200`, `height = 630`; the
//! stored PNG's own IHDR carries those dimensions, and the title is at most three lines.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{invoke, registry};
use serde_json::{Value, json};
use uuid::Uuid;

const TITLE: &str = "One branch, one commit, one pull request, no merge";

fn card_input(title: &str) -> Value {
    json!({
        "title": title,
        "claim": "A reviewed article about publishing exactly one pull request.",
        "series": "Lineage",
        "audience": "engineers",
        "og_slug": "lineage-article",
    })
}

fn request(action: &str, user_id: Uuid, input: Value) -> conveyor_actions::InvokeRequest {
    conveyor_actions::InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: user_id,
        actor_kind: "user".to_owned(),
        role: conveyor_auth::Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some(format!("rid-{}", action.replace('.', "-"))),
        trace_id: Some("trace-b07".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stores_card_png() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "blog.og_render",
            seeded.user_id,
            json!({
                "title": TITLE,
                "claim": "A reviewed article about publishing exactly one pull request.",
                "series": "Lineage",
                "audience": "engineers",
                "og_slug": "lineage-article",
            }),
        ),
    )
    .await
    .expect("the card renders");

    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["width"], json!(1200));
    assert_eq!(output["height"], json!(630));
    assert_eq!(output["content_type"], json!("image/png"));
    let lines = output["title_lines"].as_array().expect("title lines");
    assert!(
        lines.len() <= 3,
        "the title is at most three lines: {lines:?}"
    );
    assert!(TITLE.chars().count() <= 60);
    assert!(
        output["document_id"]
            .as_str()
            .is_some_and(|id| Uuid::parse_str(id).is_ok()),
        "the action returns the stored document id"
    );

    // The stored bytes are a real PNG whose own header is 1200×630 — not merely the report.
    let id = Uuid::parse_str(output["document_id"].as_str().expect("id")).expect("uuid");
    let (object_key, content_hash): (String, String) =
        sqlx::query_as("SELECT object_key, content_hash FROM document WHERE id = $1")
            .bind(id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the stored document row");
    assert_eq!(content_hash.len(), 64, "the content hash is sha256");
    let objects = conveyor_actions::integrations::objects::Objects::from_env()
        .expect("the in-memory object backend");
    let bytes = objects
        .get(&object_key)
        .await
        .expect("the stored PNG bytes");
    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]
    );
    assert_eq!(&bytes[12..16], b"IHDR");
    let width = u32::from_be_bytes(bytes[16..20].try_into().expect("width"));
    let height = u32::from_be_bytes(bytes[20..24].try_into().expect("height"));
    assert_eq!(
        (width, height),
        (1200, 630),
        "the stored PNG is the OG card size"
    );

    // The success above wrote exactly one document; the refusals below must write none.
    let documents_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the documents");

    // A 61-character title is refused, never truncated.
    let long_title = "a".repeat(61);
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "blog.og_render",
            seeded.user_id,
            json!({
                "title": long_title,
                "claim": "A reviewed article about publishing exactly one pull request.",
                "series": "Lineage",
                "audience": "engineers",
                "og_slug": "lineage-article",
            }),
        ),
    )
    .await
    .expect_err("a 61-character title is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.field == "title" && error.code == "title_too_long"),
        "the refusal names the over-long title: {refused:?}"
    );

    // A title that would need a fourth line is refused too: four 15-character words do not fit
    // in three 30-character lines. It is refused, not truncated to three lines.
    let four_lines = "aaaaaaaaaaaaaaa bbbbbbbbbbbbbbb ccccccccccccccc ddddddddddddddd";
    assert_eq!(four_lines.chars().count(), 63);
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "blog.og_render",
            seeded.user_id,
            json!({
                "title": four_lines,
                "claim": "A reviewed article about publishing exactly one pull request.",
                "series": "Lineage",
                "audience": "engineers",
                "og_slug": "lineage-article",
            }),
        ),
    )
    .await
    .expect_err("a title needing a fourth line is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert!(
        refused.errors.iter().any(|error| error.field == "title"),
        "the refusal names the title: {refused:?}"
    );

    let documents_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the documents");
    assert_eq!(
        documents_after, documents_before,
        "a refused card writes no document"
    );
}

/// @verify=R04.3 — the fourth-line refusal is removed as unreachable.
///
/// Measured: a title needs at least 63 characters to greedy-wrap to four lines at 30 characters
/// per line — two adjacent line pairs each summing to at least 30, plus the three break spaces;
/// the minimum is word lengths 1/29/1/29 (1 + 29 + 1 + 29 + 3 = 63). The 60-character cap makes
/// that unreachable, so a title that *would* need four lines uncapped is refused by the cap code,
/// never `title_too_many_lines`; a title exactly at the cap renders three lines or fewer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fourth_line_refused_or_removed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The shortest title that wraps to four lines uncapped, at the current wrap width.
    let four_lines = format!("{} {} {} {}", "x", "x".repeat(29), "x", "x".repeat(29));
    assert_eq!(four_lines.chars().count(), 63);
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("blog.og_render", seeded.user_id, card_input(&four_lines)),
    )
    .await
    .expect_err("a title needing a fourth line is over the cap and refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.field == "title" && error.code == "title_too_long"),
        "the cap refuses the four-line title: {refused:?}"
    );
    assert!(
        !refused
            .errors
            .iter()
            .any(|error| error.code == "title_too_many_lines"),
        "the fourth-line branch is removed: {refused:?}"
    );

    // A 61-character title is refused by the cap, not by a fourth-line check.
    let over_cap = "x".repeat(61);
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("blog.og_render", seeded.user_id, card_input(&over_cap)),
    )
    .await
    .expect_err("a 61-character title is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.field == "title" && error.code == "title_too_long"),
        "a 61-character title is refused with the cap code: {refused:?}"
    );

    // A title exactly at the cap, worded to force the most lines it can, still renders three or
    // fewer. 15/15/15 copies plus a 12 make exactly 60 characters.
    let at_cap = format!(
        "{} {} {} {}",
        "x".repeat(15),
        "x".repeat(15),
        "x".repeat(15),
        "x".repeat(12)
    );
    assert_eq!(at_cap.chars().count(), 60);
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("blog.og_render", seeded.user_id, card_input(&at_cap)),
    )
    .await
    .expect("a title at the cap renders");
    assert!(outcome.status == 201, "{}", outcome.body);
    let lines = outcome.body["output"]["title_lines"]
        .as_array()
        .expect("title lines");
    assert!(
        lines.len() <= 3,
        "a title at the cap renders three lines or fewer: {lines:?}"
    );
}

/// @verify=R10.1 — a re-introduced fourth line is caught.
///
/// The fourth-line branch was deleted (R04) because the 60-character cap makes it unreachable: a
/// title needs at least 63 characters to greedy-wrap to four 30-character lines (1/29/1/29 plus
/// the three break spaces). This guard exercises the real wrap through `compose_card` across
/// titles at and below the cap — including one-character words and a word longer than the wrap
/// width — and asserts the card never lays out a fourth line. It pins the cap (60) and the line
/// limit (3), so changing either, or reintroducing a branch that emits or refuses a fourth line,
/// turns it red.
#[test]
fn fourth_line_reintroduction_is_caught() {
    use conveyor_actions::blog::og::{OgRenderIn, TITLE_MAX_CHARS, TITLE_MAX_LINES, compose_card};

    assert_eq!(TITLE_MAX_CHARS, 60, "the guard pins the 60-character cap");
    assert_eq!(TITLE_MAX_LINES, 3, "the guard pins the three-line limit");

    fn input(title: &str) -> OgRenderIn {
        OgRenderIn {
            title: title.to_owned(),
            claim: "A reviewed article about a real, measured thing.".to_owned(),
            series: "Lineage".to_owned(),
            audience: "engineers".to_owned(),
            og_slug: "lineage-article".to_owned(),
            template: None,
        }
    }

    // Every title is within the cap; the word shapes sweep the wrap boundary.
    let titles = [
        // Thirty one-character words: 30 letters + 29 spaces = 59 characters.
        vec!["a"; 30].join(" "),
        // A word longer than the 30-character wrap width keeps its own line.
        format!("{} tail", "x".repeat(45)),
        // A word exactly at the wrap width, then a near-width word: 30 + 1 + 29 = 60.
        format!("{} {}", "x".repeat(30), "y".repeat(29)),
        // Four words summing to exactly 60 characters: the most lines the cap can force.
        format!(
            "{} {} {} {}",
            "x".repeat(15),
            "x".repeat(15),
            "x".repeat(15),
            "x".repeat(12)
        ),
    ];

    for title in &titles {
        assert!(
            title.chars().count() <= TITLE_MAX_CHARS,
            "{title:?} is within the cap"
        );
        let card = compose_card(&input(title))
            .unwrap_or_else(|error| panic!("{title:?}: {}", error.detail));
        assert!(
            card.title_lines.len() <= TITLE_MAX_LINES,
            "{title:?} => {:?}",
            card.title_lines
        );
        let rendered = card.svg.matches("font-weight=\"bold\"").count();
        assert_eq!(
            rendered,
            card.title_lines.len(),
            "the card emits one title <text> per line: {title:?}"
        );
        assert!(
            rendered <= TITLE_MAX_LINES,
            "{title:?} must never emit a fourth line"
        );
        assert!(
            card.title_lines.iter().all(|line| !line.trim().is_empty()),
            "{title:?} => {:?}",
            card.title_lines
        );
    }

    // The shortest title that greedy-wraps to four lines uncapped is 63 characters, so the cap —
    // not a fourth-line branch — refuses it.
    let four_lines_uncapped = format!("{} {} {} {}", "x", "x".repeat(29), "x", "x".repeat(29));
    assert_eq!(four_lines_uncapped.chars().count(), 63);
    let error = compose_card(&input(&four_lines_uncapped)).expect_err("over the cap");
    assert!(
        error
            .errors
            .iter()
            .any(|error| error.code == "title_too_long"),
        "the cap refuses the four-line title: {error:?}"
    );
    assert!(
        !error
            .errors
            .iter()
            .any(|error| error.code == "title_too_many_lines"),
        "the fourth-line branch is deleted: {error:?}"
    );

    // The cap is exactly 60: a 60-character title renders, a 61-character title is refused.
    let at_cap = "x".repeat(60);
    let card = compose_card(&input(&at_cap)).expect("60 characters renders");
    assert!(
        card.title_lines.len() <= TITLE_MAX_LINES,
        "{:?}",
        card.title_lines
    );
    let over_cap = "x".repeat(61);
    let error = compose_card(&input(&over_cap)).expect_err("61 is over the cap");
    assert!(
        error
            .errors
            .iter()
            .any(|error| error.code == "title_too_long"),
        "the cap is exactly 60: {error:?}"
    );
}

/// @verify=R04.4 — the 60-character cap is still enforced.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn title_cap_enforced() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let over_cap = "x".repeat(61);
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("blog.og_render", seeded.user_id, card_input(&over_cap)),
    )
    .await
    .expect_err("a 61-character title is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.field == "title" && error.code == "title_too_long"),
        "the refusal is the title-cap code: {refused:?}"
    );
}
