// S2's rows (Procedures & authoring + Govern & design). Each row is the census's
// walk/app/room/spec exactly; the destination module is loaded lazily (GEMBA-WALK-SPEC §6.1).
// Detail routes share their list's module and spec.

export default [
  {
    walk: "/procedures",
    app: "/procedures",
    room: "procedures",
    spec: "e2e/procedures-governance/procedures.spec.ts",
    load: () => import("../../destinations/procedures.js"),
  },
  {
    walk: "/build/processes",
    app: "/build/processes",
    room: "procedures",
    spec: "e2e/procedures-governance/processes.spec.ts",
    load: () => import("../../destinations/processes.js"),
  },
  {
    walk: "/build/processes/:process_id",
    app: "/build/processes/:process_id",
    room: "procedures",
    spec: "e2e/procedures-governance/processes.spec.ts",
    load: () => import("../../destinations/processes.js"),
  },
  {
    walk: "/build/process-map",
    app: "/build/process-map",
    room: "procedures",
    spec: "e2e/procedures-governance/process-map.spec.ts",
    load: () => import("../../destinations/process-map.js"),
  },
  {
    walk: "/build/process-map/:map_id",
    app: "/build/process-map/:map_id",
    room: "procedures",
    spec: "e2e/procedures-governance/process-map.spec.ts",
    load: () => import("../../destinations/process-map.js"),
  },
  {
    walk: "/authoring",
    app: "/authoring",
    room: "procedures",
    spec: "e2e/procedures-governance/authoring.spec.ts",
    load: () => import("../../destinations/authoring.js"),
  },
  // conveyor#1814 — the content tool bench; both routes share the one destination and spec.
  {
    walk: "/studio",
    app: "/studio",
    room: "procedures",
    spec: "e2e/studio.spec.ts",
    load: () => import("../../destinations/studio.js"),
  },
  {
    walk: "/studio/:tool",
    app: "/studio/:tool",
    room: "procedures",
    spec: "e2e/studio.spec.ts",
    load: () => import("../../destinations/studio.js"),
  },
  // M5V W4: the video editor route is web-only; the destination renders the planned state
  // that names the console surface, never a fake editor.
  {
    walk: "/studio/edit/:card_id",
    app: "/studio/edit/:card_id",
    room: "procedures",
    spec: "e2e/studio.spec.ts",
    load: () => import("../../destinations/studio.js"),
  },
  {
    walk: "/design/adm",
    app: "/design/adm",
    room: "governance",
    spec: "e2e/procedures-governance/adm.spec.ts",
    load: () => import("../../destinations/adm.js"),
  },
  {
    walk: "/documents",
    app: "/documents",
    room: "governance",
    spec: "e2e/procedures-governance/documents.spec.ts",
    load: () => import("../../destinations/documents.js"),
  },
  {
    walk: "/review",
    app: "/review",
    room: "governance",
    spec: "e2e/procedures-governance/artifact-review.spec.ts",
    load: () => import("../../destinations/review.js"),
  },
  {
    walk: "/architecture",
    app: "/architecture",
    room: "governance",
    spec: "e2e/procedures-governance/architecture.spec.ts",
    load: () => import("../../destinations/architecture.js"),
  },
  // conveyor#2796 — the C2 Data governance destination.
  {
    walk: "/data",
    app: "/data",
    room: "governance",
    spec: "e2e/procedures-governance/data-governance.spec.ts",
    load: () => import("../../destinations/data-governance.js"),
  },
  // session-21 C3 — the M3 sales screen, the M4 marketing screen and the three M8 strategy
  // rooms (Executive strategy floor S2), all in the governance room.
  {
    walk: "/sales",
    app: "/sales",
    room: "governance",
    spec: "e2e/procedures-governance/sales.spec.ts",
    load: () => import("../../destinations/sales.js"),
  },
  {
    walk: "/marketing",
    app: "/marketing",
    room: "governance",
    spec: "e2e/procedures-governance/marketing.spec.ts",
    load: () => import("../../destinations/marketing.js"),
  },
  {
    walk: "/strategy/business-model-canvas",
    app: "/strategy/business-model-canvas",
    room: "governance",
    spec: "e2e/procedures-governance/strategy-rooms.spec.ts",
    load: () => import("../../destinations/strategy-rooms.js"),
  },
  {
    walk: "/strategy/operating-model",
    app: "/strategy/operating-model",
    room: "governance",
    spec: "e2e/procedures-governance/strategy-rooms.spec.ts",
    load: () => import("../../destinations/strategy-rooms.js"),
  },
  {
    walk: "/strategy/go-to-market",
    app: "/strategy/go-to-market",
    room: "governance",
    spec: "e2e/procedures-governance/strategy-rooms.spec.ts",
    load: () => import("../../destinations/strategy-rooms.js"),
  },
  {
    walk: "/design/requirements",
    app: "/design/requirements",
    room: "governance",
    spec: "e2e/procedures-governance/requirements.spec.ts",
    load: () => import("../../destinations/requirements.js"),
  },
  {
    walk: "/design/requirements/:id",
    app: "/design/requirements/:id",
    room: "governance",
    spec: "e2e/procedures-governance/requirements.spec.ts",
    load: () => import("../../destinations/requirements.js"),
  },
  {
    walk: "/design/models",
    app: "/design/models",
    room: "governance",
    spec: "e2e/procedures-governance/models.spec.ts",
    load: () => import("../../destinations/models.js"),
  },
  {
    walk: "/design/models/:model_id",
    app: "/design/models/:model_id",
    room: "governance",
    spec: "e2e/procedures-governance/models.spec.ts",
    load: () => import("../../destinations/models.js"),
  },
  {
    walk: "/copilot",
    app: "/copilot",
    room: "governance",
    spec: "e2e/procedures-governance/copilot.spec.ts",
    load: () => import("../../destinations/copilot.js"),
  },
  // conveyor#2983 — the governance and compliance screen is a web-first surface; the
  // destination renders the planned state that names the console, never a second screen.
  {
    walk: "/governance",
    app: "/governance",
    room: "governance",
    spec: "e2e/procedures-governance/governance.spec.ts",
    load: () => import("../../destinations/governance.js"),
  },
  // conveyor#2377 U2 — the autonomy console's Modes and Audit screens.
  {
    walk: "/modes",
    app: "/modes",
    room: "governance",
    spec: "e2e/procedures-governance/modes.spec.ts",
    load: () => import("../../destinations/modes.js"),
  },
  {
    walk: "/audit",
    app: "/audit",
    room: "governance",
    spec: "e2e/procedures-governance/audit.spec.ts",
    load: () => import("../../destinations/audit.js"),
  },
  // CONTENT WP5 (conveyor#2945) — the content workbench is a web console surface; the
  // destination renders the planned state that names the console, never a second workbench.
  {
    walk: "/content",
    app: "/content",
    room: "governance",
    spec: "e2e/procedures-governance/content.spec.ts",
    load: () => import("../../destinations/content.js"),
  },
];
