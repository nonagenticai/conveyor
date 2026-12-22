// T18 (#3179): the development surfaces — repository connect, development-project charter and
// gates, and the live issue backlog. Each row is the census's walk/app/room/spec exactly; the
// destination module is loaded lazily (GEMBA-WALK-SPEC §6.1).

export default [
  {
    walk: "/repositories",
    app: "/repositories",
    room: "portfolio",
    spec: "e2e/development-surfaces.spec.ts",
    load: () => import("../../destinations/repositories.js"),
  },
  {
    walk: "/development",
    app: "/development",
    room: "portfolio",
    spec: "e2e/development-surfaces.spec.ts",
    load: () => import("../../destinations/development.js"),
  },
  {
    walk: "/issues",
    app: "/issues",
    room: "portfolio",
    spec: "e2e/development-surfaces.spec.ts",
    load: () => import("../../destinations/issues.js"),
  },
];
