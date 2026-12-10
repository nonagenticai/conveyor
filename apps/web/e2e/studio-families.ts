// The completeness sweep for the studio's w2v content families (conveyor#1823 P3).
//
// The family list is the checked data file `studio-families.json`, generated from
// `docs/plans/08-W2V-GAP-REGISTER.md` §1 (measured coverage) and §2 (the ten gaps). The tests do
// not scrape the register's prose: a register edit updates the data file in the same PR, and this
// sweep then proves no family is silently without a disposition.
//
// Exactly one disposition per family:
//   pane       — a /studio/<slug> route that must be one of the studio's PANES;
//   owner      — the unit that owns the family elsewhere: a GitHub issue (#N), an unowned unit
//                (U#), or `main` for a capability the register's §1 measures as implemented on
//                main with no owning unit (there is no gap and no issue to name);
//   deployment — a deployment-configuration disposition (no code unit).

export type Family = {
  /** The register's name for the capability; every failure message names it. */
  family: string;
  /** The register section/row measured, e.g. "§2 gap 2". */
  register: string;
  /** A studio route (/studio/<slug>) that must be present in PANES. */
  pane?: string;
  /** The owning issue (#N), unit (U#) or the measured main implementation. */
  owner?: string;
  /** A deployment-configuration disposition. */
  deployment?: string;
  /** Optional provenance detail; never a disposition. */
  note?: string;
};

export type SweepResult = { ok: boolean; problems: string[] };

const DISPOSITIONS = ["pane", "owner", "deployment"] as const;

/** An owner token: a GitHub issue (#N), an unowned unit (U#), or the measured main state. */
const OWNER = /^(#[1-9][0-9]*|U[1-9][0-9]*|main)$/;

/**
 * Sweep the register's content families against the studio's pane routes.
 *
 * Every family must carry exactly one of `pane`, `owner` or `deployment`; a pane must name a
 * route the studio actually serves; an owner must be an issue, a unit or `main`; a deployment
 * disposition must be non-empty. Any violation is a problem naming the family, so an unassigned
 * family fails the suite instead of disappearing.
 */
export function sweepFamilies(
  families: readonly Family[],
  paneRoutes: readonly string[],
): SweepResult {
  const problems: string[] = [];
  const routes = new Set(paneRoutes);
  const seen = new Set<string>();
  for (const family of families) {
    const name = String(family.family ?? "").trim();
    if (!name) {
      problems.push("a family carries no name");
      continue;
    }
    if (seen.has(name)) {
      problems.push(`${name}: listed more than once`);
    }
    seen.add(name);

    const assigned = DISPOSITIONS.filter((key) => {
      const value = family[key];
      return value !== undefined && String(value).trim() !== "";
    });
    if (assigned.length !== 1) {
      problems.push(
        assigned.length === 0
          ? `${name}: unassigned — a family must carry exactly one of pane, owner or deployment`
          : `${name}: carries ${assigned.join(" and ")} — a family must carry exactly one disposition`,
      );
      continue;
    }

    if (family.pane !== undefined) {
      if (!routes.has(family.pane)) {
        problems.push(
          `${name}: pane ${family.pane} is not in the studio PANES (${[...routes].sort().join(", ")})`,
        );
      }
    } else if (family.owner !== undefined) {
      if (!OWNER.test(family.owner)) {
        problems.push(
          `${name}: owner ${JSON.stringify(family.owner)} is not an issue (#N), a unit (U#) or main`,
        );
      }
    } else if (!String(family.deployment ?? "").trim()) {
      problems.push(`${name}: the deployment disposition is empty`);
    }
  }
  return { ok: problems.length === 0, problems };
}
