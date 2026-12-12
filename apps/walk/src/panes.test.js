// The negative control for the walk pane guard (conveyor#2185): the extractor must follow the
// console's PANES table exactly, including a multi-line entry, and a dropped entry must leave
// the set — which is what makes the tagged e2e fail when either client drops a pane.

import assert from "node:assert/strict";
import { test } from "node:test";

import { paneSlugsFrom } from "./panes.js";

const SOURCE = `pub const PANES: [(&str, &str, &[&str]); 3] = [
    ("voice", "Voice", &["produce.speech"]),
    (
        "music",
        "Music",
        &["music.register", "music.list"],
    ),
    ("decks", "Decks", &["decks.render"]),
];`;

test("every pane entry yields its slug, including multi-line entries", () => {
  assert.deepEqual(paneSlugsFrom(SOURCE), ["voice", "music", "decks"]);
});

// @verify=PPG.1.2 conveyor#2185: a pane dropped from the table leaves the extractor's set, so the
// tagged e2e's per-slug assertion fails for it.
test("a pane dropped from the table is absent from the set", () => {
  const dropped = SOURCE.replace(/^    \("decks".*\n/m, "");
  assert.deepEqual(paneSlugsFrom(dropped), ["voice", "music"]);
});

test("a source without the PANES table fails loudly", () => {
  assert.throws(() => paneSlugsFrom("pub const OTHER: i32 = 1;"), /PANES table/);
});
