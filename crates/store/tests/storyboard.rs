//! Storyboard store: version row-sets, per-panel compare-and-swap and byte-exact voice-over.
//!
//! The properties, each a way this could go wrong silently:
//!
//! 1. **Round-trip fidelity** — all twelve panel fields, scene/panel order and asset-name
//!    resolution survive a create and two reads, and a reused asset name resolves to the same
//!    board-scoped asset id (another board keeps its own row).
//! 2. **Per-panel CAS on reorder** — one stale lock refuses the whole reorder and leaves every
//!    position where it was; the current locks then land.
//! 3. **Approval freezes** — a version cannot be finalised with unapproved panels; once
//!    approved every write is `NotDraft` and changes nothing; finalising a later version
//!    supersedes the earlier one by status only.
//! 4. **Restore copies forward** — a new draft at `version + 1` carries the source's rows and
//!    the source is untouched.
//! 5. **Voice-over validation** — speed, positive seconds, panel duration and configured
//!    verbatim items are enforced, and the text is stored byte-for-byte.
//! 6. **Full-replacement update** — existing rows update in place (keeping their voice-over),
//!    new rows insert, omitted rows delete (cascading their voice-over).
//!
//! `cargo test -p conveyor-store --test storyboard -- --nocapture`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::storyboard::{
    self, NewStoryboard, NewStoryboardAsset, NewVoLine, StoryboardDraftPatch, StoryboardPanelInput,
    StoryboardSceneInput, StoryboardStoreError, StoryboardView,
};
use rust_decimal::Decimal;
use serde_json::json;
use uuid::Uuid;

fn tenant(seed: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seed.tenant).expect("non-nil")
}

fn asset(kind: &str, key: &str, name: &str) -> NewStoryboardAsset {
    NewStoryboardAsset {
        kind: kind.to_owned(),
        key: key.to_owned(),
        name: name.to_owned(),
        description: String::new(),
    }
}

fn panel_with(characters: &[&str], props: &[&str], location: Option<&str>) -> StoryboardPanelInput {
    StoryboardPanelInput {
        characters: characters.iter().map(|value| (*value).to_owned()).collect(),
        props: props.iter().map(|value| (*value).to_owned()).collect(),
        location: location.map(str::to_owned),
        ..StoryboardPanelInput::default()
    }
}

fn scene(title: &str, panels: Vec<StoryboardPanelInput>) -> StoryboardSceneInput {
    StoryboardSceneInput {
        title: title.to_owned(),
        synopsis: String::new(),
        panels,
        id: None,
    }
}

fn board(
    key: &str,
    scenes: Vec<StoryboardSceneInput>,
    assets: Vec<NewStoryboardAsset>,
) -> NewStoryboard {
    NewStoryboard {
        key: key.to_owned(),
        title: format!("Board {key}"),
        project_id: None,
        verbatim_items: json!([]),
        created_by: "tester".to_owned(),
        scenes,
        assets,
    }
}

async fn create(db: &support::TestDb, seed: &support::Seeded, input: &NewStoryboard) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(seed))
        .await
        .expect("scope");
    let created = storyboard::create_draft_tx(&mut tx, tenant(seed), input)
        .await
        .expect("create a draft");
    tx.commit().await.expect("commit");
    created.id
}

async fn read(db: &support::TestDb, seed: &support::Seeded, id: Uuid) -> StoryboardView {
    let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(seed))
        .await
        .expect("scope");
    let view = storyboard::get_version_tx(&mut tx, tenant(seed), id)
        .await
        .expect("read")
        .expect("the version exists");
    tx.rollback().await.expect("rollback");
    view
}

fn asset_id(view: &StoryboardView, name: &str) -> Uuid {
    view.assets
        .iter()
        .find(|asset| asset.name == name)
        .unwrap_or_else(|| panic!("asset {name} was not returned"))
        .id
}

fn ordered_panel_ids(view: &StoryboardView) -> Vec<Uuid> {
    view.scenes
        .iter()
        .flat_map(|scene| scene.panels.iter().map(|panel| panel.panel.id))
        .collect()
}

fn line(text: &str, seconds_tenths: i64, speed_hundredths: i64) -> NewVoLine {
    NewVoLine {
        text: text.to_owned(),
        seconds: Decimal::new(seconds_tenths, 1),
        voice_pack: String::new(),
        speed: Decimal::new(speed_hundredths, 2),
    }
}

async fn set_error(
    db: &support::TestDb,
    seed: &support::Seeded,
    panel_id: Uuid,
    lines: &[NewVoLine],
) -> StoryboardStoreError {
    let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(seed))
        .await
        .expect("scope");
    let error = storyboard::set_vo_lines_tx(&mut tx, tenant(seed), panel_id, lines)
        .await
        .expect_err("the line set must be refused");
    tx.rollback().await.expect("rollback");
    error
}

/// (a) Create and read back the whole row-set, twice, with asset names resolved to ids.
#[tokio::test(flavor = "multi_thread")]
async fn a_created_board_round_trips_and_resolves_asset_names() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "story-a").await;

    let mut first = panel_with(&["Alice"], &["Sword"], Some("Forest"));
    first.action_description = "ACTION-A".to_owned();
    first.dialogue = "DIALOGUE-A".to_owned();
    first.vo_text = "VO-A".to_owned();
    first.shot_number = "12A".to_owned();
    first.shot_size = "CU".to_owned();
    first.angle = "low".to_owned();
    first.movement = "dolly".to_owned();
    first.transition_out = "dissolve".to_owned();
    first.duration_seconds = Decimal::new(45, 1);

    let mut second = panel_with(&["Alice"], &[], None);
    second.dialogue = "DIALOGUE-B".to_owned();
    second.shot_number = "12B".to_owned();

    let input = board(
        "episode-a",
        vec![
            scene("Opening", vec![first, second]),
            scene("Finale", vec![panel_with(&[], &["Sword"], None)]),
        ],
        vec![
            asset("character", "alice", "Alice"),
            asset("prop", "sword", "Sword"),
            asset("location", "forest", "Forest"),
        ],
    );
    let id = create(&db, &seed, &input).await;

    let view = read(&db, &seed, id).await;
    assert_eq!(view.storyboard.key, "episode-a");
    assert_eq!(view.storyboard.status, "draft");
    assert_eq!(view.storyboard.version, 1);
    assert_eq!(view.storyboard.lock_version, 1);
    assert_eq!(view.scenes.len(), 2);

    let alice = asset_id(&view, "Alice");
    let sword = asset_id(&view, "Sword");
    let forest = asset_id(&view, "Forest");

    let first_panel = &view.scenes[0].panels[0].panel;
    assert_eq!(first_panel.action_description, "ACTION-A");
    assert_eq!(first_panel.dialogue, "DIALOGUE-A");
    assert_eq!(first_panel.vo_text, "VO-A");
    assert_eq!(first_panel.shot_number, "12A");
    assert_eq!(first_panel.shot_size, "CU");
    assert_eq!(first_panel.angle, "low");
    assert_eq!(first_panel.movement, "dolly");
    assert_eq!(first_panel.transition_out, "dissolve");
    assert_eq!(first_panel.duration_seconds, Decimal::new(45, 1));
    assert_eq!(first_panel.characters, vec![alice]);
    assert_eq!(first_panel.props, vec![sword]);
    assert_eq!(first_panel.location_id, Some(forest));
    assert_eq!(
        first_panel.position, 0,
        "panels are numbered board-wide in payload order"
    );

    assert_eq!(view.scenes[0].panels.len(), 2);
    assert_eq!(view.scenes[0].panels[1].panel.dialogue, "DIALOGUE-B");
    assert_eq!(view.scenes[1].panels.len(), 1);
    assert_eq!(view.scenes[1].panels[0].panel.position, 2);

    // Stable order across a second read.
    let again = read(&db, &seed, id).await;
    assert_eq!(ordered_panel_ids(&view), ordered_panel_ids(&again));

    // A second board that names the same asset resolves it to its own board-scoped row,
    // never the first board's asset (#2433 P3).
    let reuse = board(
        "episode-b",
        vec![scene("Reuse", vec![panel_with(&["Alice"], &[], None)])],
        vec![asset("character", "alice", "Alice")],
    );
    let reuse_id = create(&db, &seed, &reuse).await;
    let reuse_view = read(&db, &seed, reuse_id).await;
    let reuse_alice = asset_id(&reuse_view, "Alice");
    assert_eq!(
        reuse_view.scenes[0].panels[0].panel.characters,
        vec![reuse_alice]
    );
    assert_ne!(reuse_alice, alice);
}

/// (b) One stale panel lock refuses the whole reorder; the current locks then land.
#[tokio::test(flavor = "multi_thread")]
async fn a_stale_panel_lock_refuses_the_whole_reorder() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "story-b").await;
    let input = board(
        "reorder",
        vec![scene(
            "Only",
            vec![
                panel_with(&[], &[], None),
                panel_with(&[], &[], None),
                panel_with(&[], &[], None),
            ],
        )],
        vec![],
    );
    let id = create(&db, &seed, &input).await;
    let view = read(&db, &seed, id).await;
    let panels: Vec<(Uuid, i64)> = view.scenes[0]
        .panels
        .iter()
        .map(|panel| (panel.panel.id, panel.panel.lock_version))
        .collect();
    assert_eq!(panels.len(), 3);
    assert!(panels.iter().all(|(_, lock)| *lock == 1));

    // Reverse the order, but the middle panel carries a stale lock.
    let tampered = vec![
        (panels[2].0, panels[2].1),
        (panels[1].0, 999),
        (panels[0].0, panels[0].1),
    ];
    let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let error = storyboard::reorder_panels_tx(&mut tx, tenant(&seed), id, &tampered)
        .await
        .expect_err("a stale panel lock must refuse the reorder");
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(error, StoryboardStoreError::VersionMismatch { .. }),
        "{error}"
    );

    // No position moved.
    let unchanged = read(&db, &seed, id).await;
    let positions: Vec<(Uuid, i32)> = unchanged.scenes[0]
        .panels
        .iter()
        .map(|panel| (panel.panel.id, panel.panel.position))
        .collect();
    assert_eq!(
        positions,
        vec![(panels[0].0, 0), (panels[1].0, 1), (panels[2].0, 2)],
        "a refused reorder moves nothing"
    );

    // The current locks land.
    let correct = vec![
        (panels[2].0, panels[2].1),
        (panels[1].0, panels[1].1),
        (panels[0].0, panels[0].1),
    ];
    let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let reordered = storyboard::reorder_panels_tx(&mut tx, tenant(&seed), id, &correct)
        .await
        .expect("the current locks land");
    tx.commit().await.expect("commit");
    assert_eq!(
        reordered.iter().map(|panel| panel.id).collect::<Vec<_>>(),
        vec![panels[2].0, panels[1].0, panels[0].0]
    );
    assert_eq!(
        reordered
            .iter()
            .map(|panel| panel.position)
            .collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
}

async fn update_error(
    db: &support::TestDb,
    seed: &support::Seeded,
    id: Uuid,
) -> StoryboardStoreError {
    let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(seed))
        .await
        .expect("scope");
    let error = storyboard::update_draft_tx(
        &mut tx,
        tenant(seed),
        id,
        &StoryboardDraftPatch {
            title: Some("nope"),
            ..StoryboardDraftPatch::default()
        },
    )
    .await
    .expect_err("an approved version is frozen");
    tx.rollback().await.expect("rollback");
    error
}

async fn reorder_error(
    db: &support::TestDb,
    seed: &support::Seeded,
    id: Uuid,
    panel_id: Uuid,
) -> StoryboardStoreError {
    let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(seed))
        .await
        .expect("scope");
    let error = storyboard::reorder_panels_tx(&mut tx, tenant(seed), id, &[(panel_id, 1)])
        .await
        .expect_err("an approved version is frozen");
    tx.rollback().await.expect("rollback");
    error
}

async fn approve_error(
    db: &support::TestDb,
    seed: &support::Seeded,
    panel_id: Uuid,
) -> StoryboardStoreError {
    let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(seed))
        .await
        .expect("scope");
    let error = storyboard::approve_panel_tx(&mut tx, tenant(seed), panel_id, "editor")
        .await
        .expect_err("an approved version is frozen");
    tx.rollback().await.expect("rollback");
    error
}

/// (c) Finalising requires approved panels, freezes the version and supersedes the prior one.
#[tokio::test(flavor = "multi_thread")]
async fn finalising_freezes_the_version_and_supersedes_the_prior_one() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "story-c").await;
    let input = board(
        "finalize",
        vec![scene("Only", vec![panel_with(&[], &[], None)])],
        vec![],
    );
    let v1 = create(&db, &seed, &input).await;
    let view = read(&db, &seed, v1).await;
    let panel1 = view.scenes[0].panels[0].panel.id;

    // A version with an unapproved panel cannot be finalised.
    {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        let error = storyboard::approve_version_tx(&mut tx, tenant(&seed), v1, "editor", None)
            .await
            .expect_err("an unapproved panel blocks finalisation");
        tx.rollback().await.expect("rollback");
        assert!(
            matches!(
                error,
                StoryboardStoreError::PanelsNotApproved { remaining: 1 }
            ),
            "{error}"
        );
    }

    // Approve the panel, then the version.
    {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        storyboard::approve_panel_tx(&mut tx, tenant(&seed), panel1, "editor")
            .await
            .expect("approve the panel");
        let approved = storyboard::approve_version_tx(&mut tx, tenant(&seed), v1, "editor", None)
            .await
            .expect("approve the version");
        assert_eq!(approved.status, "approved");
        assert_eq!(approved.approved_by.as_deref(), Some("editor"));
        assert!(approved.approved_at.is_some());
        tx.commit().await.expect("commit");
    }

    let approved_view = read(&db, &seed, v1).await;
    assert_eq!(approved_view.storyboard.status, "approved");
    let title = approved_view.storyboard.title.clone();

    // Every write to the approved version is refused, and nothing changes.
    for error in [
        update_error(&db, &seed, v1).await,
        reorder_error(&db, &seed, v1, panel1).await,
        set_error(&db, &seed, panel1, &[]).await,
        approve_error(&db, &seed, panel1).await,
    ] {
        assert!(
            matches!(error, StoryboardStoreError::NotDraft(_)),
            "{error}"
        );
    }
    let still = read(&db, &seed, v1).await;
    assert_eq!(still.storyboard.title, title);
    assert_eq!(still.storyboard.status, "approved");
    assert_eq!(still.scenes[0].panels.len(), 1);
    assert_eq!(still.scenes[0].panels[0].panel.id, panel1);

    // Restore to v2, approve it, and v1 becomes superseded without its content changing.
    let v2 = {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        let restored = storyboard::restore_tx(&mut tx, tenant(&seed), v1, "editor")
            .await
            .expect("restore a new draft");
        tx.commit().await.expect("commit");
        restored
    };
    assert_eq!(v2.version, 2);
    assert_eq!(v2.status, "draft");

    let v2_view = read(&db, &seed, v2.id).await;
    let v2_panel = v2_view.scenes[0].panels[0].panel.id;
    {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        storyboard::approve_panel_tx(&mut tx, tenant(&seed), v2_panel, "editor")
            .await
            .expect("approve the restored panel");
        storyboard::approve_version_tx(&mut tx, tenant(&seed), v2.id, "editor", None)
            .await
            .expect("approve v2");
        tx.commit().await.expect("commit");
    }

    let superseded = read(&db, &seed, v1).await;
    assert_eq!(superseded.storyboard.status, "superseded");
    assert_eq!(
        superseded.storyboard.title, title,
        "superseding changes status only, never content"
    );
    assert_eq!(superseded.scenes[0].panels.len(), 1);
    assert!(
        superseded.scenes[0].panels[0].panel.approved_at.is_some(),
        "the superseded row's own approval is untouched"
    );

    // The version history is newest first.
    let history = read(&db, &seed, v1).await.versions;
    assert_eq!(
        history
            .iter()
            .map(|version| version.version)
            .collect::<Vec<_>>(),
        vec![2, 1]
    );
    assert_eq!(history[0].status, "approved");
    assert_eq!(history[1].status, "superseded");
}

/// (d) Restore copies a version's rows into the next draft and leaves the source alone.
#[tokio::test(flavor = "multi_thread")]
async fn restore_copies_into_the_next_version_and_leaves_the_source() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "story-d").await;

    let mut panel = panel_with(&[], &[], None);
    panel.action_description = "PANEL".to_owned();
    panel.duration_seconds = Decimal::new(30, 1);
    let input = board("restore", vec![scene("Scene one", vec![panel])], vec![]);
    let v1 = create(&db, &seed, &input).await;
    let view1 = read(&db, &seed, v1).await;
    let panel1 = view1.scenes[0].panels[0].panel.id;

    // Give v1 a voice-over line before approving.
    {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        storyboard::set_vo_lines_tx(
            &mut tx,
            tenant(&seed),
            panel1,
            &[NewVoLine {
                text: "  exact line\n".to_owned(),
                seconds: Decimal::new(15, 1),
                voice_pack: "narrator".to_owned(),
                speed: Decimal::new(125, 2),
            }],
        )
        .await
        .expect("write a line");
        storyboard::approve_panel_tx(&mut tx, tenant(&seed), panel1, "editor")
            .await
            .expect("approve the panel");
        storyboard::approve_version_tx(&mut tx, tenant(&seed), v1, "editor", None)
            .await
            .expect("approve v1");
        tx.commit().await.expect("commit");
    }

    let v2 = {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        let restored = storyboard::restore_tx(&mut tx, tenant(&seed), v1, "editor")
            .await
            .expect("restore");
        tx.commit().await.expect("commit");
        restored
    };
    assert_eq!(v2.version, 2);
    assert_eq!(v2.status, "draft");
    assert_eq!(v2.approved_at, None);

    let copied = read(&db, &seed, v2.id).await;
    assert_eq!(copied.scenes.len(), 1);
    assert_eq!(copied.scenes[0].scene.title, "Scene one");
    let copied_panel = &copied.scenes[0].panels[0].panel;
    assert_eq!(copied_panel.action_description, "PANEL");
    assert_eq!(copied_panel.duration_seconds, Decimal::new(30, 1));
    assert_eq!(copied_panel.lock_version, 1);
    assert_eq!(copied_panel.approved_at, None);
    assert_ne!(copied_panel.id, panel1, "the copy is a new row");
    let copied_lines = &copied.scenes[0].panels[0].vo_lines;
    assert_eq!(copied_lines.len(), 1);
    assert_eq!(copied_lines[0].text, "  exact line\n");
    assert_eq!(copied_lines[0].speed, Decimal::new(125, 2));

    // The source is untouched.
    let source = read(&db, &seed, v1).await;
    assert_eq!(source.storyboard.status, "approved");
    assert_eq!(source.storyboard.version, 1);
    assert_eq!(source.scenes[0].panels[0].panel.id, panel1);
    assert!(source.scenes[0].panels[0].panel.approved_at.is_some());
    assert_eq!(
        source.scenes[0].panels[0].vo_lines[0].text,
        "  exact line\n"
    );
}

/// (e) Voice-over validation refuses speed, seconds, duration and verbatim failures; valid
/// text is stored byte-for-byte.
#[tokio::test(flavor = "multi_thread")]
async fn voice_over_lines_are_validated_and_stored_byte_exact() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "story-e").await;

    let mut panel = panel_with(&[], &[], None);
    panel.duration_seconds = Decimal::new(50, 1);
    let mut input = board("vo", vec![scene("Only", vec![panel])], vec![]);
    input.verbatim_items = json!(["Dear viewer"]);
    let id = create(&db, &seed, &input).await;
    let view = read(&db, &seed, id).await;
    let panel_id = view.scenes[0].panels[0].panel.id;

    assert!(
        matches!(
            set_error(&db, &seed, panel_id, &[line("Dear viewer", 10, 250)]).await,
            StoryboardStoreError::InvalidSpeed { .. }
        ),
        "a speed above 2.0 is refused"
    );
    assert!(
        matches!(
            set_error(&db, &seed, panel_id, &[line("Dear viewer", 0, 100)]).await,
            StoryboardStoreError::InvalidSeconds { .. }
        ),
        "a non-positive duration is refused"
    );
    assert!(
        matches!(
            set_error(
                &db,
                &seed,
                panel_id,
                &[line("Dear viewer", 30, 100), line("Dear viewer", 30, 100)]
            )
            .await,
            StoryboardStoreError::LinesOverDuration { .. }
        ),
        "lines longer than the panel are refused"
    );
    assert!(
        matches!(
            set_error(&db, &seed, panel_id, &[line("hello", 10, 100)]).await,
            StoryboardStoreError::MissingVerbatim { .. }
        ),
        "a configured verbatim item must appear"
    );

    // A valid set lands, byte-exact.
    let text = "  Dear viewer,\n  welcome.  ";
    let written = {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        let rows = storyboard::set_vo_lines_tx(
            &mut tx,
            tenant(&seed),
            panel_id,
            &[NewVoLine {
                text: text.to_owned(),
                seconds: Decimal::new(20, 1),
                voice_pack: "narrator".to_owned(),
                speed: Decimal::new(125, 2),
            }],
        )
        .await
        .expect("write a valid line set");
        tx.commit().await.expect("commit");
        rows
    };
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].text, text);

    let read_back = {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        let rows = storyboard::list_vo_lines_tx(&mut tx, tenant(&seed), panel_id)
            .await
            .expect("list the lines");
        tx.rollback().await.expect("rollback");
        rows
    };
    assert_eq!(read_back.len(), 1);
    assert_eq!(read_back[0].text, text, "voice-over text is never trimmed");
    assert_eq!(read_back[0].speed, Decimal::new(125, 2));
}

/// (f) Full-replacement update: update in place, insert new, delete absent, keep voice-over.
#[tokio::test(flavor = "multi_thread")]
async fn update_replaces_in_place_keeps_lines_and_deletes_absent_rows() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "story-f").await;

    let mut panel = panel_with(&[], &[], None);
    panel.dialogue = "old".to_owned();
    panel.duration_seconds = Decimal::new(50, 1);
    let input = board("edit", vec![scene("Scene", vec![panel])], vec![]);
    let id = create(&db, &seed, &input).await;
    let view = read(&db, &seed, id).await;
    let scene_id = view.scenes[0].scene.id;
    let panel_id = view.scenes[0].panels[0].panel.id;
    {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        storyboard::set_vo_lines_tx(
            &mut tx,
            tenant(&seed),
            panel_id,
            &[line("kept line", 10, 100)],
        )
        .await
        .expect("write a line");
        tx.commit().await.expect("commit");
    }

    // Keep the scene and the panel (both with ids), update their fields, and add a new scene
    // with a new panel.
    let kept_scene = StoryboardSceneInput {
        id: Some(scene_id),
        title: "Scene (edited)".to_owned(),
        synopsis: String::new(),
        panels: vec![
            StoryboardPanelInput {
                id: Some(panel_id),
                dialogue: "new".to_owned(),
                duration_seconds: Decimal::new(50, 1),
                ..StoryboardPanelInput::default()
            },
            StoryboardPanelInput {
                dialogue: "new panel".to_owned(),
                ..StoryboardPanelInput::default()
            },
        ],
    };
    let added_scene = scene(
        "Added",
        vec![StoryboardPanelInput {
            dialogue: "added".to_owned(),
            ..StoryboardPanelInput::default()
        }],
    );
    let scenes = [kept_scene, added_scene];
    let patch = StoryboardDraftPatch {
        title: Some("Board (edited)"),
        scenes: Some(scenes.as_slice()),
        ..StoryboardDraftPatch::default()
    };
    {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        let updated = storyboard::update_draft_tx(&mut tx, tenant(&seed), id, &patch)
            .await
            .expect("update the draft");
        assert_eq!(updated.title, "Board (edited)");
        assert_eq!(updated.lock_version, 2);
        tx.commit().await.expect("commit");
    }

    let after = read(&db, &seed, id).await;
    assert_eq!(after.scenes.len(), 2);
    assert_eq!(
        after.scenes[0].scene.id, scene_id,
        "the existing scene is updated in place"
    );
    assert_eq!(after.scenes[0].scene.title, "Scene (edited)");
    assert_eq!(after.scenes[0].panels.len(), 2);
    let existing = &after.scenes[0].panels[0].panel;
    assert_eq!(
        existing.id, panel_id,
        "the existing panel is updated in place"
    );
    assert_eq!(existing.dialogue, "new");
    // The fixture set the panel's voice-over first, which bumps the lock by design, so the
    // edit lands on 3: one bump per accepted write to the panel.
    assert_eq!(
        existing.lock_version, 3,
        "the vo_lines.set bump and the edit both bump the lock"
    );
    assert_eq!(
        after.scenes[0].panels[0].vo_lines.len(),
        1,
        "a kept panel keeps its voice-over lines"
    );
    assert_eq!(after.scenes[0].panels[0].vo_lines[0].text, "kept line");
    assert_eq!(
        after.scenes[0].panels[1].panel.lock_version, 1,
        "a new panel starts at lock version 1"
    );
    assert_eq!(after.scenes[1].scene.title, "Added");

    // Omitting the kept panel deletes it, and its voice-over lines cascade away.
    let only_new = StoryboardSceneInput {
        id: Some(scene_id),
        title: "Scene (trimmed)".to_owned(),
        synopsis: String::new(),
        panels: Vec::new(),
    };
    let scenes = [only_new];
    let patch = StoryboardDraftPatch {
        scenes: Some(scenes.as_slice()),
        ..StoryboardDraftPatch::default()
    };
    {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        storyboard::update_draft_tx(&mut tx, tenant(&seed), id, &patch)
            .await
            .expect("trim the draft");
        tx.commit().await.expect("commit");
    }

    let trimmed = read(&db, &seed, id).await;
    assert_eq!(trimmed.scenes.len(), 1, "the added scene was deleted");
    assert_eq!(
        trimmed.scenes[0].panels.len(),
        0,
        "the omitted panel was deleted"
    );
    let lines = {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        let rows = storyboard::list_vo_lines_tx(&mut tx, tenant(&seed), panel_id)
            .await
            .expect("list the deleted panel's lines");
        tx.rollback().await.expect("rollback");
        rows
    };
    assert!(
        lines.is_empty(),
        "deleting a panel cascades its voice-over lines"
    );
}
