//! #2416 — verbatim phrases, acting direction, pronunciation proposals and the surgical
//! re-roll, proved against a fresh Postgres 19 through the compiled action registry.
//!
//! Every scenario calls the action through [`conveyor_actions::registry`]'s internal handler —
//! the same function the engine dispatches — so the test exercises the declared input schema,
//! the handler and its SQL. The two pure scenarios (a scene pin over a default voice, and the
//! byte-span splice) need no database. The three prompt scenarios assert the exact prompt text
//! the script stage sends.
//!
//! Each `test_db()` is its own database on the test server, with the estate's two roles and the
//! embedded migrations, so nothing here touches the compose database. `TEST_DATABASE_URL` is
//! the superuser URL CI and the local gate provide; a missing URL fails closed.

use conveyor_actions::narration::{
    AcceptOut, ByteSpan, CastPinIn, CastPinOut, DirectionIn, DirectionOut, DirectionRowOut,
    NarrationKind, NarrationScope, PhraseCreateIn, PhraseOut, PhraseStatus, RerollError,
    ScriptPhrase, SpanContext, lexicon_tx, matching_script_phrases, record_phrase_event_tx,
    speech_input_for_scene, speech_input_for_scene_tx, splice_wav_span, store_proposals_tx,
    validate_acting_granularity, wav_data_range,
};
use conveyor_actions::{ActionError, HandlerCtx, HandlerOutput, HandlerRef};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use sqlx::{AssertSqlSafe, PgConnection, PgPool};
use uuid::Uuid;

/// Call one registered internal action exactly as the engine would.
async fn call(
    tx: &mut PgConnection,
    tenant: TenantId,
    action: &'static str,
    input: Value,
) -> Result<HandlerOutput, ActionError> {
    let spec = conveyor_actions::registry()
        .get(action)
        .unwrap_or_else(|| panic!("{action} is registered"));
    let HandlerRef::Internal(handler) = &spec.handler else {
        panic!("{action} must be an internal action");
    };
    let handler = *handler;
    let ctx = HandlerCtx {
        tenant,
        actor_id: Uuid::nil(),
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        channel: None,
        surface: None,
        engine: true,
        pool: None,
        request_id: None,
        depth: 0,
        version: None,
        if_match: None,
        action,
        app_key: "narration-test".to_owned(),
        approval_id: None,
        usage: None,
        build: conveyor_actions::build::BuildIdentity::from_env(),
        sources: conveyor_actions::sources::IntegrationSources::from_env(),
    };
    handler(&mut *tx, ctx, input).await
}

fn decode<T: DeserializeOwned>(output: HandlerOutput) -> T {
    serde_json::from_value(output.value).expect("the action's output document")
}

/// The roles script the test database needs before the embedded migrator runs.
const ROLES_SQL: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../scripts/db-roles.sql"
));

/// Drops the test database even when the setup after `CREATE DATABASE` panics.
struct DbGuard {
    admin_url: String,
    name: String,
}

impl Drop for DbGuard {
    fn drop(&mut self) {
        let admin_url = self.admin_url.clone();
        let name = self.name.clone();
        let _ = std::thread::spawn(move || {
            let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            runtime.block_on(async move {
                if let Ok(admin) = PgPool::connect(&admin_url).await {
                    let _ = sqlx::query(AssertSqlSafe(format!(
                        "DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"
                    )))
                    .execute(&admin)
                    .await;
                    admin.close().await;
                }
            });
        })
        .join();
    }
}

struct TestDb {
    _guard: DbGuard,
    runtime: PgPool,
    tenant: TenantId,
}

fn with_database(url: &str, database: &str, credentials: Option<(&str, &str)>) -> String {
    let mut parsed = url::Url::parse(url).expect("TEST_DATABASE_URL is a URL");
    parsed.set_path(&format!("/{database}"));
    if let Some((user, password)) = credentials {
        parsed.set_username(user).expect("a settable user");
        parsed
            .set_password(Some(password))
            .expect("a settable password");
    }
    parsed.to_string()
}

/// A fresh Postgres 19 database with the estate's two roles, the embedded migrations and one
/// tenant. `TEST_DATABASE_URL` is the superuser URL CI and the local gate provide.
async fn test_db() -> TestDb {
    let admin_url = std::env::var("TEST_DATABASE_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .expect("TEST_DATABASE_URL must name a superuser Postgres 19 database");
    let name = format!(
        "conveyor_n_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
    let admin = PgPoolOptions::new()
        .max_connections(2)
        .connect(&admin_url)
        .await
        .expect("connect to the test server as superuser");
    sqlx::query(AssertSqlSafe(format!("CREATE DATABASE \"{name}\"")))
        .execute(&admin)
        .await
        .expect("create the test database");
    admin.close().await;
    // Armed the instant the database exists: the setup below may panic, and a leaked test
    // database fills the shared server exactly as the support harness's guard prevents.
    let guard = DbGuard {
        admin_url: admin_url.clone(),
        name: name.clone(),
    };

    let super_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&with_database(&admin_url, &name, None))
        .await
        .expect("connect the test database as superuser");
    sqlx::raw_sql(ROLES_SQL)
        .execute(&super_pool)
        .await
        .expect("scripts/db-roles.sql");
    super_pool.close().await;

    let owner = PgPoolOptions::new()
        .max_connections(5)
        .connect(&with_database(
            &admin_url,
            &name,
            Some(("conveyor_migrate", "conveyor_migrate_dev")),
        ))
        .await
        .expect("connect as conveyor_migrate");
    conveyor_store::migrate(&owner)
        .await
        .expect("migrate the test database");

    let runtime = PgPoolOptions::new()
        .max_connections(5)
        .connect(&with_database(
            &admin_url,
            &name,
            Some(("conveyor_runtime", "conveyor_runtime_dev")),
        ))
        .await
        .expect("connect as conveyor_runtime");

    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $2) RETURNING id")
            .bind(format!("narration-{name}"))
            .bind("Narration test tenant")
            .fetch_one(&owner)
            .await
            .expect("insert the tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    TestDb {
        _guard: guard,
        runtime,
        tenant,
    }
}

fn phrase_input(
    project_id: Uuid,
    kind: NarrationKind,
    scope: NarrationScope,
    key: &str,
    text: &str,
) -> PhraseCreateIn {
    PhraseCreateIn {
        project_id,
        kind,
        scope,
        scope_key: key.to_owned(),
        text: text.to_owned(),
    }
}

async fn create_phrase(
    tx: &mut PgConnection,
    tenant: TenantId,
    input: PhraseCreateIn,
) -> PhraseOut {
    decode::<PhraseOut>(
        call(
            tx,
            tenant,
            "narration.phrases_create",
            serde_json::to_value(input).expect("phrase input"),
        )
        .await
        .expect("create the phrase"),
    )
}

async fn list_project(tx: &mut PgConnection, tenant: TenantId, project: Uuid) -> Vec<PhraseOut> {
    decode::<Vec<PhraseOut>>(
        call(
            tx,
            tenant,
            "narration.phrases_list",
            json!({"project_id": project}),
        )
        .await
        .expect("list the phrases"),
    )
}

/// @verify=NAR.P1.1 — the create/list round trip keeps the author's bytes.
#[tokio::test]
async fn phrase_rows_round_trip() {
    assert_eq!(
        conveyor_actions::narration::ACTION_PHRASES_CREATE,
        "narration.phrases_create"
    );
    assert_eq!(
        conveyor_actions::narration::ACTION_PHRASES_LIST,
        "narration.phrases_list"
    );
    let db = test_db().await;
    let tenant = db.tenant;
    let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped tx");
    let project = Uuid::now_v7();
    let text = "read 1.0 as one point oh — “Kokoro”, exactly.";
    let created = create_phrase(
        &mut tx,
        tenant,
        phrase_input(
            project,
            NarrationKind::Tts,
            NarrationScope::Chapter,
            "chapter-1",
            text,
        ),
    )
    .await;
    assert_eq!(created.text, text);
    assert_eq!(created.status, PhraseStatus::Pending);
    assert_eq!(created.kind, NarrationKind::Tts);
    assert_eq!(created.scope, NarrationScope::Chapter);
    assert_eq!(created.scope_key, "chapter-1");

    let listed = list_project(&mut tx, tenant, project).await;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, created.id);
    assert_eq!(listed[0].text, text, "the list is byte-identical");
    tx.commit().await.expect("commit");
}

/// @verify=NAR.P1.2 — pending → placed → rejected, derived per track; no status column.
#[tokio::test]
async fn status_is_derived_per_track() {
    let db = test_db().await;
    let tenant = db.tenant;
    let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped tx");
    let project = Uuid::now_v7();
    let phrase = create_phrase(
        &mut tx,
        tenant,
        phrase_input(
            project,
            NarrationKind::Tts,
            NarrationScope::Chapter,
            "chapter-1",
            "Kokoro",
        ),
    )
    .await;
    assert_eq!(
        list_project(&mut tx, tenant, project).await[0].status,
        PhraseStatus::Pending
    );

    record_phrase_event_tx(
        &mut tx,
        tenant,
        phrase.id,
        NarrationKind::Tts,
        PhraseStatus::Placed,
        "produce.script",
    )
    .await
    .expect("place the phrase");
    assert_eq!(
        list_project(&mut tx, tenant, project).await[0].status,
        PhraseStatus::Placed
    );

    record_phrase_event_tx(
        &mut tx,
        tenant,
        phrase.id,
        NarrationKind::Tts,
        PhraseStatus::Rejected,
        "audiobook.qa",
    )
    .await
    .expect("reject the phrase");
    assert_eq!(
        list_project(&mut tx, tenant, project).await[0].status,
        PhraseStatus::Rejected
    );

    // The other track is independent: a `tts` event cannot move a `slide` phrase.
    let slide = create_phrase(
        &mut tx,
        tenant,
        phrase_input(
            project,
            NarrationKind::Slide,
            NarrationScope::Slide,
            "slide-1",
            "Read this",
        ),
    )
    .await;
    record_phrase_event_tx(
        &mut tx,
        tenant,
        slide.id,
        NarrationKind::Tts,
        PhraseStatus::Placed,
        "produce.script",
    )
    .await
    .expect("place on the other track");
    let listed = list_project(&mut tx, tenant, project).await;
    let slide = listed
        .iter()
        .find(|row| row.id == slide.id)
        .expect("slide row");
    assert_eq!(
        slide.status,
        PhraseStatus::Pending,
        "the slide track is untouched"
    );

    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name FROM information_schema.columns
          WHERE table_schema = 'public' AND table_name = 'narration_phrase'",
    )
    .fetch_all(&mut *tx)
    .await
    .expect("read the phrase columns");
    assert!(
        !columns.iter().any(|column| column == "status"),
        "status is derived, never stored: {columns:?}"
    );
    tx.commit().await.expect("commit");
}

/// @verify=NAR.P1.3 — an unknown kind or scope is refused and writes no row.
#[tokio::test]
async fn unknown_kind_or_scope_is_refused() {
    let db = test_db().await;
    let tenant = db.tenant;
    let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped tx");
    let project = Uuid::now_v7();

    let bad_kind = call(
        &mut tx,
        tenant,
        "narration.phrases_create",
        json!({"project_id": project, "kind": "music", "scope": "chapter", "scope_key": "c1", "text": "x"}),
    )
    .await;
    let error = bad_kind.expect_err("music is not a kind");
    assert_eq!(error.status, 422);

    let bad_scope = call(
        &mut tx,
        tenant,
        "narration.phrases_create",
        json!({"project_id": project, "kind": "tts", "scope": "reel", "scope_key": "r1", "text": "x"}),
    )
    .await;
    let error = bad_scope.expect_err("reel is not a scope");
    assert_eq!(error.status, 422);

    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM narration_phrase WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .fetch_one(&mut *tx)
    .await
    .expect("count the phrases");
    assert_eq!(count, 0, "a refused phrase writes no row");
    tx.commit().await.expect("commit");
}

/// @verify=NAR.P3.1 — direction and cast pins round trip and reach the speech input.
#[tokio::test]
async fn direction_and_cast_pin_round_trip() {
    assert_eq!(
        conveyor_actions::narration::ACTION_DIRECTION,
        "audiobook.direction"
    );
    let db = test_db().await;
    let tenant = db.tenant;
    let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped tx");
    let project = Uuid::now_v7();

    call(
        &mut tx,
        tenant,
        "audiobook.direction",
        serde_json::to_value(DirectionIn {
            project_id: project,
            voice_acting: Some("warm, measured".to_owned()),
            acting_granularity: Some("span".to_owned()),
            scope: Some(NarrationScope::Chapter),
            scope_key: Some("chapter-1".to_owned()),
            cast_pins: Some(vec![CastPinIn {
                scope: NarrationScope::Scene,
                scope_key: "scene-1".to_owned(),
                voice: "af_heart".to_owned(),
            }]),
        })
        .expect("direction input"),
    )
    .await
    .expect("set the direction");

    let read = decode::<DirectionOut>(
        call(
            &mut tx,
            tenant,
            "audiobook.direction",
            json!({"project_id": project}),
        )
        .await
        .expect("read the direction"),
    );
    assert_eq!(
        read.directions,
        vec![DirectionRowOut {
            scope: NarrationScope::Chapter,
            scope_key: "chapter-1".to_owned(),
            voice_acting: "warm, measured".to_owned(),
            acting_granularity: "span".to_owned(),
        }]
    );
    assert_eq!(
        read.cast_pins,
        vec![CastPinOut {
            scope: NarrationScope::Scene,
            scope_key: "scene-1".to_owned(),
            voice: "af_heart".to_owned(),
        }]
    );

    let span = SpanContext {
        chapter: "chapter-1".to_owned(),
        scene: "scene-1".to_owned(),
    };
    let speech = speech_input_for_scene_tx(
        &mut tx,
        tenant,
        project,
        &span,
        "the chapter's first line".to_owned(),
        Some("af_default".to_owned()),
    )
    .await
    .expect("build the speech input");
    assert_eq!(speech.voice_acting.as_deref(), Some("warm, measured"));
    assert_eq!(
        speech.voice.as_deref(),
        Some("af_heart"),
        "the scene pin reaches the speech input"
    );
    tx.commit().await.expect("commit");
}

/// @verify=NAR.P3.2 — a scene pin beats the default voice; a coarser granularity is refused.
#[test]
fn cast_pin_overrides_default_voice() {
    let pins = vec![CastPinOut {
        scope: NarrationScope::Scene,
        scope_key: "scene-1".to_owned(),
        voice: "af_bella".to_owned(),
    }];
    let span = SpanContext {
        chapter: "chapter-1".to_owned(),
        scene: "scene-1".to_owned(),
    };
    let speech = speech_input_for_scene(
        &[],
        &pins,
        Vec::new(),
        &span,
        "hello".to_owned(),
        Some("af_default".to_owned()),
    );
    assert_eq!(
        speech.voice.as_deref(),
        Some("af_bella"),
        "the scene pin overrides the default voice"
    );

    let error = validate_acting_granularity(Some("chapter")).expect_err("chapter is refused");
    assert_eq!(error.status, 422);
    assert_eq!(
        validate_acting_granularity(Some("span")).expect("span is the only granularity"),
        "span"
    );
}

/// @verify=NAR.P4.1 — a proposal is inert until accepted; only the accepted entry applies.
#[tokio::test]
async fn proposal_is_inert_until_accepted() {
    assert_eq!(
        conveyor_actions::narration::ACTION_ACCEPT,
        "narration.pronunciation_accept"
    );
    let db = test_db().await;
    let tenant = db.tenant;
    let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped tx");
    let project = Uuid::now_v7();
    let proposals = store_proposals_tx(
        &mut tx,
        tenant,
        project,
        "chapter-1",
        &[
            ("Kokoro".to_owned(), "koh-KOH-roh".to_owned()),
            ("Audiobook".to_owned(), "AW-dee-oh-book".to_owned()),
        ],
    )
    .await
    .expect("store the proposals");
    assert_eq!(proposals.len(), 2);
    assert!(
        proposals
            .iter()
            .all(|proposal| proposal.status == conveyor_actions::narration::ProposalStatus::Pending)
    );

    let lexicon = lexicon_tx(&mut tx, tenant, project)
        .await
        .expect("read the lexicon");
    assert!(lexicon.is_empty(), "nothing is applied until accepted");
    let span = SpanContext {
        chapter: "chapter-1".to_owned(),
        scene: "scene-1".to_owned(),
    };
    let before = speech_input_for_scene_tx(
        &mut tx,
        tenant,
        project,
        &span,
        "Kokoro speaks".to_owned(),
        None,
    )
    .await
    .expect("build the inert speech input");
    assert!(
        before.lexicon.is_none(),
        "an unaccepted proposal is not sent"
    );

    let kokoro = proposals
        .iter()
        .find(|proposal| proposal.term == "Kokoro")
        .expect("the Kokoro proposal");
    let accepted = decode::<AcceptOut>(
        call(
            &mut tx,
            tenant,
            "narration.pronunciation_accept",
            json!({"proposal": kokoro.id}),
        )
        .await
        .expect("accept the first proposal"),
    );
    assert_eq!(
        accepted.proposal.status,
        conveyor_actions::narration::ProposalStatus::Accepted
    );
    assert_eq!(
        accepted.lexicon,
        vec![conveyor_actions::integrations::audio::Pronunciation {
            term: "Kokoro".to_owned(),
            pronunciation: "koh-KOH-roh".to_owned(),
        }]
    );
    let after = speech_input_for_scene_tx(
        &mut tx,
        tenant,
        project,
        &span,
        "Kokoro speaks".to_owned(),
        None,
    )
    .await
    .expect("build the speech input");
    assert_eq!(
        after.lexicon,
        Some(vec![conveyor_actions::integrations::audio::Pronunciation {
            term: "Kokoro".to_owned(),
            pronunciation: "koh-KOH-roh".to_owned(),
        }]),
        "only the accepted entry reaches the synthesis input"
    );
    tx.commit().await.expect("commit");
}

/// @verify=NAR.P4.2 — the splice changes only the span; a span outside the audio is refused.
#[test]
fn surgical_reroll_changes_only_the_span() {
    let wav = wav_with_data(&[0x11u8; 64]);
    let (offset, length) = wav_data_range(&wav).expect("the fixture is a WAV");
    assert_eq!((offset, length), (44, 64));
    let replacement = vec![0x22u8; 16];
    let spliced = splice_wav_span(&wav, ByteSpan { start: 16, end: 32 }, &replacement)
        .expect("splice the span");
    assert_eq!(spliced.len(), wav.len());
    assert_eq!(
        &spliced[..offset + 16],
        &wav[..offset + 16],
        "the prefix is byte-identical"
    );
    assert_eq!(
        &spliced[offset + 32..],
        &wav[offset + 32..],
        "the suffix is byte-identical"
    );
    assert_eq!(
        &spliced[offset + 16..offset + 32],
        replacement.as_slice(),
        "only the span changed"
    );

    let outside = splice_wav_span(&wav, ByteSpan { start: 60, end: 80 }, &replacement);
    assert_eq!(outside, Err(RerollError::OutOfRange));
    let short = splice_wav_span(&wav, ByteSpan { start: 0, end: 16 }, &[0x22u8; 8]);
    assert_eq!(short, Err(RerollError::LengthMismatch));
}

/// A minimal RIFF/WAVE fixture whose `data` chunk carries `samples` bytes.
fn wav_with_data(samples: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + samples.len() as u32).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&24_000u32.to_le_bytes());
    bytes.extend_from_slice(&48_000u32.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes()); // block align
    bytes.extend_from_slice(&16u16.to_le_bytes()); // bits
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&(samples.len() as u32).to_le_bytes());
    bytes.extend_from_slice(samples);
    bytes
}

// ── the script prompt ───────────────────────────────────────────────────────────────────────

fn phrase(
    scope: NarrationScope,
    scope_key: &str,
    text: &str,
    status: PhraseStatus,
) -> ScriptPhrase {
    ScriptPhrase {
        id: Uuid::now_v7(),
        scope,
        scope_key: scope_key.to_owned(),
        text: text.to_owned(),
        status,
    }
}

fn prompt_for(phrases: &[ScriptPhrase], chapter: Option<&str>) -> (String, Vec<String>) {
    let brief = "a two-second teaser";
    let skeleton = conveyor_produce::script::skeleton(brief, 2_000);
    let ids: Vec<&str> = skeleton.iter().map(|shot| shot.id.as_str()).collect();
    let matched = matching_script_phrases(phrases, chapter);
    (
        conveyor_actions::produce::script_system_prompt(&ids, &matched),
        ids.iter().map(|id| (*id).to_owned()).collect(),
    )
}

/// @verify=NAR.P2.1 — the prompt carries the phrase and its verbatim instruction, and the
/// assembled script keeps the phrase byte-identical.
#[test]
fn prompt_carries_verbatim_phrases() {
    let text = "read 1.0 as one point oh — “Kokoro”, exactly.";
    let phrases = vec![phrase(
        NarrationScope::Chapter,
        "chapter-1",
        text,
        PhraseStatus::Placed,
    )];
    let (prompt, ids) = prompt_for(&phrases, Some("chapter-1"));
    assert!(
        prompt.contains(text),
        "the phrase reaches the prompt byte-identically: {prompt}"
    );
    assert!(
        prompt.to_lowercase().contains("verbatim"),
        "the prompt carries the verbatim instruction: {prompt}"
    );

    let script = conveyor_produce::script::assemble(
        "a two-second teaser",
        2_000,
        "a storyline",
        &[(ids[0].clone(), text.to_owned())],
    );
    assert_eq!(
        script.shots[0].description, text,
        "the output keeps the phrase byte-identical"
    );
}

/// @verify=NAR.P2.2 — a rejected phrase never reaches the prompt, and neither does the
/// instruction that would have carried it.
#[test]
fn rejected_phrase_is_not_injected() {
    let text = "read 1.0 as one point oh";
    let phrases = vec![phrase(
        NarrationScope::Chapter,
        "chapter-1",
        text,
        PhraseStatus::Rejected,
    )];
    let (prompt, _) = prompt_for(&phrases, Some("chapter-1"));
    assert!(
        !prompt.contains(text),
        "a rejected phrase is absent: {prompt}"
    );
    assert!(
        !prompt.to_lowercase().contains("verbatim"),
        "no verbatim instruction when nothing is injectable: {prompt}"
    );
}

/// @verify=NAR.P2.3 — another chapter's phrase is not this chapter's instruction.
#[test]
fn other_scope_phrase_is_not_injected() {
    let text = "the other chapter's line";
    let phrases = vec![phrase(
        NarrationScope::Chapter,
        "chapter-2",
        text,
        PhraseStatus::Placed,
    )];
    let (prompt, _) = prompt_for(&phrases, Some("chapter-1"));
    assert!(
        !prompt.contains(text),
        "another chapter's phrase is absent: {prompt}"
    );
}
