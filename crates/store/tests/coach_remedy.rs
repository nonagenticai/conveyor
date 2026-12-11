//! The coach's remedies: the T4-AM-01 class→remedy matrix, the confidence floor and the `move`
//! remedy's lane kinds (SPEC_V2 §6.2; conveyor#935, #2091).
//!
//! The matrix is data (`REMEDY_MATRIX`): every (triage class, remedy) cell is classified
//! `Default`, `Allowed` or `Refused`, the resolver refuses every refused cell by name, and the
//! class-derived default is the row's one `Default` cell. The remedy applies its effect with
//! its own UPDATE, not through `cards.move`, so it owes the `done`-lane rule itself: `done` and
//! `archive` are gate outcomes — a card reaches `done` only through an approved `card_done`
//! gate — and a raw placement there would bypass the gate the coach exists to protect. A
//! working lane stays a legal destination.
//!
//! `cargo test -p conveyor-store --test coach_remedy`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::coach::{AppliedRemedy, CoachStoreError, RemedyEffect, apply_remedy_tx};
use serde_json::json;
use uuid::Uuid;

/// One lane on the seeded card's board.
async fn lane(
    pool: &sqlx::PgPool,
    seeded: &support::Seeded,
    name: &str,
    kind: &str,
    position: i32,
) -> Uuid {
    // `list.position` is `numeric`; `$5::numeric` binds the test's own constant, so the query
    // stays a literal (the workspace's dynamic-SQL lint refuses a formatted statement).
    sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, $3, $5::numeric, $4) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.board)
    .bind(name)
    .bind(kind)
    .bind(position.to_string())
    .fetch_one(pool)
    .await
    .expect("the lane")
}

/// An open interruption on the seeded card and one `move` remedy pointing at `target`.
async fn record_move(
    pool: &sqlx::PgPool,
    seeded: &support::Seeded,
    target: Uuid,
    signature: &str,
) -> Uuid {
    let interruption: Uuid = sqlx::query_scalar(
        "INSERT INTO coach_interruption
             (tenant_id, coach_card_id, interrupted_card_id, failed_run_id, signature,
              window_ends_at)
         VALUES ($1, $2, $3, $4, $5, now() + interval '1 hour')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.card)
    .bind(seeded.card)
    .bind(seeded.run)
    .bind(signature)
    .fetch_one(pool)
    .await
    .expect("the interruption");
    sqlx::query_scalar(
        "INSERT INTO coach_remedy (tenant_id, interruption_id, remedy_class, detail)
         VALUES ($1, $2, 'move', $3) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(interruption)
    .bind(json!({ "list_id": target.to_string() }))
    .fetch_one(pool)
    .await
    .expect("the move remedy")
}

/// A `move` remedy may return a card to a working lane; it may not place it in `done` or
/// `archive`, which are the `card_done` gate's outcomes.
#[tokio::test]
async fn a_move_remedy_cannot_target_a_done_or_archive_lane() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "coach-move").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");

    let waiting = lane(&db.super_pool, &seeded, "Waiting", "waiting", 2048).await;
    let done = lane(&db.super_pool, &seeded, "Done", "done", 3072).await;
    let archive = lane(&db.super_pool, &seeded, "Archive", "archive", 4096).await;
    let to_waiting = record_move(&db.super_pool, &seeded, waiting, "move|waiting").await;
    let to_done = record_move(&db.super_pool, &seeded, done, "move|done").await;
    let to_archive = record_move(&db.super_pool, &seeded, archive, "move|archive").await;

    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("tenant scope");

    let applied = apply_remedy_tx(&mut tx, tenant, to_waiting)
        .await
        .expect("a working lane is a legal destination");
    assert!(
        matches!(
            &applied,
            Some(AppliedRemedy {
                effect: RemedyEffect::Moved { list_id },
                ..
            }) if *list_id == waiting
        ),
        "the control move must apply: {applied:?}"
    );

    for (remedy, lane) in [(to_done, "done"), (to_archive, "archive")] {
        let refused = apply_remedy_tx(&mut tx, tenant, remedy)
            .await
            .expect_err("a gate outcome is not a move destination");
        assert!(
            matches!(
                &refused,
                CoachStoreError::RemedyInvalid(message) if message.contains("done or archive lane")
            ),
            "the {lane} target must be refused as a gate outcome: {refused}"
        );
    }

    tx.commit().await.expect("commit the control move");
    let placed: Uuid =
        sqlx::query_scalar("SELECT list_id FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant)
            .bind(seeded.card)
            .fetch_one(&db.super_pool)
            .await
            .expect("the card's lane");
    assert_eq!(
        placed, waiting,
        "the refused moves left the card where the control move put it"
    );
}

/// Store-side coverage for T4-AM-01's 5×6 matrix: every cell is classified, every `Refused`
/// cell is refused by name, every `Default`/`Allowed` cell proceeds, and no matrix refused cell
/// is left unrefused. The acceptance binding is the action-level
/// `the_remedy_matrix_classifies_every_cell` (`crates/actions/tests/coach.rs`); this file is not
/// a second binding.
#[test]
fn refused_matrix_cell_is_refused_in_code() {
    use conveyor_store::coach::{
        REMEDY_CLASSES, REMEDY_MATRIX, RemedyCell, RemedyResolution, TRIAGE_CLASSES,
        remedy_matrix_cell, resolve_remedy,
    };

    assert_eq!(
        REMEDY_MATRIX.len(),
        TRIAGE_CLASSES.len(),
        "one matrix row per triage class"
    );
    let mut refused = 0;
    for (row, triage) in TRIAGE_CLASSES.iter().enumerate() {
        assert_eq!(
            REMEDY_MATRIX[row].len(),
            REMEDY_CLASSES.len(),
            "{triage}: one matrix column per remedy"
        );
        let defaults: Vec<&str> = REMEDY_CLASSES
            .iter()
            .enumerate()
            .filter(|(column, _)| REMEDY_MATRIX[row][*column] == RemedyCell::Default)
            .map(|(_, remedy)| *remedy)
            .collect();
        assert_eq!(
            defaults.len(),
            1,
            "{triage} must have exactly one default cell: {defaults:?}"
        );
        for remedy in REMEDY_CLASSES {
            let cell = remedy_matrix_cell(triage, remedy)
                .unwrap_or_else(|| panic!("({triage}, {remedy}) is a closed pair"));
            match cell {
                RemedyCell::Refused => {
                    refused += 1;
                    assert_eq!(
                        resolve_remedy(triage, Some(remedy), 1.0, 0.7),
                        Err(RemedyResolution::Refused {
                            triage_class: (*triage).to_owned(),
                            remedy_class: (*remedy).to_owned(),
                        }),
                        "the refused ({triage}, {remedy}) cell must be refused in code"
                    );
                }
                RemedyCell::Default | RemedyCell::Allowed => {
                    assert_eq!(
                        resolve_remedy(triage, Some(remedy), 1.0, 0.7),
                        Ok(remedy),
                        "the {cell:?} ({triage}, {remedy}) cell must proceed"
                    );
                }
            }
        }
    }
    assert!(
        refused > 0,
        "a matrix that refuses nothing enforces nothing"
    );
    // The class-specific instrument is refused outside its own class.
    for (triage, instrument) in [
        ("transient", "block"),
        ("transient", "repull"),
        ("conveyor_defect", "retry"),
        ("conveyor_defect", "repull"),
        ("job_defect", "retry"),
        ("job_defect", "block"),
        ("project_decision", "retry"),
        ("project_decision", "repull"),
        ("project_decision", "block"),
        ("external", "retry"),
        ("external", "repull"),
        ("external", "block"),
    ] {
        assert!(
            matches!(
                resolve_remedy(triage, Some(instrument), 1.0, 0.7),
                Err(RemedyResolution::Refused { .. })
            ),
            "({triage}, {instrument}) is a refused cell"
        );
    }
}

/// Store-side coverage for the class-derived default and the confidence floor: a default cell
/// and an allowed cell proceed, and a below-floor triage is refused naming the floor. The
/// acceptance binding is the action-level
/// `a_refused_cell_is_refused_naming_class_and_remedy` (`crates/actions/tests/coach.rs`); this
/// file is not a second binding.
#[test]
fn class_derived_default_and_confidence_floor() {
    use conveyor_store::coach::{RemedyResolution, matrix_default, resolve_remedy};

    let defaults = [
        ("transient", "retry"),
        ("conveyor_defect", "block"),
        ("job_defect", "repull"),
        ("project_decision", "ask"),
        ("external", "note"),
    ];
    for (class, expected) in defaults {
        assert_eq!(
            matrix_default(class),
            Some(expected),
            "{class}'s default cell"
        );
        assert_eq!(
            resolve_remedy(class, None, 1.0, 0.7),
            Ok(expected),
            "{class} derives its default"
        );
        assert_eq!(
            resolve_remedy(class, Some("note"), 1.0, 0.7),
            Ok("note"),
            "{class}: an allowed cell proceeds"
        );
    }

    for (class, _) in defaults {
        assert_eq!(
            resolve_remedy(class, None, 0.5, 0.7),
            Ok("ask"),
            "{class}: below the floor the coach asks"
        );
        assert_eq!(
            resolve_remedy(class, Some("ask"), 0.5, 0.7),
            Ok("ask"),
            "{class}: the human ask is lawful below the floor"
        );
        assert_eq!(
            resolve_remedy(class, Some("retry"), 0.5, 0.7),
            Err(RemedyResolution::BelowFloor { floor: 0.7 }),
            "{class}: a below-floor action is refused naming the floor"
        );
    }
}
