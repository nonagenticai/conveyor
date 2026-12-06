//! S03 schema: the archive-exclusion claim — every hot card index filters `archived_at`.
//!
//! `cargo test -p conveyor-store --test s03_schema`.
//!
//! `crates/domain/src/board.rs`'s module doc claims `archived_at` excludes a card from every hot
//! index. `0002_domain.sql` created the two board scans with the predicate but left the lease
//! sweep and the text-search index unfiltered; migration 0129 redefines both. This test reads the
//! live schema the migrations produced — the claim is about the schema, not the query text.

#[path = "support/mod.rs"]
mod support;

/// The four hot indexes the board's scans, the lease sweep and text search read.
const HOT_CARD_INDEXES: [&str; 4] = [
    "card_board_list_position_idx",
    "card_board_position_idx",
    "card_assignee_lease_idx",
    "card_tsv_idx",
];

#[tokio::test(flavor = "multi_thread")]
async fn every_hot_card_index_excludes_archived_rows() {
    let db = support::TestDb::fresh().await;
    for name in HOT_CARD_INDEXES {
        let definition: Option<String> = sqlx::query_scalar(
            "SELECT indexdef FROM pg_indexes \
              WHERE schemaname = current_schema() AND tablename = 'card' AND indexname = $1",
        )
        .bind(name)
        .fetch_optional(&db.super_pool)
        .await
        .expect("read pg_indexes");
        let definition = definition.unwrap_or_else(|| panic!("{name} is absent from the schema"));
        assert!(
            definition.contains("archived_at IS NULL"),
            "{name} indexes archived rows: {definition}"
        );
    }
}
