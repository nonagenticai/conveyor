/* Capability scope — the programme envelope from SPEC_V2 §0 and D80–D86.

   One public destination that answers "what is this framework for, and where does its edge lie":
   the four-layer outcome chain, the three interaction surfaces, the product applications it
   serves, the capability domains with the projects that deliver them, the CMMI-5 improvement
   loop, and the non-goals.

   The data is authored here (tracked source) because `data/` is a build output. A project's
   status is never claimed by this file: when the published coverage record is loaded
   (`data/coverage.js` → `window.CONVEYOR_COVERAGE`) the page shows its measured status; with no
   record it says so, and names the gate. No fetch, no fixture rows. */
"use strict";
window.ScopePack = (function () {
  const esc = (value) =>
    String(value == null ? "" : value).replace(
      /[&<>"']/g,
      (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c],
    );

  const SCOPE = {
    schema: "design-scope/v1",
    measured_at: "2026-12-22",
    spec: "docs/SPEC_V2.md",
    decisions: ["D80", "D81", "D82", "D83", "D84", "D85", "D86"],
    layers: [
      {
        name: "Strategy",
        purpose: "Mandate, portfolio, programme, benefits and tranches — the objectives and the money.",
        rows: "programme, portfolio, benefit_profile, programme_tranche",
        projects: ["P0", "T1", "T10", "T11", "RESEARCH"],
      },
      {
        name: "Tactical programme and architecture management",
        purpose: "Blueprint, ADM phases and plateaus, contracts, compliance, change and the chain of command.",
        rows: "architecture_artifact, architecture_contract, governance_body",
        projects: ["T9", "T16", "T20", "ARCH-PRELIM", "ARCH-PRINCIPLES", "ARCH-DATA", "ARCH-MODEL", "ARCH-BIZ"],
      },
      {
        name: "Operational project execution",
        purpose: "Charter, WBS, baseline, gates, meetings and closure — projects that start and finish on evidence.",
        rows: "project, wbs_node, project_baseline, approval",
        projects: ["T3", "T4", "T6", "T7", "T19", "T19F"],
      },
      {
        name: "Operational work-package completion",
        purpose: "Story, scenarios, DoR/DoD, card, run and proof — the work itself, measured.",
        rows: "card, run, action_invocation, event",
        projects: ["T0", "T2", "T5", "T8", "T12", "T13", "T14", "T15", "REMED", "PROMPT-PARTS", "OPENPLANNER-V2-DEMO-PACKAGE-ASSE", "PROCESS-FLOW-PROBE-2026-12-24", "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"],
      },
    ],
    surfaces: [
      {
        name: "Leptos web UI",
        where: "apps/web",
        stack: "Leptos CSR, the same binary on :8930",
        contract: "tenant session + the action registry",
      },
      {
        name: "Bevy Gemba Walk",
        where: "apps/walk",
        stack: "Bevy / bevy_ecs, a wasm world layer",
        contract: "the same registry and the P6 parity gate",
      },
      {
        name: "MCP",
        where: "/mcp",
        stack: "JSON-RPC, task-level",
        contract: "projects.execute; approvals as task input requests",
      },
    ],
    products: [
      {
        name: "conveyor",
        role: "the framework's own estate",
        scope: "self-development (T6), operations (T7), the public programme site",
        note: "the first tenant; it builds and runs itself under its own gates",
      },
      {
        name: "merqi.nl",
        role: "marketing application",
        scope: "M3/M4 campaigns, M5A–M5C content, W1 website content",
        note: "a read-only input; no runtime dependency (D4)",
      },
      {
        name: "raisemytickets.com",
        role: "ticketing sales",
        scope: "M3 sales work and W1 website content",
        note: "the separate agent platform runs its customer conversation (D81)",
      },
      {
        name: "w2v",
        role: "media estate",
        scope: "M5A/M5T/M5V content production toolset",
        note: "the toolset is absorbed as conveyor tools and projects",
      },
      {
        name: "future tenants",
        role: "any application",
        scope: "the same projects, per tenant",
        note: "tenant configuration, not code (AP-10)",
      },
    ],
    domains: [
      {
        name: "Organisational management",
        projects: ["T0", "T1", "T2", "T3", "T4", "T7", "T8", "T9", "T10", "T11", "T12", "T19", "T19F", "T20", "ARCH-PRELIM", "ARCH-PRINCIPLES", "ARCH-DATA", "ARCH-MODEL", "ARCH-BIZ"],
      },
      {
        name: "Software delivery",
        projects: [
          "T6", "T13", "T14", "T15", "T16", "T17", "T18",
          "A1", "CODING-DRILL", "DESIGN-PUBLISH", "GEMBA-WALK", "PLATFORM", "SPEC-V2",
          "S00", "S01", "S02", "S03", "S04", "S05", "S06", "S06a", "S06b", "S06c", "S06d",
          "S07", "S08", "S09", "S10", "S11", "S12", "S13", "S14", "S15", "S16",
          "REMED", "PROMPT-PARTS", "OPENPLANNER-V2-DEMO-PACKAGE-ASSE", "PROCESS-FLOW-PROBE-2026-12-24",
        ],
      },
      {
        name: "Marketing and sales",
        projects: ["M0", "M1", "M2", "M3", "M4", "M6", "M7", "M8"],
      },
      {
        name: "Content, web and media",
        projects: ["M5A", "M5B", "M5C", "M5T", "M5V", "W1", "BLOG-PROGRAMME", "ASSET", "CONTENT", "WEBSITE-PROSPECTS", "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"],
      },
      {
        name: "Measurement and improvement",
        projects: ["T11", "S17", "S18", "S19", "S20", "S21", "C1", "C2", "RESEARCH"],
      },
    ],
    loop: [
      {
        step: "Baseline",
        records: "run, approval, eval*, benchmark*, inference_call",
        note: "the process-performance baseline the change is measured against",
      },
      {
        step: "Causal analysis",
        records: "kata, coach card, decision",
        note: "the measured deviation, its cause and the candidate change",
      },
      {
        step: "Configuration change",
        records: "procedure, prompt, job and tool versions",
        note: "versioned, never an edit in place",
      },
      {
        step: "Adoption",
        records: "decision + instrument evidence",
        note: "a person adopts; the change is kept only while the measurement holds",
      },
    ],
    non_goals: [
      "Video and render production outside M5V stays deferred (D84); whether that covers M5T's `media.generate_video` is undecided. The owner superseded D84 for the M5V video-editing studio only (M5V-VIDEO, 2026-12-30): M5V makes videos, as merqi D11 set out. No provider is designated yet for the tenant's `video_gen` service (D10, D11).",
      "The agent platform is not absorbed — a separate product and MCP consumer (D81, D59).",
      "Customer care remains the agent platform's product (D48).",
      "Tenant provisioning stays with the estate's provisioning automation.",
    ],
  };

  // The architecture and analysis set. Each row links to the kept Markdown source on GitHub;
  // the rendered document site was removed with the studio mock UI.
  const ASSESSMENTS = [
    ["Programme architecture", "The programme-level target architecture across the layers", "https://github.com/nonagenticai/conveyor/blob/main/docs/plans/architecture/programme-architecture.md"],
    ["Capability model", "Capabilities C-01…C-24 (24 active; C-11 Sales, C-23 Research, C-24 HR staffing), their resources and the layered service map", "https://github.com/nonagenticai/conveyor/blob/main/docs/plans/architecture/capability-model.md"],
    ["Resource-gap analysis", "The ranked resource gaps against the updated plans, with the plan-impact table", "https://github.com/nonagenticai/conveyor/blob/main/docs/plans/architecture/resource-gap-analysis.md"],
    ["Service catalogue and BDD", "The layered services, their contracts and the per-service BDD handoff", "https://github.com/nonagenticai/conveyor/blob/main/docs/plans/architecture/service-catalogue.md"],
    ["Current state (TOGAF B–D)", "The measured as-is across business, application, data and technology", "https://github.com/nonagenticai/conveyor/blob/main/docs/plans/architecture/current-state.md"],
    ["Future state (TOGAF E)", "The target across the same four domains and the gap-closure matrix", "https://github.com/nonagenticai/conveyor/blob/main/docs/plans/architecture/future-state.md"],
    ["State by tranche and project", "Every tranche 0–16 and every project's current → future state", "https://github.com/nonagenticai/conveyor/blob/main/docs/plans/architecture/state-by-tranche.md"],
    ["Plateau plan", "The programme, tranche and project plateaus and their transitions", "https://github.com/nonagenticai/conveyor/blob/main/docs/plans/architecture/plateau-plan.md"],
  ];

  const TONE = {
    built: "green",
    live: "green",
    partial: "amber",
    planned: "purple",
    proposed: "purple",
    unproven: "orange",
    absent: "red",
    archived: "",
    standing: "",
  };

  const coverage = () => {
    const data = window.CONVEYOR_COVERAGE;
    return data && Array.isArray(data.projects) ? data : null;
  };

  const consoleSignedIn = () =>
    !!(window.ConveyorConsole &&
      typeof window.ConveyorConsole.signedIn === "function" &&
      window.ConveyorConsole.signedIn());

  const snapshotIds = () => {
    if (window.CONVEYOR_QA_NO_SNAPSHOT === true) return new Map();
    if (consoleSignedIn()) return new Map();
    const snap = window.CONVEYOR_SNAPSHOT;
    const rows =
      snap &&
      snap.schema === "design-snapshot/v1" &&
      snap.programme &&
      Array.isArray(snap.programme.projects)
        ? snap.programme.projects
        : [];
    return new Map(rows.filter((p) => p && p.key && p.id).map((p) => [p.key, p.id]));
  };

  function statusOf(key) {
    const record = coverage();
    if (!record) return null;
    const row = record.projects.find((item) => item.key === key);
    return row ? row.status : null;
  }

  function statusBadge(key) {
    const record = coverage();
    const status = statusOf(key);
    const row = record && record.projects.find((item) => item.key === key);
    if (!status) return `<span class="muted">see the gate</span>`;
    const deferred =
      row && row.deferred
        ? ` <span class="badge amber" data-deferred="true">${esc(
            row.deferred_to_tranche != null
              ? `deferred · tranche ${row.deferred_to_tranche}`
              : "deferred",
          )}</span>`
        : "";
    return `<span class="badge ${TONE[status] || ""}">${esc(status)}</span>${deferred}`;
  }

  function nameOf(key) {
    const record = coverage();
    const row = record && record.projects.find((item) => item.key === key);
    return row && row.name ? row.name : key;
  }

  function projectKeyCell(key, ids) {
    const id = ids.get(key);
    const label = id
      ? `<a class="e-project-link" href="#projects/${esc(encodeURIComponent(id))}">${esc(key)}</a>`
      : esc(key);
    return `<td class="mono">${label}</td>`;
  }

  function layerCard(layer, ids) {
    const projects = layer.projects
      .map(
        (key) =>
          `<tr>${projectKeyCell(key, ids)}<td>${esc(nameOf(key))}</td><td>${statusBadge(key)}</td></tr>`,
      )
      .join("");
    return `<article class="panel"><div class="panel-head"><h2>${esc(layer.name)}</h2></div><div class="panel-body"><p>${esc(layer.purpose)}</p><p class="muted mono">${esc(layer.rows)}</p><table><thead><tr><th>Key</th><th>Project</th><th>Status</th></tr></thead><tbody>${projects}</tbody></table></div></article>`;
  }

  function domainTable(ids) {
    const rows = SCOPE.domains
      .map((domain) => {
        const projects = domain.projects
          .map(
            (key) =>
              `<tr>${projectKeyCell(key, ids)}<td>${esc(nameOf(key))}</td><td>${statusBadge(key)}</td></tr>`,
          )
          .join("");
        return `<tr><th colspan="3">${esc(domain.name)}</th></tr>${projects}`;
      })
      .join("");
    return `<table><thead><tr><th>Key</th><th>Project</th><th>Status</th></tr></thead><tbody>${rows}</tbody></table>`;
  }

  function page(api) {
    const loaded = coverage();
    const signedIn = consoleSignedIn();
    const ids = snapshotIds();
    const summary =
      loaded && loaded.summary && typeof loaded.summary === "object"
        ? loaded.summary
        : null;
    const totals = [];
    if (summary) {
      const projectTotal = summary.projects && summary.projects.total;
      const screenTotal = summary.screens && summary.screens.total;
      const actionsInvoked = summary.screens && summary.screens.actions_invoked;
      if (Number.isFinite(projectTotal)) totals.push(`${projectTotal} projects`);
      if (Number.isFinite(screenTotal)) totals.push(`${screenTotal} screens`);
      if (Number.isFinite(actionsInvoked)) totals.push(`${actionsInvoked} actions invoked`);
    }
    const totalsText = totals.length ? totals.join(" · ") : "summary not published";
    const ribbon = loaded
      ? `<span class="v2-src">coverage record loaded — ${esc(totalsText)} · scope reviewed ${esc(SCOPE.measured_at)}</span>`
      : `<span class="v2-src">no coverage record in this checkout — the gate owns every status</span>`;
    const noSnapshotNote =
      ids.size === 0
        ? `<p class="muted">${
            signedIn
              ? "Project keys are shown without links in the signed-in console; open Projects to reach a tenant project."
              : "No published snapshot projects are loaded; project keys are shown without links to project pages."
          }</p>`
        : "";
    const surfaces = SCOPE.surfaces
      .map(
        (surface) =>
          `<tr><td><strong>${esc(surface.name)}</strong><div class="muted mono">${esc(surface.where)}</div></td><td>${esc(surface.stack)}</td><td>${esc(surface.contract)}</td></tr>`,
      )
      .join("");
    const products = SCOPE.products
      .map(
        (product) =>
          `<tr><td><strong>${esc(product.name)}</strong><div class="muted">${esc(product.role)}</div></td><td>${esc(product.scope)}</td><td>${esc(product.note)}</td></tr>`,
      )
      .join("");
    const loop = SCOPE.loop
      .map(
        (step, index) =>
          `<tr><td class="mono">${index + 1}. ${esc(step.step)}</td><td class="mono">${esc(step.records)}</td><td>${esc(step.note)}</td></tr>`,
      )
      .join("");
    const nonGoals = SCOPE.non_goals.map((line) => `<li>${esc(line)}</li>`).join("");
    const layers = SCOPE.layers.map((layer) => layerCard(layer, ids)).join("");
    return `<div class="page enterprise">
${api.header(
  "Capability scope",
  "The programme envelope: one multi-agent framework carrying an outcome from strategy to completed work package, and the product applications it serves. SPEC_V2 §0 states it; D80–D86 are its decisions.",
  "",
  "PROGRAMME / CAPABILITY SCOPE",
)}
<div class="v2-ribbon" role="note"><strong>ENVELOPE</strong><span>Every capability here is a governed project with a plan and an owner; its status is the measured coverage record, never this page's prose.</span>${ribbon}</div>${noSnapshotNote}
<section class="docs-group"><h2>The outcome chain<span class="docs-count">4 layers</span></h2>${layers}</section>
<section class="docs-group"><h2>Interaction surfaces<span class="docs-count">3</span></h2><table><thead><tr><th>Surface</th><th>What it is</th><th>Contract</th></tr></thead><tbody>${surfaces}</tbody></table><p class="muted">A conversation product is an MCP client, not a fourth surface (D83).</p></section>
<section class="docs-group"><h2>Product applications<span class="docs-count">${SCOPE.products.length}</span></h2><table><thead><tr><th>Application</th><th>Conveyor authors</th><th>Boundary</th></tr></thead><tbody>${products}</tbody></table></section>
<section class="docs-group"><h2>Capability domains and their projects<span class="docs-count">${SCOPE.domains.length}</span></h2>${domainTable(ids)}</section>
<section class="docs-group"><h2>The measurement and improvement loop<span class="docs-count">CMMI-5</span></h2><table><thead><tr><th>Step</th><th>Rows</th><th>What it means</th></tr></thead><tbody>${loop}</tbody></table><p class="muted">A configuration change without an instrument is refused (P5, D85–D86).</p></section>
<section class="docs-group"><h2>Architecture and analysis<span class="docs-count">${ASSESSMENTS.length}</span></h2><table><thead><tr><th>Document</th><th>What it answers</th><th>Read</th></tr></thead><tbody>${ASSESSMENTS.map(([name, what, href]) => `<tr><td><strong>${esc(name)}</strong></td><td>${esc(what)}</td><td><a href="${esc(href)}">open</a></td></tr>`).join("")}</tbody></table><p class="muted">The diagrams — capability→resource, layered services, current/future state and the transition — are on the <button class="link" data-page="architecture">System architecture</button> page's Capability envelope tab.</p></section>
<section class="docs-group"><h2>Non-goals<span class="docs-count">${SCOPE.non_goals.length}</span></h2><ul class="docs-list">${nonGoals}</ul></section>
</div>`;
  }

  return { page };
})();
