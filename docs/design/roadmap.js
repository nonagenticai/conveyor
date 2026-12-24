/* Roadmap waves and the deferred marker — the studio truth for `meta.roadmap` and
   `meta.deferred`.

   Pure functions over rows the caller already holds: a project row (with `meta.roadmap`,
   `meta.deferred`, `meta.closure_deferred_to_tranche`) and the programme's project rows. No
   fetch, no state, no DOM. The caller (v2.js) renders the HTML; `check-roadmap.cjs` drifts the
   same functions with fixtures, and `scripts/ci/tests/studio_roadmap.sh` runs both.

   The wave table is the V2-ROADMAP.md mapping: each wave names its primary owning project
   row, its WBS milestone/deliverable, and the rows whose `meta.roadmap.waves` carry it. */
"use strict";
window.CONVEYOR_ROADMAP = (function () {
  const list = (value) => (Array.isArray(value) ? value : []);
  const escOf =
    (esc) =>
    (value) =>
      String(value == null ? "" : value).replace(
        /[&<>"']/g,
        (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c],
      );

  const WAVES = {
    A: {
      key: "A",
      label: "Wave A",
      title: "Foundation",
      owner: "M6",
      milestone: "Wave A — Foundation",
      deliverable:
        "autonomy substrate and console; site.plan/site.publish; lead.capture and email.send",
    },
    M8: {
      key: "M8",
      label: "Wave M8",
      title: "Strategy capability + studio roadmap",
      owner: "M8",
      milestone: "Wave M8 — Strategy capability + studio roadmap",
      deliverable:
        "strategy + brand set (positioning, ICP, personas, evidence-backed claims, messaging, brand identity)",
    },
    B: {
      key: "B",
      label: "Wave B",
      title: "Content & web publishing",
      owner: "W1",
      milestone: "Wave B — Content & web publishing",
      deliverable: "W1 site seam, blog pipeline, content flows, conveyor's own pages",
    },
    D: {
      key: "D",
      label: "Wave D",
      title: "Pull demand generation",
      owner: "M4",
      milestone: "Wave D — Pull demand generation",
      deliverable:
        "placement, landing/lead capture, newsletter/email, qualification, handover, diagnostics",
    },
    E: {
      key: "E",
      label: "Wave E",
      title: "Deferred",
      owner: "M7",
      milestone: "Wave E — Deferred",
      deliverable:
        "conversational SDR, sales pipeline (M3), proposals/pricing/contracts, w2v retirement (M7)",
    },
  };
  const WAVE_ORDER = ["A", "M8", "B", "D", "E"];

  /** A project is deferred when its meta says so or its seed/plan state carries a deferral. */
  function projectDeferred(project) {
    const meta = (project || {}).meta || {};
    const raw = `${meta.plan_status || ""} ${meta.measured_status || ""} ${meta.status || ""}`.toLowerCase();
    return Boolean(
      meta.deferred ||
        meta.closure_deferred_to_tranche ||
        meta.deferred_to_tranche ||
        raw.includes("deferred"),
    );
  }

  function deferredDetail(project) {
    const meta = (project || {}).meta || {};
    const to =
      meta.closure_deferred_to_tranche ?? meta.deferred_to_tranche ?? meta.deferred_to ?? null;
    const reason =
      meta.deferred_reason ||
      (projectDeferred(project)
        ? "deferred — the roadmap names this item as later work rather than active delivery"
        : "");
    return { deferred: projectDeferred(project), to, reason };
  }

  /** The badge a project row carries when it is deferred; empty otherwise. */
  function deferralBadge(project, esc) {
    if (!projectDeferred(project)) return "";
    const E = escOf(esc);
    const detail = deferredDetail(project);
    const label = detail.to != null ? `deferred · tranche ${detail.to}` : "deferred";
    return `<span class="badge amber" data-deferred="true">${E(label)}</span>`;
  }

  function waveOf(key) {
    const raw = String(key == null ? "" : key);
    if (WAVES[raw]) return WAVES[raw];
    return {
      key: raw,
      label: `Wave ${raw}`,
      title: "Unnamed wave",
      owner: "",
      milestone: `Wave ${raw}`,
      deliverable: "not mapped in roadmap.js",
    };
  }

  /** The waves a single project's `meta.roadmap.waves` names, in roadmap order. */
  function wavesOf(project) {
    const roadmap = ((project || {}).meta || {}).roadmap || {};
    const keys = list(roadmap.waves);
    return keys
      .map(waveOf)
      .sort((a, b) => {
        const ia = WAVE_ORDER.indexOf(a.key);
        const ib = WAVE_ORDER.indexOf(b.key);
        return (ia < 0 ? 99 : ia) - (ib < 0 ? 99 : ib) || a.key.localeCompare(b.key);
      });
  }

  function wbsMatch(node, wave) {
    if (!node || typeof node !== "object") return false;
    const kind = String(node.kind || "").toLowerCase();
    if (kind !== "milestone" && kind !== "deliverable") return false;
    const title = String(node.title || "").toLowerCase();
    if (title.includes(wave.label.toLowerCase())) return true;
    if (wave.key === "M8" && title.includes("m8") && title.includes("strategy")) return true;
    return false;
  }

  /** Group every row's `meta.roadmap.waves` under the canonical wave descriptors. */
  function waveGroups(rows, wbs) {
    const projects = list(rows).filter((row) => row && typeof row === "object");
    const nodes = list(wbs);
    const byKey = new Map();
    for (const project of projects) {
      const roadmap = (project.meta || {}).roadmap || {};
      for (const key of list(roadmap.waves)) {
        const wave = waveOf(key);
        if (!byKey.has(wave.key)) {
          byKey.set(wave.key, {
            ...wave,
            projects: [],
            path: roadmap.path || "",
          });
        }
        const entry = byKey.get(wave.key);
        if (project.key && !entry.projects.includes(project.key)) entry.projects.push(project.key);
        if (!entry.path && roadmap.path) entry.path = roadmap.path;
      }
    }
    const ownerRow = new Map(projects.map((row) => [row.key, row]));
    return [...byKey.values()]
      .sort((a, b) => {
        const ia = WAVE_ORDER.indexOf(a.key);
        const ib = WAVE_ORDER.indexOf(b.key);
        return (ia < 0 ? 99 : ia) - (ib < 0 ? 99 : ib) || a.key.localeCompare(b.key);
      })
      .map((entry) => {
        const owner = ownerRow.get(entry.owner) || null;
        const matched = nodes.filter(
          (node) => node && owner && node.project_id === owner.id && wbsMatch(node, entry),
        );
        return {
          ...entry,
          projects: entry.projects.sort(),
          ownerPresent: Boolean(owner),
          wbs: matched.map((node) => ({
            id: node.id || "",
            title: node.title || entry.milestone,
            kind: node.kind || "milestone",
            status: node.status || "",
          })),
        };
      });
  }

  function hrefOf(path, planHref) {
    if (!path) return "";
    if (typeof planHref === "function") return planHref(path);
    return "docs/" + String(path).replace(/^docs\//, "").replace(/\.md(?=#|$)/, ".html");
  }

  function waveRow(wave, options) {
    const E = escOf(options && options.esc);
    const href = hrefOf(wave.path, options && options.planHref);
    const wbs = wave.wbs.length
      ? wave.wbs
          .map((node) => `${E(node.title)}${node.status ? ` · ${E(node.status)}` : ""}`)
          .join("<br>")
      : "no WBS milestone node recorded";
    const projects = wave.projects
      .map((key) => `<span class="mono" data-wave-project="${E(key)}">${E(key)}</span>`)
      .join(" · ");
    const owner = wave.owner
      ? `<span class="mono">${E(wave.owner)}</span>${wave.ownerPresent ? "" : ' <small class="muted">not in this programme read</small>'}`
      : "—";
    return `<tr data-wave="${E(wave.key)}"><td><strong>${E(wave.label)}</strong><div class="muted">${E(wave.title)}</div></td><td>${E(wave.deliverable)}</td><td>${owner}</td><td>${wbs}</td><td>${projects}${
      href ? ` · <a class="e-project-link" href="${E(href)}">roadmap ↗</a>` : ""
    }</td></tr>`;
  }

  function panel(title, body, options) {
    const E = escOf(options && options.esc);
    return `<article class="panel" data-testid="roadmap-waves-panel"><div class="panel-head"><h2>${E(title)}</h2></div><div class="panel-body">${body}</div></article>`;
  }

  /** One project's roadmap waves as a studio panel; empty when it carries no `meta.roadmap`. */
  function roadmapPanel(project, rows, options = {}) {
    const meta = (project || {}).meta || {};
    const roadmap = meta.roadmap || null;
    if (!roadmap || !list(roadmap.waves).length) return "";
    const E = escOf(options.esc);
    const wbs = list(options.wbs);
    const rowsList = list(rows);
    const waves = wavesOf(project).map((wave) => {
      const ownerRow =
        rowsList.find((row) => row && row.key === wave.owner) ||
        (wave.owner === (project || {}).key ? project : null);
      const matched = wbs.filter(
        (node) => node && ownerRow && node.project_id === ownerRow.id && wbsMatch(node, wave),
      );
      return {
        ...wave,
        path: roadmap.path || "",
        projects: [project.key].filter(Boolean),
        ownerPresent: Boolean(ownerRow),
        wbs: matched.map((node) => ({
          id: node.id || "",
          title: node.title || wave.milestone,
          kind: node.kind || "milestone",
          status: node.status || "",
        })),
      };
    });
    const head = `<p class="muted">Waves declared in <span class="mono">meta.roadmap</span>${
      roadmap.path ? ` (<span class="mono">${E(roadmap.path)}</span>)` : ""
    }. The owner/milestone mapping is the roadmap's wave table; the WBS column is the owning project's node when the row is loaded.</p>`;
    const body = `${head}<div class="e-table-scroll"><table class="e-table" data-testid="project-roadmap-waves"><thead><tr><th>Wave</th><th>Deliverable</th><th>Owning row</th><th>WBS milestone</th><th>This project / roadmap</th></tr></thead><tbody>${waves
      .map((wave) => waveRow(wave, options))
      .join("")}</tbody></table></div>`;
    return panel(`${project.key} · Roadmap waves`, body, options);
  }

  /** The whole programme's roadmap waves, grouped from each row's `meta.roadmap.waves`. */
  function overviewPanel(rows, options = {}) {
    const wbs = list(options.wbs);
    const groups = waveGroups(rows, wbs);
    if (!groups.length) return "";
    const body = `<p class="muted">Measured from the programme rows' <span class="mono">meta.roadmap.waves</span>. Each wave names its primary owning row, its WBS milestone/deliverable and every row carrying it.</p><div class="e-table-scroll"><table class="e-table" data-testid="roadmap-waves"><thead><tr><th>Wave</th><th>Deliverable</th><th>Owning row</th><th>WBS milestone</th><th>Projects / roadmap</th></tr></thead><tbody>${groups
      .map((wave) => waveRow(wave, options))
      .join("")}</tbody></table></div>`;
    return panel("Roadmap waves", body, options);
  }

  return {
    WAVES,
    WAVE_ORDER,
    projectDeferred,
    deferredDetail,
    deferralBadge,
    wavesOf,
    waveGroups,
    roadmapPanel,
    overviewPanel,
  };
})();
