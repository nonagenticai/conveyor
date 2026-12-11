// The console's PANES table is the authority for the walk Studio's pane set (conveyor#2064).
// A pure extractor so the tagged e2e and its fixture test read the SAME table shape; a guard
// that keeps its own hand-written copy passes when the console drops a pane (conveyor#2185).

/**
 * Every pane slug a `apps/web/src/screens/studio/shell.rs` PANES source declares. The table is
 * `pub const PANES: [(&str, &str, &[&str]); N] = [("slug", "Label", &[...]), ...];` and an entry
 * may span lines (the multi-action panes do).
 *
 * @param {string} source the shell.rs text
 * @returns {string[]} the slugs, in table order
 */
export function paneSlugsFrom(source) {
  const start = source.indexOf("pub const PANES");
  const end = source.indexOf("];", start);
  if (start < 0 || end < 0) throw new Error("the console's PANES table was not found");
  return [...source.slice(start, end).matchAll(/\(\s*\n?\s*"([a-z_]+)"/g)].map((m) => m[1]);
}
