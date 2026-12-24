#![forbid(unsafe_code)]
//! S16 usage report — the unknown cache bucket is a separate bucket in every aggregate (SPEC D23;
//! RESC.2), through the **public** domain API. The database proof is
//! `crates/store/tests/inference_.rs::insert_list_and_aggregate`; this file proves the pure tally
//! rule that the report's arithmetic rests on.

use conveyor_domain::inference::{CacheStatus, tally_cache_classes};

/// @verify=RESC.2
#[test]
fn an_unknown_bucket_is_separate_in_every_aggregate() {
    // Aggregated by model: the alias bucket holds one write and one unknown call; the served
    // bucket holds one hit. Unknown is its own column, never a miss.
    let by_model = tally_cache_classes([
        ("served-a", CacheStatus::Hit),
        ("alias", CacheStatus::Write),
        ("alias", CacheStatus::Unknown),
    ]);
    assert_eq!(by_model.len(), 2);
    let served = &by_model["served-a"];
    assert_eq!(
        (
            served.calls,
            served.hits,
            served.writes,
            served.misses,
            served.unknown
        ),
        (1, 1, 0, 0, 0)
    );
    assert_eq!(served.classified(), 1);
    assert_eq!(served.hit_ratio(), 1.0);

    let alias = &by_model["alias"];
    assert_eq!(
        (
            alias.calls,
            alias.hits,
            alias.writes,
            alias.misses,
            alias.unknown
        ),
        (2, 0, 1, 0, 1)
    );
    assert_eq!(alias.classified(), 1, "unknown is never a classified class");
    assert_eq!(alias.hit_ratio(), 0.0, "unknown does not count as a hit");

    // Aggregated by cache class: all four classes are four distinct buckets, and the unknown
    // bucket carries its call with hits and misses at zero.
    let calls = [
        ("m", CacheStatus::Hit),
        ("m", CacheStatus::Write),
        ("m", CacheStatus::Miss),
        ("m", CacheStatus::Unknown),
    ];
    let by_class = tally_cache_classes(calls.map(|(_, status)| (status.as_str(), status)));
    assert_eq!(
        by_class.len(),
        4,
        "hit, write, miss and unknown are four separate buckets"
    );
    let unknown = &by_class["unknown"];
    assert_eq!(
        (
            unknown.calls,
            unknown.hits,
            unknown.writes,
            unknown.misses,
            unknown.unknown
        ),
        (1, 0, 0, 0, 1)
    );
    assert_eq!(unknown.classified(), 0);
    assert_eq!(unknown.hit_ratio(), 0.0);
    let miss = &by_class["miss"];
    assert_eq!(
        (
            miss.calls,
            miss.hits,
            miss.writes,
            miss.misses,
            miss.unknown
        ),
        (1, 0, 0, 1, 0),
        "the miss bucket does not absorb the unknown call"
    );

    // An unknown-only aggregate bucket exists and is not an empty, hit, or miss bucket.
    let unknown_only = tally_cache_classes([("only-unknown", CacheStatus::Unknown)]);
    let only = &unknown_only["only-unknown"];
    assert_eq!(
        (
            only.calls,
            only.hits,
            only.writes,
            only.misses,
            only.unknown
        ),
        (1, 0, 0, 0, 1)
    );
    assert_eq!(only.classified(), 0);
    assert_eq!(only.hit_ratio(), 0.0);

    // The four cache counters always partition `calls`: no call is double-counted or dropped.
    for tally in by_model
        .values()
        .chain(by_class.values())
        .chain(unknown_only.values())
    {
        assert_eq!(
            tally.hits + tally.writes + tally.misses + tally.unknown,
            tally.calls
        );
    }
}
