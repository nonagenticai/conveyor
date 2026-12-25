//! Wave E.5 — the remaining seven locales: declared locale rows, key-complete i18n catalogue
//! gating, right-to-left `dir` emission and unknown-locale refusal.
//!
//! @verify=WVE.5.1 site.plan accepts the eight merqi.nl locales ar, de, en, es, fr, he, nl and
//!                    pl as lower-case language tags and plans deterministic targets
//!                    `<locale>/<route>/index.html` or `<locale>/index.html`.
//! @verify=WVE.5.2 i18n.catalog_set fails named (`catalogue_incomplete`) when a required key is
//!                    missing and writes no row, publishes a complete catalogue with rtl for
//!                    `ar`/`he`, reads it back through i18n.catalog_get and lists it through
//!                    i18n.catalog_list and i18n.locale_list.
//! @verify=WVE.5.3 site.publish emits `<html lang="<locale>"` and `dir="rtl"` for `ar` and `he`
//!                    (and only `lang` for the ltr locales) with the locale/route/plan markers.
//! @verify=WVE.5.4 site.plan and i18n.catalog_set refuse an unknown or upper-case locale naming
//!                    the supported set, writing no catalogue row.
//!
//! Source-complete integration tests; runtime execution is pending preflight (the merged
//! `integration` target after `tests/all.rs` declares this module).

use crate::blog_support;
use crate::support;

use conveyor_actions::{
    ActionError, InvokeOutcome, InvokeRequest, invoke, invoke_with_build, registry,
};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{}", Uuid::now_v7())),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
}

fn output(outcome: &InvokeOutcome) -> &Value {
    &outcome.body["output"]
}

fn snapshot_for(locales: &[(&str, &str)]) -> Value {
    let locale_rows: Vec<Value> = locales
        .iter()
        .map(|(locale, title)| json!({"locale": locale, "title": title}))
        .collect();
    json!({
        "site": "merqi",
        "pages": [
            {
                "path": "/",
                "sections": [{"kind": "hero", "props": {}}],
                "locales": locale_rows
            },
            {
                "path": "/about",
                "sections": [{"kind": "prose", "props": {}}],
                "locales": [
                    {"locale": "en", "title": "About"},
                    {"locale": "ar", "title": "حول"}
                ]
            }
        ]
    })
}

fn publish_input(repository_id: Uuid, snapshot: Value) -> Value {
    json!({
        "repository_id": repository_id,
        "base": "main",
        "snapshot": snapshot,
    })
}

async fn repository(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.write",
        b"test-github-write-token",
        "tenant",
    )
    .await
    .expect("the write secret");
    let repo = conveyor_store::repository::create_repository_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::repository::NewRepository {
            provider: "github".to_owned(),
            url: "https://github.com/o/r".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: Some(secret.id),
        },
    )
    .await
    .expect("the repository row");
    tx.commit().await.expect("commit");
    repo.id
}

/// @verify=WVE.5.1 — the eight declared locale rows plan deterministic per-locale targets.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_5_1_declared_locale_rows_plan_deterministic_targets() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let locales = [
        ("ar", "الرئيسية"),
        ("de", "Startseite"),
        ("en", "Home"),
        ("es", "Inicio"),
        ("fr", "Accueil"),
        ("he", "דף הבית"),
        ("nl", "Start"),
        ("pl", "Strona główna"),
    ];

    let outcome = call(&pg, &seeded, "site.plan", snapshot_for(&locales))
        .await
        .unwrap_or_else(|error| panic!("site.plan refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let body = output(&outcome);
    let pages = body["pages"].as_array().expect("pages");
    assert_eq!(pages.len(), 2);
    let root_targets: Vec<String> = pages[0]["targets"]
        .as_array()
        .expect("root targets")
        .iter()
        .map(|target| target["path"].as_str().expect("target path").to_owned())
        .collect();
    assert_eq!(
        root_targets,
        vec![
            "ar/index.html",
            "de/index.html",
            "en/index.html",
            "es/index.html",
            "fr/index.html",
            "he/index.html",
            "nl/index.html",
            "pl/index.html",
        ]
    );
    let about_targets: Vec<String> = pages[1]["targets"]
        .as_array()
        .expect("about targets")
        .iter()
        .map(|target| target["path"].as_str().expect("target path").to_owned())
        .collect();
    assert_eq!(
        about_targets,
        vec!["ar/about/index.html", "en/about/index.html"]
    );
    assert_eq!(
        body["plan_sha"].as_str().expect("plan_sha").len(),
        64,
        "the plan SHA is a hex SHA-256"
    );
}

/// @verify=WVE.5.2 — a catalogue with missing required keys fails named and key-complete
/// catalogues publish/read/list with rtl for `ar`/`he`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_5_2_key_complete_catalog_gating() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let refused = call(
        &pg,
        &seeded,
        "i18n.catalog_set",
        json!({
            "locale": "ar",
            "catalogue_key": "merqi/home",
            "page_route": "/",
            "entries": {"nav.home": "الرئيسية", "hero.title": "مرحبا"},
            "required_keys": ["nav.home", "hero.title", "nav.about"],
            "publish": true,
        }),
    )
    .await
    .expect_err("a catalogue missing a required key is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "catalogue_incomplete");
    assert!(
        refused.detail.contains("nav.about"),
        "the missing key is named: {}",
        refused.detail
    );
    let count: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM i18n_catalogue WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count catalogues");
    assert_eq!(count, 0, "no catalogue row is written on a refused set");

    let created = call(
        &pg,
        &seeded,
        "i18n.catalog_set",
        json!({
            "locale": "ar",
            "catalogue_key": "merqi/home",
            "page_route": "/",
            "entries": {
                "nav.home": "الرئيسية",
                "hero.title": "مرحبا",
                "nav.about": "حول"
            },
            "required_keys": ["nav.home", "hero.title", "nav.about"],
            "publish": true,
        }),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "i18n.catalog_set refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(created.status, 200, "{}", created.body);
    let created_out = output(&created).clone();
    assert_eq!(created_out["locale"], json!("ar"));
    assert_eq!(created_out["rtl"], json!(true));
    assert_eq!(created_out["direction"], json!("rtl"));
    assert_eq!(created_out["status"], json!("published"));
    assert_eq!(created_out["complete"], json!(true));
    assert_eq!(created_out["entry_count"], json!(3));
    assert_eq!(created_out["entries"]["hero.title"], json!("مرحبا"));

    // An update that omits required_keys inherits the stored requirement and refuses a drop.
    let merged_refused = call(
        &pg,
        &seeded,
        "i18n.catalog_set",
        json!({
            "locale": "ar",
            "catalogue_key": "merqi/home",
            "page_route": "/",
            "entries": {"nav.home": "الرئيسية", "hero.title": "مرحبا"},
        }),
    )
    .await
    .expect_err("an update dropping a stored required key is refused");
    assert_eq!(merged_refused.code, "catalogue_incomplete");
    assert!(
        merged_refused.detail.contains("nav.about"),
        "{}",
        merged_refused.detail
    );

    let draft = call(
        &pg,
        &seeded,
        "i18n.catalog_set",
        json!({
            "locale": "en",
            "catalogue_key": "merqi/home",
            "page_route": "/",
            "entries": {"nav.home": "Home", "nav.about": "About"},
            "required_keys": ["nav.home", "nav.about"],
        }),
    )
    .await
    .unwrap_or_else(|error| panic!("draft set refused: {} — {}", error.code, error.detail));
    let draft_out = output(&draft);
    assert_eq!(draft_out["status"], json!("draft"));
    assert_eq!(draft_out["rtl"], json!(false));
    assert_eq!(draft_out["direction"], json!("ltr"));

    let fetched = call(
        &pg,
        &seeded,
        "i18n.catalog_get",
        json!({"locale": "ar", "catalogue_key": "merqi/home"}),
    )
    .await
    .expect("i18n.catalog_get");
    assert_eq!(fetched.status, 200, "{}", fetched.body);
    assert_eq!(output(&fetched)["entries"]["nav.about"], json!("حول"));

    let listed = call(
        &pg,
        &seeded,
        "i18n.catalog_list",
        json!({"locale": "ar", "page_route": "/"}),
    )
    .await
    .expect("i18n.catalog_list");
    assert_eq!(listed.status, 200, "{}", listed.body);
    let items = output(&listed)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["catalogue_key"], json!("merqi/home"));

    let locales = call(&pg, &seeded, "i18n.locale_list", json!({}))
        .await
        .expect("i18n.locale_list");
    assert_eq!(locales.status, 200, "{}", locales.body);
    let table = output(&locales)["locales"].as_array().expect("locales");
    assert_eq!(table.len(), 8);
    let rtl_codes: Vec<&str> = table
        .iter()
        .filter(|row| row["rtl"] == json!(true))
        .filter_map(|row| row["code"].as_str())
        .collect();
    assert_eq!(rtl_codes, vec!["ar", "he"]);
    let ar = table
        .iter()
        .find(|row| row["code"] == json!("ar"))
        .expect("the ar locale row");
    assert_eq!(ar["declared"], json!(true));
}

/// @verify=WVE.5.3 — site.publish emits `<html lang>` plus `dir="rtl"` for `ar`/`he`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_5_3_publish_emits_lang_and_rtl_dir() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    let snapshot = snapshot_for(&[("ar", "الرئيسية"), ("en", "Home"), ("he", "דף הבית")]);

    let outcome = invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "site.publish",
            seeded.user_id,
            publish_input(repository_id, snapshot),
        ),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| panic!("site.publish refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{}", outcome.body);

    let ar = github
        .created_file_bytes("ar/index.html")
        .expect("the ar root page");
    let ar = String::from_utf8(ar).expect("utf8");
    assert!(ar.contains("<html lang=\"ar\" dir=\"rtl\">"), "{ar}");
    assert!(ar.contains("<meta name=\"conveyor-locale\" content=\"ar\">"));
    assert!(ar.contains("<meta name=\"conveyor-route\" content=\"/\">"));
    assert!(ar.contains("<meta name=\"conveyor-plan-sha\""));

    let he = github
        .created_file_bytes("he/index.html")
        .expect("the he root page");
    let he = String::from_utf8(he).expect("utf8");
    assert!(he.contains("<html lang=\"he\" dir=\"rtl\">"), "{he}");

    let en = github
        .created_file_bytes("en/index.html")
        .expect("the en root page");
    let en = String::from_utf8(en).expect("utf8");
    assert!(en.contains("<html lang=\"en\">"), "{en}");
    assert!(!en.contains("dir=\"rtl\""), "{en}");

    let ar_about = github
        .created_file_bytes("ar/about/index.html")
        .expect("the ar about page");
    let ar_about = String::from_utf8(ar_about).expect("utf8");
    assert!(
        ar_about.contains("<html lang=\"ar\" dir=\"rtl\">"),
        "{ar_about}"
    );
    assert!(ar_about.contains("<meta name=\"conveyor-route\" content=\"/about\">"));
}

/// @verify=WVE.5.4 — unknown and upper-case locales are refused naming the supported set.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_5_4_unknown_and_uppercase_locales_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let unknown = call(
        &pg,
        &seeded,
        "site.plan",
        snapshot_for(&[("xx", "Unknown")]),
    )
    .await
    .expect_err("an unknown locale is refused");
    assert_eq!(unknown.status, 422, "{unknown:?}");
    assert_eq!(unknown.code, "action-invalid-input");
    assert_eq!(unknown.errors.len(), 1);
    assert_eq!(unknown.errors[0].field, "pages[0].locales[0].locale");
    assert_eq!(unknown.errors[0].code, "invalid_locale");
    assert!(
        unknown.errors[0].detail.contains("unknown locale"),
        "{}",
        unknown.errors[0].detail
    );
    assert!(
        unknown.errors[0]
            .detail
            .contains("ar, de, en, es, fr, he, nl, pl"),
        "{}",
        unknown.errors[0].detail
    );

    let upper = call(&pg, &seeded, "site.plan", snapshot_for(&[("EN", "Home")]))
        .await
        .expect_err("an upper-case locale tag is refused");
    assert_eq!(upper.errors[0].code, "invalid_locale");

    let catalogue_unknown = call(
        &pg,
        &seeded,
        "i18n.catalog_set",
        json!({
            "locale": "zz",
            "catalogue_key": "merqi/home",
            "entries": {"nav.home": "x"},
        }),
    )
    .await
    .expect_err("an unknown catalogue locale is refused");
    assert_eq!(catalogue_unknown.errors[0].code, "unknown_locale");
    assert!(
        catalogue_unknown.errors[0].detail.contains("zz"),
        "{}",
        catalogue_unknown.errors[0].detail
    );
    assert!(
        catalogue_unknown.errors[0]
            .detail
            .contains("ar, de, en, es, fr, he, nl, pl"),
        "{}",
        catalogue_unknown.errors[0].detail
    );

    let catalogue_upper = call(
        &pg,
        &seeded,
        "i18n.catalog_set",
        json!({
            "locale": "EN",
            "catalogue_key": "merqi/home",
            "entries": {"nav.home": "x"},
        }),
    )
    .await
    .expect_err("an upper-case catalogue locale is refused");
    assert_eq!(catalogue_upper.errors[0].code, "invalid_locale");

    let count: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM i18n_catalogue WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count catalogues");
    assert_eq!(count, 0, "refused locales write no catalogue row");
}
