// R10 (conveyor#3423): the research room — the six research capability destinations. Each row
// is the census's walk/app/room/spec exactly; the destination module is loaded lazily
// (GEMBA-WALK-SPEC §6.1).

export default [
  {
    walk: "/research/protocols",
    app: "/research/protocols",
    room: "research",
    spec: "e2e/research/research.spec.ts",
    load: () => import("../../destinations/research-protocols.js"),
  },
  {
    walk: "/research/corpus",
    app: "/research/corpus",
    room: "research",
    spec: "e2e/research/research.spec.ts",
    load: () => import("../../destinations/research-corpus.js"),
  },
  {
    walk: "/research/screening",
    app: "/research/screening",
    room: "research",
    spec: "e2e/research/research.spec.ts",
    load: () => import("../../destinations/research-screening.js"),
  },
  {
    walk: "/research/evidence",
    app: "/research/evidence",
    room: "research",
    spec: "e2e/research/research.spec.ts",
    load: () => import("../../destinations/research-evidence.js"),
  },
  {
    walk: "/research/analysis",
    app: "/research/analysis",
    room: "research",
    spec: "e2e/research/research.spec.ts",
    load: () => import("../../destinations/research-analysis.js"),
  },
  {
    walk: "/research/outputs",
    app: "/research/outputs",
    room: "research",
    spec: "e2e/research/research.spec.ts",
    load: () => import("../../destinations/research-outputs.js"),
  },
  {
    walk: "/research/business",
    app: "/research/business",
    room: "research",
    spec: "e2e/research/research.spec.ts",
    load: () => import("../../destinations/research-business.js"),
  },
];
