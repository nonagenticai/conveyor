//! #2377 U2 — the book campaign actions over the real action surface.
//!
//! `cargo test -p conveyor-actions --test book_campaign`.
//!
//! @verify=BOOK-EDITIONS `editions_ensure_and_list`: eight language editions per product, with
//! bucket/asset presence derived from attached conveyor documents.
//! @verify=BOOK-ASSETS `asset_import_is_idempotent`: an import stores one document and manifest
//! row; a replay returns the same document and imports zero new rows.
//! @verify=BOOK-REQUEST `request_create_one_lead_one_email`: a request creates one lead card and
//! one email-log row; a same-address repeat inside 10 minutes returns the existing outcome; the
//! 3/day per-address cap refuses the fourth request.
//! @verify=BOOK-TOKENS `download_token_lifecycle`: non-mutating read, audio mint without
//! consuming, atomic consume, second consume refused, expired refused, signed delivery read.
//! @verify=BOOK-FOLLOWUP `followup_step_start_at`: the follow-up card cannot move before
//! `start_at` and the 40-day step fires once only when `start_at <= now()`.
//! @verify=BOOK-WAITLIST `waitlist_backfill_is_idempotent`: waitlisted requests are backfilled
//! once their edition lands; a replay queues zero.
//! @verify=BOOK-INTERVIEW `interview_event_idempotent`: one ending's `event_key` records once.
//! @verify=BOOK-COACHING `coaching_lifecycle`: one conversation per reader, one live session,
//! idempotent messages, partials persisted, completion detected once, summary written once to
//! the card, and a second finalize does not double-write.
//! @verify=BOOK-REAPER `coaching_reap_and_revive`: the 15-minute reaper abandons an idle live
//! session and a new message revives it with a monotonic epoch.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{ActionError, Authority, InvokeRequest, Precondition};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

const EPUB_B64: &str = "UEsDBGVwdWIgdGVzdCBwYXlsb2Fk";
const EPUB_SHA: &str = "83c7120cd98b8ff38b5bc903e86b9f107cf8ea6b8177770275dc296153e1e5dd";
const AUDIO_B64: &str = "SUQzBAAAYXVkaW8gdGVzdCBwYXlsb2Fk";
const AUDIO_SHA: &str = "2798de1ced282dbe4937d9858718af3e36420c44d72c62df0e35ee76a59e2592";
const HANDLE_SECRET: &str = "test-book-handle-secret";

async fn invoke_raw(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
    precondition: Option<Precondition>,
) -> Result<Value, ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Role,
            request_id: Some(format!("rid-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .map(|outcome| {
        assert!(
            matches!(outcome.status, 200 | 201),
            "{action}: {}",
            outcome.body
        );
        outcome.body["output"].clone()
    })
}

async fn call(pg: &support::Pg, seeded: &support::Seeded, action: &str, input: Value) -> Value {
    invoke_raw(pg, seeded, action, input, None)
        .await
        .unwrap_or_else(|error| panic!("{action}: {error:?}"))
}

async fn refused(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> ActionError {
    invoke_raw(pg, seeded, action, input, None)
        .await
        .err()
        .unwrap_or_else(|| panic!("{action} unexpectedly succeeded"))
}

async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    support::set_env("CONVEYOR_BOOK_HANDLE_SECRET", HANDLE_SECRET);
    support::set_env("CONVEYOR_S3_BACKEND", "memory");
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    (pg, seeded)
}

async fn seed_board(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid) {
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Book campaign fixture') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("BOOK-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name)
         VALUES ($1, $2, 'Book board') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("list");
    for (code, label) in [("feature", "Feature"), ("crm_lead", "Lead")] {
        sqlx::query(
            "INSERT INTO card_type (tenant_id, code, label)
             VALUES ($1, $2, $3)
             ON CONFLICT (tenant_id, code) DO NOTHING",
        )
        .bind(seeded.tenant_id)
        .bind(code)
        .bind(label)
        .execute(&pg.super_pool)
        .await
        .expect("card type");
    }
    (board, list)
}

async fn import_asset(
    pg: &support::Pg,
    seeded: &support::Seeded,
    language: &str,
    kind: &str,
) -> Value {
    let (bytes_b64, sha) = if kind == "audio" {
        (AUDIO_B64, AUDIO_SHA)
    } else {
        (EPUB_B64, EPUB_SHA)
    };
    call(
        pg,
        seeded,
        "book.asset_import",
        json!({
            "language": language,
            "asset_kind": kind,
            "source_bucket": "book-common-practice",
            "source_key": format!("{language}.{}", if kind == "audio" { "mp3" } else { "epub" }),
            "content_sha256": sha,
            "content_base64": bytes_b64,
        }),
    )
    .await
}

async fn create_card_direct(
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: Uuid,
    list: Uuid,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position, meta)
         SELECT $1, $2, $3, t.id, 'Coaching case', 0, '{}'::jsonb
           FROM card_type t
          WHERE t.tenant_id = $1 AND t.code = 'feature'
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .bind(list)
    .fetch_one(&pg.super_pool)
    .await
    .expect("card")
}

/// @verify=book-editions
#[tokio::test]
async fn editions_ensure_and_list() {
    let (pg, seeded) = fixture().await;
    let ensured = call(&pg, &seeded, "book.editions_ensure", json!({})).await;
    assert_eq!(ensured["product_key"], "common-practice");
    let editions = ensured["editions"].as_array().expect("editions");
    assert_eq!(editions.len(), 8, "{ensured}");
    let codes: Vec<&str> = editions
        .iter()
        .map(|edition| edition["language"].as_str().expect("language"))
        .collect();
    assert_eq!(codes, ["en", "nl", "pl", "fr", "es", "de", "ar", "he"]);
    assert!(
        editions
            .iter()
            .all(|edition| edition["epub_present"] == false)
    );

    let listed = call(
        &pg,
        &seeded,
        "book.editions_list",
        json!({"language": "ar"}),
    )
    .await;
    let listed_editions = listed["editions"].as_array().expect("editions");
    assert_eq!(listed_editions.len(), 1);
    assert_eq!(listed_editions[0]["dir"], "rtl");
    assert_eq!(listed_editions[0]["language"], "ar");
}

/// @verify=book-assets
#[tokio::test]
async fn asset_import_is_idempotent() {
    let (pg, seeded) = fixture().await;
    let first = import_asset(&pg, &seeded, "en", "epub").await;
    assert_eq!(first["imported"], true, "{first}");
    assert_eq!(first["content_hash"], EPUB_SHA);
    let document_id = first["document_id"]
        .as_str()
        .expect("document id")
        .to_owned();

    let replay = import_asset(&pg, &seeded, "en", "epub").await;
    assert_eq!(replay["imported"], false, "{replay}");
    assert_eq!(replay["document_id"], document_id);

    let manifest_rows: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM book_asset_import WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("manifest count");
    assert_eq!(manifest_rows, 1, "a replay imports zero new rows");

    let audio = import_asset(&pg, &seeded, "en", "audio").await;
    assert_eq!(audio["imported"], true);

    let listed = call(
        &pg,
        &seeded,
        "book.editions_list",
        json!({"language": "en"}),
    )
    .await;
    let edition = &listed["editions"][0];
    assert_eq!(edition["epub_present"], true, "{listed}");
    assert_eq!(edition["audio_present"], true, "{listed}");
    assert_eq!(edition["epub_document_id"], document_id);
}

/// @verify=book-request
#[tokio::test]
async fn request_create_one_lead_one_email() {
    let (pg, seeded) = fixture().await;
    let (board, list) = seed_board(&pg, &seeded).await;
    import_asset(&pg, &seeded, "en", "epub").await;

    let created = call(
        &pg,
        &seeded,
        "book.request_create",
        json!({
            "email": "reader@example.com",
            "language": "en",
            "lead_list_id": list,
            "lead_board_id": board,
        }),
    )
    .await;
    assert_eq!(created["state"], "issued", "{created}");
    assert_eq!(created["duplicate"], false);
    assert!(created["token"].is_string(), "{created}");
    let request_id = created["request_id"]
        .as_str()
        .expect("request id")
        .to_owned();
    assert!(created["lead_card_id"].is_string(), "{created}");

    let repeat = call(
        &pg,
        &seeded,
        "book.request_create",
        json!({
            "email": "reader@example.com",
            "language": "en",
            "lead_list_id": list,
            "lead_board_id": board,
        }),
    )
    .await;
    assert_eq!(repeat["duplicate"], true, "{repeat}");
    assert_eq!(repeat["request_id"], request_id);

    let requests: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM book_request WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("request count");
    let emails: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM book_email_log WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("email count");
    let cards: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM card WHERE tenant_id = $1 AND meta->>'lead_source' = 'book'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("lead card count");
    assert_eq!(requests, 1, "one request for the repeat");
    assert_eq!(emails, 1, "one email-log row for the repeat");
    assert_eq!(cards, 1, "one lead card for the repeat");

    // The fourth public request for one address inside 24 h trips the 3/day cap.
    for language in ["en", "nl", "pl"] {
        call(
            &pg,
            &seeded,
            "book.request_create",
            json!({"email": "cap@example.com", "language": language}),
        )
        .await;
    }
    let limited = refused(
        &pg,
        &seeded,
        "book.request_create",
        json!({"email": "cap@example.com", "language": "fr"}),
    )
    .await;
    assert_eq!(limited.status, 429, "{limited:?}");
    assert_eq!(limited.code, "rate_limited");
}

/// @verify=book-tokens
#[tokio::test]
async fn download_token_lifecycle() {
    let (pg, seeded) = fixture().await;
    import_asset(&pg, &seeded, "en", "epub").await;
    import_asset(&pg, &seeded, "en", "audio").await;

    let issued = call(
        &pg,
        &seeded,
        "book.downloads_issue",
        json!({"email": "token@example.com", "language": "en"}),
    )
    .await;
    let token = issued["token"].as_str().expect("token").to_owned();
    let request_id = issued["request_id"]
        .as_str()
        .expect("request id")
        .to_owned();

    let read = call(&pg, &seeded, "book.downloads_read", json!({"token": token})).await;
    assert_eq!(read["state"], "issued", "{read}");
    assert_eq!(read["epub_ready"], true);
    assert_eq!(read["audio_ready"], true);
    // The read is non-mutating: consuming afterwards still succeeds.
    let audio = call(
        &pg,
        &seeded,
        "book.downloads_audio_mint",
        json!({"token": token, "country": "nl"}),
    )
    .await;
    assert_eq!(audio["state"], "ready", "{audio}");
    let audio_handle = audio["handle"].as_str().expect("audio handle").to_owned();
    let still_issued = call(&pg, &seeded, "book.downloads_read", json!({"token": token})).await;
    assert_eq!(
        still_issued["state"], "issued",
        "audio mint is non-consuming"
    );

    let consumed = call(
        &pg,
        &seeded,
        "book.downloads_consume",
        json!({"token": token, "country": "nl"}),
    )
    .await;
    assert_eq!(consumed["state"], "consumed", "{consumed}");
    let handle = consumed["handle"].as_str().expect("handle").to_owned();
    assert!(
        consumed["download_url"]
            .as_str()
            .unwrap_or_default()
            .contains("h=")
    );

    let second = refused(
        &pg,
        &seeded,
        "book.downloads_consume",
        json!({"token": token}),
    )
    .await;
    assert_eq!(second.status, 410, "{second:?}");
    assert_eq!(second.code, "download_consumed");
    let after_consume = refused(&pg, &seeded, "book.downloads_read", json!({"token": token})).await;
    assert_eq!(after_consume.status, 410);
    let audio_after = refused(
        &pg,
        &seeded,
        "book.downloads_consume",
        json!({"token": token}),
    )
    .await;
    assert_eq!(audio_after.code, "download_consumed");

    let delivery = call(
        &pg,
        &seeded,
        "book.delivery_read",
        json!({"h": handle, "include_bytes": true}),
    )
    .await;
    assert_eq!(delivery["kind"], "epub", "{delivery}");
    assert_eq!(delivery["content_hash"], EPUB_SHA);
    assert_eq!(delivery["content_base64"], EPUB_B64);
    assert_eq!(delivery["filename"], "common-practice-en.epub");
    assert_eq!(delivery["product_key"], "common-practice");

    let audio_delivery = call(
        &pg,
        &seeded,
        "book.delivery_read",
        json!({"h": audio_handle, "include_bytes": true}),
    )
    .await;
    assert_eq!(audio_delivery["kind"], "audio", "{audio_delivery}");
    assert_eq!(audio_delivery["content_hash"], AUDIO_SHA);
    let tampered = refused(
        &pg,
        &seeded,
        "book.delivery_read",
        json!({"h": format!("{handle}tampered")}),
    )
    .await;
    assert_eq!(tampered.status, 410);

    // Expired tokens are refused by read, consume and audio-mint, then marked by expire.
    let expiring = call(
        &pg,
        &seeded,
        "book.downloads_issue",
        json!({"request_id": request_id}),
    )
    .await;
    let expired_token = expiring["token"].as_str().expect("token").to_owned();
    sqlx::query(
        "UPDATE book_download_token SET expires_at = now() - interval '1 minute'
          WHERE tenant_id = $1 AND token = $2",
    )
    .bind(seeded.tenant_id)
    .bind(&expired_token)
    .execute(&pg.super_pool)
    .await
    .expect("expire the token");
    let expired_read = refused(
        &pg,
        &seeded,
        "book.downloads_read",
        json!({"token": expired_token}),
    )
    .await;
    assert_eq!(expired_read.status, 410);
    assert_eq!(expired_read.code, "download_expired");
    let expired_consume = refused(
        &pg,
        &seeded,
        "book.downloads_consume",
        json!({"token": expired_token}),
    )
    .await;
    assert_eq!(expired_consume.code, "download_expired");
    let expired_audio = refused(
        &pg,
        &seeded,
        "book.downloads_audio_mint",
        json!({"token": expired_token}),
    )
    .await;
    assert_eq!(expired_audio.code, "download_expired");

    let expired = call(&pg, &seeded, "book.downloads_expire", json!({})).await;
    assert_eq!(expired["expired"], 1, "{expired}");
    assert_eq!(expired["tokens"][0], expired_token);
}

/// @verify=book-followup
#[tokio::test]
async fn followup_step_start_at() {
    let (pg, seeded) = fixture().await;
    let (board, list) = seed_board(&pg, &seeded).await;
    import_asset(&pg, &seeded, "en", "epub").await;
    let created = call(
        &pg,
        &seeded,
        "book.request_create",
        json!({"email": "followup@example.com", "language": "en"}),
    )
    .await;
    let request_id = created["request_id"]
        .as_str()
        .expect("request id")
        .to_owned();

    let scheduled = call(
        &pg,
        &seeded,
        "book.followup_schedule",
        json!({
            "request_id": request_id,
            "board_id": board,
            "list_id": list,
        }),
    )
    .await;
    assert_eq!(scheduled["created"], true, "{scheduled}");
    let card_id = scheduled["card_id"].as_str().expect("card id").to_owned();
    let once = call(
        &pg,
        &seeded,
        "book.followup_schedule",
        json!({
            "request_id": request_id,
            "board_id": board,
            "list_id": list,
        }),
    )
    .await;
    assert_eq!(once["created"], false, "one follow-up card per request");

    // Before start_at the step fires nothing and cards.move refuses.
    let early = call(&pg, &seeded, "book.followup_run", json!({})).await;
    assert_eq!(early["fired"], 0, "{early}");
    let card_uuid = Uuid::parse_str(&card_id).expect("card uuid");
    let version: i64 =
        sqlx::query_scalar("SELECT version FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(card_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("card version");
    let move_refused = invoke_raw(
        &pg,
        &seeded,
        "cards.move",
        json!({"id": card_id, "list_id": list}),
        Some(Precondition::Version(version)),
    )
    .await
    .expect_err("a card cannot move before start_at");
    assert_eq!(move_refused.status, 409, "{move_refused:?}");
    assert_eq!(move_refused.code, "card_not_started");

    // Once due, the step fires once and mints one interview token.
    sqlx::query(
        "UPDATE card SET start_at = now() - interval '1 minute'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(card_uuid)
    .execute(&pg.super_pool)
    .await
    .expect("make the card due");
    let fired = call(&pg, &seeded, "book.followup_run", json!({})).await;
    assert_eq!(fired["fired"], 1, "{fired}");
    assert!(fired["items"][0]["interview_token"].is_string(), "{fired}");
    assert_eq!(fired["items"][0]["email"], "followup@example.com");
    let tokens: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM book_interview_token WHERE tenant_id = $1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("interview tokens");
    assert_eq!(tokens, 1);
    let emails: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM book_email_log WHERE tenant_id = $1 AND kind = 'interview'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("interview emails");
    assert_eq!(emails, 1);
    let second = call(&pg, &seeded, "book.followup_run", json!({})).await;
    assert_eq!(second["fired"], 0, "the step fires once");
}

/// @verify=book-waitlist
#[tokio::test]
async fn waitlist_backfill_is_idempotent() {
    let (pg, seeded) = fixture().await;
    let waitlisted = call(
        &pg,
        &seeded,
        "book.request_create",
        json!({"email": "wait@example.com", "language": "es"}),
    )
    .await;
    assert_eq!(waitlisted["state"], "waitlist", "{waitlisted}");
    assert!(waitlisted["token"].is_null());

    let still = call(
        &pg,
        &seeded,
        "book.waitlist_backfill",
        json!({"language": "es"}),
    )
    .await;
    assert_eq!(still["candidates"], 1, "{still}");
    assert_eq!(still["queued"], 0);
    assert_eq!(still["skipped"], 1);

    import_asset(&pg, &seeded, "es", "epub").await;
    let backfilled = call(
        &pg,
        &seeded,
        "book.waitlist_backfill",
        json!({"language": "es"}),
    )
    .await;
    assert_eq!(backfilled["queued"], 1, "{backfilled}");
    let replay = call(
        &pg,
        &seeded,
        "book.waitlist_backfill",
        json!({"language": "es"}),
    )
    .await;
    assert_eq!(replay["candidates"], 0, "{replay}");
    assert_eq!(replay["queued"], 0);
    let tokens: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM book_download_token WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("tokens");
    assert_eq!(tokens, 1);
}

/// @verify=book-interview
#[tokio::test]
async fn interview_event_idempotent() {
    let (pg, seeded) = fixture().await;
    let created = call(
        &pg,
        &seeded,
        "book.request_create",
        json!({"email": "event@example.com", "language": "en"}),
    )
    .await;
    let request_id = created["request_id"]
        .as_str()
        .expect("request id")
        .to_owned();
    let first = call(
        &pg,
        &seeded,
        "book.interview_event",
        json!({
            "request_id": request_id,
            "session_id": "sess-1",
            "status": "complete",
            "summary": "A good interview",
            "event_key": "sess-1:complete:0",
        }),
    )
    .await;
    assert_eq!(first["ok"], true);
    assert_eq!(first["deduped"], false, "{first}");
    let retry = call(
        &pg,
        &seeded,
        "book.interview_event",
        json!({
            "request_id": request_id,
            "session_id": "sess-1",
            "status": "complete",
            "summary": "A good interview",
            "event_key": "sess-1:complete:0",
        }),
    )
    .await;
    assert_eq!(retry["deduped"], true, "{retry}");
    let second_ending = call(
        &pg,
        &seeded,
        "book.interview_event",
        json!({
            "request_id": request_id,
            "session_id": "sess-1",
            "status": "complete",
            "event_key": "sess-1:complete:1",
        }),
    )
    .await;
    assert_eq!(second_ending["deduped"], false);
    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM book_email_log
          WHERE tenant_id = $1 AND kind = 'interview_complete'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("event rows");
    assert_eq!(rows, 2, "one row per ending key");
    let unknown = refused(
        &pg,
        &seeded,
        "book.interview_event",
        json!({
            "request_id": Uuid::now_v7(),
            "status": "complete",
        }),
    )
    .await;
    assert_eq!(unknown.status, 404);
}

/// @verify=book-coaching
#[tokio::test]
async fn coaching_lifecycle() {
    let (pg, seeded) = fixture().await;
    let (board, list) = seed_board(&pg, &seeded).await;
    let card = create_card_direct(&pg, &seeded, board, list).await;
    import_asset(&pg, &seeded, "en", "epub").await;
    let request = call(
        &pg,
        &seeded,
        "book.request_create",
        json!({"email": "coach@example.com", "language": "en"}),
    )
    .await;
    let request_id = request["request_id"].as_str().expect("request id");

    let started = call(
        &pg,
        &seeded,
        "book.coaching_start",
        json!({
            "reader_ref": "reader-1",
            "request_id": request_id,
            "card_id": card,
            "language": "en",
            "opening_message": "Hello, let's talk about the book.",
        }),
    )
    .await;
    assert_eq!(started["created"], true, "{started}");
    assert_eq!(started["resumed"], false);
    let session_id = started["session_id"]
        .as_str()
        .expect("session id")
        .to_owned();
    let conversation_id = started["conversation_id"]
        .as_str()
        .expect("conversation id")
        .to_owned();
    assert_eq!(started["messages"].as_array().expect("messages").len(), 1);

    let resumed = call(
        &pg,
        &seeded,
        "book.coaching_start",
        json!({"reader_ref": "reader-1"}),
    )
    .await;
    assert_eq!(resumed["resumed"], true, "{resumed}");
    assert_eq!(resumed["session_id"], session_id);
    assert_eq!(
        resumed["conversation_id"], conversation_id,
        "one conversation per reader"
    );

    let message = call(
        &pg,
        &seeded,
        "book.coaching_message",
        json!({
            "session_id": session_id,
            "role": "user",
            "content": "I liked chapter one.",
            "client_msg_id": "client-1",
        }),
    )
    .await;
    assert_eq!(message["deduped"], false, "{message}");
    let replay = call(
        &pg,
        &seeded,
        "book.coaching_message",
        json!({
            "session_id": session_id,
            "role": "user",
            "content": "I liked chapter one.",
            "client_msg_id": "client-1",
        }),
    )
    .await;
    assert_eq!(replay["deduped"], true, "{replay}");
    assert_eq!(replay["id"], message["id"]);
    let partial = call(
        &pg,
        &seeded,
        "book.coaching_message",
        json!({
            "session_id": session_id,
            "role": "assistant",
            "content": "That is a good start to the reflection.",
            "partial": true,
        }),
    )
    .await;
    assert_eq!(partial["partial"], true, "{partial}");

    // Assistant turns: opening (1), partial does not count, two full turns and the closing (4).
    call(
        &pg,
        &seeded,
        "book.coaching_message",
        json!({"session_id": session_id, "role": "assistant", "content": "What else?"}),
    )
    .await;
    call(
        &pg,
        &seeded,
        "book.coaching_message",
        json!({"session_id": session_id, "role": "assistant", "content": "Tell me more."}),
    )
    .await;
    let closing = call(
        &pg,
        &seeded,
        "book.coaching_message",
        json!({
            "session_id": session_id,
            "role": "assistant",
            "content": "If you want to continue, write to george@nonagentic.ai.",
        }),
    )
    .await;
    assert_eq!(closing["completion_detected"], true, "{closing}");
    assert_eq!(closing["session_status"], "complete");
    let after_complete = refused(
        &pg,
        &seeded,
        "book.coaching_message",
        json!({"session_id": session_id, "role": "user", "content": "One more thing"}),
    )
    .await;
    assert_eq!(after_complete.status, 409, "{after_complete:?}");
    assert_eq!(after_complete.code, "session_complete");

    let finalized = call(
        &pg,
        &seeded,
        "book.coaching_finalize",
        json!({
            "session_id": session_id,
            "status": "complete",
            "summary": "Reader finished chapter one.",
            "event_key": format!("{session_id}:complete:0"),
        }),
    )
    .await;
    assert_eq!(
        finalized["completed"], false,
        "completion was detected once already: {finalized}"
    );
    assert_eq!(finalized["already_terminal"], true);
    assert_eq!(finalized["summary_written"], true, "{finalized}");
    assert_eq!(finalized["card_summary_written"], true, "{finalized}");
    assert_eq!(finalized["event_recorded"], true, "{finalized}");
    let transcript_handle = finalized["transcript_handle"]
        .as_str()
        .expect("transcript handle")
        .to_owned();

    let second = call(
        &pg,
        &seeded,
        "book.coaching_finalize",
        json!({
            "session_id": session_id,
            "status": "complete",
            "summary": "A second summary must not overwrite.",
            "event_key": format!("{session_id}:complete:0"),
        }),
    )
    .await;
    assert_eq!(second["summary_written"], false, "{second}");
    assert_eq!(second["card_summary_written"], false, "{second}");
    assert_eq!(second["event_deduped"], true, "{second}");
    assert_eq!(second["event_recorded"], false, "{second}");

    let card_meta: Value = sqlx::query_scalar(
        "SELECT meta->'coaching_summary' FROM card WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("card summary");
    assert_eq!(
        card_meta["summary"], "Reader finished chapter one.",
        "{card_meta}"
    );
    assert_eq!(card_meta["session_id"], session_id);

    let read = call(
        &pg,
        &seeded,
        "book.coaching_get",
        json!({"session_id": session_id}),
    )
    .await;
    assert_eq!(read["status"], "complete", "{read}");
    assert_eq!(read["summary"], "Reader finished chapter one.");
    assert!(read["messages"].as_array().expect("messages").len() >= 5);

    let stats = call(&pg, &seeded, "book.coaching_stats", json!({})).await;
    assert_eq!(stats["sessions"], 1, "{stats}");
    assert_eq!(stats["partial_messages"], 1, "{stats}");

    let transcript = call(
        &pg,
        &seeded,
        "book.coaching_transcript_read",
        json!({"h": transcript_handle}),
    )
    .await;
    assert_eq!(transcript["id"], session_id);
    let bad_transcript = refused(
        &pg,
        &seeded,
        "book.coaching_transcript_read",
        json!({"h": format!("{transcript_handle}x")}),
    )
    .await;
    assert_eq!(bad_transcript.status, 410);
}

/// @verify=book-reaper
#[tokio::test]
async fn coaching_reap_and_revive() {
    let (pg, seeded) = fixture().await;
    let started = call(
        &pg,
        &seeded,
        "book.coaching_start",
        json!({"reader_ref": "idle-reader"}),
    )
    .await;
    let session_id = started["session_id"]
        .as_str()
        .expect("session id")
        .to_owned();
    let session_uuid = Uuid::parse_str(&session_id).expect("session uuid");
    sqlx::query(
        "UPDATE book_coaching_session
            SET created_at = now() - interval '20 minutes'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(session_uuid)
    .execute(&pg.super_pool)
    .await
    .expect("age the session");

    let reaped = call(&pg, &seeded, "book.coaching_reap", json!({})).await;
    assert_eq!(reaped["reaped"], 1, "{reaped}");
    assert_eq!(reaped["session_ids"][0], session_id);

    let revived = call(
        &pg,
        &seeded,
        "book.coaching_message",
        json!({
            "session_id": session_id,
            "role": "user",
            "content": "I am back.",
        }),
    )
    .await;
    assert_eq!(revived["session_status"], "in_progress", "{revived}");
    let epoch: i32 = sqlx::query_scalar(
        "SELECT revive_count FROM book_coaching_session WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(session_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("revive count");
    assert_eq!(epoch, 1, "the revive epoch is monotonic");

    // Abandoned sessions can only transition to complete/abandoned, never flip back.
    let abandoned = call(
        &pg,
        &seeded,
        "book.coaching_finalize",
        json!({"session_id": session_id, "status": "abandoned"}),
    )
    .await;
    assert_eq!(abandoned["completed"], true, "{abandoned}");
    assert_eq!(abandoned["status"], "abandoned");
    let flip = refused(
        &pg,
        &seeded,
        "book.coaching_finalize",
        json!({"session_id": session_id, "status": "complete"}),
    )
    .await;
    assert_eq!(flip.status, 409, "{flip:?}");
    assert_eq!(flip.code, "coaching_invalid_transition");
}

/// @verify=book-tenant-isolation
#[tokio::test]
async fn book_tenant_isolation() {
    let pg = support::Pg::fresh().await;
    support::set_env("CONVEYOR_BOOK_HANDLE_SECRET", HANDLE_SECRET);
    let a = support::seed(&pg, "book-a", "alice", "Alice").await;
    let b = support::seed(&pg, "book-b", "bob", "Bob").await;
    import_asset(&pg, &a, "en", "epub").await;
    let issued = call(
        &pg,
        &a,
        "book.downloads_issue",
        json!({"email": "iso@example.com", "language": "en"}),
    )
    .await;
    let token = issued["token"].as_str().expect("token");
    let cross = refused(&pg, &b, "book.downloads_read", json!({"token": token})).await;
    assert_eq!(cross.status, 410, "{cross:?}");
    let sessions_b: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM book_download_token WHERE tenant_id = $1")
            .bind(b.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("tenant B tokens");
    assert_eq!(sessions_b, 0);
    let edition = call(&pg, &b, "book.editions_list", json!({})).await;
    assert!(
        edition["editions"]
            .as_array()
            .expect("editions")
            .iter()
            .all(|row| row["epub_present"] == false),
        "tenant B cannot see tenant A's asset"
    );
}
