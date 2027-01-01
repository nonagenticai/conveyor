import { readFileSync } from "node:fs";

type Section = { kind: string };
type Screen = { path: string; reads?: unknown[]; sections?: Section[] };

// The file the game compiles in (`src/destinations/screens.rs` includes it), so a read added to
// a screen moves the game and the specs together.
const SCREENS = (
  JSON.parse(readFileSync(new URL("../data/screens.json", import.meta.url), "utf8")) as {
    screens: Screen[];
  }
).screens;

/**
 * How many reads the game issues for one catalogue path (`/projects/:project_id`, not an
 * instance of it). It counts as `ScreenSpec::read_specs` does: a board section is two reads
 * (the board and its cards), a table section is one, then the screen's own `reads`.
 */
export function readCount(path: string): number {
  const screen = SCREENS.find((row) => row.path === path);
  if (screen === undefined) throw new Error(`no screen ${path} in data/screens.json`);
  const sections = (screen.sections ?? []).reduce(
    (total, section) => total + (section.kind === "board" ? 2 : 1),
    0,
  );
  const count = sections + (screen.reads ?? []).length;
  // A wait for zero reads would pass before the screen loaded anything.
  if (count === 0) throw new Error(`the screen ${path} has no read in data/screens.json`);
  return count;
}
