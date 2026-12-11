//! conveyor#2110 P5 — the nine image/video stage rows resolve to registered actions.
//!
//! The procedure inventory is the M1 conversion target for the w2v stages
//! (`docs/plans/merqi/M1/procedure-inventory.md`). Each of the nine image/video rows names the
//! action its procedure will call; the M2 design (procedure-conversion-design.md §3) makes a pure
//! direction/selection/planning stage with no action call a knowledge row instead. This test
//! resolves every row against the live registry, so a stage cannot be converted onto an action
//! this build does not serve, or onto a second renderer beside the three the unit names.

use std::collections::BTreeSet;

/// The inventory is the contract; `include_str!` makes a move a compile error, not a silent skip.
const INVENTORY: &str = include_str!("../../../docs/plans/merqi/M1/procedure-inventory.md");

/// The nine rows the unit's P5 names (course, generic, lesson and promo image/video stages).
const ROWS: [&str; 9] = [
    "PR-P48", "PR-P78", "PR-P79", "PR-P87", "PR-P90", "PR-P103", "PR-P104", "PR-P105", "PR-P110",
];

/// The three renderers the stage family may resolve to — never a second transport.
const RENDERERS: [&str; 3] = [
    "media.generate_image",
    "media.generate_video",
    "media.produce_video",
];

/// One procedure row's conversion-target cell.
fn target(ident: &str) -> String {
    INVENTORY
        .lines()
        .find_map(|line| {
            let trimmed = line.trim();
            if !trimmed.starts_with("| PR-") {
                return None;
            }
            let cells: Vec<&str> = trimmed
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            (cells.len() == 4 && cells[0] == ident).then(|| cells[3].to_owned())
        })
        .unwrap_or_else(|| panic!("{ident} is missing from the procedure inventory"))
}

/// Every backticked token in a cell, in order.
fn backticked(text: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('`') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('`') else {
            break;
        };
        tokens.push(&after[..close]);
        rest = &after[close + 1..];
    }
    tokens
}

/// A backticked token looks like an action name when it starts with one of the factory families.
fn action_tokens(text: &str) -> Vec<&str> {
    backticked(text)
        .into_iter()
        .filter(|token| {
            [
                "produce.",
                "media.",
                "analyse.",
                "decks.",
                "youtube.",
                "webscraper.",
            ]
            .iter()
            .any(|family| token.starts_with(family))
        })
        .collect()
}

/// @verify=M5A-SV-5.1 — every image/video stage row resolves to a registered renderer (or, for
/// the one pure direction row, to the M2 knowledge-row classification), and no row names a second
/// transport.
#[test]
fn the_image_and_video_stage_rows_resolve_to_registered_actions() {
    let registry = conveyor_actions::registry();
    let registered: BTreeSet<&str> = registry.names().into_iter().collect();

    // The three renderers the family depends on are served by this build.
    for renderer in RENDERERS {
        assert!(
            registered.contains(renderer),
            "{renderer} is not registered; the stage family has no transport for it"
        );
    }

    let mut action_rows = 0;
    let mut knowledge_rows = 0;
    for ident in ROWS {
        let target = target(ident);
        let actions = action_tokens(&target);
        if actions.is_empty() {
            knowledge_rows += 1;
            // The M2 contract: a pure direction stage with no action call is a knowledge row.
            assert!(
                target.contains("knowledge row"),
                "{ident} names no action and is not a knowledge row: {target}"
            );
            continue;
        }
        action_rows += 1;
        for action in actions {
            assert!(
                RENDERERS.contains(&action),
                "{ident} names {action}, which is not one of the three renderers"
            );
            assert!(
                registered.contains(action),
                "{ident} names {action}, which this build does not register"
            );
        }
    }

    assert_eq!(action_rows, 8, "eight stage rows call a renderer");
    assert_eq!(
        knowledge_rows, 1,
        "PR-P105 (`promo_visual_director`) is the M2 design's one direction-only knowledge row"
    );

    // The one knowledge row is the visual director; it must not smuggle a renderer in.
    let director = target("PR-P105");
    assert!(
        director.contains("direct the visuals"),
        "PR-P105 is the direction row: {director}"
    );
    assert!(
        action_tokens(&director).is_empty(),
        "the direction row calls no renderer: {director}"
    );
}
