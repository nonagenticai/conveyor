import { readFileSync } from "node:fs";

// Independent expectations in top-down order (S2 through B3). The native fixture tests
// compare these with the authored seed, so a change to the seed needs an explicit review.
export const COUNTS: Array<Record<string, number>> = JSON.parse(
  readFileSync(new URL("./floor-counts.json", import.meta.url), "utf8"),
);
export const ROOMS = COUNTS.map((floor) => Object.values(floor).reduce((sum, n) => sum + n, 0));
