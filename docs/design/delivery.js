/* Delivery view — the four levels of work the public pack renders.
   L1 portfolio: programmes + standalone change initiatives (Gantt)
   L2 programme: its projects, grouped by MSP tranche (Gantt + tranche/benefit rails)
   L3 project: a kanban of work packages and loose cards, plus its governance record
   L4 work package: the card's execution and its child cards as their own kanban

   Pure renderers over the published snapshot: no fetch, no state, no DOM events. The caller
   (v2.js) supplies the rows and the route; this module only turns data into HTML. Every number
   shown is either in the snapshot or explicitly "—": a project with no observed event is never a
   bar, and a call on an unpriced model is never "$0". The MSP/TOGAF/SAFE artefacts are the
   snapshot's own rows (`msp.json`, `architecture.json`, `work.json`); an absent row is stated as
   absent, never invented. */
"use strict";
window.CONVEYOR_DELIVERY = (function () {
  const DAY = 86_400_000;
  const MONTHS = [
    "Jan",
    "Feb",
    "Mar",
    "Apr",
    "May",
    "Jun",
    "Jul",
    "Aug",
    "Sep",
    "Oct",
    "Nov",
    "Dec",
  ];
  // The conformance audit's own placeholder rule (scripts/audit-programme-conformance.py): a
  // baseline that says one of these has not been measured.
  const PLACEHOLDER =
    /(not measured|no instrument|unknown|tbd|to be determined|n\/?a|placeholder|none)/i;
  const list = (value) => (Array.isArray(value) ? value : []);
  const esc = (value) =>
    String(value == null ? "" : value).replace(
      /[&<>"']/g,
      (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c],
    );
  const num = (value) => (typeof value === "number" ? value : parseFloat(value));
  const parse = (value) => {
    if (value == null || value === "") return null;
    const t = Date.parse(value);
    return Number.isFinite(t) ? t : null;
  };
  const tokens = (n) => {
    if (!Number.isFinite(n)) return "—";
    if (n >= 1e9) return (n / 1e9).toFixed(1) + "B";
    if (n >= 1e6) return (n / 1e6).toFixed(1) + "M";
    if (n >= 1e3) return (n / 1e3).toFixed(1) + "k";
    return String(n);
  };
  // `cost_usd` is a decimal STRING in the snapshot (the metering report's own rendering), so the
  // parser accepts both. `—` is the money answer when nothing is priced: zero is a claim.
  const usd = (value) => {
    const n = num(value);
    if (!Number.isFinite(n)) return "—";
    return "$" + n.toFixed(n > 0 && n < 0.01 ? 4 : 2);
  };
  const day = (ms) => {
    if (!Number.isFinite(ms)) return "—";
    const d = new Date(ms);
    return `${d.getUTCDate()} ${MONTHS[d.getUTCMonth()]} ${d.getUTCFullYear()}`;
  };
  const shortDate = (ms) => {
    if (!Number.isFinite(ms)) return "—";
    const d = new Date(ms);
    return `${d.getUTCDate()} ${MONTHS[d.getUTCMonth()]}`;
  };
  const byPosition = (a, b) => Number(a.position || 0) - Number(b.position || 0);
  const byNumber = (a, b) => Number(a.number || 0) - Number(b.number || 0);
  const byKey = (a, b) => String(a.key || "").localeCompare(String(b.key || ""));

  // One spend rendering for every level. `priced_calls` is the decider: tokens with no priced
  // call are "—*", never "$0.00".
  function spendText(tokensN, usdValue, priced, unpriced) {
    if (!Number.isFinite(tokensN)) return "no spend";
    const p = Number(priced || 0);
    const u = Number(unpriced || 0);
    if (p === 0 && u > 0) return `${tokens(tokensN)} tok · —*`;
    const money = Number.isFinite(num(usdValue)) ? usd(usdValue) : "—";
    return `${tokens(tokensN)} tok · ${money}${u > 0 ? "*" : ""}`;
  }

  function addSpend(acc, row) {
    if (!row) return acc;
    if (Number.isFinite(Number(row.total_tokens))) acc.tokens += Number(row.total_tokens);
    const n = num(row.cost_usd);
    if (Number.isFinite(n)) acc.usd += n;
    acc.priced += Number(row.priced_calls || 0);
    acc.unpriced += Number(row.unpriced_calls || 0);
    acc.any = true;
    return acc;
  }

  // The tenant's own metering total, when the snapshot publishes no per-project/per-card split.
  // Absence of attribution is named, never rendered as "no spend".
  function tenantSpend(measure) {
    const inference = (measure || {}).inference || {};
    if (list(inference.by_project).length || list(inference.by_card).length) return null;
    const totals = inference.totals;
    if (!totals) return null;
    const row = Array.isArray(totals) ? totals[0] : totals;
    if (!row) return null;
    // A totals row with no amount is not a spend claim; stay silent rather than render "0 tok".
    if (!Number.isFinite(Number(row.total_tokens)) && !Number.isFinite(num(row.cost_usd))) {
      return null;
    }
    const acc = { tokens: 0, usd: 0, priced: 0, unpriced: 0, any: false };
    addSpend(acc, row);
    return acc;
  }

  // When `work.project_activity` is absent (or omits a project), the window is derived from the
  // observed cards and runs, exactly as the signed-in console computes it: first and last event.
  // A project with no card and no run still gets no bar.
  function observedWindows(work) {
    const boardProject = new Map(
      list((work || {}).boards).map((row) => [row.id, row.project_id]),
    );
    const cardProject = new Map();
    const events = new Map();
    const add = (projectId, value) => {
      const at = parse(value);
      if (!projectId || at == null) return;
      const entry = events.get(projectId) || { start: at, end: at };
      entry.start = Math.min(entry.start, at);
      entry.end = Math.max(entry.end, at);
      events.set(projectId, entry);
    };
    list((work || {}).cards).forEach((card) => {
      const projectId = boardProject.get(card.board_id);
      if (!projectId) return;
      cardProject.set(card.id, projectId);
      add(projectId, card.created_at);
      add(projectId, card.list_changed_at);
      add(projectId, card.updated_at);
      add(projectId, card.archived_at);
    });
    list((work || {}).runs).forEach((run) => {
      const projectId = run.project_id || cardProject.get(run.card_id);
      add(projectId, run.created_at);
      add(projectId, run.started_at);
      add(projectId, run.finished_at);
    });
    return events;
  }

  // A code finding's evidence is a location (`path:line`); any other evidence is its own text.
  function evidenceText(value) {
    if (value == null || value === "") return "";
    if (typeof value === "string") return value;
    if (Array.isArray(value)) return list(value).map(evidenceText).filter(Boolean).join(" · ");
    if (typeof value === "object") {
      const path = value.path || value.file || value.location;
      const line = value.line != null ? value.line : value.line_start;
      if (path && line != null) return `${path}:${line}`;
      if (path) return String(path);
      // An artefact finding names the artefact and the section it lacks, plus the snapshot
      // containers that were empty. Without this the register's package panel said "no evidence
      // reference" for every one of the artefact packages.
      if (value.artefact) {
        const section = value.section ? ` · ${value.section}` : "";
        const snapshot = list(value.snapshot)
          .map((entry) =>
            Array.isArray(entry)
              ? entry.filter((part) => part != null && part !== "").join("#")
              : evidenceText(entry),
          )
          .filter(Boolean)
          .join(", ");
        return `${value.artefact}${section}${snapshot ? ` (${snapshot})` : ""}`;
      }
      if (value.evidence) return evidenceText(value.evidence);
      if (value.subject) return evidenceText(value.subject);
      if (value.detail) return evidenceText(value.detail);
      return "";
    }
    return String(value);
  }

  // A tile cap keeps a lane readable; the note carries the full remainder, never a silent cut.
  const TILE_CAP = 25;
  function cardColumn(cards, render) {
    const all = list(cards);
    const shown = all.slice(0, TILE_CAP);
    const rest = all.length - shown.length;
    return `${shown.map(render).join("")}${
      rest > 0 ? `<div class="kanban-more">${rest} more</div>` : ""
    }`;
  }

  // WSJF only exists when job_size is positive and all three components are measured.
  function wsjfOf(node) {
    const size = num(node.job_size);
    if (!Number.isFinite(size) || size <= 0) return null;
    const parts = [node.business_value, node.time_criticality, node.risk_reduction].map(num);
    if (!parts.every(Number.isFinite)) return null;
    return parts.reduce((sum, value) => sum + value, 0) / size;
  }

  // `rework.apply_to` names a project by id or key; both resolve to the same route.
  function appliesTo(row, projectId, projectKey) {
    const target = row && row.apply_to;
    if (target == null) return false;
    return target === projectId || (projectKey != null && target === projectKey);
  }

  function projectRef(project) {
    if (project && typeof project === "object") {
      return { id: project.id, key: project.key || null };
    }
    return { id: project, key: null };
  }

  /* ------------------------------------------------------------- the artefacts */
  // MSP §8.3 and TOGAF §8.1 rows, scoped to one programme. A row without `programme_id` is from an
  // older snapshot or a study fixture; it is shown rather than dropped.
  const scoped = (rows, programmeId) =>
    list(rows).filter((row) => !row.programme_id || row.programme_id === programmeId);

  function programmeArtefacts(msp, programmeId) {
    const M = msp || {};
    const tranches = scoped(M.tranches, programmeId).sort(byNumber);
    const benefits = scoped(M.benefit_profiles, programmeId);
    const transitions = scoped(M.benefit_transitions, programmeId);
    const reviews = list(M.tranche_reviews);
    const stakeholders = scoped(M.stakeholder_profiles, programmeId);
    const links = scoped(M.benefit_links, programmeId);
    const cadences = scoped(M.cadences, programmeId);
    // The realisation rows carry the project and the benefit reference; they are scoped by the
    // programme's own benefit references (a row for another programme's benefit is not ours).
    const realisationPublished = Array.isArray(M.benefit_realisation);
    const refs = new Set(benefits.map((row) => row.reference).filter(Boolean));
    const realisation = realisationPublished
      ? list(M.benefit_realisation)
          .filter((row) => !row.programme_id || row.programme_id === programmeId)
          .filter((row) => !refs.size || refs.has(row.reference))
      : [];
    const realisationByRef = new Map(realisation.map((row) => [row.reference, row]));
    const measured = benefits.filter((row) => benefitMeasured(row, transitions));
    const realised = benefits.filter((row) => benefitRealised(row, transitions));
    // A realisation claim counts only with a measured baseline / a numeric post measurement.
    const measuredRealisation = realisation.filter(
      (row) => row.baseline && row.baseline.measured_at && !row.baseline.placeholder,
    );
    const realisedRealisation = realisation.filter(
      (row) =>
        String(row.state || "").toLowerCase() === "realised" &&
        Number.isFinite(num(row.latest_post)),
    );
    const stateByNumber = new Map(tranches.map((row) => [Number(row.number), row]));
    return {
      tranches,
      benefits,
      transitions,
      reviews,
      stakeholders,
      links,
      cadences,
      realisationPublished,
      realisation,
      realisationByRef,
      stateByNumber,
      trancheSummary: trancheSummary(tranches),
      benefitsMeasured: realisationPublished ? measuredRealisation.length : measured.length,
      benefitsRealised: realisationPublished ? realisedRealisation.length : realised.length,
    };
  }

  function benefitMeasured(profile, transitions) {
    const own = list(transitions).filter((row) => row.benefit_id === profile.id);
    if (own.some((row) => row.baseline_measured_at)) return true;
    const baseline = String(profile.baseline || "").trim();
    return Boolean(baseline) && !PLACEHOLDER.test(baseline);
  }

  // `realized` is a transition with a post-transition measurement — never the profile's own status
  // (SPEC_V2 §8.3: a benefit whose baseline was never measured cannot claim an improvement).
  function benefitRealised(profile, transitions) {
    return list(transitions)
      .filter((row) => row.benefit_id === profile.id)
      .some((row) => row.post_measured_at);
  }

  // "T0 closed · T1–13 planned", compressing consecutive numbers that share a state.
  function trancheSummary(tranches) {
    if (!tranches.length) return "no tranche row";
    const groups = new Map();
    tranches.forEach((row) => {
      const state = String(row.state || "planned");
      if (!groups.has(state)) groups.set(state, []);
      groups.get(state).push(Number(row.number));
    });
    return [...groups.entries()]
      .map(([state, numbers]) => {
        const sorted = numbers.sort((a, b) => a - b);
        const runs = [];
        let from = sorted[0];
        let to = sorted[0];
        sorted.slice(1).forEach((n) => {
          if (n === to + 1) {
            to = n;
            return;
          }
          runs.push(from === to ? `T${from}` : `T${from}–${to}`);
          from = n;
          to = n;
        });
        runs.push(from === to ? `T${from}` : `T${from}–${to}`);
        return `${runs.join(", ")} ${state}`;
      })
      .join(" · ");
  }

  const tone = (state) =>
    /closed|approved|adopted|realised|realized|continue/i.test(String(state || ""))
      ? "ok"
      : /authorised|authorized|in_review|active|tracking/i.test(String(state || ""))
        ? "amber"
        : "";

  function chip(label, value, state, title) {
    return `<span class="rail-chip ${tone(state)}"${title ? ` title="${esc(title)}"` : ""}><b>${esc(
      label,
    )}</b>${value ? ` ${esc(value)}` : ""}</span>`;
  }

  // MSP tranche rail: one chip per tranche, state and review date where the row carries one.
  function trancheRail(artefacts) {
    const a = artefacts || {};
    const reviews = new Map();
    list(a.reviews).forEach((row) => {
      const existing = reviews.get(row.tranche_id);
      if (!existing || String(row.reviewed_at || row.created_at || "") > String(existing.reviewed_at || existing.created_at || "")) {
        reviews.set(row.tranche_id, row);
      }
    });
    const chips = list(a.tranches)
      .map((row) => {
        const review = reviews.get(row.id);
        const when = row.review_at || (review && (review.reviewed_at || review.created_at));
        const decision = review && review.decision ? ` · ${review.decision}` : "";
        return chip(
          `T${row.number}`,
          `${row.state || "planned"}${when ? ` · ${shortDate(parse(when))}` : ""}${decision}`,
          row.state,
          row.baseline_ref ? `baseline ${row.baseline_ref}` : "",
        );
      })
      .join("");
    const head = a.trancheSummary ? ` · ${a.trancheSummary}` : "";
    return `<div class="delivery-rail"><span class="rail-label">MSP tranches${esc(head)}</span><div class="rail-chips">${
      chips || `<span class="rail-chip">no tranche row published</span>`
    }</div></div>`;
  }

  // MSP benefit rail. When the register publishes `benefit_realisation`, that row is the truth
  // (state, measured vs placeholder baseline, delta); otherwise the older profile/transition rows
  // are read. Every profile renders — nothing is silently truncated.
  function benefitRail(artefacts) {
    const a = artefacts || {};
    const benefits = list(a.benefits);
    const byRef = a.realisationByRef || new Map();
    const useRealisation = Boolean(a.realisationPublished);
    const chips = benefits
      .map((row) => {
        if (useRealisation) {
          const real = byRef.get(row.reference) || null;
          const state = real ? realisationState(real) : "—";
          const baseline = real ? baselineText(real.baseline) : "baseline —";
          // The baseline state is visible, not hidden in a title: a phone has no hover.
          const baselineMark = real && real.baseline
            ? real.baseline.placeholder
              ? "baseline placeholder"
              : real.baseline.measured_at
                ? "baseline measured"
                : `baseline ${
                    real.baseline.value == null || real.baseline.value === ""
                      ? "—"
                      : real.baseline.value
                  }`
            : "baseline —";
          const delta =
            real && Number.isFinite(num(real.delta))
              ? ` · Δ ${num(real.delta) > 0 ? "+" : ""}${num(real.delta)}`
              : "";
          const target =
            real && real.target != null
              ? ` · target ${real.target}`
              : String(row.target || row.observable_outcome || "").trim()
                ? ` · target ${String(row.target || row.observable_outcome).trim()}`
                : "";
          const title = [
            baseline,
            real && real.measurement_method
              ? `method: ${real.measurement_method}`
              : row.measurement_method
                ? `method: ${row.measurement_method}`
                : "",
            real && real.owner_role ? `owner: ${real.owner_role}` : "",
            real && real.latest_post != null ? `latest post: ${real.latest_post}` : "",
          ]
            .filter(Boolean)
            .join(" · ");
          return chip(
            row.reference || String(row.id || "").slice(0, 8),
            `${row.description || ""} · ${state} · ${baselineMark}${delta}${target}`,
            state === "realised"
              ? "closed"
              : state === "baselined" || state === "transitioned"
                ? "in_review"
                : state === "retired"
                  ? "planned"
                  : "",
            title,
          );
        }
        const measured = benefitMeasured(row, a.transitions);
        const realised = benefitRealised(row, a.transitions);
        const state = realised ? "realised" : measured ? "measured" : "unmeasured";
        const target = String(row.target || row.observable_outcome || "").trim();
        return chip(
          row.reference || String(row.id || "").slice(0, 8),
          `${row.description || ""} · ${state}`,
          realised ? "closed" : measured ? "in_review" : "planned",
          [target ? `target: ${target}` : "", row.measurement_method ? `method: ${row.measurement_method}` : ""]
            .filter(Boolean)
            .join(" · "),
        );
      })
      .join("");
    const count = benefits.length
      ? `${a.benefitsRealised}/${benefits.length} realised · ${a.benefitsMeasured} with a measured baseline`
      : "";
    return `<div class="delivery-rail"><span class="rail-label">MSP benefits${esc(
      count ? ` · ${count}` : "",
    )}</span><div class="rail-chips">${
      chips || `<span class="rail-chip">no benefit profile published</span>`
    }</div></div>`;
  }

  // A claimed "realised" without a numeric post measurement is not realised; say "—" instead.
  function realisationState(row) {
    const state = String(row.state || "").toLowerCase();
    if (!state) return "—";
    if (state === "realised" && !Number.isFinite(num(row.latest_post))) return "—";
    return state;
  }

  function baselineText(baseline) {
    if (!baseline) return "baseline —";
    const value = baseline.value == null || baseline.value === "" ? "—" : baseline.value;
    if (baseline.placeholder) return `baseline ${value} (placeholder)`;
    if (baseline.measured_at) {
      return `baseline ${value} (measured ${shortDate(parse(baseline.measured_at))})`;
    }
    return `baseline ${value}`;
  }

  // MSP dependency register: typed/untyped edges, unknown targets and cycles.
  function dependencyRail(dependencies) {
    const d = dependencies || null;
    if (!d || (!d.edges && !d.counts)) {
      return `<div class="delivery-rail"><span class="rail-label">Dependencies</span><div class="rail-chips"><span class="rail-chip">no dependency row published</span></div></div>`;
    }
    const edges = list(d.edges);
    const counts = d.counts || {};
    const typed = Number.isFinite(Number(counts.typed))
      ? Number(counts.typed)
      : edges.filter((row) => row && row.typed).length;
    const untyped = Number.isFinite(Number(counts.untyped))
      ? Number(counts.untyped)
      : edges.filter((row) => row && !row.typed).length;
    const total = Number.isFinite(Number(counts.total)) ? Number(counts.total) : edges.length;
    const unknown = list(d.unknown_targets);
    const cycles = list(d.cycles);
    const chips = [
      chip(
        "Edges",
        `${total} · ${typed} typed · ${untyped} untyped`,
        untyped > 0 ? "in_review" : "approved",
      ),
      unknown.length
        ? chip(
            "Unknown targets",
            `${unknown.length}: ${unknown
              .slice(0, 3)
              .map((row) => `${row.from || "—"}→${row.to || "—"}`)
              .join(", ")}${unknown.length > 3 ? ` +${unknown.length - 3}` : ""}`,
            "planned",
          )
        : "",
      cycles.length
        ? chip(
            "Cycles",
            `${cycles
              .slice(0, 3)
              .map((cycle) => list(cycle).join(" → "))
              .join(" · ")}${cycles.length > 3 ? ` +${cycles.length - 3}` : ""}`,
            "planned",
          )
        : "",
      !unknown.length && !cycles.length
        ? chip("Integrity", "no unknown target · no cycle", "approved")
        : "",
    ]
      .filter(Boolean)
      .join("");
    return `<div class="delivery-rail"><span class="rail-label">Dependencies</span><div class="rail-chips">${chips}</div></div>`;
  }

  // MSP tranche reconciliation: declared state vs the review's authorisation, with its flags.
  function reconciliationRail(rows) {
    const listRows = list(rows);
    if (!listRows.length) {
      return `<div class="delivery-rail"><span class="rail-label">Tranche reconciliation</span><div class="rail-chips"><span class="rail-chip">no tranche reconciliation published</span></div></div>`;
    }
    const chips = listRows
      .sort(byNumber)
      .map((row) => {
        const review = row.review
          ? `${row.review.decision || "—"} ${shortDate(parse(row.review.decided_at))}`
          : "no review";
        const projects = row.projects || {};
        const counts = [
          projects.total != null
            ? `${projects.active == null ? "—" : projects.active}/${projects.total} active`
            : "",
          projects.closed != null ? `${projects.closed} closed` : "",
          projects.archived ? `${projects.archived} archived` : "",
        ]
          .filter(Boolean)
          .join(" · ");
        const flags = list(row.flags);
        return chip(
          `T${row.number == null ? "—" : row.number}`,
          `${row.declared_state || "—"} · ${row.authorised ? "authorised" : "not authorised"} · ${review}${
            counts ? ` · ${counts}` : ""
          }${flags.length ? ` · ${flags.length} flag${flags.length === 1 ? "" : "s"}` : ""}`,
          flags.length ? "in_review" : row.authorised ? "authorised" : "planned",
          flags.join(" · "),
        );
      })
      .join("");
    return `<div class="delivery-rail"><span class="rail-label">Tranche reconciliation</span><div class="rail-chips">${chips}</div></div>`;
  }

  // TOGAF A–H phase progress per project. Each cell names its own contract and compliance state.
  function phaseStrip(phaseProgress, projects) {
    const rows = list(phaseProgress);
    if (!rows.length) {
      return `<div class="delivery-rail"><span class="rail-label">TOGAF A–H phases</span><div class="rail-chips"><span class="rail-chip">phase progress not published</span></div></div>`;
    }
    const ids = new Set();
    const keys = new Set();
    list(projects).forEach((row) => {
      if (row && row.id) ids.add(row.id);
      if (row && row.key) keys.add(row.key);
    });
    const mine = rows.filter((row) => ids.has(row.project) || keys.has(row.project));
    const shown = list(projects).length ? mine : rows;
    if (!shown.length) {
      return `<div class="delivery-rail"><span class="rail-label">TOGAF A–H phases</span><div class="rail-chips"><span class="rail-chip">no phase progress for this programme's projects</span></div></div>`;
    }
    const rank = (value) => {
      const text = String(value || "").toUpperCase();
      if (/^PREL/.test(text)) return 0;
      const code = text.charCodeAt(0) - 64;
      return code >= 1 && code <= 8 ? code : 99;
    };
    const lines = shown
      .map((row) => {
        const phases = list(row.phases)
          .slice()
          .sort((a, b) => rank(a.phase) - rank(b.phase));
        const cells = phases
          .map((phase) => {
            const title = [
              `state ${phase.state || "—"}`,
              phase.contract ? `contract ${phase.contract}` : "",
              phase.compliance ? `compliance ${phase.compliance}` : "",
            ]
              .filter(Boolean)
              .join(" · ");
            return `<span class="phase-cell ${tone(phase.state)}" title="${esc(title)}"><b>${esc(
              phase.phase || "—",
            )}</b><small>${esc(phase.state || "—")}</small></span>`;
          })
          .join("");
        const declared = row.declared
          ? chip(
              "declared",
              `${row.declared.adm_phase || "—"}${
                row.declared.programme_stage
                  ? ` · stage ${row.declared.programme_stage}`
                  : ""
              }`,
            )
          : chip("declared", "—");
        const next = row.next_required ? chip("next", row.next_required) : "";
        return `<div class="phase-row"><span class="phase-project">${esc(
          row.project || "—",
        )}</span><div class="phase-strip">${
          cells || `<span class="muted">no phase row</span>`
        }</div>${declared}${next}</div>`;
      })
      .join("");
    return `<div class="delivery-rail phase-rail"><span class="rail-label">TOGAF A–H phases</span><div class="phase-rows">${lines}</div></div>`;
  }

  // SAFe cadences: the programme's own rows, or the absence.
  function cadenceRail(artefacts) {
    const rows = list((artefacts || {}).cadences);
    const chips = rows
      .map((row) => {
        const kind = row.kind || row.name || "cadence";
        const cadence = row.cadence || row.frequency || row.rhythm || row.period || "";
        const owner = row.owner_role || row.owner || "";
        return chip(
          kind,
          [cadence, owner].filter(Boolean).join(" · "),
          row.state || "active",
        );
      })
      .join("");
    return `<div class="delivery-rail"><span class="rail-label">SAFe cadence</span><div class="rail-chips">${
      chips || `<span class="rail-chip">no cadence row</span>`
    }</div></div>`;
  }

  // Rework register grouped by standard: open P0/P1/P2 counts and one chip per package. A package
  // whose `apply_to` names a project links to that project's board; the rest say what they apply to.
  function reworkRail(rework, projects) {
    const register = rework || null;
    const packages = list(register && register.packages);
    if (!packages.length) {
      return `<div class="delivery-rail"><span class="rail-label">Rework</span><div class="rail-chips"><span class="rail-chip">${
        register ? "rework register · no package" : "rework register not published"
      }</span></div></div>`;
    }
    const target = new Map();
    list(projects).forEach((row) => {
      if (!row) return;
      if (row.id) target.set(row.id, row.id);
      if (row.key) target.set(row.key, row.id);
    });
    const open = packages.filter((row) => String(row.status || "open") !== "suppressed");
    const groups = new Map();
    open.forEach((row) => {
      const standard = String(row.standard || "—");
      if (!groups.has(standard)) groups.set(standard, { p0: 0, p1: 0, p2: 0 });
      const severity = String(row.severity || "").toUpperCase();
      if (severity === "P0" || severity === "P1" || severity === "P2") {
        groups.get(standard)[severity.toLowerCase()] += 1;
      }
    });
    const counts = [...groups.entries()]
      .map(
        ([standard, group]) =>
          `<span class="rail-chip"><b>${esc(standard)}</b> P0 ${group.p0} · P1 ${group.p1} · P2 ${group.p2}</span>`,
      )
      .join("");
    const items = open
      .slice(0, 12)
      .map((row) => {
        const label = `${row.severity ? String(row.severity).toUpperCase() + " · " : ""}${
          row.rule || row.key || "package"
        }`;
        const title = [row.title || "", row.apply_to ? `applies to ${row.apply_to}` : ""]
          .filter(Boolean)
          .join(" · ");
        const severity = String(row.severity || "").toLowerCase();
        const body = `${esc(label)}${
          row.title ? ` <small>${esc(row.title)}</small>` : ""
        }`;
        const id = target.get(row.apply_to);
        return id
          ? `<a class="rail-chip sev-${esc(severity)}" href="#projects/${esc(
              id,
            )}" title="${esc(title)}">${body}</a>`
          : `<span class="rail-chip sev-${esc(severity)}" title="${esc(title)}">${body}</span>`;
      })
      .join("");
    const more =
      open.length > 12
        ? `<span class="rail-chip">showing 12 of ${open.length} packages</span>`
        : "";
    const suppressed = packages.length - open.length;
    return `<div class="delivery-rail"><span class="rail-label">Rework${
      suppressed ? ` · ${suppressed} suppressed` : ""
    }</span><div class="rail-chips">${counts}${items}${more}</div></div>`;
  }

  // The output register (#756 P2): per project, the kinds the standard declares against the
  // kinds the project published. A missing kind is named, never rounded away, and a project no
  // class matches says so. The conformance gap register's posture rides beside it. A project
  // chip drills into that project's page.
  function registerRail(register, projects) {
    const data = register || null;
    if (!data) {
      return `<div class="delivery-rail"><span class="rail-label">Output register</span><div class="rail-chips"><span class="rail-chip">register not published</span></div></div>`;
    }
    const rows = list(data.projects);
    const totals = data.totals || {};
    const target = new Map();
    list(projects).forEach((row) => {
      if (!row) return;
      if (row.id) target.set(row.id, row.id);
      if (row.key) target.set(row.key, row.id);
    });
    const missingOf = (row) =>
      list(row.missing && row.missing.now).length + list(row.missing && row.missing.closure).length;
    const gapped = rows.filter((row) => missingOf(row) > 0);
    const classChips = list(data.classes)
      .map((cls) => {
        const count = list(cls.projects).length;
        return `<span class="rail-chip"><b>${esc(cls.name)}</b> ${count} project${
          count === 1 ? "" : "s"
        }</span>`;
      })
      .join("");
    const items = gapped
      .slice(0, 8)
      .map((row) => {
        const missing = [
          ...list(row.missing && row.missing.now),
          ...list(row.missing && row.missing.closure),
        ];
        const declared =
          list(row.declared && row.declared.now).length +
          list(row.declared && row.declared.closure).length;
        const title = `${row.key} · class ${row.class || "unmatched"} · declared ${declared} · evidenced ${
          list(row.evidenced).length
        } · missing ${missing.join(", ")}`;
        const id = target.get(row.id) || target.get(row.key);
        const label = `${esc(row.key)} · ${missing.length} missing`;
        const links = [];
        if (id) links.push(`<a href="#projects/${esc(id)}">page</a>`);
        const issue = list(row.issues)[0];
        if (issue) {
          links.push(
            `<a href="https://github.com/nonagenticai/conveyor/issues/${esc(issue)}">#${esc(issue)}</a>`,
          );
        }
        const drill = links.length ? ` · ${links.join(" · ")}` : "";
        return `<span class="rail-chip sev-p1" title="${esc(title)}">${label}${drill}</span>`;
      })
      .join("");
    const more =
      gapped.length > 8
        ? `<span class="rail-chip">showing 8 of ${gapped.length} projects with a gap</span>`
        : "";
    const unmatched = Number(totals.projects_without_class || 0);
    const posture = data.gaps
      ? `<span class="rail-chip">conformance gaps · ${Object.entries(data.gaps.counts || {})
          .map(([severity, count]) => `${esc(severity)} ${esc(count)}`)
          .join(" · ")}</span>`
      : `<span class="rail-chip">conformance gaps not recorded</span>`;
    return `<div class="delivery-rail"><span class="rail-label">Output register · ${esc(
      totals.projects || rows.length,
    )} projects · ${esc(totals.declared || 0)} declared · ${esc(
      totals.evidenced || 0,
    )} evidenced · ${esc(totals.missing || 0)} missing${
      unmatched ? ` · ${unmatched} with no class` : ""
    }</span><div class="rail-chips">${classChips}${items}${more}${posture}</div></div>`;
  }

  // L1 scorecard: one tile per standard from the register's own scorecard, plus the delivery tile.
  // A standard the register does not score shows "—"; a denominator is never invented.
  function scorecard(rework, delivery) {
    const register = rework || null;
    const score = register && register.scorecard ? register.scorecard : null;
    const d = delivery || {};
    if (!score) {
      return `<div class="delivery-scorecard"><span class="muted">rework register not published</span></div>`;
    }
    const openByStandard = new Map();
    list(register.packages).forEach((row) => {
      if (String(row.status || "open") === "suppressed") return;
      const standard = String(row.standard || "—");
      openByStandard.set(standard, (openByStandard.get(standard) || 0) + 1);
    });
    const tiles = ["MSP", "TOGAF", "SAFe", "PMP", "SPEC"]
      .map((standard) => {
        const row = score[standard] || null;
        const clean =
          row && Number.isFinite(num(row.rules_clean)) && Number.isFinite(num(row.rules))
            ? `${num(row.rules_clean)}/${num(row.rules)}`
            : "—";
        const counted = openByStandard.get(standard);
        const open =
          counted != null
            ? counted
            : row && Number.isFinite(num(row.packages)) && Number.isFinite(num(row.suppressed))
              ? Math.max(num(row.packages) - num(row.suppressed), 0)
              : "—";
        const findings = row && Number.isFinite(num(row.findings)) ? num(row.findings) : "—";
        const gaps =
          row && Number.isFinite(num(row.rules_with_gaps))
            ? `${num(row.rules_with_gaps)} rule${num(row.rules_with_gaps) === 1 ? "" : "s"} with gaps`
            : "";
        return `<div class="score-tile${row ? "" : " absent"}">
          <span class="score-standard">${esc(standard)}</span>
          <span class="score-value"><b>${esc(clean)}</b> clean</span>
          <span class="score-meta">${open === "—" ? "open —" : `${open} open`} · ${
            findings === "—" ? "findings —" : `${findings} findings`
          }</span>
          ${row ? "" : `<span class="score-meta">not in the register</span>`}
          ${gaps ? `<span class="score-meta">${esc(gaps)}</span>` : ""}
        </div>`;
      })
      .join("");
    const deliveryTile = `<div class="score-tile score-delivery">
      <span class="score-standard">Delivery</span>
      <span class="score-value"><b>${
        Number.isFinite(num(d.inFlight)) ? num(d.inFlight) : "—"
      }</b> in flight · <b>${
        Number.isFinite(num(d.completed)) ? num(d.completed) : "—"
      }</b> completed</span>
      <span class="score-meta">${esc(d.spend || "spend —")}</span>
    </div>`;
    const generated = register.generated_at
      ? `<p class="score-foot muted">register generated ${esc(day(parse(register.generated_at)))}</p>`
      : "";
    return `<div class="delivery-scorecard">${tiles}${deliveryTile}</div>${generated}`;
  }

  // SAFe cadence and the TOGAF capability the programme runs under. Both are the snapshot's rows;
  // an empty set is named, not faked.
  function governanceLine(artefacts, architecture) {
    const a = artefacts || {};
    const arch = architecture || {};
    const profile = list(arch.profiles)[0];
    const board = list(arch.board)[0];
    const contracts = list(arch.contracts).length;
    const reviews = list(arch.compliance_reviews || arch.reviews).length;
    const capability = profile
      ? `ADM profile <b>${esc(profile.key || profile.name || "—")}</b> ${esc(profile.status || "")}${
          board ? ` · board ${esc(board.status || "—")}` : ""
        }${contracts ? ` · ${contracts} contract${contracts === 1 ? "" : "s"}` : " · no contract"}`
      : "no ADM profile published";
    const counts = `${list(a.stakeholders).length} stakeholder profile${
      list(a.stakeholders).length === 1 ? "" : "s"
    } · ${list(a.links).length} benefit-map edge${list(a.links).length === 1 ? "" : "s"}${
      reviews ? ` · ${reviews} compliance review${reviews === 1 ? "" : "s"}` : ""
    }`;
    return `<div class="delivery-rail"><span class="rail-label">TOGAF capability</span><div class="rail-chips"><span class="rail-chip ${
      profile ? tone(profile.status) : ""
    }">${capability}</span><span class="rail-chip">${esc(counts)}</span></div></div>`;
  }

  /* ---------------------------------------------------------------- the model */
  // The activity window and the spend are the snapshot's own rows (`work.project_activity`,
  // `measure.inference.by_project`). A project with no event has no bar; the page says so.
  function activityIndex(programme, work, measure, clock) {
    const now = Number.isFinite(clock) ? clock : parse((programme || {}).generated_at) ?? Date.now();
    const projects = list((programme || {}).projects);
    const activity = new Map(
      list((work || {}).project_activity).map((row) => [row.project_id, row]),
    );
    // No `project_activity` row is not "no activity": the same first/last-event rule the signed-in
    // console uses derives the window from the cards and runs that are in the snapshot.
    const derived = observedWindows(work);
    const inference = (measure || {}).inference || {};
    const usage = new Map(list(inference.by_project).map((row) => [row.project_id, row]));
    const boardProject = new Map(
      list((work || {}).boards).map((row) => [row.id, row.project_id]),
    );
    const boardCount = new Map();
    boardProject.forEach((projectId) => {
      boardCount.set(projectId, (boardCount.get(projectId) || 0) + 1);
    });
    const lanes = new Map(list((work || {}).lists).map((row) => [row.id, row]));
    // #1112: the app's read model is the authority. The card-derived counts below are the
    // child-aware fallback for a snapshot published before `work.progress` existed: a project
    // counts its ROOT cards only, and a parent is done when all of its children are.
    const appProgress = ((work || {}).progress || {}).project || {};
    const projectCards = new Map();
    list((work || {}).cards).forEach((card) => {
      const projectId = boardProject.get(card.board_id);
      if (!projectId) return;
      const rows = projectCards.get(projectId) || [];
      rows.push(card);
      projectCards.set(projectId, rows);
    });
    const doneMemo = new Map();
    const cardDone = (card, cards) => {
      if (doneMemo.has(card.id)) return doneMemo.get(card.id);
      doneMemo.set(card.id, false);
      const children = cards.filter((other) => other.parent_card_id === card.id);
      const kind = (lanes.get(card.list_id) || {}).kind;
      const laneDone = Boolean(card.archived_at) || kind === "done" || kind === "archive";
      const result = children.length
        ? children.every((child) => cardDone(child, cards))
        : laneDone;
      doneMemo.set(card.id, result);
      return result;
    };
    const progress = new Map();
    projectCards.forEach((cards, projectId) => {
      const ids = new Set(cards.map((card) => card.id));
      const roots = cards.filter((card) => !card.parent_card_id || !ids.has(card.parent_card_id));
      progress.set(projectId, {
        done: roots.filter((card) => cardDone(card, cards)).length,
        total: roots.length,
      });
    });
    const index = new Map();
    projects.forEach((project) => {
      const observed = derived.get(project.id) || null;
      const window =
        activity.get(project.id) ||
        (observed
          ? {
              started_at: new Date(observed.start).toISOString(),
              last_activity_at: new Date(observed.end).toISOString(),
              derived: true,
            }
          : null);
      const derivedProgress = appProgress[project.id] || null;
      // The row's completed/active split is the project's own status OR the derived read model's
      // `completed`. An empty derived level (no work package) does not demote a closed project,
      // and a fully evidenced project completes the row even before its status catches up.
      const completed =
        project.status === "closed" ||
        project.status === "archived" ||
        (derivedProgress ? derivedProgress.state === "completed" : false);
      const start = window ? parse(window.started_at) : null;
      const observedEnd = window ? parse(window.last_activity_at) : null;
      const end = start == null ? null : completed ? observedEnd ?? start : now;
      const spend = usage.get(project.id) || null;
      const counts = derivedProgress
        ? { done: Number(derivedProgress.done || 0), total: Number(derivedProgress.total || 0) }
        : progress.get(project.id) || { done: 0, total: 0 };
      index.set(project.id, {
        id: project.id,
        key: project.key,
        name: project.name,
        sub: project.key,
        status: project.status || "draft",
        programmeId: project.programme_id || null,
        // #1778: the membership the snapshot carries; a row that names none stays unassigned.
        portfolioId: project.portfolio_id || null,
        tranche:
          project.meta && project.meta.tranche != null ? Number(project.meta.tranche) : null,
        type: project.project_type_code || (project.meta || {}).track || null,
        state: completed ? "completed" : "in_progress",
        start,
        end: start == null ? null : Math.max(end ?? start, start),
        planStart: parse((project.meta || {}).plan_start),
        planEnd: parse((project.meta || {}).plan_end),
        done: counts.done,
        total: counts.total,
        progress: derivedProgress,
        hasBoard: (boardCount.get(project.id) || 0) > 0,
        tokens: spend ? Number(spend.total_tokens) : null,
        usd: spend ? spend.cost_usd : null,
        priced: spend ? Number(spend.priced_calls || 0) : null,
        unpriced: spend ? Number(spend.unpriced_calls || 0) : null,
      });
    });
    return index;
  }

  // Roll a programme up from its projects: earliest start, latest end (open while any project is
  // open — and then the end is the snapshot clock, never a sliver at the start). `entry` is the
  // snapshot's `work.progress.programme[id]`: its integrity counts are carried so the row names
  // `done_unproven`/`inconsistent` instead of silently summing them away.
  function rollUp(programme, members, clock, entry) {
    const dated = members.filter((row) => Number.isFinite(row.start));
    const open = members.some((row) => row.state !== "completed");
    const start = dated.length ? Math.min(...dated.map((row) => row.start)) : null;
    const ends = dated.map((row) => row.end).filter(Number.isFinite);
    const end = start == null ? null : open ? clock : Math.max(...ends, start);
    const sums = members.reduce(
      (acc, row) => {
        if (Number.isFinite(row.tokens)) acc.tokens += row.tokens;
        const n = num(row.usd);
        if (Number.isFinite(n)) acc.usd += n;
        acc.priced += Number(row.priced || 0);
        acc.unpriced += Number(row.unpriced || 0);
        acc.done += row.done || 0;
        acc.total += row.total || 0;
        return acc;
      },
      { tokens: 0, usd: 0, priced: 0, unpriced: 0, done: 0, total: 0 },
    );
    const withSpend = members.some((row) => Number.isFinite(row.tokens));
    const completed = programme.status === "closed" || (members.length > 0 && !open);
    return {
      id: programme.id,
      key: programme.name,
      name: programme.name,
      sub: `${members.length} project${members.length === 1 ? "" : "s"}`,
      status: programme.status || "active",
      kind: "programme",
      // #1778: the programme row's portfolio, projected since the snapshot carries it.
      portfolioId: programme.portfolio_id || null,
      state: completed ? "completed" : "in_progress",
      start,
      end,
      planStart: null,
      planEnd: null,
      done: sums.done,
      total: sums.total,
      tokens: withSpend ? sums.tokens : null,
      usd: withSpend ? sums.usd : null,
      priced: withSpend ? sums.priced : null,
      unpriced: sums.unpriced,
      // The snapshot's programme entry: `rowHtml` names its unproven/inconsistent counts.
      progress: entry || null,
      members,
    };
  }

  // L1's rows for the page. The portfolio READ MODEL stays in flight: SPEC_V2 §5.1 defines the
  // portfolio as "every project and programme in flight for the tenant" and says closed and
  // archived work is history and is not listed. The owner asked this page for work in progress
  // AND completed, including its token cost, so the page appends a clearly labelled history
  // section BELOW the in-flight Gantt: closed programmes and closed standalone projects with an
  // observed span. Archived work stays out (it is history in §5.1's sense and still renders at
  // L2 inside its programme); the in-flight projection (`portfolio.in_flight`) is unchanged.
  // A completed row with no observed event is not invented — it stays absent, so no bar is
  // manufactured from a plan date or `created_at`.
  //
  // The caller concatenates `programmes` then `standalone` (v2.js), so the history marker and
  // its rows ride the tail of `standalone`: that is the only position that renders after every
  // in-flight row without changing the caller. They are page rows, not an in-flight model row.
  function portfolioRows(programme, index, clock, msp, progress) {
    const rows = list((programme || {}).programme);
    const programmeProgress = (progress || {}).programme || {};
    const membersOf = (id) => [...index.values()].filter((p) => p.programmeId === id);
    const programmes = rows
      .filter((row) => row.status !== "closed" && row.status !== "archived")
      .map((row) => ({
        ...rollUp(row, membersOf(row.id), clock, programmeProgress[row.id]),
        artefacts: programmeArtefacts(msp, row.id),
      }));
    // A standalone project is public only when it is active/paused AND carries a board or a card
    // (SPEC_V2 §5.1); a draft or a bare session fixture is not a portfolio row.
    const standalone = [...index.values()].filter(
      (p) =>
        !p.programmeId &&
        ["active", "paused"].includes(String(p.status || "").toLowerCase()) &&
        (p.hasBoard || p.total > 0),
    );
    // Completed history: closed programmes and closed standalone projects, each only when the
    // snapshot carries an observed span for it. Archived rows are deliberately not listed here.
    const completed = [
      ...rows
        .filter((row) => row.status === "closed")
        .map((row) => ({
          ...rollUp(row, membersOf(row.id), clock, programmeProgress[row.id]),
          artefacts: programmeArtefacts(msp, row.id),
        }))
        .filter((row) => Number.isFinite(row.start)),
      ...[...index.values()]
        .filter(
          (p) =>
            !p.programmeId &&
            String(p.status || "").toLowerCase() === "closed" &&
            (p.hasBoard || p.total > 0) &&
            Number.isFinite(p.start),
        )
        .sort((a, b) => (b.end ?? b.start) - (a.end ?? a.start)),
    ];
    const portfolio = (progress || {}).portfolio || null;
    const history = completed.length
      ? [
          {
            group: true,
            section: "history",
            id: "history-completed",
            label: "Completed · history",
            sub: `${completed.length} finished row${completed.length === 1 ? "" : "s"} · observed span`,
          },
          ...completed,
        ]
      : [];
    // #1778: group the in-flight rows under the portfolio the snapshot names them in. A row that
    // carries no portfolio stays unassigned rather than being invented into one; a snapshot
    // published before the projection (no row names a portfolio at all) keeps the flat shape, so
    // an older pack renders exactly as it did until the next publish carries the field.
    const grouped = portfolioGroups([...programmes, ...standalone]);
    return {
      programmes,
      standalone: [...standalone, ...history],
      portfolio,
      grouped: grouped ? [...grouped, ...history] : null,
    };
  }

  // #1778: the L1 rows grouped by the membership the snapshot carries — programme roll-ups
  // (`kind: "programme"`) and standalone project rows side by side, an explicit unassigned group
  // last for rows that name no portfolio.
  function portfolioGroups(rows) {
    if (!list(rows).some((row) => row.portfolioId)) return null;
    const groups = new Map();
    list(rows).forEach((row) => {
      const key = row.portfolioId || "";
      if (!groups.has(key)) groups.set(key, []);
      groups.get(key).push(row);
    });
    const keys = [...groups.keys()].sort((a, b) =>
      a === "" ? 1 : b === "" ? -1 : String(a).localeCompare(String(b)),
    );
    const out = [];
    keys.forEach((key) => {
      const members = groups.get(key);
      const programmes = members.filter((row) => row.kind === "programme").length;
      const solo = members.length - programmes;
      out.push({
        group: true,
        id: key ? `portfolio-${key}` : "portfolio-unassigned",
        label: key ? `Portfolio ${String(key).slice(0, 8)}` : "Unassigned",
        sub: `${members.length} row${members.length === 1 ? "" : "s"} · ${programmes} programme${
          programmes === 1 ? "" : "s"
        } · ${solo} solo project${solo === 1 ? "" : "s"}`,
      });
      out.push(...members);
    });
    return out;
  }

  // L2: one programme's projects (completed included — a programme's history is its own)
  // grouped by the MSP tranche carried on `project.meta.tranche`.
  function programmeRows(programme, index, programmeId, msp) {
    const row = list((programme || {}).programme).find((p) => p.id === programmeId);
    if (!row) return { programme: null, projects: [], artefacts: null };
    return {
      programme: row,
      projects: [...index.values()].filter((p) => p.programmeId === row.id),
      artefacts: programmeArtefacts(msp, row.id),
    };
  }

  // Insert a group row per tranche; the Gantt draws it as a full-width divider.
  function trancheRows(projects, artefacts, progress) {
    const a = artefacts || {};
    const snapshotTranches = (progress || {}).tranche || {};
    const groups = new Map();
    list(projects).forEach((row) => {
      const key = row.tranche == null ? "—" : String(row.tranche);
      if (!groups.has(key)) groups.set(key, []);
      groups.get(key).push(row);
    });
    // #1322: the level shows every tranche the record carries, not only the ones a project row
    // happens to name. A stopped or closed tranche whose work has left the board index keeps its
    // measure, and a tranche with no member project still states its level rather than vanishing.
    (a.stateByNumber || new Map()).forEach((tranche, number) => {
      if (tranche && tranche.id && snapshotTranches[tranche.id]) {
        const key = String(number);
        if (!groups.has(key)) groups.set(key, []);
      }
    });
    const numbers = [...groups.keys()].sort((x, y) =>
      x === "—" ? 1 : y === "—" ? -1 : Number(x) - Number(y),
    );
    const out = [];
    numbers.forEach((key) => {
      const rows = groups.get(key).sort(byKey);
      const tranche = key === "—" ? null : (a.stateByNumber || new Map()).get(Number(key));
      const done = rows.filter((row) => row.state === "completed").length;
      const entry = tranche && tranche.id ? snapshotTranches[tranche.id] || null : null;
      // A snapshot without this tranche entry still carries each member row's own counts (the
      // project fallback or the card projection): the group states their sum instead of going
      // silent, so the tranche level is never blank while its projects have counts.
      const memberDone = rows.reduce((acc, row) => acc + (row.done || 0), 0);
      const memberTotal = rows.reduce((acc, row) => acc + (row.total || 0), 0);
      const counts = entry
        ? `${entry.done}/${entry.total} work packages`
        : memberTotal
          ? `${memberDone}/${memberTotal} work packages`
          : null;
      const integrity = entry
        ? `${entry.unproven ? ` · ${entry.unproven} done_unproven` : ""}${
            entry.inconsistent ? ` · ${entry.inconsistent} inconsistent` : ""
          }`
        : "";
      // #1231: a tranche group carries the same delivery measure as its member rows. A snapshot
      // without the tranche entry falls back to the members' own counts, exactly as the work
      // package total does.
      const memberScenarios = rows.reduce(
        (acc, row) => {
          const value = row.progress && row.progress.scenarios;
          if (value) {
            acc.evidenced += Number(value.evidenced) || 0;
            acc.total += Number(value.total) || 0;
          }
          return acc;
        },
        { evidenced: 0, total: 0 },
      );
      const memberSpecs = rows.reduce(
        (acc, row) => {
          const value = row.progress && row.progress.specs;
          if (value) {
            acc.authored += Number(value.authored) || 0;
            acc.total += Number(value.total) || 0;
          }
          return acc;
        },
        { authored: 0, total: 0 },
      );
      const measureScenarios =
        entry && entry.scenarios && entry.scenarios.total > 0 ? entry.scenarios : memberScenarios;
      const measureSpecs =
        entry && entry.specs && entry.specs.total > 0 ? entry.specs : memberSpecs;
      const measure = `${
        measureScenarios.total > 0
          ? ` · ${measureScenarios.evidenced}/${measureScenarios.total} scenarios`
          : ""
      }${measureSpecs.total > 0 ? ` · ${measureSpecs.authored}/${measureSpecs.total} specs` : ""}`;
      out.push({
        group: true,
        id: `tranche-${key}`,
        label:
          key === "—"
            ? "Tranche not recorded"
            : `Tranche ${key}${tranche ? ` · ${tranche.state || "planned"}` : ""}`,
        sub: `${rows.length} project${rows.length === 1 ? "" : "s"} · ${done} completed${
          counts ? ` · ${counts}` : ""
        }${measure}${integrity}`,
        progress: entry,
      });
      out.push(...rows);
    });
    return out;
  }

  // #2065: the portfolio level is the tranche chain. The record holds one programme, so a
  // programme roll-up is a single row; the tranches are the time-phased portfolio the owner asked
  // to see. A bar is the observed activity envelope of the tranche's projects — never a plan — and
  // the governance events the record carries are markers on the same track. A tranche declared
  // closed while its projects are still active carries that contradiction as a warning.
  function trancheTimelineRows(programme, msp, index, clock, standards) {
    const at = Number.isFinite(clock) ? clock : Date.now();
    // #2372: when the caller passes the standards record, each row states its artefacts.
    // A 4-argument call keeps the previous shape exactly (the existing fixtures rely on it).
    const join = standards === undefined ? null : artefactJoin(standards, (programme || {}).projects);
    const chips = (number) => (join === null ? "" : ` · ${artefactChips(join, number)}`);
    const tranches = list((msp || {}).tranches);
    if (!tranches.length) return [];
    const recon = new Map();
    list((msp || {}).tranche_reconciliation).forEach((row) => {
      if (row && row.number != null) recon.set(Number(row.number), row);
    });
    const members = [...index.values()];
    const rows = tranches
      .map((tranche) => {
        const number = Number(tranche.number);
        const reconciliation = recon.get(number) || null;
        // A project with no tranche is not tranche 0: `Number(null)` is 0, so the null guard is
        // load-bearing. The unassigned rows are drawn in their own row below.
        const mine = members.filter(
          (row) => row.tranche != null && Number(row.tranche) === number,
        );
        const declared = String(
          (reconciliation && reconciliation.declared_state) || tranche.state || "planned",
        ).toLowerCase();
        const planned = declared === "planned";
        // The timeline row carries the tranche's declared state (closed/authorised/planned), never
        // deriving every tranche as in-progress from its member projects. A closed tranche with
        // active projects keeps that contradiction as a warning.
        const declaredState =
          declared === "closed" ? "completed" : declared || "planned";
        // #2144: the programme rows are the live project set; the reconciliation is the record's
        // own count and can lag it. The row carries the live count, and a disagreement is named
        // rather than silently preferred either way.
        const live = {
          total: mine.length,
          closed: mine.filter((row) => row.state === "completed").length,
          active: mine.filter((row) => row.state !== "completed").length,
          archived: mine.filter(
            (row) => String(row.status || "").toLowerCase() === "archived",
          ).length,
          draft: mine.filter((row) => String(row.status || "").toLowerCase() === "draft").length,
        };
        const reconciled =
          reconciliation && reconciliation.projects ? reconciliation.projects : null;
        const dated = mine.filter((row) => Number.isFinite(row.start));
        const starts = dated.map((row) => row.start).filter(Number.isFinite);
        const ends = dated.map((row) => row.end).filter(Number.isFinite);
        const observedStart = starts.length ? Math.min(...starts) : null;
        const observedEnd = ends.length ? Math.max(...ends) : null;
        const stillOpen = live.active > 0;
        const start =
          observedStart ?? parse(tranche.authorised_at) ?? parse(tranche.created_at) ?? null;
        const decidedAt =
          reconciliation && reconciliation.review
            ? parse(reconciliation.review.decided_at)
            : null;
        const endCandidates = [observedEnd, decidedAt, start].filter(Number.isFinite);
        const end = planned
          ? at
          : stillOpen
            ? at
            : endCandidates.length
              ? Math.max(...endCandidates)
              : null;
        const markers = [];
        const authorised = parse(tranche.authorised_at);
        if (authorised != null) {
          markers.push({ at: authorised, kind: "auth", label: "authorised" });
        }
        const reviewed = decidedAt ?? parse(tranche.review_at);
        if (reviewed != null) {
          markers.push({
            at: reviewed,
            kind: "review",
            label:
              (reconciliation && reconciliation.review && reconciliation.review.decision) ||
              "reviewed",
          });
        }
        const warnings = [];
        if (!planned && live.active > 0) {
          warnings.push(
            `${live.active} active project${live.active === 1 ? "" : "s"} in a tranche declared ${declared}`,
          );
        }
        if (live.archived > 0) {
          warnings.push(
            `${live.archived} archived project${live.archived === 1 ? "" : "s"}`,
          );
        }
        if (reconciled) {
          const reconciledTotal = Number(reconciled.total || 0);
          const reconciledActive = Number(reconciled.active || 0);
          if (reconciledTotal !== live.total || reconciledActive !== live.active) {
            warnings.push(
              `reconciliation says ${reconciledTotal} project${
                reconciledTotal === 1 ? "" : "s"
              } (${reconciledActive} active); ${live.total} live (${live.active} active)`,
            );
          }
        }
        if (list(reconciliation && reconciliation.flags).includes("review_missing")) {
          warnings.push("review missing");
        }
        const total = live.total;
        const closed = live.closed;
        const activeProjects = live.active;
        const decision =
          reconciliation && reconciliation.review
            ? String(reconciliation.review.decision || "reviewed")
            : planned
              ? "no review"
              : "review not recorded";
        return {
          id: `tranche-${number}`,
          name: `Tranche ${number}`,
          sub:
            (total
              ? `${total} project${total === 1 ? "" : "s"} · ${decision}${
                  activeProjects ? ` · ${activeProjects} active` : ""
                }`
              : "no project") + chips(number),
          status: declared,
          kind: "tranche",
          state: declaredState,
          planned,
          start,
          end: start == null ? null : Math.max(end, start),
          metric: total ? `${closed}/${total} closed` : "no project",
          total,
          done: closed,
          markers,
          warnings,
          wording: "record",
          hideStatus: true,
        };
      })
      .sort(
        (a, b) =>
          Number(String(a.id).split("-").pop()) - Number(String(b.id).split("-").pop()),
      );
    // #2144: a project the record assigns to no tranche is not silently dropped from the
    // portfolio. It is drawn as its own row so the row totals reconcile with the project list.
    const unassigned = members.filter((row) => row.tranche == null);
    if (unassigned.length) {
      const closed = unassigned.filter((row) => row.state === "completed").length;
      const active = unassigned.length - closed;
      const dated = unassigned.filter((row) => Number.isFinite(row.start));
      const start = dated.length ? Math.min(...dated.map((row) => row.start)) : null;
      const end =
        start == null
          ? null
          : active > 0
            ? at
            : Math.max(...dated.map((row) => row.end).filter(Number.isFinite), start);
      const names = unassigned
        .map((row) => row.key || row.name)
        .filter(Boolean);
      const listed =
        names.slice(0, 4).join(", ") +
        (names.length > 4 ? ` +${names.length - 4}` : "");
      rows.push({
        id: "tranche-unassigned",
        name: "Unassigned · no MSP tranche",
        sub: `${unassigned.length} project${unassigned.length === 1 ? "" : "s"} · no tranche${
          listed ? ` · ${listed}` : ""
        }${
          join && join.state === "measured" && join.unattributed
            ? ` · ${join.unattributed} artefact(s) not attributed`
            : ""
        }`,
        status: "unassigned",
        kind: "tranche",
        state: active > 0 ? "in_progress" : "completed",
        planned: false,
        start,
        end: start == null ? null : Math.max(end, start),
        metric: `${closed}/${unassigned.length} closed`,
        total: unassigned.length,
        done: closed,
        markers: [],
        warnings: [],
        wording: "record",
        hideStatus: true,
      });
    }
    return rows;
  }

  // #2144: the programme-level producer is pure and testable: the schedule baseline a record took
  // becomes a marker on the project's track, a Delivery row drills into the Delivery project level,
  // and the public Portfolio page keeps its own links and no markers. Extracted from v2.js so the
  // check exercises the producer rather than a fixture that carries the answer.
  function programmeTimelineRows(rows, msp, options = {}) {
    const delivery = Boolean(options.delivery);
    const baselineByProject = new Map();
    if (delivery) {
      list((msp || {}).project_baselines)
        .filter((row) => String(row.kind || "") === "schedule")
        .forEach((row) => {
          const at = parse(row.taken_at);
          if (at == null) return;
          const markers = baselineByProject.get(row.project_id) || [];
          markers.push({ at, kind: "baseline", label: "schedule baseline taken" });
          baselineByProject.set(row.project_id, markers);
        });
    }
    return list(rows).map((row) =>
      row && row.group
        ? row
        : {
            ...row,
            href:
              row.kind === "programme"
                ? `#portfolio/${row.id}`
                : delivery
                  ? `#delivery/project/${row.id}`
                  : `#projects/${row.id}`,
            markers: [...list(row.markers), ...(baselineByProject.get(row.id) || [])],
            wording: delivery ? "record" : row.wording,
          },
    );
  }

  // #2065: the project level draws what the record actually holds — the project's WBS deliverables
  // and its root-card activity. The work-package read model registers only four cards estate-wide,
  // so the old level was empty for 52 of 56 projects. An accepted WBS node carries no per-item
  // acceptance timestamp, so its bar is the record's create/update event and says so; it is never
  // presented as a delivery date.
  function projectDeliveryRows(msp, work, project, clock) {
    const at = Number.isFinite(clock) ? clock : Date.now();
    const id = (project || {}).id;
    const nodes = list((msp || {}).wbs_nodes).filter((node) => node.project_id === id);
    const nodeRows = nodes.map((node) => {
      const start = parse(node.created_at);
      const updated = parse(node.updated_at);
      const accepted = String(node.status || "").toLowerCase() === "accepted";
      const evidence = list(node.evidence).length;
      return {
        id: `wbs-${node.id}`,
        name: node.title || "Untitled WBS node",
        sub: `${node.kind || "node"} · ${node.status || "unknown"}`,
        status: node.status || "unknown",
        kind: "wbs",
        state: accepted ? "completed" : "in_progress",
        start,
        end: start == null ? null : accepted ? Math.max(updated ?? start, start) : at,
        metric: evidence
          ? `${evidence} evidence item${evidence === 1 ? "" : "s"}`
          : "no evidence",
        wording: "record",
        hideStatus: true,
      };
    });
    const boards = new Set(
      list((work || {}).boards)
        .filter((board) => board.project_id === id)
        .map((board) => board.id),
    );
    const cards = list((work || {}).cards).filter((card) => boards.has(card.board_id));
    const ids = new Set(cards.map((card) => card.id));
    const roots = cards.filter((card) => !card.parent_card_id || !ids.has(card.parent_card_id));
    const lanes = new Map(list((work || {}).lists).map((lane) => [lane.id, lane]));
    const cardRows = roots
      .map((card) => {
        const lane = lanes.get(card.list_id) || {};
        const times = [
          card.created_at,
          card.list_changed_at,
          card.updated_at,
          card.archived_at,
        ]
          .map(parse)
          .filter((value) => value != null);
        const start = times.length ? Math.min(...times) : null;
        const done =
          Boolean(card.archived_at) || ["done", "archive"].includes(String(lane.kind || ""));
        return {
          id: `card-${card.id}`,
          name: card.name || "Untitled card",
          sub: lane.name ? String(lane.name) : String(lane.kind || "card"),
          status: done ? "closed" : String(lane.kind || "open"),
          kind: "card",
          state: done ? "completed" : "in_progress",
          start,
          end: start == null ? null : done ? Math.max(...times, start) : at,
          metric: "",
          wording: "record",
          hideStatus: true,
        };
      })
      .sort((a, b) => (a.start ?? Number.MAX_SAFE_INTEGER) - (b.start ?? Number.MAX_SAFE_INTEGER));
    const out = [];
    if (nodeRows.length) {
      const accepted = nodeRows.filter((row) => row.state === "completed").length;
      out.push({
        group: true,
        id: `wbs-group-${id}`,
        label: "Deliverables · WBS",
        sub: `${nodeRows.length} node${nodeRows.length === 1 ? "" : "s"} · ${accepted} accepted · ${
          nodeRows.length - accepted
        } open · no per-item acceptance timestamp`,
      });
      out.push(...nodeRows);
    }
    if (cardRows.length) {
      const done = cardRows.filter((row) => row.state === "completed").length;
      out.push({
        group: true,
        id: `card-group-${id}`,
        label: "Work · card activity",
        sub: `${cardRows.length} root card${cardRows.length === 1 ? "" : "s"} · ${done} closed`,
      });
      out.push(...cardRows);
    }
    return out;
  }

  function summary(rows) {
    const all = list(rows).filter((row) => !row.group);
    const inFlight = all.filter((row) => row.state !== "completed").length;
    const spend = all.reduce(
      (acc, row) => {
        if (Number.isFinite(row.tokens)) acc.tokens += row.tokens;
        const n = num(row.usd);
        if (Number.isFinite(n)) acc.usd += n;
        acc.priced += Number(row.priced || 0);
        acc.unpriced += Number(row.unpriced || 0);
        return acc;
      },
      { tokens: 0, usd: 0, priced: 0, unpriced: 0 },
    );
    return {
      count: all.length,
      inFlight,
      completed: all.length - inFlight,
      hasSpend: all.some((row) => Number.isFinite(row.tokens)),
      ...spend,
    };
  }

  /* ---------------------------------------------------------------- the Gantt */
  function domainOf(rows) {
    const visible = list(rows).filter((row) => !row.group);
    const starts = visible.map((row) => row.start).filter(Number.isFinite);
    const ends = visible
      .map((row) => (Number.isFinite(row.end) ? row.end : row.start))
      .filter(Number.isFinite);
    if (!starts.length) return null;
    let from = Math.min(...starts);
    let to = Math.max(...ends);
    const pad = Math.max((to - from) * 0.04, DAY / 2);
    from -= pad;
    to += pad;
    if (to - from < DAY) to = from + DAY;
    return { from, to };
  }

  function ticks(domain) {
    const span = domain.to - domain.from;
    const step =
      span <= 14 * DAY ? DAY : span <= 120 * DAY ? 7 * DAY : span <= 730 * DAY ? 30 * DAY : 90 * DAY;
    const out = [];
    // Start on a UTC day boundary, then walk forward.
    let t = Math.ceil(domain.from / DAY) * DAY;
    if (step > DAY) t = Math.ceil(domain.from / step) * step;
    for (; t <= domain.to; t += step) {
      out.push({
        at: t,
        label:
          step >= 28 * DAY
            ? `${MONTHS[new Date(t).getUTCMonth()]} ${String(new Date(t).getUTCFullYear()).slice(2)}`
            : `${new Date(t).getUTCDate()} ${MONTHS[new Date(t).getUTCMonth()]}`,
      });
    }
    return { step, marks: out };
  }

  function bar(row, domain) {
    const span = domain.to - domain.from;
    const left = ((row.start - domain.from) / span) * 100;
    const raw = (((row.end ?? row.start) - row.start) / span) * 100;
    const width = Math.max(raw, 0.8);
    return `left:${Math.max(0, left).toFixed(3)}%;width:${Math.min(100 - Math.max(0, left), width).toFixed(3)}%`;
  }

  function costCell(row) {
    if (!Number.isFinite(row.tokens)) {
      return `<span class="gantt-cost muted">no spend</span>`;
    }
    const unpriced = Number(row.unpriced || 0);
    return `<span class="gantt-cost">${esc(spendText(row.tokens, row.usd, row.priced, unpriced))}${
      unpriced > 0
        ? ` <span class="muted" title="${unpriced} call(s) have no commercial price">unpriced</span>`
        : ""
    }</span>`;
  }

  function rowHtml(row, domain) {
    if (row.group) {
      return `<div class="gantt-group"><span>${esc(row.label)}</span><small>${esc(
        row.sub || "",
      )}</small></div>`;
    }
    const label = row.href
      ? `<a class="gantt-name" href="${esc(row.href)}" title="${esc(row.name)}">${esc(row.name)}</a>`
      : `<span class="gantt-name" title="${esc(row.name)}">${esc(row.name)}</span>`;
    const progress = row.metric
      ? `<span class="gantt-progress">${esc(row.metric)}</span>`
      : row.total > 0
        ? `<span class="gantt-progress" title="${row.done} of ${row.total} work packages done">${row.done}/${row.total} work packages</span>`
        : "";
    // #1231: the delivery standard's own measure, derived by `work.progress` and already carried
    // at every level. A level with no scenario or no work package states nothing rather than 0/0.
    const scenarios =
      row.progress && row.progress.scenarios && row.progress.scenarios.total > 0
        ? `<span class="gantt-scenarios" title="${row.progress.scenarios.evidenced} of ${row.progress.scenarios.total} acceptance scenarios evidenced">${row.progress.scenarios.evidenced}/${row.progress.scenarios.total} scenarios</span>`
        : "";
    const specs =
      row.progress && row.progress.specs && row.progress.specs.total > 0
        ? `<span class="gantt-specs" title="${row.progress.specs.authored} of ${row.progress.specs.total} work packages carry a §5.8 spec">${row.progress.specs.authored}/${row.progress.specs.total} specs</span>`
        : "";
    const integrity =
      row.progress && (row.progress.unproven || row.progress.inconsistent)
        ? `<span class="gantt-integrity">${
            row.progress.unproven ? `${row.progress.unproven} done_unproven` : ""
          }${row.progress.unproven && row.progress.inconsistent ? " · " : ""}${
            row.progress.inconsistent ? `${row.progress.inconsistent} inconsistent` : ""
          }</span>`
        : "";
    // A completed row says so in words, not only in `data-state` and a hover title, and carries
    // its observed span as text: a phone has no title attribute. History rows always have a
    // finite start (portfolioRows filters the rest), so this is the span the bar itself spans.
    const closedWording = row.wording === "record" ? "closed in record" : "completed";
    const spanText =
      Number.isFinite(row.start) && Number.isFinite(row.end)
        ? `<small class="gantt-span">${esc(day(row.start))} → ${esc(day(row.end))}</small>`
        : "";
    const state =
      row.state === "completed"
        ? `<span class="gantt-state completed rail-chip ok">${closedWording}</span>${spanText}`
        : row.planned
          ? `<span class="gantt-state planned rail-chip">planned</span>${spanText}`
          : row.state && row.state !== "in_progress"
            ? `<span class="gantt-state ${esc(row.state)} rail-chip">${esc(row.state)}</span>${spanText}`
            : "";
    const warnings = list(row.warnings).length
      ? `<span class="gantt-warn">${row.warnings.map((warning) => esc(warning)).join(" · ")}</span>`
      : "";
    const artefacts = row.artefacts
      ? `<span class="gantt-artefacts">${esc(
          [row.artefacts.trancheSummary, `${row.artefacts.benefitsMeasured}/${row.artefacts.benefits.length} benefits measured`]
            .filter(Boolean)
            .join(" · "),
        )}</span>`
      : "";
    // #2043: an in-flight bar is observed activity to the snapshot clock, not a plan and not
    // "in progress" against a baseline that does not exist. The class and the title say both.
    const open = row.state !== "completed";
    const actualTitle = row.planned
      ? `planned — not authorised and no activity observed · ${day(row.start)} → ${day(row.end)}`
      : open
        ? `activity observed to the snapshot clock — not a plan · ${day(row.start)} → ${day(row.end)}`
        : row.wording === "record"
          ? `closed in the record — not a verified delivery · ${day(row.start)} → ${day(row.end)}`
          : `completed · ${day(row.start)} → ${day(row.end)}`;
    const markers = list(row.markers)
      .filter((marker) => Number.isFinite(marker.at))
      .map((marker) => {
        const pct = ((marker.at - domain.from) / (domain.to - domain.from)) * 100;
        if (!(pct >= 0 && pct <= 100)) return "";
        return `<span class="gantt-marker m-${esc(marker.kind || "event")}" style="left:${pct.toFixed(3)}%" title="${esc(marker.label || "")} · ${esc(day(marker.at))}"></span>`;
      })
      .join("");
    const track = Number.isFinite(row.start)
      ? `${Number.isFinite(row.planStart) && Number.isFinite(row.planEnd) ? `<span class="gantt-plan" style="${bar({ start: row.planStart, end: row.planEnd }, domain)}" title="planned ${esc(day(row.planStart))} → ${esc(day(row.planEnd))}"></span>` : ""}<span class="gantt-actual ${row.state}${open ? " gantt-open" : ""}${row.planned ? " gantt-planned" : ""}" style="${bar(row, domain)}" title="${esc(actualTitle)}"><i></i></span>${markers}`
      : `<span class="gantt-nodate muted">no dated activity</span>`;
    return `<div class="gantt-row" data-state="${esc(row.state)}">
      <div class="gantt-label">${label}<small>${esc(row.sub || "")}${
        row.kind === "programme" || row.hideStatus
          ? ""
          : ` · ${esc(row.status)}${row.type ? ` · ${esc(row.type)}` : ""}`
      }</small>${state}${warnings}${progress}${scenarios}${specs}${integrity}${artefacts}${costCell(row)}</div>
      <div class="gantt-track">${track}</div>
    </div>`;
  }

  // One Gantt block: its own axis domain, rows and table. `gantt` composes one block for the
  // in-flight rows and, when the page appended a history marker, a second one below it. A block
  // with its own domain is what keeps an old completed span from flattening today's bars.
  function ganttBlock(rows, options = {}) {
    const visible = list(rows).filter((row) => row && !row.section);
    if (!visible.length) {
      return `<div class="gantt gantt-empty muted">${esc(options.emptyNote || "No work is published for this level.")}</div>`;
    }
    const domain = domainOf(visible);
    const axis = domain
      ? ticks(domain)
          .marks.map(
            (mark) =>
              `<span class="gantt-tick" style="left:${(((mark.at - domain.from) / (domain.to - domain.from)) * 100).toFixed(3)}%">${esc(mark.label)}</span>`,
          )
          .join("")
      : "";
    // #2065: the vertical line is the clock the bars use. The Delivery page passes the snapshot
    // clock; a page that passes none keeps the reader's "today" as before. Two clocks on one
    // chart is a lie by juxtaposition.
    const lineAt = Number.isFinite(options.clock) ? options.clock : Date.now();
    const today =
      domain && lineAt >= domain.from && lineAt <= domain.to
        ? `<span class="gantt-now" style="left:${(((lineAt - domain.from) / (domain.to - domain.from)) * 100).toFixed(3)}%" title="${options.clock ? "snapshot clock" : "today"} · ${esc(day(lineAt))}"></span>`
        : "";
    const body = visible.map((row) => rowHtml(row, domain || { from: 0, to: 1 })).join("");
    const hasMarkers = visible.some((row) => list(row.markers).length);
    // #2043: the legend distinguishes the three things a bar can be. A planned segment is
    // never drawn without a baseline; the key says so rather than implying one exists.
    const legend =
      options.legend === false
        ? ""
        : `<div class="gantt-legend"><span class="lg lg-done">closed in the record — not a verified delivery</span><span class="lg lg-open">activity observed to the snapshot clock — not a plan</span><span class="lg lg-plan">planned — only when a baseline exists</span>${
            hasMarkers
              ? `<span class="lg lg-marker">◆ authorisation · review decision · ◇ baseline taken</span>`
              : ""
          }<span class="lg lg-now">${
            Number.isFinite(options.clock)
              ? `snapshot clock · ${esc(day(options.clock))}`
              : "today"
          }</span></div>`;
    // #2144: the domain is on the element so a check (and a reader debugging a bar) can compute
    // the expected position of the snapshot-clock line instead of trusting the renderer.
    const domainAttrs = domain
      ? ` data-from="${domain.from}" data-to="${domain.to}"`
      : "";
    return `<div class="gantt${options.tall ? " gantt-tall" : ""}${
      options.section ? ` gantt-${esc(options.section)}` : ""
    }"${domainAttrs}${options.section === "history" ? ' style="margin-top:12px"' : ""}>${legend}<div class="gantt-scroll">
      <div class="gantt-head"><div class="gantt-head-label">${esc(options.label || "Work")}</div><div class="gantt-axis">${axis}${today}</div></div>
      <div class="gantt-body">${body}</div>
    </div><details class="gantt-data"><summary>Table view</summary>${ganttTable(visible)}</details></div>`;
  }

  // The page's one Gantt call. A `section: "history"` marker (portfolioRows) splits the rows: the
  // in-flight block keeps its own domain, and the completed block gets the marker's label and a
  // `gantt-history` class below it. No marker means the ordinary single block.
  function gantt(rows, options = {}) {
    const visible = list(rows).filter(Boolean);
    const marker = visible.find((row) => row && row.section === "history") || null;
    if (!marker) return ganttBlock(visible, options);
    const at = visible.indexOf(marker);
    const live = visible.slice(0, at);
    const history = visible.slice(at + 1);
    const head = live.length ? ganttBlock(live, options) : "";
    const tail = history.length
      ? ganttBlock(history, {
          ...options,
          label: marker.label || "Completed · history",
          section: "history",
          emptyNote: "No completed row carries an observed span.",
        })
      : "";
    return head || tail ? `${head}${tail}` : ganttBlock([], options);
  }

  function ganttTable(rows) {
    // #1322: the table view is a reader of the same rows, so it lists the tranche dividers too —
    // dropping the group rows there hid the tranche level from every table-only reader.
    const body = list(rows)
      .map((row) =>
        row.group
          ? `<tr class="gantt-table-group"><td colspan="6"><strong>${esc(row.label)}</strong><small>${esc(row.sub || "")}</small></td></tr>`
          : `<tr><td><strong>${esc(row.name)}</strong><small>${esc(row.sub || "")}</small></td>
          <td>${esc(row.state === "completed" ? "completed" : "activity observed")}</td>
          <td>${esc(day(row.start))}</td><td>${esc(day(row.end))}</td>
          <td>${esc(Number.isFinite(row.tokens) ? tokens(row.tokens) : "—")}</td>
          <td>${esc(
            Number.isFinite(row.tokens)
              ? spendText(row.tokens, row.usd, row.priced, row.unpriced).replace(/^.* tok · /, "")
              : "—",
          )}${
            Number(row.unpriced || 0) > 0 ? ` <small class="muted">${Number(row.unpriced)} unpriced</small>` : ""
          }</td></tr>`,
      )
      .join("");
    return `<div class="e-table-scroll"><table class="e-table"><thead><tr><th>Work</th><th>State</th><th>Start</th><th>End</th><th>Tokens</th><th>Cost</th></tr></thead><tbody>${body}</tbody></table></div>`;
  }

  // The project's own Gantt rows: one per root work package (#1112). A work package is a card the
  // app's read model published under `progress.card`; one whose parent is also a work package is
  // not a root, so a parent and its children are never drawn as two separate units. A snapshot
  // published before `work.progress` fell back to the project's root cards: the bar is still drawn
  // from observed events, and no count is claimed for it.
  function projectRows(work, project, clock) {
    const boards = new Set(
      list((work || {}).boards)
        .filter((board) => board.project_id === project.id)
        .map((board) => board.id),
    );
    const cards = list((work || {}).cards).filter((card) => boards.has(card.board_id));
    const byId = new Map(cards.map((card) => [card.id, card]));
    const cardProgress = ((work || {}).progress || {}).card || {};
    const proven = new Set(Object.keys(cardProgress));
    const roots = cards.filter((card) =>
      proven.size
        ? proven.has(card.id) && !(card.parent_card_id && proven.has(card.parent_card_id))
        : !card.parent_card_id || !byId.has(card.parent_card_id),
    );
    const runsByCard = new Map();
    list((work || {}).runs).forEach((run) => {
      if (!run.card_id) return;
      const rows = runsByCard.get(run.card_id) || [];
      rows.push(run);
      runsByCard.set(run.card_id, rows);
    });
    // #2043: an open row ends at the snapshot clock, never at the reader's wall clock.
    const now = Number.isFinite(clock) ? clock : Date.now();
    const projectProgress = (((work || {}).progress || {}).project || {})[project.id] || null;
    // #1231: the project's own measure sits above its work-package rows, exactly as the tranche
    // group carries its members' measure. A project with no scenario states nothing.
    const measure =
      projectProgress && projectProgress.scenarios && projectProgress.scenarios.total > 0
        ? `${projectProgress.scenarios.evidenced}/${projectProgress.scenarios.total} scenarios${
            projectProgress.specs && projectProgress.specs.total > 0
              ? ` · ${projectProgress.specs.authored}/${projectProgress.specs.total} specs`
              : ""
          }`
        : "";
    return [
      ...(measure
        ? [
            {
              group: true,
              id: `project-${project.id}-standard`,
              label: `${project.key} · delivery standard`,
              sub: measure,
            },
          ]
        : []),
      ...roots.map((card) => {
      const entry = cardProgress[card.id] || null;
      const times = [
        card.created_at,
        card.list_changed_at,
        card.updated_at,
        card.archived_at,
        ...list(runsByCard.get(card.id)).flatMap((run) => [
          run.created_at,
          run.started_at,
          run.finished_at,
        ]),
      ]
        .map(parse)
        .filter((value) => value != null);
      const start = times.length ? Math.min(...times) : null;
      // A completed row ends at its last observed event; a live row ends at the snapshot clock.
      const end =
        start == null ? null : entry && entry.state === "completed" ? Math.max(...times) : now;
      return {
        id: card.id,
        name: card.name,
        sub: card.unit_key || card.rework_key || "",
        status: entry && entry.state === "completed" ? "closed" : "active",
        kind: "card",
        state: entry && entry.state === "completed" ? "completed" : "in_progress",
        start,
        end: end == null ? null : Math.max(end, start),
        done: entry ? Number(entry.done || 0) : 0,
        total: entry ? Number(entry.total || 0) : 0,
        progress: entry,
        href: entry ? `#projects/${project.id}/wp/${card.id}` : null,
      };
    }),
    ];
  }

  /* ---------------------------------------------------------------- the kanban */
  function spendByCard(measure) {
    const inference = ((measure || {}).inference || {});
    return new Map(list(inference.by_card).map((row) => [row.card_id, row]));
  }

  function latestRun(work) {
    const map = new Map();
    list((work || {}).runs).forEach((run) => {
      if (!run.card_id) return;
      const previous = map.get(run.card_id);
      if (!previous || String(run.created_at) > String(previous.created_at)) map.set(run.card_id, run);
    });
    return map;
  }

  function laneKind(work) {
    return new Map(list((work || {}).lists).map((row) => [row.id, row.kind]));
  }

  function isDone(card, lanes) {
    return Boolean(card.archived_at) || ["done", "archive"].includes(lanes.get(card.list_id));
  }

  // `children` is a Map on the L3 board and an array on the L4 package (it is exactly the
  // package's own children there); one reader handles both.
  function childrenOf(model, card) {
    if (Array.isArray(model.children)) return model.children;
    return model.children.get(card.id) || [];
  }

  function cardSpend(model, card) {
    const own = model.spend.get(card.id) || null;
    const acc = { tokens: 0, usd: 0, priced: 0, unpriced: 0, any: false };
    addSpend(acc, own);
    childrenOf(model, card).forEach((child) => addSpend(acc, model.spend.get(child.id)));
    return acc.any ? acc : null;
  }

  function tile(card, model) {
    const spend = cardSpend(model, card);
    const run = model.runs.get(card.id);
    const type = model.types.get(card.card_type_id);
    const children = model.children.get(card.id) || [];
    const closed = children.filter((child) => isDone(child, model.laneKinds)).length;
    const isPackage = children.length > 0;
    const issue =
      card.issue != null
        ? `<a class="kanban-issue" href="https://github.com/nonagenticai/conveyor/issues/${encodeURIComponent(card.issue)}" target="_blank" rel="noopener">#${esc(card.issue)}</a>`
        : "";
    // Every card opens L4: the card's own execution, and its children when it has any.
    const head = `<a class="kanban-open" href="${esc(model.wpBase)}/${esc(card.id)}">${esc(
      card.name,
    )}</a>`;
    const dod = type && type.definition && list(type.definition.acceptance).length
      ? `${list(type.definition.acceptance).length} DoD checks`
      : "";
    // A rework card carries its register key, rule and severity; the tile says so on the board.
    const rework = card.rework_key
      ? `<span class="kanban-rework sev-${esc(
          String(card.severity || "").toLowerCase(),
        )}">${esc(String(card.severity || "—").toUpperCase())} · ${esc(
          card.rule || card.rework_key,
        )}</span>`
      : "";
    return `<article class="kanban-card${isPackage ? " work-package" : ""}${isDone(card, model.laneKinds) ? " done" : ""}">
      ${isPackage ? `<span class="kanban-kind">WORK PACKAGE · ${children.length}</span>` : ""}
      ${head}
      <small class="kanban-meta">${esc(type ? type.code : "—")}${card.assignee_name ? ` · ${esc(card.assignee_name)}` : ""} ${issue}</small>
      ${rework}
      ${isPackage ? `<span class="kanban-count">${closed}/${children.length} cards done</span>` : ""}
      ${dod ? `<span class="kanban-count">${esc(dod)}</span>` : ""}
      ${run ? `<span class="kanban-run ${run.status === "succeeded" ? "ok" : run.status === "failed" ? "bad" : ""}">${esc(run.status)}</span>` : ""}
      <span class="kanban-cost">${
        spend
          ? esc(spendText(spend.tokens, spend.usd, spend.priced, spend.unpriced))
          : "no spend"
      }</span>
    </article>`;
  }

  // L3: one project's boards. Roots only; a root with children is the work package. Archived cards
  // stay visible in their own column — a closed project's work is still its work. The WBS plan and
  // the rework register are the project's own rows; `project` may be the row or its id.
  function boardModel(work, project, measure, msp, rework) {
    const ref = projectRef(project);
    const projectId = ref.id;
    const boards = list((work || {}).boards)
      .filter((row) => row.project_id === projectId)
      .sort(byPosition);
    const boardIds = new Set(boards.map((board) => board.id));
    const all = list((work || {}).cards).filter((card) => boardIds.has(card.board_id));
    const open = all.filter((card) => !card.archived_at);
    const archived = all.filter((card) => card.archived_at);
    const openIds = new Set(open.map((card) => card.id));
    const children = new Map();
    // Children include archived ones: a work package's progress counts the child that is done.
    // A child whose parent is archived or absent is a loose card, not an orphan tile.
    all.forEach((card) => {
      if (!card.parent_card_id || !openIds.has(card.parent_card_id)) return;
      if (!children.has(card.parent_card_id)) children.set(card.parent_card_id, []);
      children.get(card.parent_card_id).push(card);
    });
    const roots = open.filter(
      (card) => !card.parent_card_id || !openIds.has(card.parent_card_id),
    );
    const lanes = new Map(
      list((work || {}).lists)
        .filter((lane) => boardIds.has(lane.board_id))
        .map((lane) => [lane.id, lane]),
    );
    const wbs = list((msp || {}).wbs_nodes).filter(
      (row) => row.project_id === projectId || (ref.key && row.project_id === ref.key),
    );
    const plan = wbs.filter((node) =>
      /^(work[_-]?package|wp|package)$/i.test(String(node.kind || "")),
    );
    const packages = list((rework || {}).packages).filter((row) =>
      appliesTo(row, projectId, ref.key),
    );
    // #1160: a card and a register package match on the key alone — the materialiser writes
    // `meta.rework_key = package.key` (`scripts/materialise-rework.py`). Rule equality is not a
    // match: one rule spans subjects, so it would count a card of another subject as this
    // package's materialisation and hide the package from the "not yet materialised" lane.
    const cardKeys = new Set();
    all.forEach((card) => {
      if (card.rework_key) cardKeys.add(card.rework_key);
    });
    const unmatchedRework = packages.filter((row) => !cardKeys.has(row.key));
    return {
      projectId,
      boards,
      board: boards[0] || null,
      lanes: [...lanes.values()].sort(byPosition),
      laneMap: lanes,
      roots,
      archived,
      children,
      laneKinds: laneKind(work),
      types: new Map(list((work || {}).card_types).map((row) => [row.id, row])),
      runs: latestRun(work),
      spend: spendByCard(measure),
      unattributed: tenantSpend(measure),
      wbs,
      plan,
      reworkCards: roots.filter((card) => card.rework_key),
      reworkPackages: packages,
      unmatchedRework,
      wpBase: `#projects/${projectId}/wp`,
    };
  }

  // L3's Plan lane: the selected project's WBS work packages (never its phase/deliverable rows).
  // Acceptance is the node's own check count; WSJF appears only when job_size is positive.
  function planColumn(model) {
    const nodes = list(model.plan);
    const body = cardColumn(nodes, (node) => {
      const acceptance = list(node.acceptance).length;
      const wsjf = wsjfOf(node);
      const size = num(node.job_size);
      return `<article class="kanban-card plan-card">
        <span class="kanban-open">${esc(node.title || node.id || "—")}</span>
        <small class="kanban-meta">${esc(node.kind || "wbs")} · ${esc(node.status || "—")}</small>
        ${acceptance ? `<span class="kanban-count">${acceptance} acceptance check${acceptance === 1 ? "" : "s"}</span>` : ""}
        ${wsjf != null ? `<span class="kanban-count">WSJF ${wsjf.toFixed(1)}</span>` : size > 0 ? `<span class="kanban-count">WSJF —</span>` : ""}
      </article>`;
    });
    const empty = nodes.length
      ? ""
      : `<div class="kanban-more">${
          list(model.wbs).length
            ? `no WBS work package row (${list(model.wbs).length} node${list(model.wbs).length === 1 ? "" : "s"} of other kinds)`
            : "no WBS work package row"
        }</div>`;
    return `<section class="kanban-col kanban-plan" data-lane="plan"><header><span>Plan · WBS</span><b>${nodes.length}</b></header><div class="kanban-cards">${body}${empty}</div></section>`;
  }

  // A register package with no card yet is named as such; it links nowhere because there is no L4.
  function notMaterialisedTile(pkg) {
    return `<article class="kanban-card not-materialised">
      <span class="kanban-open">${esc(pkg.title || pkg.key || "rework package")}</span>
      <small class="kanban-meta">${esc(
        [pkg.standard, pkg.rule, String(pkg.severity || "").toUpperCase()]
          .filter(Boolean)
          .join(" · "),
      )}</small>
      <span class="kanban-count">not yet materialised</span>
    </article>`;
  }

  // L3's Rework lane: cards carrying a `rework_key`, plus register packages not yet materialised.
  function reworkColumn(model) {
    const cards = list(model.reworkCards);
    const pending = list(model.unmatchedRework);
    const total = cards.length + pending.length;
    return `<section class="kanban-col kanban-rework" data-lane="rework"><header><span>Rework</span><b>${total}</b></header><div class="kanban-cards">${cardColumn(
      cards,
      (card) => tile(card, model),
    )}${cardColumn(pending, notMaterialisedTile)}${
      total ? "" : `<div class="kanban-more">no rework card on this project</div>`
    }</div></section>`;
  }

  function kanban(model, options = {}) {
    const side =
      list(model.plan).length ||
      list(model.reworkCards).length ||
      list(model.unmatchedRework).length;
    if (!model.boards.length && !side) {
      return `<div class="kanban kanban-empty muted">${esc(
        options.noBoard || "This project has no board in the snapshot; cards and runs need one.",
      )}</div>`;
    }
    if (!model.roots.length && !model.archived.length && !side) {
      return `<div class="kanban kanban-empty muted">${esc(
        options.emptyNote ||
          "No card on this board. Open a card to see its own execution and child cards.",
      )}</div>`;
    }
    const lanes = model.lanes.filter((lane) => lane.kind !== "archive");
    const note = model.unattributed
      ? `<p class="muted kanban-note">${esc(
          spendText(
            model.unattributed.tokens,
            model.unattributed.usd,
            model.unattributed.priced,
            model.unattributed.unpriced,
          ),
        )} unattributed to a project.</p>`
      : "";
    const sections = model.boards.map((board, index) => {
      const boardRoots = model.roots.filter((card) => card.board_id === board.id);
      const boardLanes = lanes.filter((lane) => lane.board_id === board.id);
      const columns = boardLanes.map((lane) => {
        const cards = boardRoots.filter((card) => card.list_id === lane.id).sort(byPosition);
        return `<section class="kanban-col" data-lane="${esc(lane.kind)}">
          <header><span>${esc(lane.name)}</span><b>${cards.length}</b></header>
          <div class="kanban-cards">${cardColumn(cards, (card) => tile(card, model))}</div>
        </section>`;
      });
      const loose = boardRoots.filter((card) => !boardLanes.some((lane) => lane.id === card.list_id));
      if (loose.length) {
        columns.push(`<section class="kanban-col" data-lane="unknown">
          <header><span>No lane</span><b>${loose.length}</b></header>
          <div class="kanban-cards">${cardColumn(loose, (card) => tile(card, model))}</div>
        </section>`);
      }
      // The project-level Plan and Rework lanes belong to the project, not to one board.
      if (index === 0) columns.push(planColumn(model), reworkColumn(model));
      const archived = model.archived.filter((card) => card.board_id === board.id);
      if (archived.length) {
        columns.push(`<section class="kanban-col kanban-archived" data-lane="archived">
          <header><span>Archived</span><b>${archived.length}</b></header>
          <div class="kanban-cards">${cardColumn(
            archived.sort(byPosition),
            (card) => tile(card, model),
          )}</div>
        </section>`);
      }
      const heading =
        model.boards.length > 1
          ? `<div class="kanban-board-head">${esc(board.name)}</div>`
          : "";
      return `${heading}<div class="kanban">${columns.join("")}</div>`;
    });
    if (!model.boards.length) {
      sections.push(`<div class="kanban">${planColumn(model)}${reworkColumn(model)}</div>`);
    }
    return `<div class="kanban-wrap">${note}${sections.join("")}</div>`;
  }

  // L2's roll-up board (#1848): the programme's live member projects, grouped by MSP tranche
  // and then by project, read over the same `work.boards` → `lists` → `cards` rows the L3 board
  // reads. There is no board row above project level (#1777): the groups are a view, and every
  // count is a member project's own cards. `work` is the loaded snapshot; a member a lazy read
  // has not fetched yet (the caller's `loaded: false`) says `not loaded` rather than rendering
  // a zero. A project with no board is named, never counted.
  // A test row is not a programme project; the marker and the two pre-marker e2e keys are the
  // store's own rule (`crates/store/src/snapshot.rs`), so the pack and the board agree.
  const LEGACY_TEST_PROJECT_KEYS = new Set([
    "AAA-UI-PROOF-285-2026-11-19T07-3-2",
    "AAA-UI-PROOF-285-2026-11-19T07-4",
  ]);
  function isTestRow(row) {
    const meta = (row && row.meta) || {};
    if (meta.test_row === true) return true;
    return LEGACY_TEST_PROJECT_KEYS.has(String((row && row.key) || ""));
  }

  // The shared card read (#1848, #1861): a loaded snapshot carries the board and card arrays.
  // No work is the console's lazy read, not an empty board: the two states must never render as
  // the same zero.
  function boardContext(work) {
    const loaded =
      Boolean(work) &&
      typeof work === "object" &&
      Array.isArray(work.boards) &&
      Array.isArray(work.cards);
    const lanes = laneKind(work);
    const boardsOf = new Map();
    list((work || {}).boards).forEach((board) => {
      if (!boardsOf.has(board.project_id)) boardsOf.set(board.project_id, []);
      boardsOf.get(board.project_id).push(board);
    });
    return { loaded, lanes, boardsOf };
  }

  // One project's cards, exactly the board read: its boards' cards, with archived cards and
  // the done/archive-lane cards counted apart from the open ones (never dropped).
  function projectRead(boardsOf, work, lanes) {
    return (project) => {
      const boards = boardsOf.get(project.id) || [];
      const boardIds = new Set(boards.map((board) => board.id));
      const all = list((work || {}).cards).filter((card) => boardIds.has(card.board_id));
      return {
        boards,
        open: all.filter((card) => !isDone(card, lanes)).sort(byPosition),
        done: all.filter(
          (card) => !card.archived_at && ["done", "archive"].includes(lanes.get(card.list_id)),
        ).length,
        archived: all.filter((card) => Boolean(card.archived_at)).length,
      };
    };
  }

  // A group's roll-up badge: the counted rows' open/done/archived totals. A row whose board the
  // console has not fetched yet says `not loaded` rather than counting as a zero, and a group
  // with no board at all is named, never counted.
  function countBadge(rows, reads, loaded) {
    const pending = rows.some((project) => project.loaded === false);
    const counted = rows
      .filter((project) => project.loaded !== false)
      .map((project) => reads.get(project.id))
      .filter((read) => read && read.boards.length);
    const totals = counted.reduce(
      (acc, read) => {
        acc.open += read.open.length;
        acc.done += read.done;
        acc.archived += read.archived;
        return acc;
      },
      { open: 0, done: 0, archived: 0 },
    );
    return !loaded || (pending && !counted.length)
      ? `<span class="pb-note">not loaded</span>`
      : counted.length
        ? `<b class="pb-count">${totals.open} open · ${totals.done} done · ${totals.archived} archived</b>${
            pending ? `<span class="pb-note">not loaded</span>` : ""
          }`
        : `<span class="pb-note">no boards in the snapshot</span>`;
  }

  function projectGroupHtml(project, read, loaded) {
    const key = project.key || project.id || "";
    const name = project.key
      ? `${project.key}${project.name ? ` · ${project.name}` : ""}`
      : project.name || project.id;
    const head = `<a class="pb-project-link" href="${esc(
      `#projects/${project.id}`,
    )}">${esc(name || "—")}</a>`;
    // The caller marks a member whose board the signed-in console has not fetched yet
    // (`loaded: false`); that is unknown work, not an empty board.
    if (!loaded || project.loaded === false) {
      return `<div class="pb-project" data-project-key="${esc(
        key,
      )}"><header class="pb-project-head">${head}<span class="pb-note">not loaded</span></header></div>`;
    }
    if (!read.boards.length) {
      return `<div class="pb-project" data-project-key="${esc(
        key,
      )}"><header class="pb-project-head">${head}<span class="pb-note">no board in the snapshot</span></header></div>`;
    }
    const tiles = read.open
      .slice(0, TILE_CAP)
      .map(
        (card) =>
          `<a class="pb-card" href="${esc(
            `#projects/${project.id}/wp/${card.id}`,
          )}">${esc(card.name || card.id)}</a>`,
      );
    const more = read.open.length - tiles.length;
    const cards = tiles.length
      ? `<div class="pb-cards">${tiles.join("")}${
          more > 0 ? `<span class="pb-more muted">${more} more</span>` : ""
        }</div>`
      : "";
    return `<div class="pb-project" data-project-key="${esc(
      key,
    )}"><header class="pb-project-head">${head}<span class="pb-count">${
      read.open.length
    } open · ${read.done} done · ${read.archived} archived</span></header>${cards}</div>`;
  }

  // The tranche sections a member set groups into: one section per recorded MSP tranche, the
  // unrecorded tranche last, each project row read over the shared card read.
  function trancheSections(members, reads, loaded, tranches) {
    const groups = new Map();
    members.forEach((project) => {
      const raw = project.meta && typeof project.meta === "object" ? project.meta.tranche : null;
      const number = raw == null ? null : Number(raw);
      const key = Number.isFinite(number) ? String(number) : "—";
      if (!groups.has(key)) groups.set(key, []);
      groups.get(key).push(project);
    });
    // The unrecorded tranche sorts last, exactly as the L2 tranche rows do.
    const numbers = [...groups.keys()].sort((a, b) =>
      a === "—" ? 1 : b === "—" ? -1 : Number(a) - Number(b),
    );
    return numbers.map((key) => {
      const rows = groups.get(key).sort(byKey);
      const tranche = key === "—" ? null : tranches.get(Number(key)) || null;
      const label =
        key === "—"
          ? "Tranche not recorded"
          : `Tranche ${key}${tranche && tranche.state ? ` · ${tranche.state}` : ""}`;
      const count = countBadge(rows, reads, loaded);
      return `<section class="pb-tranche" data-tranche="${esc(
        key,
      )}"><header class="pb-tranche-head"><span class="pb-label">${esc(
        label,
      )}</span>${count}</header>${rows
        .map((project) => projectGroupHtml(project, reads.get(project.id), loaded))
        .join("")}</section>`;
    });
  }

  function programmeBoard(programme, projects, work, msp) {
    const prog = programme || {};
    const programmeId = prog.id != null ? prog.id : null;
    const { loaded, lanes, boardsOf } = boardContext(work);
    // In flight only (SPEC_V2 §5.1): closed and archived projects are history, and a marked
    // test row is not a programme project.
    const members = list(projects).filter(
      (row) =>
        row &&
        programmeId != null &&
        row.programme_id === programmeId &&
        ["active", "paused"].includes(String(row.status || "").toLowerCase()) &&
        !isTestRow(row),
    );
    // The tranche join is by number; `scoped` is the same programme rule `programmeArtefacts`
    // uses, so another programme's tranche never labels this board's group.
    const tranches = new Map(
      scoped((msp || {}).tranches, programmeId).map((row) => [Number(row.number), row]),
    );
    const readProject = projectRead(boardsOf, work, lanes);
    const reads = new Map(
      members.map((project) => [project.id, loaded ? readProject(project) : null]),
    );
    const sections = trancheSections(members, reads, loaded, tranches);
    const body = sections.length
      ? sections.join("")
      : `<div class="pb-empty muted">${esc("This programme has no live member project.")}</div>`;
    return `<div id="programme-board" class="programme-board">${body}</div>`;
  }

  // L1's portfolio board (#1861): the in-flight programmes and the solo projects, grouped under
  // the portfolio the snapshot names them in, each programme carrying its own tranche sections
  // over the same card read. A closed or archived programme is history and not listed (#1778's
  // in-flight rule); a solo project without a board in the snapshot is a bare fixture, not a row.
  function portfolioBoard(programmeDoc, projects, work, msp) {
    const doc = programmeDoc || {};
    const { loaded, lanes, boardsOf } = boardContext(work);
    const readProject = projectRead(boardsOf, work, lanes);
    const live = list(projects).filter(
      (row) =>
        row &&
        ["active", "paused"].includes(String(row.status || "").toLowerCase()) &&
        !isTestRow(row),
    );
    const programmes = list(doc.programme).filter(
      (row) => row.status !== "closed" && row.status !== "archived",
    );
    const membersOf = (programmeId) =>
      live.filter((row) => programmeId != null && row.programme_id === programmeId);
    const solo = live.filter(
      (row) => row.programme_id == null && (boardsOf.get(row.id) || []).length > 0,
    );
    const reads = new Map();
    [...programmes.flatMap((p) => membersOf(p.id)), ...solo].forEach((row) => {
      if (!reads.has(row.id)) reads.set(row.id, loaded ? readProject(row) : null);
    });
    // Portfolio membership is the snapshot's own field (#1778): a row that names none is
    // unassigned, never invented into a portfolio, and the unassigned group sorts last.
    const groups = new Map();
    const groupOf = (key) => {
      if (!groups.has(key)) groups.set(key, { programmes: [], solo: [] });
      return groups.get(key);
    };
    programmes.forEach((p) => groupOf(p.portfolio_id || "").programmes.push(p));
    solo.forEach((row) => groupOf(row.portfolio_id || "").solo.push(row));
    const keys = [...groups.keys()].sort((a, b) =>
      a === "" ? 1 : b === "" ? -1 : String(a).localeCompare(String(b)),
    );
    const sections = keys.map((key) => {
      const group = groups.get(key);
      const label = key ? `Portfolio ${String(key).slice(0, 8)}` : "Unassigned";
      const programmeSections = group.programmes.sort(byKey).map((p) => {
        const members = membersOf(p.id);
        const tranches = new Map(
          scoped((msp || {}).tranches, p.id).map((row) => [Number(row.number), row]),
        );
        const tranchesHtml = members.length
          ? trancheSections(members, reads, loaded, tranches).join("")
          : `<div class="pb-empty muted">${esc(
              "This programme has no live member project.",
            )}</div>`;
        return `<section class="pb-programme" data-programme="${esc(
          p.id,
        )}"><header class="pb-programme-head"><a class="pb-project-link" href="${esc(
          `#portfolio/${p.id}`,
        )}">${esc(p.name || p.id)}</a>${countBadge(
          members,
          reads,
          loaded,
        )}</header>${tranchesHtml}</section>`;
      });
      const soloRows = group.solo.sort(byKey);
      const soloBadge = soloRows.length
        ? countBadge(soloRows, reads, loaded)
        : `<span class="pb-note">no in-flight solo project</span>`;
      const soloSection = `<section class="pb-solo"><header class="pb-solo-head"><span class="pb-label">Solo projects</span>${soloBadge}</header>${soloRows
        .map((row) => projectGroupHtml(row, reads.get(row.id), loaded))
        .join("")}</section>`;
      return `<section class="pb-portfolio" data-portfolio="${esc(
        key || "unassigned",
      )}"><header class="pb-portfolio-head"><span class="pb-label">${esc(
        label,
      )}</span></header>${programmeSections.join("")}${soloSection}</section>`;
    });
    const body = sections.length
      ? sections.join("")
      : `<div class="pb-empty muted">${esc(
          "No in-flight programme or solo project in the snapshot.",
        )}</div>`;
    return `<div id="portfolio-board" class="portfolio-board">${body}</div>`;
  }

  function runRows(work, card) {
    const runs = list((work || {}).runs)
      .filter((run) => run.card_id === card.id)
      .sort((a, b) => String(b.created_at || "").localeCompare(String(a.created_at || "")));
    const steps = new Map();
    const runIds = new Set(runs.map((run) => run.id));
    list((work || {}).run_steps).forEach((step) => {
      if (!runIds.has(step.run_id)) return;
      const rows = steps.get(step.run_id) || [];
      rows.push(step);
      steps.set(step.run_id, rows);
    });
    return runs.map((run) => {
      const rows = (steps.get(run.id) || []).sort(
        (a, b) =>
          Number(a.position || 0) - Number(b.position || 0) ||
          Number(a.attempt || 0) - Number(b.attempt || 0),
      );
      return {
        ...run,
        steps: rows.length,
        plan: list(run.scenario_keys),
        stepRows: rows,
      };
    });
  }

  // L4's execution record: what actually ran, what the gate said, what "done" means.
  function executionPanel(model, work) {
    const card = model.parent;
    if (!card) return "";
    const runs = runRows(work, card);
    const type = model.types.get(card.card_type_id) || null;
    const dod = type && type.definition ? list(type.definition.acceptance) : [];
    const approvals = list((work || {}).approvals).filter(
      (row) => row.card_id === card.id,
    );
    const spend = cardSpend(model, card);
    const runTable = runs.length
      ? `<div class="e-table-scroll"><table class="e-table"><thead><tr><th>Run</th><th>Status</th><th>Scenario plan</th><th>Attempts (keys)</th><th>Started</th><th>Finished</th></tr></thead><tbody>${runs
          .slice(0, 8)
          .map((run) => {
            const plan = run.plan.length
              ? run.plan.map((key) => `<code>${esc(key)}</code>`).join(" ")
              : `<span class="muted">no plan</span>`;
            const attempts = run.stepRows.length
              ? run.stepRows
                  .map((step) => {
                    const keys = list(step.scenario_keys);
                    const verified = keys.length
                      ? keys.map((key) => `<code>${esc(key)}</code>`).join(" ")
                      : `<span class="muted">verifies nothing</span>`;
                    return `<span class="mono">a${esc(String(step.attempt ?? "?"))}</span> ${verified}`;
                  })
                  .join("<br>")
              : `<span class="muted">no step</span>`;
            return `<tr data-run="${esc(String(run.id || ""))}"><td class="mono">${esc(
              String(run.id || "").slice(-8),
            )}</td><td>${esc(run.status || "—")}</td><td>${plan}</td><td>${attempts}</td><td>${esc(
              shortDate(parse(run.started_at)),
            )}</td><td>${esc(shortDate(parse(run.finished_at)))}</td></tr>`;
          })
          .join("")}</tbody></table></div>${
          runs.length > 8
            ? `<p class="muted">Showing the latest 8 of ${runs.length} runs.</p>`
            : ""
        }`
      : `<p class="muted">No run is recorded on this card.</p>`;
    const gate = approvals.length
      ? approvals
          .map(
            (row) =>
              `<span class="rail-chip ${tone(row.status)}" title="${esc(
                row.kind || "",
              )}"><b>${esc(row.gate || "gate")}</b> ${esc(row.status || "")}${
                Number(row.required_decisions || 1) > 1 ? ` · ${row.required_decisions} decisions` : ""
              }</span>`,
          )
          .join("")
      : `<span class="rail-chip">no approval on this card</span>`;
    const defined = dod.length
      ? `<ul class="exec-dod">${dod.map((line) => `<li>${esc(line)}</li>`).join("")}</ul>`
      : `<p class="muted">This card type carries no Definition of Done.</p>`;
    return `<div class="exec">
      <div class="exec-head"><span class="exec-title">Execution</span><span class="muted">${
        runs.length
          ? `${runs.length} run${runs.length === 1 ? "" : "s"} · latest ${esc(runs[0].status || "—")}`
          : "no run recorded"
      }${spend ? ` · ${esc(spendText(spend.tokens, spend.usd, spend.priced, spend.unpriced))}` : " · no spend"}</span></div>
      ${runTable}
      <div class="delivery-rail"><span class="rail-label">Gate</span><div class="rail-chips">${gate}</div></div>
      <div class="exec-dod-wrap"><span class="rail-label">Definition of Done${
        type ? ` · ${esc(type.code)}` : ""
      }</span>${defined}</div>
    </div>`;
  }

  // L4: the work package's own board. The parent lookup is scoped to the named project's boards, so
  // a card id from another project cannot render here. A childless card is a work package too: its
  // execution is the answer, and the page says there are no child cards. A card carrying a
  // `rework_key` also resolves its register package, rendered before the execution panel.
  function packageModel(work, project, cardId, measure, rework) {
    const ref = projectRef(project);
    const projectId = ref.id;
    const boards = list((work || {}).boards).filter((board) => board.project_id === projectId);
    const boardIds = new Set(boards.map((board) => board.id));
    const cards = list((work || {}).cards).filter((card) => boardIds.has(card.board_id));
    const parent = cards.find((card) => card.id === cardId) || null;
    const children = cards.filter((card) => card.parent_card_id === cardId);
    const lanes = list((work || {}).lists)
      .filter((lane) => boardIds.has(lane.board_id))
      .sort(byPosition);
    const packages = list((rework || {}).packages);
    // #1160: resolve the register package on the key the materialiser writes
    // (`meta.rework_key = package.key`). A rule match alone would render another subject's
    // package (its story, scenarios, INVEST rows and DoD) on this card's page.
    const pkg =
      parent && parent.rework_key
        ? packages.find((row) => row.key === parent.rework_key) || null
        : null;
    return {
      projectId,
      parent,
      children,
      lanes,
      boards,
      laneKinds: laneKind(work),
      types: new Map(list((work || {}).card_types).map((row) => [row.id, row])),
      runs: latestRun(work),
      spend: spendByCard(measure),
      unattributed: tenantSpend(measure),
      rework: pkg,
      // #1191: the card's own §5.8 spec, published in the snapshot exactly as `cards.spec_get`
      // returns it (story, parsed scenarios, INVEST DoR, derived DoD).
      spec: parent ? parent.spec || null : null,
      // The app's own work-package predicate, read from the derived progress map: a card of the
      // delivery type or one a WBS work-package node links. Only such a card states the DoR
      // refusal when it has no spec; a meeting or system card is outside the rule.
      isWorkPackage: Boolean((((work || {}).progress || {}).card || {})[cardId]),
      // #1231: the card's derived progress entry (done, scenarios, specs), rendered in the head.
      progress: (((work || {}).progress || {}).card || {})[cardId] || null,
      wpBase: `#projects/${projectId}/wp`,
      backHref: `#projects/${projectId}`,
    };
  }

  function packageBoard(model, work, architecture) {
    if (!model.parent) {
      return `<div class="kanban kanban-empty muted">This card is not on this project's boards in the published snapshot.</div>`;
    }
    const done = model.children.filter((child) => isDone(child, model.laneKinds)).length;
    // #1231: the card's own delivery measure, derived at card level by `work.progress`.
    const measure =
      model.progress && model.progress.scenarios && model.progress.scenarios.total > 0
        ? ` · ${model.progress.scenarios.evidenced}/${model.progress.scenarios.total} scenarios${
            model.progress.specs && model.progress.specs.total > 0
              ? ` · ${model.progress.specs.authored}/${model.progress.specs.total} specs`
              : ""
          }`
        : "";
    const head = `<div class="kanban-package-head"><a class="gantt-name" href="${esc(model.backHref)}">← ${esc(
      model.parent.name,
    )}</a><span class="muted">work package · ${
      model.children.length ? `${done}/${model.children.length} cards done` : "no child cards"
    }${measure}</span></div>`;
    // The register package is the reason the card exists; it is read before the execution record.
    const rework = reworkPackagePanel(model.rework, list((architecture || {}).standard));
    // #1191: the card's own §5.8 spec — the same four artefacts `cards.spec_get` returns. A
    // work package without one states the refusal instead of showing an empty page.
    const spec = workPackageSpecPanel(model.spec, model.isWorkPackage);
    const execution = executionPanel(model, work);
    const note = model.unattributed
      ? `<p class="muted kanban-note">${esc(
          spendText(
            model.unattributed.tokens,
            model.unattributed.usd,
            model.unattributed.priced,
            model.unattributed.unpriced,
          ),
        )} unattributed to a project.</p>`
      : "";
    if (!model.children.length) {
      return `<div class="kanban-wrap">${head}${rework}${spec}${execution}${note}<div class="kanban-empty muted">No child cards. This work package's execution is above; a child card would appear in its lane here.</div></div>`;
    }
    const lanes = model.lanes.filter((lane) => lane.kind !== "archive");
    const live = model.children.filter((card) => !card.archived_at);
    const columns = lanes.map((lane) => {
      const cards = live.filter((card) => card.list_id === lane.id).sort(byPosition);
      return `<section class="kanban-col" data-lane="${esc(lane.kind)}">
        <header><span>${esc(lane.name)}</span><b>${cards.length}</b></header>
        <div class="kanban-cards">${cardColumn(cards, (card) => packageTile(card, model))}</div>
      </section>`;
    });
    // An archived child renders once, in the Archived column — never also in its old lane.
    const orphan = live.filter((card) => !lanes.some((lane) => lane.id === card.list_id));
    const archived = model.children.filter((card) => card.archived_at);
    if (orphan.length) {
      columns.push(`<section class="kanban-col" data-lane="unknown"><header><span>No lane</span><b>${orphan.length}</b></header><div class="kanban-cards">${cardColumn(
        orphan,
        (card) => packageTile(card, model),
      )}</div></section>`);
    }
    if (archived.length) {
      columns.push(`<section class="kanban-col kanban-archived" data-lane="archived"><header><span>Archived</span><b>${archived.length}</b></header><div class="kanban-cards">${cardColumn(
        archived,
        (card) => packageTile(card, model),
      )}</div></section>`);
    }
    return `<div class="kanban-wrap">${head}${rework}${spec}${execution}${note}<div class="kanban">${columns.join("")}</div></div>`;
  }

  function packageTile(card, model) {
    const spend = model.spend.get(card.id);
    const rework = card.rework_key
      ? `<span class="kanban-rework sev-${esc(
          String(card.severity || "").toLowerCase(),
        )}">${esc(String(card.severity || "—").toUpperCase())} · ${esc(
          card.rule || card.rework_key,
        )}</span>`
      : "";
    return `<article class="kanban-card${isDone(card, model.laneKinds) ? " done" : ""}">
      <a class="kanban-open" href="${esc(model.wpBase)}/${esc(card.id)}">${esc(card.name)}</a>
      <small class="kanban-meta">${esc((model.types.get(card.card_type_id) || {}).code || "—")}${
        model.runs.get(card.id) ? ` · ${esc(model.runs.get(card.id).status)}` : ""
      }</small>
      ${rework}
      <span class="kanban-cost">${
        spend ? esc(spendText(Number(spend.total_tokens), spend.cost_usd, spend.priced_calls, spend.unpriced_calls)) : "no spend"
      }</span>
    </article>`;
  }

  // L4's own §5.8 spec (#1191): the card's story, its parsed Gherkin scenarios, the INVEST
  // Definition of Ready and the derived DoD — the shape `cards.spec_get` returns, published by
  // the snapshot on `work.cards[].spec`. A work package with no spec names the refusal the app
  // would give; a card outside the standard (not a delivery card, no WBS link) says nothing.
  function workPackageSpecPanel(spec, isWorkPackage) {
    if (!spec) {
      if (!isWorkPackage) return "";
      return `<div class="exec spec">
        <div class="exec-head"><span class="exec-title">Work package spec · SPEC_V2 §5.8</span><span class="muted">no spec</span></div>
        <p class="muted">No <span class="mono">work_package_spec</span> is authored for this card. A run start or dispatch is refused with <span class="mono">422 work_package_dor_unmet</span> until its story, Gherkin scenarios and INVEST definition of ready are written.</p>
      </div>`;
    }
    const story = spec.story || {};
    const storyHtml = `<div class="exec-dod-wrap"><span class="rail-label">User story</span><p class="rework-story">As <strong>${esc(
      story.persona || "—",
    )}</strong>, I want ${esc(story.action || "—")}, so that ${esc(story.benefit || "—")}.</p></div>`;
    const scenarioRows = list(spec.scenarios);
    const scenariosHtml = scenarioRows.length
      ? `<div class="exec-dod-wrap"><span class="rail-label">Acceptance scenarios · ${scenarioRows.length}</span><ul class="rework-scenarios">${scenarioRows
          .map(
            (scenario) =>
              `<li><span class="mono">@verify=${esc(scenario.verify || "—")}</span> <span class="mono">${esc(
                scenario.key || "—",
              )}</span> <strong>${esc(scenario.name || "—")}</strong>${["given", "when", "then"]
                .map((type) => {
                  const steps = list(scenario[type]);
                  return steps.length
                    ? `<div class="rework-step"><span class="rail-label">${type}</span>${steps
                        .map((step) => esc(step))
                        .join(" · ")}</div>`
                    : "";
                })
                .join("")}</li>`,
          )
          .join("")}</ul></div>`
      : "";
    const order = ["independent", "negotiable", "valuable", "estimable", "small", "testable"];
    const dor = spec.dor && typeof spec.dor === "object" ? spec.dor : {};
    const readinessRows = order
      .filter((criterion) => dor[criterion])
      .map((criterion) => ({ criterion, ...(dor[criterion] || {}) }));
    const readinessHtml = readinessRows.length
      ? `<div class="exec-dod-wrap"><span class="rail-label">Definition of Ready · INVEST</span><table class="matrix"><thead><tr><th>Criterion</th><th>Evidence</th><th>Met</th></tr></thead><tbody>${readinessRows
          .map(
            (row) =>
              `<tr><td>${esc(row.criterion)}</td><td>${esc(row.evidence || "—")}</td><td>${
                row.met ? "met" : "open"
              }</td></tr>`,
          )
          .join("")}</tbody></table></div>`
      : "";
    const dodRows = list(spec.dod);
    const verified = dodRows.filter((row) => row && row.verified).length;
    const dodHtml = dodRows.length
      ? `<div class="exec-dod-wrap"><span class="rail-label">Definition of Done · per scenario</span><table class="matrix"><thead><tr><th>Scenario</th><th>Evidence</th><th>Met</th></tr></thead><tbody>${dodRows
          .map(
            (row) =>
              `<tr><td class="mono">${esc(row.scenario || "—")}</td><td>${
                row.verified
                  ? `${list(row.evidence).length} approved evidence object${
                      list(row.evidence).length === 1 ? "" : "s"
                    }`
                  : "no approved card_done evidence"
              }</td><td>${row.verified ? "verified" : "open"}</td></tr>`,
          )
          .join("")}</tbody></table></div>`
      : "";
    return `<div class="exec spec">
      <div class="exec-head"><span class="exec-title">Work package spec · SPEC_V2 §5.8</span><span class="muted">${verified}/${
        dodRows.length
      } scenarios verified${spec.version != null ? ` · v${esc(String(spec.version))}` : ""}</span></div>
      ${storyHtml}${scenariosHtml}${readinessHtml}${dodHtml}
    </div>`;
  }

  // L4's register panel: why the card exists, what it must prove, and the exact acceptance command.
  // Evidence is the finding's own location (`path:line`); absence is named, never fabricated.
  function reworkPackagePanel(pkg, standard) {
    if (!pkg) return "";
    const dod = list(pkg.dod);
    const met = dod.filter((row) => row && row.met).length;
    const subjects = list(pkg.subjects)
      .map((subject) => {
        const facts = [
          subject.severity ? String(subject.severity).toUpperCase() : "",
          subject.disposition || "",
          subject.owner ? `owner ${subject.owner}` : "",
          subject.expires ? `expires ${day(parse(subject.expires))}` : "",
          subject.reason || "",
        ]
          .filter(Boolean)
          .join(" · ");
        const evidence = evidenceText(subject.evidence);
        return `<li class="rework-subject"><span class="mono">${esc(
          subject.subject || "—",
        )}</span>${subject.detail ? ` <span>${esc(subject.detail)}</span>` : ""}${
          facts ? `<small class="muted">${esc(facts)}</small>` : ""
        }${evidence ? `<code class="rework-evidence">${esc(evidence)}</code>` : ""}</li>`;
      })
      .join("");
    const dodHtml = dod.length
      ? `<ul class="exec-dod">${dod
          .map(
            (row) =>
              `<li class="${row && row.met ? "met" : "open"}">${
                row && row.met ? "met" : "open"
              } · ${esc(row ? row.item : "—")}${
                row && row.evidence ? ` <small class="muted">${esc(row.evidence)}</small>` : ""
              }</li>`,
          )
          .join("")}</ul>`
      : `<p class="muted">This package carries no Definition of Done item.</p>`;
    const facts = [
      chip("Standard", [pkg.standard, pkg.spec].filter(Boolean).join(" · ") || "—"),
      chip("Rule", pkg.rule || "—"),
      chip("Severity", String(pkg.severity || "—").toUpperCase()),
      pkg.artefact ? chip("Artefact", pkg.artefact) : "",
      pkg.scope ? chip("Scope", pkg.scope) : "",
      pkg.apply_to ? chip("Applies to", pkg.apply_to) : "",
      list(pkg.depends_on).length ? chip("Depends on", list(pkg.depends_on).join(", ")) : "",
      pkg.owner_project ? chip("Owner", pkg.owner_project) : "",
    ]
      .filter(Boolean)
      .join("");
    // The package's artefact named by the standard (#1106): a diagram key draws its type card;
    // any other key says honestly that it produces no diagram artefact.
    const DG = window.CONVEYOR_DIAGRAM || null;
    const diagramCard = DG ? DG.packageCard(standard, pkg.artefact) : "";
    const evidence = evidenceText(pkg.evidence);
    const baseline = pkg.baseline
      ? `<div class="exec-dod-wrap"><span class="rail-label">Baseline</span><code class="rework-evidence">${esc(
          evidenceText(pkg.baseline),
        )}</code></div>`
      : "";
    // #1098: the package carries the four §5.8 delivery artefacts — the story, the Gherkin
    // scenarios with their @verify keys, the six INVEST rows and one DoD row per scenario — the
    // same contract a delivery card carries. A package published before the projection landed
    // renders none of them and says nothing rather than inventing a row.
    const story = pkg.story && (pkg.story.persona || pkg.story.action || pkg.story.benefit)
      ? `<div class="exec-dod-wrap"><span class="rail-label">User story</span><p class="rework-story">As <strong>${esc(
          pkg.story.persona || "—",
        )}</strong>, I want ${esc(pkg.story.action || "—")}, so that ${esc(
          pkg.story.benefit || "—",
        )}.</p></div>`
      : "";
    const scenarioRows = list(pkg.scenarios);
    const scenariosHtml = scenarioRows.length
      ? `<div class="exec-dod-wrap"><span class="rail-label">Acceptance scenarios · ${scenarioRows.length}</span><ul class="rework-scenarios">${scenarioRows
          .map(
            (scenario) =>
              `<li><span class="mono">@verify=${esc(
                scenario.key || "—",
              )}</span> <strong>${esc(scenario.name || "—")}</strong>${[
                "given",
                "when",
                "then",
              ]
                .map((type) => {
                  const steps = list(scenario[type]);
                  return steps.length
                    ? `<div class="rework-step"><span class="rail-label">${type}</span>${steps
                        .map((step) => esc(step))
                        .join(" · ")}</div>`
                    : "";
                })
                .join("")}</li>`,
          )
          .join("")}</ul></div>`
      : "";
    const readiness = list(pkg.definition_of_ready);
    const readinessHtml = readiness.length
      ? `<div class="exec-dod-wrap"><span class="rail-label">Definition of Ready · INVEST</span><table class="matrix"><thead><tr><th>Criterion</th><th>Evidence</th><th>Met</th></tr></thead><tbody>${readiness
          .map(
            (row) =>
              `<tr><td>${esc(row.criterion || "—")}</td><td>${esc(
                row.evidence || "—",
              )}</td><td>${row.met ? "met" : "open"}</td></tr>`,
          )
          .join("")}</tbody></table></div>`
      : "";
    const contractDone = list(pkg.definition_of_done);
    const contractDoneHtml = contractDone.length
      ? `<div class="exec-dod-wrap"><span class="rail-label">Definition of Done · per scenario</span><table class="matrix"><thead><tr><th>Scenario</th><th>Evidence</th><th>Met</th></tr></thead><tbody>${contractDone
          .map(
            (row) =>
              `<tr><td class="mono">${esc(row.scenario || "—")}</td><td>${esc(
                row.evidence || "—",
              )}</td><td>${row.met ? "met" : "open"}</td></tr>`,
          )
          .join("")}</tbody></table></div>`
      : "";
    return `<div class="exec rework-package">
      <div class="exec-head"><span class="exec-title">Rework package</span><span class="muted">${esc(
        pkg.title || pkg.key || "",
      )} · ${met}/${dod.length} DoD met</span></div>
      <div class="delivery-rail"><span class="rail-label">Finding</span><div class="rail-chips">${facts}</div></div>
      ${diagramCard ? `<div class="exec-dod-wrap">${diagramCard}</div>` : ""}
      ${baseline}${story}${scenariosHtml}${readinessHtml}${contractDoneHtml}
      <div class="exec-dod-wrap"><span class="rail-label">Subjects${
        list(pkg.subjects).length ? ` · ${list(pkg.subjects).length}` : ""
      }</span>${
        subjects
          ? `<ul class="rework-subjects">${subjects}</ul>`
          : `<p class="muted">No subject is published on this package.</p>`
      }</div>
      <div class="exec-dod-wrap"><span class="rail-label">Definition of Done</span>${dodHtml}</div>
      <div class="exec-dod-wrap"><span class="rail-label">Acceptance command</span><code class="rework-command">${esc(
        pkg.acceptance_command || "—",
      )}</code></div>
      <div class="exec-dod-wrap"><span class="rail-label">Evidence</span>${
        evidence
          ? `<code class="rework-evidence">${esc(evidence)}</code>`
          : `<p class="muted">No evidence reference is published.</p>`
      }</div>
    </div>`;
  }

  // L3's governance record: the project's own template, plan and TOGAF rows. Absent rows are named.
  function projectGovernance(project, msp, architecture, work) {
    if (!project) return "";
    const meta = project.meta || {};
    const contracts = list((architecture || {}).contracts).filter(
      (row) => row.project_id === project.id,
    );
    const reviews = list((architecture || {}).compliance_reviews || (architecture || {}).reviews).filter(
      (row) => row.project_id === project.id,
    );
    const wbs = list((msp || {}).wbs_nodes).filter((row) => row.project_id === project.id);
    const registers = list((msp || {}).register_items).filter((row) => row.project_id === project.id);
    const baselines = list((msp || {}).project_baselines).filter((row) => row.project_id === project.id);
    const approvals = list((work || {}).approvals).filter((row) => row.project_id === project.id);
    const chips = [
      chip("Type", project.project_type_code || meta.track || "—"),
      chip("Tranche", meta.tranche == null ? "—" : `T${meta.tranche}`),
      chip("Measured", meta.measured_status || "—"),
      project.phase_code ? chip("ADM phase", project.phase_code) : "",
      ...contracts.map((row) =>
        chip(
          "Contract",
          `${row.kind || "contract"} · ${row.phase_code || "—"} · ${row.status || "—"}`,
          row.status,
        ),
      ),
      ...reviews.map((row) =>
        chip("Compliance", `${row.level || "—"} · ${row.outcome || "—"}`, row.level),
      ),
      wbs.length ? chip("WBS", `${wbs.length} nodes`) : "",
      registers.length ? chip("Registers", `${registers.length} items`) : "",
      baselines.length ? chip("Baselines", `${baselines.length}`) : "",
      approvals.length ? chip("Gates", `${approvals.length}`) : "",
    ]
      .filter(Boolean)
      .join("");
    const declared = list(meta.expected_outputs);
    const closure = list(meta.closure_outputs);
    const missing = [];
    if (!contracts.length) missing.push("no architecture contract");
    if (!wbs.length) missing.push("no WBS row");
    if (!registers.length) missing.push("no register row");
    if (!baselines.length) missing.push("no baseline row");
    return `<div class="delivery-gov">
      <div class="delivery-rail"><span class="rail-label">Project record · TOGAF · PMP</span><div class="rail-chips">${chips}</div></div>
      <div class="delivery-rail"><span class="rail-label">Declared artefacts</span><div class="rail-chips">${
        declared.length
          ? chip("expected", `${declared.length}: ${declared.join(", ")}`)
          : `<span class="rail-chip">none declared</span>`
      }${closure.length ? chip("closure", closure.join(", ")) : ""}${
        missing.length ? `<span class="rail-chip">${esc(missing.join(" · "))}</span>` : ""
      }</div></div>
    </div>`;
  }

  // The generated standards record. Every MSP/TOGAF/SAFe/PMP artefact is a row with a status and
  // a published page; an absent or partial artefact names the package that must close. The rail
  // never invents an artefact: no record means "not published", not an empty set of green chips.
  // L2's roll-up: every project's own artefact record, worst first. The programme rail lists the
  // programme's artefacts; this answers "which projects carry the missing work" without opening
  // each project. The count includes the project's phase, architecture-artefact and card pages.
  function projectArtefactRollup(standards, projects) {
    const artefacts = list(standards && standards.artefacts);
    if (!artefacts.length) return "";
    const rows = list(projects)
      .map((project) => {
        const mine = artefacts.filter(
          (artefact) => (artefact.subject || {}).project_key === project.key,
        );
        return {
          project,
          total: mine.length,
          evidenced: mine.filter((artefact) => artefact.status === "evidenced").length,
          absent: mine.filter((artefact) => artefact.status === "absent").length,
        };
      })
      .filter((row) => row.total > 0)
      .sort(
        (left, right) =>
          right.absent - left.absent || String(left.project.key).localeCompare(String(right.project.key)),
      );
    if (!rows.length) return "";
    const shown = rows.slice(0, 12).map(
      (row) =>
        `<a class="rail-chip std-chip" href="#projects/${esc(row.project.id)}"><b>${esc(
          row.project.key,
        )}</b> ${row.evidenced}/${row.total} evidenced · ${row.absent} absent</a>`,
    );
    // #1522: the remainder is a project-filtered destination, never a dead count. The standards
    // destination accepts the remaining projects' keys as its fifth route segment (#1522), so the
    // chip's "+N projects" and the rows it opens are the same set.
    if (rows.length > 12) {
      const remaining = rows.slice(12);
      const keys = remaining.map((row) => row.project.key).filter(Boolean);
      const href = keys.length
        ? `#standards/${["all", "all", "all", "all", encodeURIComponent(keys.join(","))].join("/")}`
        : "#standards";
      shown.push(
        `<a class="rail-chip" href="${href}">+${rows.length - 12} projects · filtered artefact record</a>`,
      );
    }
    return `<div class="delivery-rail std-rail"><span class="rail-label">Project artefact record</span><div class="rail-chips">${shown.join(
      "",
    )}</div></div>`;
  }

  // The record's provenance — standard version, scope, generation, age and the stale judgement —
  // is one computation shared by the summary rail and the #standards destination (#1167), so the
  // two can never disagree about whether what the reader sees is current. The record is a
  // committed artefact served beside a live snapshot; a record that predates the snapshot it is
  // served in, or that was generated under another standard version, is red — never silently
  // green (#997). #1022 P3: the served record's age is on the rail; past the publication
  // interval it is red — a stale count is never passed off as current.
  function standardsStamp(standards) {
    const summary = (standards && standards.summary) || {};
    const output = window.CONVEYOR_OUTPUT_STANDARD || {};
    const snapshot = window.CONVEYOR_SNAPSHOT || {};
    const recordVersion = summary.standard_version;
    const versionMismatch =
      recordVersion != null && output.version != null && String(recordVersion) !== String(output.version);
    const recordAt = Date.parse((standards && standards.generated_at) || "");
    const snapshotAt = Date.parse(snapshot.generated_at || "");
    const stale = Number.isFinite(recordAt) && Number.isFinite(snapshotAt) && recordAt < snapshotAt;
    const RECORD_INTERVAL_MINUTES = 30;
    const recordAgeMinutes = Number.isFinite(recordAt)
      ? Math.max(0, Math.floor((Date.now() - recordAt) / 60000))
      : null;
    const ageStale = recordAgeMinutes != null && recordAgeMinutes > RECORD_INTERVAL_MINUTES;
    const ageText =
      recordAgeMinutes == null
        ? ""
        : recordAgeMinutes < 1
          ? "under a minute"
          : recordAgeMinutes < 60
            ? `${recordAgeMinutes} min`
            : `${Math.floor(recordAgeMinutes / 60)} h`;
    const stampParts = [
      recordVersion != null ? `v${recordVersion}` : "",
      summary.scope_through_tranche != null ? `scope 0–${summary.scope_through_tranche}` : "",
      Number.isFinite(recordAt) ? `record ${String(standards.generated_at).slice(0, 10)}` : "",
      ageText ? `age ${ageText}` : "",
      // The sha is the tree that generated the pack. A squash merge rewrites the commit, so
      // calling it "main" would name a sha main never carried (#997 review).
      standards.git_sha ? `tree ${String(standards.git_sha).slice(0, 12)}` : "",
    ].filter(Boolean);
    if (!stampParts.length) return "";
    return `<span class="std-stamp${versionMismatch || stale || ageStale ? " stale" : ""}" title="${
      versionMismatch
        ? `the record is v${recordVersion}, the code is v${output.version}`
        : stale
          ? "the record was generated before the snapshot it is served in"
          : ageStale
            ? `the record is ${ageText} old; the publication interval is ${RECORD_INTERVAL_MINUTES} minutes`
            : "the record's standard version, scope and generation"
    }">${esc(stampParts.join(" · "))}${versionMismatch || stale || ageStale ? " · stale" : ""}</span>`;
  }

  function standardsSummary(standards) {
    const artefacts = list(standards && standards.artefacts);
    if (!artefacts.length) {
      return `<div class="delivery-rail std-rail"><span class="rail-label">Standards artefacts</span><div class="rail-chips"><span class="rail-chip">the standards record is not published</span></div></div>`;
    }
    // Required is the gate; optional is visible work. A pre-v4 record has no due_state: every
    // row was due and `mandatory` is the only split it carries, so the fallbacks keep the page
    // truthful during the rollout instead of painting 0/0.
    const isDue = (artefact) =>
      artefact.due_state ? artefact.due_state === "due" : true;
    const isRequired = (artefact) => artefact.mandatory !== false;
    const stat = (rows) => ({
      total: rows.length,
      evidenced: rows.filter((artefact) => artefact.status === "evidenced").length,
      partial: rows.filter((artefact) => artefact.status === "partial").length,
      absent: rows.filter((artefact) => artefact.status === "absent").length,
    });
    // #1214 P1: every count on this rail is a destination, or it is an aggregate the reader
    // cannot audit. The route's segments are the destination's own (`v2.js` `standardsPage`):
    // standard / status / due / class, each `all` when the chip does not filter it, so the
    // destination's "Showing N" is exactly the rows the chip counted.
    const href = (standard, status, dueState, mandatory) =>
      `#standards/${[standard, status, dueState, mandatory]
        .map((part) => encodeURIComponent(part || "all"))
        .join("/")}`;
    const due = artefacts.filter(isDue);
    const required = due.filter(isRequired);
    const optional = due.filter((artefact) => !isRequired(artefact));
    const all = stat(required);
    const optionalAbsent = stat(optional).absent;
    const scheduled = artefacts.filter((artefact) => artefact.due_state === "scheduled").length;
    const lead = `<a class="rail-chip std-chip" href="${href("", "", "due", "required")}"><b>Required</b> ${all.evidenced}/${all.total} evidenced · ${all.partial} partial · ${all.absent} absent</a>`;
    const optionalChip = optional.length
      ? `<a class="rail-chip" href="${href("", "", "due", "optional")}"><b>Optional</b> ${optionalAbsent} absent · ${optional.length} due</a>`
      : "";
    const scheduledChip = scheduled
      ? `<a class="rail-chip" href="${href("", "", "scheduled", "")}"><b>Scheduled</b> ${scheduled} not due</a>`
      : "";
    const chips = [...new Set(artefacts.map((artefact) => artefact.standard))]
      .sort()
      .map((standard) => {
        const row = stat(
          required.filter((artefact) => artefact.standard === standard),
        );
        return `<a class="rail-chip std-chip" href="${href(standard, "", "due", "required")}"><b>${esc(standard)}</b> ${row.evidenced}/${row.total} required evidenced · ${row.partial} partial · ${row.absent} absent</a>`;
      })
      .join("");
    const stamp = standardsStamp(standards);
    return `<div class="delivery-rail std-rail"><span class="rail-label">Standards artefacts · <a href="#standards">full record</a> · <a href="docs/standards/index.html">index</a>${stamp}</span><div class="rail-chips">${lead}${optionalChip}${scheduledChip}${chips}</div></div>`;
  }

  function artefactRail(standards, options = {}) {
    const artefacts = list(standards && standards.artefacts);
    if (!artefacts.length) {
      return `<div class="delivery-rail std-rail"><span class="rail-label">Standards artefacts</span><div class="rail-chips"><span class="rail-chip">the standards record is not published</span></div></div>`;
    }
    const rows = artefacts
      .filter((artefact) => {
        const subject = artefact.subject || {};
        if (options.cardId && subject.id === options.cardId) return true;
        if (options.projectKey && subject.project_key === options.projectKey) return true;
        if (
          options.programmeId &&
          subject.programme_id === options.programmeId &&
          ["programme", "capability", "tranche", "benefit"].includes(artefact.subject_kind)
        ) {
          return true;
        }
        return false;
      })
      .sort((left, right) => {
        const rank = { absent: 0, partial: 1, evidenced: 2 };
        return (
          (rank[left.status] ?? 3) - (rank[right.status] ?? 3) ||
          String(left.standard).localeCompare(String(right.standard)) ||
          String(left.category).localeCompare(String(right.category))
        );
      });
    if (!rows.length) {
      return `<div class="delivery-rail std-rail"><span class="rail-label">Standards artefacts</span><div class="rail-chips"><span class="rail-chip">no standards artefact applies to this subject</span></div></div>`;
    }
    const groups = new Map();
    rows.forEach((artefact) => {
      const bucket = groups.get(artefact.standard) || [];
      bucket.push(artefact);
      groups.set(artefact.standard, bucket);
    });
    const body = [...groups.keys()]
      .sort()
      .map((standard) => {
        const items = groups
          .get(standard)
          .map((artefact) => {
            const missing = list(artefact.sections)
              .filter((section) => section && section.status !== "evidenced")
              .map((section) => section.heading)
              .filter(Boolean);
            const missingText = missing.length
              ? `<small class="std-missing">missing: ${esc(
                  missing.slice(0, 6).join(", "),
                )}${missing.length > 6 ? ` +${missing.length - 6}` : ""}</small>`
              : "";
            return `<li><a class="std-link ${esc(artefact.status)}" href="docs/standards/${esc(
              artefact.id,
            )}.html">${esc(artefact.category)} · ${esc((artefact.subject || {}).title || "—")}</a><span class="std-state">${esc(
              artefact.status,
            )}</span>${
              artefact.status === "evidenced"
                ? ""
                : `<code class="std-package">${esc(artefact.package_key || "no package")}</code>`
            }${missingText}</li>`;
          })
          .join("");
        return `<div class="std-group"><span class="std-standard">${esc(standard)}</span><ul class="std-links">${items}</ul></div>`;
      })
      .join("");
    const counts = rows.reduce(
      (acc, artefact) => {
        acc[artefact.status] = (acc[artefact.status] || 0) + 1;
        return acc;
      },
      {},
    );
    return `<div class="delivery-rail std-rail"><span class="rail-label">Standards artefacts · ${
      rows.length
    } · ${counts.evidenced || 0} evidenced · ${counts.partial || 0} partial · ${
      counts.absent || 0
    } absent</span><div class="std-groups">${body}</div></div>`;
  }

  /* ------------------------------------------------------------ delivery unit
     SPEC_V2 §10.5.9 (#782 P2): one unit's real evidence, read from the snapshot's `delivery`
     section — the charter, the immutable steps, the three development gates and the closure.
     Every value is the row's own; a unit with no issue reference or no closure says
     "not recorded" rather than rendering a guess. The route id is user input, matched against
     the rows, never used as a selector. */
  function unitRepo(unit) {
    return typeof unit.repo === "string" && /^[^/\s]+\/[^/\s]+$/.test(unit.repo)
      ? unit.repo
      : null;
  }

  function unitIssueUrl(unit) {
    const ref = typeof unit.issue_ref === "string" ? unit.issue_ref : "";
    const hash = ref.lastIndexOf("#");
    const number = hash >= 0 ? ref.slice(hash + 1) : "";
    const repo = unitRepo(unit);
    return repo && /^\d+$/.test(number) ? `https://github.com/${repo}/issues/${number}` : null;
  }

  function unitClosure(closure, repo) {
    if (!closure || typeof closure !== "object") {
      return `<div class="empty">Closure: not recorded.</div>`;
    }
    const cell = (value) => (value == null || value === "" ? "—" : esc(value));
    const pr = closure.pr_url
      ? `<a href="${esc(closure.pr_url)}">${esc(closure.pr_url)}</a>`
      : "—";
    const ciHref =
      repo && closure.ci_run_id ? `https://github.com/${repo}/actions/runs/${closure.ci_run_id}` : null;
    const ci = ciHref
      ? `<a class="mono" href="${esc(ciHref)}">${esc(closure.ci_run_id)}</a>`
      : cell(closure.ci_run_id);
    return `<table class="matrix"><thead><tr><th>PR</th><th>CI</th><th>Merge</th><th>Digest</th><th>Live check</th><th>Reviewer</th></tr></thead><tbody><tr>
      <td>${pr}</td>
      <td>${ci} ${cell(closure.ci_verdict)}</td>
      <td class="mono">${cell(closure.merge_sha)}</td>
      <td class="mono">${cell(closure.deployed_digest)}</td>
      <td>${closure.live_check ? esc(JSON.stringify(closure.live_check)) : "—"}</td>
      <td>${cell(closure.reviewer)}</td></tr></tbody></table>`;
  }

  function unitDetail(data, issue) {
    const units = list(data && data.delivery && data.delivery.units);
    const wanted = String(issue == null ? "" : issue).trim();
    const unit = units.find((row) => {
      const ref = typeof row.issue_ref === "string" ? row.issue_ref : "";
      return ref !== "" && (ref === wanted || ref.endsWith("#" + wanted));
    });
    if (!unit) {
      return `<div class="page"><h2>Delivery unit</h2><div class="empty">Delivery unit: not recorded for <span class="mono">${esc(wanted || "—")}</span>. The snapshot carries ${units.length} unit${units.length === 1 ? "" : "s"}.</div></div>`;
    }
    const steps = list(unit.steps)
      .map((step) => {
        const evidence = step.evidence && typeof step.evidence === "object" ? step.evidence : {};
        const links = [];
        if (evidence.pr_url) links.push(`<a href="${esc(evidence.pr_url)}">PR</a>`);
        if (evidence.ci_run_id)
          links.push(`<span class="mono">CI ${esc(evidence.ci_run_id)}</span>`);
        if (evidence.merge_sha) links.push(`<span class="mono">${esc(evidence.merge_sha)}</span>`);
        return `<tr><td class="mono">${esc(step.step)}</td><td>${day(parse(step.recorded_at))}</td><td>${links.join(" ") || "—"}</td></tr>`;
      })
      .join("");
    const gates = list(unit.gates)
      .map(
        (gate) =>
          `<tr><td class="mono">${esc(gate.gate)}</td><td>${esc(gate.status)}</td><td>${day(parse(gate.decided_at))}</td></tr>`,
      )
      .join("");
    const url = unitIssueUrl(unit);
    const ref = typeof unit.issue_ref === "string" ? unit.issue_ref : "not recorded";
    const title = url ? `<a href="${esc(url)}" class="mono">${esc(ref)}</a>` : esc(ref);
    return `<div class="page"><h2>Delivery unit ${title}</h2>
      <div class="row"><span class="mono">${esc(unit.repo)}</span><span class="mono">${esc(unit.lane)}</span><span>${esc(unit.status)}</span></div>
      <h3>Steps</h3>${steps ? `<table class="matrix"><thead><tr><th>Step</th><th>Recorded</th><th>Evidence</th></tr></thead><tbody>${steps}</tbody></table>` : `<div class="empty">No steps recorded.</div>`}
      <h3>Gates</h3>${gates ? `<table class="matrix"><thead><tr><th>Gate</th><th>Status</th><th>Decided</th></tr></thead><tbody>${gates}</tbody></table>` : `<div class="empty">No gates recorded.</div>`}
      <h3>Closure</h3>${unitClosure(unit.closure, unitRepo(unit))}</div>`;
  }

  // #2043: the honest assessment. Every tile names its source; a source that is absent is
  // NOT MEASURED with the reason, never 0. `now` is injectable so the fixture check can pin
  // the staleness arithmetic.
  function assessmentPanel(data, now) {
    const at = Number.isFinite(now) ? now : Date.now();
    if (!data || data.schema !== "design-pack-assessment/v1") {
      return `<div class="assessment assessment-empty"><strong>NOT MEASURED</strong><p>The published assessment is not loaded. The page will not substitute zero for a fact it cannot read.</p></div>`;
    }
    const tiers = data.tiers || {};
    const clocks = data.clocks || {};
    const plan = data.plan || {};
    const count = (tier) => {
      if (!tier || tier.state === "not_measured") return "NOT MEASURED";
      return tier.count == null ? "NOT MEASURED" : String(tier.count);
    };
    const note = (tier) =>
      tier && tier.state === "not_measured" ? tier.reason || "the source is absent" : "";
    const merged = tiers.merged || {};
    const verified = tiers.verified || {};
    const active = tiers.active || {};
    const claimed = tiers.claimed_only || {};
    const blocked = tiers.blocked || {};
    const documented = tiers.documented_only || {};
    const openTotal =
      active.state !== "not_measured" &&
      claimed.state !== "not_measured" &&
      blocked.state !== "not_measured"
        ? Number(active.count || 0) + Number(claimed.count || 0) + Number(blocked.count || 0)
        : null;
    const tiles = [
      ["verified", "Verified / live", count(verified), note(verified), verified.state === "not_measured"],
      [
        "merged",
        "Merged (linked PR)",
        count(merged),
        merged.state === "not_measured"
          ? merged.reason
          : `${merged.unproven == null ? "?" : merged.unproven} closed units have no linked PR; ${merged.total == null ? "?" : merged.total} closed units total; ${merged.sampled == null ? "?" : merged.sampled} sampled`,
        merged.state === "not_measured",
      ],
      [
        "active",
        "Active",
        count(active),
        openTotal == null ? "" : `open units with a PR or no claim; ${openTotal} open units in all`,
        active.state === "not_measured",
      ],
      ["claimed", "Claimed only", count(claimed), "a claim branch, no open PR", claimed.state === "not_measured"],
      ["blocked", "Blocked", count(blocked), "an open unit labelled blocked", blocked.state === "not_measured"],
      [
        "documented",
        "Documented only",
        count(documented),
        "chartered projects with no observed card/run and no linked unit",
        documented.state === "not_measured",
      ],
    ];
    const tilesHtml = tiles
      .map(
        ([id, label, value, why, bad]) =>
          `<div class="assess-tile${bad ? " not-measured" : ""}" data-tier="${esc(id)}"><span class="assess-label">${esc(label)}</span><strong class="assess-value">${esc(value)}</strong>${why ? `<small>${esc(why)}</small>` : ""}</div>`,
      )
      .join("");
    // #2065/#2473: the verdict comes before the tiles. One sentence states what is proven,
    // what is unproven and what the record cannot measure. The plan is the kanban model:
    // effort, the longest dependency chain and the widest parallel layer; dates are not used.
    const kanban = plan.kanban || {};
    const kEffort = kanban.effort || {};
    const kSequence = kanban.sequence || {};
    const kParallel = kanban.parallel || {};
    const kanbanMeasured =
      kanban.state === "measured" &&
      kEffort.state === "measured" &&
      kSequence.state === "measured" &&
      kSequence.chain_length != null &&
      kParallel.state === "measured" &&
      kParallel.width != null;
    const kanbanReason =
      kanban.reason ||
      kEffort.reason ||
      kSequence.reason ||
      kParallel.reason ||
      "the record carries no kanban plan block";
    const bit = (tier, label, missing) => {
      if (!tier || tier.state === "not_measured" || tier.count == null) return missing;
      return `${Number(tier.count)} ${label}`;
    };
    const verdictBits = [];
    if (merged.total != null) verdictBits.push(`${Number(merged.total)} closed unit issues`);
    if (merged.state !== "not_measured" && merged.count != null) {
      verdictBits.push(
        `${Number(merged.count)} of ${merged.sampled == null ? "?" : Number(merged.sampled)} sampled link a merged PR`,
      );
    }
    if (merged.unproven != null) verdictBits.push(`${Number(merged.unproven)} unproven`);
    verdictBits.push(
      verified.state === "not_measured"
        ? `0 verified (NOT MEASURED: ${verified.reason || "the record carries no closure rows"})`
        : `${Number(verified.count || 0)} verified`,
    );
    const planVerdict = kanbanMeasured
      ? `Plan model (kanban): ${Number(kEffort.sized)} of ${Number(
          kEffort.nodes,
        )} WBS nodes sized (${Number(kEffort.points)} pts) · longest dependency chain ${Number(
          kSequence.chain_length,
        )} · widest parallel layer ${Number(kParallel.width)}; dates not used.`
      : `Plan model (kanban) NOT MEASURED: ${kanbanReason}.`;
    const openBits = [
      bit(active, "active", "active NOT MEASURED"),
      bit(claimed, "claimed", "claimed NOT MEASURED"),
      bit(blocked, "blocked", "blocked NOT MEASURED"),
      bit(documented, "documented", "documented NOT MEASURED"),
    ];
    const verdict = `<div class="assess-verdict"><strong>${esc(
      verdictBits.join(" · "),
    )}.</strong><span>${esc(planVerdict)}</span><small>Open work: ${esc(
      openBits.join(" · "),
    )}</small></div>`;
    const flags = list(data.flags)
      .map(
        (flag) =>
          `<li class="assess-flag ${esc(flag.tone || "info")}"><strong>${esc(flag.label || flag.id)}</strong><span>${esc(flag.value || "")}</span><small>${esc(flag.source || "")}</small></li>`,
      )
      .join("");
    const controlAt = parse(clocks.control && clocks.control.measured_at);
    const snapshotAt = parse(clocks.snapshot && clocks.snapshot.generated_at);
    const controlAge = controlAt == null ? null : Math.max(0, Math.round((at - controlAt) / 1000));
    const snapshotAge = snapshotAt == null ? null : Math.max(0, Math.round((at - snapshotAt) / 1000));
    const staleAfter = Number((clocks.control || {}).stale_after_seconds);
    const controlStale = controlAge != null && Number.isFinite(staleAfter) && controlAge > staleAfter;
    const snapshotStale = snapshotAge != null && snapshotAge > 86400;
    const ageText = (seconds) =>
      seconds == null
        ? "not recorded"
        : seconds >= 86400
          ? `${Math.floor(seconds / 86400)} d`
          : seconds >= 3600
            ? `${Math.floor(seconds / 3600)} h`
            : `${Math.floor(seconds / 60)} m`;
    const provenance = `<div class="assess-provenance${controlStale ? " bad" : snapshotStale ? " warn" : ""}"><span><strong>Assessment</strong> ${esc(data.generated_at || "not recorded")}</span><span><strong>Pack</strong> ${esc((clocks.snapshot || {}).generated_at || "not recorded")} · ${esc(ageText(snapshotAge))}${snapshotStale ? " · STALE" : ""}</span><span><strong>Control</strong> ${esc((clocks.control || {}).measured_at || "not recorded")} · ${esc(ageText(controlAge))}${controlStale ? " · STALE" : ""}</span><span><strong>GitHub</strong> ${esc((data.sources || {}).github || "not measured")}</span></div>`;
    const planHtml = `<div class="assess-plan info"><strong>Plan model (kanban)</strong><span>${esc(
      kanban.note ||
        "kanban: work is done when it is done — effort, sequencing and parallel width are the plan; dates are not required",
    )} · ${esc(
      String(plan.planned_rows == null ? "?" : plan.planned_rows),
    )} planned row(s); ${esc(
      String(plan.schedule_baseline_rows == null ? "?" : plan.schedule_baseline_rows),
    )} schedule baseline(s), ${esc(
      String(plan.dated_baselines == null ? "?" : plan.dated_baselines),
    )} dated — secondary information only.</span></div>`;
    const units = list(data.units);
    const unitRows = units
      .map((unit) => {
        const link = list(unit.evidence)[0];
        const name = unit.number == null ? unit.title : `#${unit.number}`;
        const label = link
          ? `<a href="${esc(link)}">${esc(name)}</a>`
          : `<span>${esc(name)}</span>`;
        const prs = list(unit.prs)
          .map((pr) =>
            pr.url
              ? `<a class="mono" href="${esc(pr.url)}">#${esc(String(pr.number))}</a>`
              : `#${esc(String(pr.number))}`,
          )
          .join(" ");
        return `<tr><td>${label}<small>${esc(unit.title || "")}</small></td><td><span class="assess-tier ${esc(unit.tier || "")}">${esc(unit.tier || "unknown")}</span></td><td>${esc(unit.state || "")}</td><td>${esc(day(parse(unit.closed_at)))}</td><td>${prs || "—"}</td></tr>`;
      })
      .join("");
    const unitsHtml = units.length
      ? `<details class="assess-units"><summary>Unit evidence · ${units.length} sampled rows</summary><div class="e-table-scroll"><table class="e-table"><thead><tr><th>Unit</th><th>Tier</th><th>State</th><th>Closed</th><th>Linked PR</th></tr></thead><tbody>${unitRows}</tbody></table></div></details>`
      : "";
    return `<div class="assessment">${verdict}<div class="assess-tiles">${tilesHtml}</div>${flags ? `<ul class="assess-flags">${flags}</ul>` : ""}${planHtml}${provenance}${unitsHtml}</div>`;
  }

  /* ------------------------------------------------------------------ record coverage
     #2372: the record's own coverage, measured by the assessment producer from the materialised
     pack, plus the served manifest's coverage of the published output index. An absent source is
     NOT MEASURED with its reason; a measured zero stays a zero.

     The package manifest is a snapshot bundle index, not the served page set: pages written
     outside the bundle (the console publish's output pages) are served without a manifest entry.
     So this measures coverage — how many indexed rows the same-generation manifest accounts
     for — and never a dead-link count. Reachability is a live HTTP probe, not a manifest join
     (measured 2026-12-12: every one of the 49 rows the manifest did not list returned 200). */

  function manifestCoverage(indexPaths, manifest) {
    if (!manifest || !Array.isArray(manifest.files)) {
      return {
        state: "not_measured",
        reason: "the package manifest is not loaded",
        indexed: null,
        listed: null,
        unlisted: null,
        sample: [],
      };
    }
    const norm = (value) =>
      String(value == null ? "" : value)
        .replace(/\\/g, "/")
        .replace(/^(\.\.\/|\.\/)+/, "");
    const pages = new Set();
    list(manifest.files).forEach((file) => {
      const path = typeof file === "string" ? file : file && file.path;
      if (path) pages.add(norm(path));
    });
    const rows = list(indexPaths).map(norm).filter(Boolean);
    const unlisted = rows.filter((path) => !pages.has(path));
    return {
      state: "measured",
      reason: null,
      indexed: rows.length,
      listed: rows.length - unlisted.length,
      unlisted: unlisted.length,
      sample: unlisted.slice(0, 20),
      generated_at: manifest.generated_at || null,
    };
  }

  function artefactJoin(standards, projects) {
    if (!standards || !Array.isArray(standards.artefacts)) {
      return {
        state: "not_measured",
        reason: "the standards record is not loaded",
        byTranche: {},
        unattributed: null,
        total: null,
      };
    }
    const trancheOf = new Map();
    list(projects).forEach((project) => {
      if (!project || !project.key) return;
      const tranche = ((project || {}).meta || {}).tranche;
      if (tranche != null) trancheOf.set(String(project.key), Number(tranche));
    });
    const byTranche = {};
    let unattributed = 0;
    standards.artefacts.forEach((artefact) => {
      const key = String((((artefact || {}).subject || {}).project_key) || "");
      const tranche = key ? trancheOf.get(key) : undefined;
      if (tranche == null) {
        unattributed += 1;
        return;
      }
      const bucket =
        byTranche[tranche] || (byTranche[tranche] = { evidenced: 0, partial: 0, absent: 0, other: 0 });
      const status = String((artefact || {}).status || "");
      if (status === "evidenced" || status === "partial" || status === "absent") {
        bucket[status] += 1;
      } else {
        bucket.other += 1;
      }
    });
    return {
      state: "measured",
      reason: null,
      byTranche,
      unattributed,
      total: standards.artefacts.length,
    };
  }

  function artefactChips(join, tranche) {
    if (!join || join.state !== "measured") {
      return `artefacts NOT MEASURED${join && join.reason ? ` (${join.reason})` : ""}`;
    }
    const row = (join.byTranche || {})[Number(tranche)] || {
      evidenced: 0,
      partial: 0,
      absent: 0,
      other: 0,
    };
    const bits = [`${row.evidenced} evidenced`];
    if (row.partial) bits.push(`${row.partial} partial`);
    if (row.absent) bits.push(`${row.absent} absent`);
    if (row.other) bits.push(`${row.other} other`);
    return `artefacts ${bits.join(" · ")}`;
  }

  function recordCoverage(record, drift) {
    if (!record || !Array.isArray(record.families) || !record.families.length) {
      return `<div class="record-coverage record-empty"><strong>NOT MEASURED</strong><p>The record's coverage is not in the published assessment. The page renders no family rather than a zero it cannot read.</p></div>`;
    }
    const families = record.families;
    const measured = (family) => Boolean(family) && family.state === "measured";
    const cell = (family, value) =>
      measured(family) && value != null ? String(value) : "NOT MEASURED";
    const rows = families
      .map((family) => {
        const dead = measured(family) ? Number(family.dead || 0) : null;
        const deadCell =
          dead == null
            ? `<span class="muted">NOT MEASURED</span><small>${esc(family.reason || "")}</small>`
            : dead > 0
              ? `<strong class="record-dead">${dead}</strong>`
              : "0";
        return `<tr class="${dead ? "record-dead-row" : ""}"><td>${esc(family.label || family.id)}<small class="mono">${esc(family.source || "")}</small></td><td>${esc(cell(family, family.record))}</td><td>${esc(cell(family, family.indexed))}</td><td>${esc(cell(family, family.pages))}</td><td>${deadCell}</td></tr>`;
      })
      .join("");
    const deadInfo =
      record.dead_links && Number(record.dead_links.count || 0) > 0 ? record.dead_links : null;
    const deadList = deadInfo
      ? `<details class="record-dead-links"><summary><strong>${Number(deadInfo.count)}</strong> indexed row(s) name no published page — showing ${Math.min(list(deadInfo.sample).length, Number(deadInfo.count))}</summary><ul>${list(deadInfo.sample)
          .map((path) => `<li class="mono">${esc(path)}</li>`)
          .join("")}</ul></details>`
      : "";
    const orphanBits = families
      .filter((family) => measured(family) && Number(family.orphans || 0) > 0)
      .map(
        (family) =>
          `${Number(family.orphans)} ${esc(String(family.label || family.id).toLowerCase())} page(s) are not in the index`,
      );
    const totals = list(record.totals)
      .map((total) => {
        const value =
          total && total.state === "measured" && total.count != null
            ? String(total.count)
            : "NOT MEASURED";
        const body = `<strong>${esc(value)}</strong> ${esc(
          (total && (total.label || total.id)) || "record rows",
        )}`;
        return total && total.route
          ? `<a class="record-total" href="${esc(total.route)}">${body}</a>`
          : `<span class="record-total">${body}</span>`;
      })
      .join("");
    const duplicates = record.duplicates || {};
    const dupes =
      Number(duplicates.shared_titles || 0) || Number(duplicates.content_groups || 0)
        ? `<p class="record-dupes"><strong>${esc(
            String(duplicates.shared_titles == null ? 0 : duplicates.shared_titles),
          )}</strong> shared title(s) across ${esc(
            String(duplicates.rows == null ? 0 : duplicates.rows),
          )} output row(s); <strong>${esc(
            String(duplicates.content_groups == null ? 0 : duplicates.content_groups),
          )}</strong> whole-page duplicate group(s) (advisory).</p>`
        : "";
    const driftLine =
      drift && drift.state === "measured"
        ? `<div class="record-drift"><strong>Package manifest</strong> lists ${Number(drift.listed)} of ${Number(drift.indexed)} indexed output row(s)${
            Number(drift.unlisted) > 0
              ? ` — ${Number(drift.unlisted)} row(s) are served outside the bundle index`
              : ""
          } · manifest ${esc(drift.generated_at || "undated")} · page reachability is probed live, not inferred from this index</div>`
        : `<div class="record-drift muted"><strong>Package manifest</strong> NOT MEASURED${
            drift && drift.reason ? ` — ${esc(drift.reason)}` : ""
          }</div>`;
    return `<div class="record-coverage"><div class="record-head"><strong>The record · ${families.length} families</strong><span>assessment ${esc(
      record.generated_at || "undated",
    )}</span></div><div class="e-table-scroll"><table class="e-table record-matrix"><thead><tr><th>Family</th><th>In record</th><th>Indexed</th><th>Pages</th><th>Dead</th></tr></thead><tbody>${rows}</tbody></table></div>${deadList}${
      orphanBits.length
        ? `<p class="record-orphans muted">${orphanBits.join(" · ")}</p>`
        : ""
    }${totals ? `<div class="record-totals">${totals}</div>` : ""}${dupes}${driftLine}</div>`;
  }

  /* ------------------------------------------------------------------ the state of the build
     #2388: the studio landing's honest band. It composes the same published assessment the
     Delivery page renders in full — the proof funnel, the record's coverage, the flag register
     and the kanban plan model (effort, longest chain, widest layer; dates not used) — into one
     measured instrument panel. Every number names its source; a fact the record cannot measure
     is NOT MEASURED, never zero. The manifest line is coverage provenance, never a dead-link
     claim (the manifest is a bundle index, not the page set). */

  function stateOfBuild(assessment, coverage) {
    const stampText = (value) => (value ? String(value) : "not recorded");
    if (!assessment || assessment.schema !== "design-pack-assessment/v1") {
      const why =
        (assessment && assessment.reason) || "the published assessment is not loaded";
      return `<section class="build-state build-state-empty" aria-label="The state of the build"><div class="build-state-head"><div><span class="eyebrow">Measured, not narrated</span><h2>The state of the build</h2></div><span class="build-state-stamp">measured from the published record</span></div><p class="build-state-not-measured"><strong>NOT MEASURED</strong> — ${esc(
        why,
      )}. The landing states no number it cannot read.</p></section>`;
    }
    const tiers = assessment.tiers || {};
    const plan = assessment.plan || {};
    const clocks = assessment.clocks || {};
    const record = assessment.record || null;
    const tier = (id) => tiers[id] || {};
    const measured = (row) => Boolean(row) && row.state !== "not_measured";
    const value = (row) =>
      measured(row) && row.count != null ? Number(row.count) : null;
    const num = (n) => Number(n).toLocaleString("en-US");
    const merged = tier("merged");
    const verified = tier("verified");
    const active = tier("active");
    const claimed = tier("claimed_only");
    const blocked = tier("blocked");
    const documented = tier("documented_only");
    const openRows = [active, claimed, blocked, documented];
    const openTotal = openRows.every(measured)
      ? openRows.reduce((sum, row) => sum + Number(value(row) || 0), 0)
      : null;
    const families = record && Array.isArray(record.families) ? record.families : [];
    const family = (id) => families.find((row) => row && row.id === id) || null;
    const standards = family("standards");
    const standardCount =
      standards && standards.state === "measured" && standards.record != null
        ? Number(standards.record)
        : null;
    const flag = (id) => list(assessment.flags).find((row) => row && row.id === id) || null;
    const overCap = flag("over_cap");
    const verdictBits = [];
    if (merged.total != null) verdictBits.push(`${num(merged.total)} closed unit issues`);
    if (measured(merged) && merged.count != null) {
      verdictBits.push(
        `${num(merged.count)} of ${
          merged.sampled == null ? "?" : num(merged.sampled)
        } sampled link a merged PR`,
      );
    }
    if (merged.unproven != null) verdictBits.push(`${num(merged.unproven)} unproven`);
    verdictBits.push(
      measured(verified)
        ? `${num(value(verified) || 0)} verified`
        : "0 verified (NOT MEASURED: the record carries no unit closure rows)",
    );
    const kanban = plan.kanban || {};
    const kEffort = kanban.effort || {};
    const kSequence = kanban.sequence || {};
    const kParallel = kanban.parallel || {};
    const kanbanMeasured =
      kanban.state === "measured" &&
      kEffort.state === "measured" &&
      kSequence.state === "measured" &&
      kSequence.chain_length != null &&
      kParallel.state === "measured" &&
      kParallel.width != null;
    const kanbanReason =
      kanban.reason ||
      kEffort.reason ||
      kSequence.reason ||
      kParallel.reason ||
      "the record carries no kanban plan block";
    const planLine = kanbanMeasured
      ? `Plan model (kanban): ${num(kEffort.sized)} of ${num(
          kEffort.nodes,
        )} WBS nodes sized (${num(kEffort.points)} pts) · longest dependency chain ${num(
          kSequence.chain_length,
        )} · widest parallel layer ${num(kParallel.width)}; dates not used.`
      : `Plan model (kanban) NOT MEASURED: ${kanbanReason}.`;
    // The funnel bar: the closed units split by what the sample proved. Not-sampled is the
    // arithmetic remainder, labelled as such; the verified stage is not scaled by a count the
    // record cannot measure.
    const total = merged.total != null ? Number(merged.total) : null;
    const sampled = merged.sampled != null ? Number(merged.sampled) : null;
    const linked = measured(merged) ? Number(merged.count || 0) : null;
    const unproven = merged.unproven != null ? Number(merged.unproven) : null;
    const notSampled = total != null && sampled != null ? Math.max(0, total - sampled) : null;
    const pct = (n) => (total ? ((Number(n) / total) * 100).toFixed(3) : "0");
    const funnel =
      total != null && sampled != null && linked != null
        ? `<div class="build-funnel" role="img" aria-label="${esc(
            `${num(total)} closed unit issues; ${num(sampled)} sampled; ${num(
              linked,
            )} link a merged PR; ${num(unproven)} unproven`,
          )}"><span class="build-funnel-part muted" style="width:${pct(
            notSampled,
          )}%"></span><span class="build-funnel-part linked" style="width:${pct(
            linked,
          )}%"></span><span class="build-funnel-part unproven" style="width:${pct(
            unproven,
          )}%"></span></div><ul class="build-funnel-legend"><li><i class="sw muted"></i>${num(
            notSampled,
          )} closed, not sampled</li><li><i class="sw linked"></i>${num(
            linked,
          )} sampled · linked PR</li><li><i class="sw unproven"></i>${num(
            unproven,
          )} sampled · unproven</li></ul>`
        : `<p class="build-state-not-measured"><strong>NOT MEASURED</strong> — the merged tier carries no closed-unit total.</p>`;
    const verifiedChip = `<div class="build-verified${
      measured(verified) ? "" : " not-measured"
    }"><span>Verified / live</span><strong>${
      measured(verified) ? num(value(verified) || 0) : "NOT MEASURED"
    }</strong><small>${esc(
      measured(verified)
        ? "closed units with a live receipt"
        : verified.reason || "the record carries no unit closure rows",
    )}</small></div>`;
    const familyRow = (row) => {
      if (!row) return "";
      const ok = row.state === "measured";
      const rec = ok && row.record != null ? Number(row.record) : null;
      const pages = ok && row.pages != null ? Number(row.pages) : null;
      const dead = ok && row.dead != null ? Number(row.dead) : null;
      const orphans = ok && row.orphans != null ? Number(row.orphans) : null;
      const fill = rec ? Math.min(100, Math.round(((pages || 0) / rec) * 100)) : 0;
      const deadPct = rec && dead ? Math.min(100, Math.round((dead / rec) * 100)) : 0;
      const counts = ok
        ? `${num(rec)} in record · ${num(pages)} page(s)${
            dead ? ` · <strong class="bad">${num(dead)} dead</strong>` : " · 0 dead"
          }${orphans ? ` · ${num(orphans)} orphan page(s)` : ""}`
        : `NOT MEASURED${row.reason ? ` — ${esc(row.reason)}` : ""}`;
      return `<li class="build-record-row"><span class="build-record-label">${esc(
        row.label || row.id,
      )}<small>${esc(row.source || "")}</small></span><span class="build-record-bar"><i style="width:${fill}%"></i>${
        deadPct ? `<b class="dead" style="width:${deadPct}%"></b>` : ""
      }</span><span class="build-record-counts">${counts}</span></li>`;
    };
    const recordRows = families.map(familyRow).join("");
    const totalsStrip = list(record && record.totals)
      .map((row) => {
        if (!row) return "";
        const shown = row.state === "measured" && row.count != null ? num(row.count) : "NOT MEASURED";
        const body = `<strong>${esc(shown)}</strong> ${esc(row.label || row.id)}`;
        return row.route
          ? `<a class="build-record-total" href="${esc(row.route)}">${body}</a>`
          : `<span class="build-record-total">${body}</span>`;
      })
      .join("");
    const toneRank = { bad: 0, warn: 1, info: 2, ok: 3 };
    const flags = list(assessment.flags)
      .slice()
      .sort(
        (left, right) =>
          (toneRank[left && left.tone] == null ? 9 : toneRank[left.tone]) -
          (toneRank[right && right.tone] == null ? 9 : toneRank[right.tone]),
      )
      .map(
        (row) =>
          `<li class="build-flag ${esc((row && row.tone) || "info")}"><strong>${esc(
            (row && (row.label || row.id)) || "flag",
          )}</strong><span>${esc((row && row.value) || "")}</span><small>${esc(
            (row && row.source) || "",
          )}</small></li>`,
      )
      .join("");
    const coverageLine =
      coverage && coverage.state === "measured"
        ? `Package manifest lists ${num(coverage.listed)} of ${num(
            coverage.indexed,
          )} indexed output row(s) · manifest ${esc(
            stampText(coverage.generated_at),
          )} · page reachability is probed live, not inferred from this index`
        : `Package manifest NOT MEASURED${
            coverage && coverage.reason ? ` — ${esc(coverage.reason)}` : ""
          }`;
    const tiles = [
      {
        id: "delivered",
        label: "Delivered",
        value: merged.total != null ? num(merged.total) : "NOT MEASURED",
        note: measured(merged)
          ? `${num(merged.count)} of ${
              merged.sampled == null ? "?" : num(merged.sampled)
            } sampled link a merged PR${merged.unproven ? ` · ${num(merged.unproven)} unproven` : ""}`
          : merged.reason || "",
        tone: "",
      },
      {
        id: "verified",
        label: "Verified / live",
        value: measured(verified) ? num(value(verified) || 0) : "NOT MEASURED",
        note: measured(verified)
          ? "closed units with a live receipt"
          : verified.reason || "the record carries no unit closure rows",
        tone: measured(verified) ? "" : "not-measured",
      },
      {
        id: "open",
        label: "In flight",
        value: openTotal == null ? "NOT MEASURED" : num(openTotal),
        note:
          openTotal == null
            ? "one or more open tiers are not measured"
            : `${num(value(active))} active · ${num(value(claimed))} claimed · ${num(
                value(blocked),
              )} blocked${
                documented && value(documented) ? ` · ${num(value(documented))} documented only` : ""
              }${overCap ? ` · ${esc(overCap.value)}` : ""}`,
        tone: overCap && overCap.tone === "bad" ? "bad" : "",
      },
      {
        id: "plan",
        label: "Plan",
        value: kanbanMeasured ? `${num(kEffort.sized)} sized` : "NOT MEASURED",
        note: kanbanMeasured
          ? `${num(kEffort.points)} points · longest chain ${num(
              kSequence.chain_length,
            )} · widest layer ${num(kParallel.width)} · dates not used`
          : kanbanReason,
        tone: kanbanMeasured ? "" : "not-measured",
      },
    ];
    const tilesHtml = tiles
      .map(
        (tile) =>
          `<div class="build-tile${tile.tone ? ` ${tile.tone}` : ""}" data-build="${
            tile.id
          }"><span class="build-tile-label">${esc(tile.label)}</span><strong>${esc(
            tile.value,
          )}</strong><small>${esc(tile.note || "")}</small></div>`,
      )
      .join("");
    return `<section class="build-state" aria-label="The state of the build" data-state="measured"><div class="build-state-head"><div><span class="eyebrow">Measured, not narrated</span><h2>The state of the build</h2></div><span class="build-state-stamp">assessment ${esc(
      stampText(assessment.generated_at),
    )} · pack ${esc(
      stampText((clocks.snapshot || {}).generated_at),
    )} · control ${esc(stampText((clocks.control || {}).measured_at))}</span></div><p class="build-verdict"><strong>${esc(
      verdictBits.join(" · "),
    )}.</strong> ${esc(planLine)}</p><div class="build-tiles">${tilesHtml}</div><div class="build-grid"><div class="build-block"><h3>Proof funnel</h3>${funnel}${verifiedChip}</div><div class="build-block"><h3>What the record holds</h3>${
      recordRows
        ? `<ul class="build-record">${recordRows}</ul>${
            totalsStrip ? `<div class="build-record-totals">${totalsStrip}</div>` : ""
          }`
        : `<p class="build-state-not-measured"><strong>NOT MEASURED</strong> — the published assessment carries no record section.</p>`
    }</div></div>${
      flags ? `<ul class="build-flags">${flags}</ul>` : ""
    }<div class="build-foot"><span>${esc(
      coverageLine,
    )}</span><span class="build-links"><a href="#delivery">Full assessment and the three-level gantt</a><a href="#standards">${
      standardCount != null ? `All ${num(standardCount)} artefacts` : "The standards record"
    }</a></span></div></section>`;
  }

  // #3735: evidence-based completion from the published snapshot — verified scenario runs
  // (succeeded runs whose `scenario_keys` carries a spec scenario's @verify id or key) and
  // accepted work packages whose DoD is verified. Never a constant zero by construction.
  function evidenceCompletion(work, wbs) {
    const cards = new Map();
    list((work || {}).cards).forEach((card) => {
      if (card && card.id) cards.set(String(card.id), card);
    });
    const boardProject = new Map();
    list((work || {}).boards).forEach((board) => {
      if (board && board.id) boardProject.set(String(board.id), String(board.project_id || ""));
    });
    const projectIds = new Set([...boardProject.values()].filter(Boolean));
    list(wbs).forEach((node) => {
      if (node && node.project_id) projectIds.add(String(node.project_id));
    });
    const scoped = projectIds.size > 0;
    const inScope = (projectId) => !scoped || projectIds.has(String(projectId || ""));
    const runs = list((work || {}).runs).filter((run) => run && run.status === "succeeded");
    const specScenarios = (card) => {
      const spec = card && card.spec;
      if (!spec || typeof spec !== "object" || !Array.isArray(spec.scenarios)) return [];
      const dod = new Map();
      list(spec.dod).forEach((row) => {
        if (row && row.scenario != null) dod.set(String(row.scenario), row.verified === true);
      });
      return spec.scenarios
        .filter((scenario) => scenario && typeof scenario === "object")
        .map((scenario) => {
          const key = String(scenario.key || "");
          const verify = String(scenario.verify || "");
          const ids = [verify, key].filter(Boolean);
          const dodVerified = dod.get(key) === true || dod.get(verify) === true;
          const hits = runs.filter((run) => {
            if (String(run.card_id || "") !== String(card.id)) return false;
            // The spec-version pin is required: a legacy run without it never verifies.
            if (spec.version == null || run.work_package_spec_version !== spec.version) return false;
            const keys = list(run.scenario_keys).map(String);
            return ids.some((id) => keys.includes(id));
          });
          return {
            key,
            verify,
            verified: dodVerified || hits.length > 0,
            run: hits.length > 0,
            runIds: hits.map((run) => String(run.id || "")).filter(Boolean),
          };
        });
    };
    const stateByCard = new Map();
    const verifiedRunKeys = new Set();
    let scenariosTotal = 0;
    let scenariosVerified = 0;
    cards.forEach((card, id) => {
      if (!inScope(boardProject.get(String(card.board_id || "")))) return;
      const scenarios = specScenarios(card);
      stateByCard.set(id, scenarios);
      scenarios.forEach((scenario) => {
        scenariosTotal += 1;
        if (scenario.verified) scenariosVerified += 1;
        scenario.runIds.forEach((runId) => verifiedRunKeys.add(`${id}:${runId}`));
      });
    });
    let workPackagesTotal = 0;
    let workPackagesProven = 0;
    list(wbs).forEach((node) => {
      if (!node || node.kind !== "work_package") return;
      if (!inScope(node.project_id)) return;
      workPackagesTotal += 1;
      const scenarios = stateByCard.get(String(node.card_id || "")) || [];
      const allVerified = scenarios.length > 0 && scenarios.every((row) => row.verified);
      if (node.status === "accepted" && allVerified) workPackagesProven += 1;
    });
    return {
      work_packages_total: workPackagesTotal,
      work_packages_proven: workPackagesProven,
      scenarios_total: scenariosTotal,
      scenarios_verified: scenariosVerified,
      verified_scenario_runs: verifiedRunKeys.size,
    };
  }

  // #3735 follow-up: the programme's actual state from the published snapshot plus the
  // 2026-12-25 audit ledger projection (`docs/design/programme-truth.js`). Completion labels
  // never stand without their evidence counts; a project with no work package is incomplete
  // with that named reason.
  const TRUTH_CLASS_LABELS = {
    FULLY_DONE: "fully done (audit ledger)",
    CLAIMED_DONE_UNPROVEN: "claimed done — unproven",
    IN_FLIGHT: "in flight",
    BLOCKED: "blocked",
    NOT_STARTED: "not started",
    ABANDONED_SUPERSEDED: "superseded",
    HONEST_EMPTY: "no deliverable row",
  };
  function programmeTruth(projects, msp, work, ledger, snapshotSha) {
    const projectRows = list(projects).filter((row) => row && row.key);
    const ledgerDoc = ledger && typeof ledger === "object" ? ledger : null;
    const ledgerByKey = new Map(
      list(ledgerDoc && ledgerDoc.projects)
        .filter((row) => row && row.key)
        .map((row) => [String(row.key), row]),
    );
    const ledgerMatches = Boolean(
      ledgerDoc &&
        snapshotSha &&
        ledgerDoc.snapshot_git_sha &&
        String(ledgerDoc.snapshot_git_sha) === String(snapshotSha),
    );
    const cards = new Map();
    list((work || {}).cards).forEach((card) => {
      if (card && card.id) cards.set(String(card.id), card);
    });
    const boardProject = new Map();
    list((work || {}).boards).forEach((board) => {
      if (board && board.id) boardProject.set(String(board.id), String(board.project_id || ""));
    });
    const runs = list((work || {}).runs).filter((run) => run && run.status === "succeeded");
    const cardScenarios = (card) => {
      const spec = card && card.spec;
      if (!spec || typeof spec !== "object" || !Array.isArray(spec.scenarios)) return [];
      const dod = new Map();
      list(spec.dod).forEach((row) => {
        if (row && row.scenario != null) dod.set(String(row.scenario), row.verified === true);
      });
      return spec.scenarios
        .filter((scenario) => scenario && typeof scenario === "object")
        .map((scenario) => {
          const key = String(scenario.key || "");
          const verify = String(scenario.verify || "");
          const ids = [verify, key].filter(Boolean);
          const dodVerified = dod.get(key) === true || dod.get(verify) === true;
          const hits = runs.filter((run) => {
            if (String(run.card_id || "") !== String(card.id)) return false;
            // The spec-version pin is required: a legacy run without it never verifies.
            if (spec.version == null || run.work_package_spec_version !== spec.version) return false;
            const keys = list(run.scenario_keys).map(String);
            return ids.some((id) => keys.includes(id));
          });
          return {
            key,
            verify,
            dodVerified,
            runVerified: hits.length > 0,
            verified: dodVerified || hits.length > 0,
            runIds: hits.map((run) => String(run.id || "")).filter(Boolean),
          };
        });
    };
    const cardStates = new Map();
    cards.forEach((card, id) => cardStates.set(id, cardScenarios(card)));
    const projectOfCard = (card) => {
      const id = String((card && card.board_id) || "");
      const pid = boardProject.get(id) || "";
      return projectRows.find((row) => String(row.id || "") === pid) || null;
    };
    const pods = projectRows.map((row) => ({
      key: String(row.key),
      name: String(row.name || row.key),
      id: String(row.id || ""),
      tranche: (row.meta || {}).tranche,
      recordStatus: String(row.status || ""),
      workPackagesTotal: 0,
      workPackagesAccepted: 0,
      workPackagesDodVerified: 0,
      workPackagesScenarioVerified: 0,
      workPackagesProven: 0,
      scenariosTotal: 0,
      scenariosDodVerified: 0,
      scenariosRunVerified: 0,
      verifiedScenarioRuns: 0,
      specsAuthored: 0,
      runIds: new Set(),
    }));
    const byId = new Map(pods.map((pod) => [pod.id, pod]));
    const byKey = new Map(pods.map((pod) => [pod.key, pod]));
    cards.forEach((card) => {
      const project = projectOfCard(card);
      const pod = project ? byId.get(String(project.id || "")) : null;
      if (!pod) return;
      const states = cardStates.get(String(card.id)) || [];
      if (states.length) pod.specsAuthored += 1;
      states.forEach((state) => {
        pod.scenariosTotal += 1;
        if (state.dodVerified) pod.scenariosDodVerified += 1;
        if (state.runVerified) pod.scenariosRunVerified += 1;
        state.runIds.forEach((runId) => pod.runIds.add(runId));
      });
    });
    list((msp || {}).wbs_nodes).forEach((node) => {
      if (!node || node.kind !== "work_package") return;
      const pid = String(node.project_id || "");
      const pod = byId.get(pid);
      if (!pod) return;
      pod.workPackagesTotal += 1;
      const accepted = node.status === "accepted";
      if (!accepted) return;
      pod.workPackagesAccepted += 1;
      const states = node.card_id
        ? cardStates.get(String(node.card_id)) || []
        : [];
      const allDod = states.length > 0 && states.every((state) => state.dodVerified);
      const allVerified = states.length > 0 && states.every((state) => state.verified);
      if (allDod) pod.workPackagesDodVerified += 1;
      if (allVerified) pod.workPackagesScenarioVerified += 1;
      if (allVerified) pod.workPackagesProven += 1;
    });
    const rows = pods.map((pod) => {
      pod.verifiedScenarioRuns = pod.runIds.size;
      delete pod.runIds;
      const ledgerRow = ledgerByKey.get(pod.key) || null;
      const auditClass = ledgerRow ? String(ledgerRow.class || "") : "";
      const auditLabel =
        TRUTH_CLASS_LABELS[auditClass] || (auditClass ? auditClass.toLowerCase() : "not in the audit ledger");
      const noWorkPackages = pod.workPackagesTotal === 0;
      const reasons = [];
      if (noWorkPackages) {
        reasons.push("no work package");
      } else {
        if (pod.workPackagesAccepted < pod.workPackagesTotal) {
          reasons.push(
            `${pod.workPackagesTotal - pod.workPackagesAccepted} of ${pod.workPackagesTotal} work packages not accepted`,
          );
        }
        if (pod.workPackagesDodVerified < pod.workPackagesAccepted) {
          reasons.push(
            `${pod.workPackagesAccepted - pod.workPackagesDodVerified} accepted work package${
              pod.workPackagesAccepted - pod.workPackagesDodVerified === 1 ? "" : "s"
            } lack verified DoD`,
          );
        }
        if (pod.workPackagesScenarioVerified < pod.workPackagesAccepted) {
          reasons.push(
            `${pod.workPackagesAccepted - pod.workPackagesScenarioVerified} accepted work package${
              pod.workPackagesAccepted - pod.workPackagesScenarioVerified === 1 ? "" : "s"
            } lack scenario evidence`,
          );
        }
        if (pod.workPackagesProven < pod.workPackagesTotal) {
          reasons.push(
            `${pod.workPackagesTotal - pod.workPackagesProven} of ${pod.workPackagesTotal} work packages not proven`,
          );
        }
      }
      if (auditClass && auditClass !== "FULLY_DONE") {
        reasons.push(`audit ledger: ${auditLabel}`);
      }
      if (auditClass === "FULLY_DONE" && noWorkPackages) {
        reasons.push("audit ledger fully done without a work package (deliverable/closure evidence only)");
      }
      const evidenceComplete =
        pod.workPackagesTotal > 0 &&
        pod.workPackagesProven === pod.workPackagesTotal &&
        pod.scenariosTotal > 0 &&
        pod.scenariosDodVerified === pod.scenariosTotal;
      return {
        ...pod,
        auditClass,
        auditLabel,
        ledgerSnapshotMatch: ledgerMatches,
        claimProven: ledgerRow ? Number(ledgerRow.claim_proven || 0) : null,
        claimUnproven: ledgerRow ? Number(ledgerRow.claim_unproven || 0) : null,
        receipt: ledgerRow ? String(ledgerRow.receipt || "") : "",
        receiptAt: ledgerRow ? String(ledgerRow.receipt_at || "") : "",
        debt: ledgerRow ? Number(ledgerRow.debt || 0) : null,
        gapP0: ledgerRow ? Number(ledgerRow.gap_p0 || 0) : null,
        gapP1: ledgerRow ? Number(ledgerRow.gap_p1 || 0) : null,
        missingOutputs: ledgerRow ? Number(ledgerRow.missing_outputs || 0) : null,
        blocker: ledgerRow ? String(ledgerRow.blocker || "") : "",
        noWorkPackages,
        evidenceComplete,
        incompleteReasons: reasons,
      };
    });
    const rowClassCounts = {};
    rows.forEach((row) => {
      if (row.auditClass) rowClassCounts[row.auditClass] = (rowClassCounts[row.auditClass] || 0) + 1;
    });
    const ledgerProjects = list(ledgerDoc && ledgerDoc.projects).filter((row) => row && row.key);
    const ledgerClassCounts = {};
    const ledgerClassKeys =
      ledgerDoc && ledgerDoc.classes && typeof ledgerDoc.classes === "object"
        ? Object.keys(ledgerDoc.classes)
        : [];
    if (ledgerDoc && ledgerClassKeys.length > 0) {
      ledgerClassKeys.forEach((key) => {
        ledgerClassCounts[key] = Number(ledgerDoc.classes[key] || 0);
      });
    } else {
      ledgerProjects.forEach((row) => {
        const cls = String(row.class || "");
        if (cls) ledgerClassCounts[cls] = (ledgerClassCounts[cls] || 0) + 1;
      });
    }
    // Class counts come from the ledger's own rows when a ledger is loaded, so a stale ledger
    // does not silently change a class total (e.g. HONEST_EMPTY 3 -> 2) against a smaller or
    // larger current snapshot. Evidence counts stay current-snapshot scoped.
    const classes = ledgerDoc ? ledgerClassCounts : rowClassCounts;
    const ledgerProjectsTotal = ledgerDoc
      ? Number((ledgerDoc.summary && ledgerDoc.summary.projects_total) || ledgerProjects.length)
      : null;
    const fullyDoneKeys = (ledgerDoc ? ledgerProjects : rows)
      .filter((row) => String(row.class || "") === "FULLY_DONE" || row.auditClass === "FULLY_DONE")
      .map((row) => String(row.key || ""));
    const fullyDoneCount = ledgerDoc
      ? Number(classes.FULLY_DONE || 0)
      : rows.filter((row) => row.auditClass === "FULLY_DONE").length;
    const sum = (key) => rows.reduce((total, row) => total + Number(row[key] || 0), 0);
    const withWp = rows.filter((row) => !row.noWorkPackages).length;
    return {
      ledgerLoaded: Boolean(ledgerDoc),
      ledgerMatches,
      ledgerSnapshotSha: ledgerDoc ? String(ledgerDoc.snapshot_git_sha || "") : "",
      ledgerSnapshotAt: ledgerDoc ? String(ledgerDoc.snapshot_generated_at || "") : "",
      ledgerSource: ledgerDoc ? String(ledgerDoc.source || "") : "",
      ledgerProjectsTotal,
      ledgerClasses: ledgerClassCounts,
      classes,
      fullyDoneKeys,
      summary: {
        projectsTotal: rows.length,
        fullyDone: fullyDoneCount,
        fullyDoneLabel: ledgerDoc ? `${fullyDoneCount}` : "not loaded",
        evidenceComplete: rows.filter((row) => row.evidenceComplete).length,
        projectsWithWorkPackages: withWp,
        projectsWithoutWorkPackages: rows.length - withWp,
        workPackagesTotal: sum("workPackagesTotal"),
        workPackagesAccepted: sum("workPackagesAccepted"),
        workPackagesDodVerified: sum("workPackagesDodVerified"),
        workPackagesScenarioVerified: sum("workPackagesScenarioVerified"),
        workPackagesProven: sum("workPackagesProven"),
        scenariosTotal: sum("scenariosTotal"),
        scenariosDodVerified: sum("scenariosDodVerified"),
        scenariosRunVerified: sum("scenariosRunVerified"),
        verifiedScenarioRuns: sum("verifiedScenarioRuns"),
        specsAuthored: sum("specsAuthored"),
      },
      projects: rows,
    };
  }

  // Pure renderer for the programme-truth summary block, shared by the Portfolio dashboard and
  // the Programme → Progress tab. A ledger that does not match the current snapshot is rendered
  // as HISTORICAL with its own class totals and a machine-readable mismatch flag.
  function programmeTruthSummaryHtml(truth, currentSha) {
    if (!truth) return "";
    const escText = (value) =>
      String(value == null ? "" : value).replace(/[&<>"]/g, (c) => ({
        "&": "&amp;",
        "<": "&lt;",
        ">": "&gt;",
        '"': "&quot;",
      })[c]);
    const num = (value) => Number(value || 0).toLocaleString("en-US");
    const ts = truth.summary;
    const loaded = Boolean(truth.ledgerLoaded);
    const matches = Boolean(truth.ledgerMatches);
    const currentProjects = ts.projectsTotal;
    const ledgerProjects = Number(truth.ledgerProjectsTotal || currentProjects);
    const ledgerShort = String(truth.ledgerSnapshotSha || "").slice(0, 8);
    const ledgerDate = String(truth.ledgerSnapshotAt || "").slice(0, 10);
    const ledgerLabel = ledgerDate ? `Audit ledger ${ledgerDate}` : "Audit ledger";
    const currentShort = String(currentSha || "").slice(0, 8);
    const doneKeyText = list(truth.fullyDoneKeys).join(", ");
    const fullyDoneText = loaded
      ? matches
        ? `${num(ts.fullyDone)} of ${num(ledgerProjects)} fully done (audit ledger${
            doneKeyText ? `: ${doneKeyText}` : ""
          })`
        : `HISTORICAL audit ledger (snapshot ${escText(ledgerShort)}, ${num(ledgerProjects)} projects): ${num(ts.fullyDone)} fully done${
            doneKeyText ? ` (${escText(doneKeyText)})` : ""
          }; current snapshot ${escText(currentShort)} has ${num(currentProjects)} projects`
      : "fully done not measured (audit ledger not loaded)";
    const classOrder = [
      ["FULLY_DONE", "fully done"],
      ["CLAIMED_DONE_UNPROVEN", "claimed done — unproven"],
      ["IN_FLIGHT", "in flight"],
      ["BLOCKED", "blocked"],
      ["NOT_STARTED", "not started"],
      ["ABANDONED_SUPERSEDED", "superseded"],
      ["HONEST_EMPTY", "honest empty / no deliverable row"],
    ];
    const classChips = classOrder
      .filter(([key]) => truth.classes && truth.classes[key] != null)
      .map(
        ([key, label]) =>
          `<span data-truth-class-chip="${escText(key)}" data-truth-class-basis="${
            matches ? "current" : "historical"
          }">${escText(`${num(truth.classes[key])} ${label}`)}</span>`,
      )
      .join(" · ");
    const ledgerLine = !loaded
      ? "No audit ledger projection is loaded; ledger class labels are not shown."
      : matches
        ? `${ledgerLabel} (snapshot ${escText(ledgerShort)}) matches this snapshot.`
        : `${ledgerLabel} HISTORICAL — ledger snapshot ${escText(ledgerShort)} (${num(ledgerProjects)} projects) does not match current snapshot ${escText(currentShort)} (${num(currentProjects)} projects). Class totals are the ledger's own historical counts; evidence counts are current.`;
    return `<div data-truth-summary data-truth-ledger-loaded="${loaded}" data-truth-ledger-mismatch="${
      loaded && !matches ? "true" : "false"
    }"><p><strong>Programme truth: ${escText(fullyDoneText)} · ${num(
      ts.workPackagesProven,
    )} of ${num(ts.workPackagesTotal)} work packages proven · ${num(
      ts.projectsWithoutWorkPackages,
    )} of ${num(currentProjects)} projects have no work package</strong></p><p class="muted" data-truth-classes>${
      classChips || "no audit ledger classes"
    }</p><p class="muted" data-truth-wp>Work packages: ${num(ts.workPackagesProven)} proven / ${num(
      ts.workPackagesTotal,
    )} total · ${num(ts.workPackagesAccepted)} accepted · ${num(
      ts.workPackagesDodVerified,
    )} DoD-verified · ${num(ts.workPackagesScenarioVerified)} scenario-verified · ${num(
      ts.specsAuthored,
    )} specs authored</p><p class="muted" data-truth-coverage>Projects: ${num(
      ts.projectsWithWorkPackages,
    )} with at least one work package · ${num(
      ts.projectsWithoutWorkPackages,
    )} without (no work package) · ${num(
      ts.evidenceComplete,
    )} evidence-complete under the work-package rule</p><p class="muted" data-truth-scenarios>Scenarios: ${num(
      ts.scenariosDodVerified,
    )} of ${num(ts.scenariosTotal)} DoD-verified · ${num(
      ts.scenariosRunVerified,
    )} scenario keys carry succeeded-run evidence (${num(
      ts.verifiedScenarioRuns,
    )} runs)</p><p class="muted" data-truth-ledger>${escText(ledgerLine)}</p></div>`;
  }

  return {
    activityIndex,
    assessmentPanel,
    evidenceCompletion,
    programmeTruth,
    programmeTruthSummaryHtml,
    recordCoverage,
    manifestCoverage,
    stateOfBuild,
    artefactJoin,
    projectRows,
    projectDeliveryRows,
    trancheTimelineRows,
    programmeTimelineRows,
    portfolioRows,
    programmeRows,
    trancheRows,
    programmeArtefacts,
    trancheRail,
    benefitRail,
    dependencyRail,
    reconciliationRail,
    phaseStrip,
    cadenceRail,
    reworkRail,
    registerRail,
    scorecard,
    standardsSummary,
    standardsStamp,
    artefactRail,
    projectArtefactRollup,
    governanceLine,
    projectGovernance,
    executionPanel,
    reworkPackagePanel,
    summary,
    gantt,
    ganttTable,
    boardModel,
    kanban,
    programmeBoard,
    portfolioBoard,
    packageModel,
    packageBoard,
    unitDetail,
    tenantSpend,
    spendText,
    tokens,
    usd,
  };
})();
