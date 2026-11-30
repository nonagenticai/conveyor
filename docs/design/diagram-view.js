/* Diagram view — the architecture capability's typed diagram artefacts.
 *
 * A diagram artefact is a document with typed metadata and a viewpoint, never a live
 * metamodel (SPEC_V2 §8.1). This module draws what the row actually records: an inline
 * schematic laid out from the artefact's own entries (`axis_a` = element, `axis_b` =
 * description), a caption that names the type through the adopted standard, and the
 * standard's diagram types with their counts and the three notations the skills model in.
 *
 * Pure renderers over supplied rows: no fetch, no state, no clock, no randomness. An
 * unrecorded notation or document is said to be unrecorded, never guessed. The caller
 * (v2.js, delivery.js) hands in the rows; this module only turns them into HTML/SVG.
 */
"use strict";
window.CONVEYOR_DIAGRAM = (function () {
  const list = (value) => (Array.isArray(value) ? value : []);
  const esc = (value) =>
    String(value == null ? "" : value).replace(
      /[&<>"']/g,
      (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c],
    );
  const short = (value, n) => {
    const text = String(value == null ? "" : value);
    return text.length > n ? text.slice(0, Math.max(0, n - 1)) + "…" : text;
  };
  // An entry's value is any JSON: a string, or an object carrying the sentence under one of
  // the names the modelling skills write (`note`, `statement`, `decision`, `evidence`). Never
  // invented: an object with none of those renders its compact JSON.
  const labelOf = (value) => {
    if (value == null || value === "") return "";
    if (typeof value === "string" || typeof value === "number") return String(value);
    if (typeof value === "object") {
      for (const key of ["note", "statement", "decision", "evidence", "description", "source"]) {
        if (typeof value[key] === "string" && value[key].trim()) return value[key];
      }
      try {
        return JSON.stringify(value);
      } catch {
        return String(value);
      }
    }
    return String(value);
  };
  const ordered = (items) =>
    list(items).slice().sort((a, b) => {
      const pa = Number(a && a.position);
      const pb = Number(b && b.position);
      if (Number.isFinite(pa) && Number.isFinite(pb) && pa !== pb) return pa - pb;
      return 0;
    });

  // ---- notation ---------------------------------------------------------------------
  // The recorded notation, else the notation the recorded viewpoint names, else "notation not
  // recorded". A `diagram_kind` alone is a UML family, not a notation: it never invents one.
  function notationOf(meta) {
    const m = meta && typeof meta === "object" ? meta : {};
    const explicit = typeof m.notation === "string" ? m.notation.trim() : "";
    if (explicit) return { notation: explicit, recorded: true, via: "meta.notation" };
    const viewpoint = typeof m.viewpoint === "string" ? m.viewpoint.trim() : "";
    const match = /^(ArchiMate(?:\s+\d+(?:\.\d+)?)?|UML(?:\s+\d+(?:\.\d+)?)?|BPMN(?:\s+\d+(?:\.\d+)?)?)\b/i.exec(
      viewpoint,
    );
    if (match) return { notation: match[1], recorded: true, via: "meta.viewpoint" };
    return { notation: "notation not recorded", recorded: false, via: "" };
  }
  const viewpointOf = (meta) => {
    const m = meta && typeof meta === "object" ? meta : {};
    return typeof m.viewpoint === "string" ? m.viewpoint.trim() : "";
  };
  const kindOf = (meta) => {
    const m = meta && typeof meta === "object" ? meta : {};
    return typeof m.diagram_kind === "string" ? m.diagram_kind.trim() : "";
  };

  // ---- the inline schematic ---------------------------------------------------------
  // Two columns: the distinct elements an entry names (`axis_a`) on the left, the entry's
  // description (`axis_b`, else its value) on the right, one connector per entry. Layout is a
  // function of the entries alone, so the same artefact always draws the same picture.
  const MAX_ROWS = 14;
  function toSvg(items, options) {
    const rows = ordered(items);
    if (!rows.length) return "";
    const shown = rows.slice(0, MAX_ROWS);
    const drawn = shown.map((row) => ({
      element: String((row && row.axis_a) || "").trim() || "—",
      description: String((row && row.axis_b) || "").trim() || labelOf(row && row.value),
    }));
    const elements = [];
    const elementAt = new Map();
    drawn.forEach((row) => {
      if (!elementAt.has(row.element)) {
        elementAt.set(row.element, elements.length);
        elements.push(row.element);
      }
    });
    const rowH = 30;
    const pad = 14;
    const leftW = 200;
    const rightW = 250;
    const width = pad * 2 + leftW + 46 + rightW;
    const height = pad * 2 + Math.max(elements.length, drawn.length) * rowH;
    const leftY = (i) => pad + i * rowH + rowH / 2;
    const rightY = (i) => pad + i * rowH + rowH / 2;
    const box = (x, y, w, text, cls) =>
      `<g class="${cls}"><rect x="${x}" y="${y - 11}" width="${w}" height="22" rx="5"></rect>` +
      `<text x="${x + 8}" y="${y + 4}">${esc(short(text, Math.floor((w - 16) / 6.4)))}</text></g>`;
    const parts = [];
    drawn.forEach((row, i) => {
      const from = { x: pad + leftW, y: leftY(elementAt.get(row.element)) };
      const to = { x: pad + leftW + 46, y: rightY(i) };
      const mid = (from.x + to.x) / 2;
      parts.push(
        `<path class="diagram-edge" d="M${from.x} ${from.y} C${mid} ${from.y} ${mid} ${to.y} ${to.x} ${to.y}"></path>`,
      );
    });
    elements.forEach((element, i) => parts.push(box(pad, leftY(i), leftW, element, "diagram-node")));
    drawn.forEach((row, i) =>
      parts.push(box(pad + leftW + 46, rightY(i), rightW, row.description, "diagram-node detail")),
    );
    const title = options && options.title ? ` role="img" aria-label="${esc(options.title)}"` : "";
    const more =
      rows.length > MAX_ROWS
        ? `<text class="diagram-more" x="${pad}" y="${height - 2}">${
            rows.length - MAX_ROWS
          } more entries are in the table below</text>`
        : "";
    return (
      `<svg class="diagram-view" viewBox="0 0 ${width} ${height + (more ? 12 : 0)}" ` +
      `xmlns="http://www.w3.org/2000/svg" preserveAspectRatio="xMinYMin meet"${title}>` +
      `${parts.join("")}${more}</svg>`
    );
  }

  // ---- the caption ------------------------------------------------------------------
  // Type through the adopted standard by `artifact_type_id`; phase, plateau and the recorded
  // viewpoint; the document state said honestly when none is linked.
  function caption(art, standard) {
    const row = list(standard).find((item) => item && item.id === art.artifact_type_id) || null;
    const type = row ? row.name || row.key || "—" : "untyped (no standard row)";
    const notation = notationOf(art.meta);
    const viewpoint = viewpointOf(art.meta);
    const kind = kindOf(art.meta);
    const pieces = [
      `Type ${esc(type)}`,
      `phase ${esc(art.phase_code || "—")}`,
      `plateau ${esc(art.plateau || "—")}`,
      notation.recorded ? `notation ${esc(notation.notation)}` : esc(notation.notation),
    ];
    if (viewpoint) pieces.push(`viewpoint ${esc(viewpoint)}`);
    if (kind) pieces.push(`diagram kind ${esc(kind)}`);
    pieces.push(art.document_id ? `document ${esc(short(art.document_id, 8))}` : "no document linked");
    return `<p class="diagram-caption">${pieces.join(" · ")}</p>`;
  }

  // The inspector block: the drawing (or an honest note) above the entries table.
  function inspector(art, items, standard) {
    if (!art || art.artifact_kind !== "diagram") return "";
    const rows = list(items);
    const svg = toSvg(rows, { title: art.title || "diagram" });
    const body = svg
      ? svg
      : `<p class="muted">This diagram records no entries, so there is nothing to draw; its row and metadata remain below.</p>`;
    const untyped = !list(standard).some((row) => row && row.id === art.artifact_type_id)
      ? `<p class="diagram-untyped">The artefact's type does not resolve in the adopted standard.</p>`
      : "";
    return `<div class="diagram-inspector">${body}${caption(art, standard)}${untyped}</div>`;
  }

  // ---- the standard's diagram types -------------------------------------------------
  function typeCards(standard, artifacts) {
    const drawings = list(artifacts).filter((row) => row && row.artifact_kind === "diagram");
    const types = list(standard).filter((row) => row && row.artifact_kind === "diagram");
    const countOf = (id) => drawings.filter((row) => row.artifact_type_id === id).length;
    const ids = new Set(types.map((row) => row.id));
    const untyped = drawings.filter((row) => !row.artifact_type_id || !ids.has(row.artifact_type_id)).length;
    const cards = types
      .map(
        (row) =>
          `<article class="diagram-type-card" data-type="${esc(row.key || row.id)}">` +
          `<h4>${esc(row.name || row.key || "—")}</h4>` +
          `<p class="mono">${esc(row.key || "")}</p>` +
          `<p class="muted">phase ${esc(row.phase_code || "—")} · plateau ${esc(row.plateau || "—")}</p>` +
          `<p><strong>${countOf(row.id)}</strong> artefact${countOf(row.id) === 1 ? "" : "s"}</p></article>`,
      )
      .join("");
    const untypedCard =
      `<article class="diagram-type-card untyped"><h4>Untyped</h4>` +
      `<p class="muted">diagrams with no standard type</p>` +
      `<p><strong>${untyped}</strong> artefact${untyped === 1 ? "" : "s"}</p></article>`;
    return `<div class="diagram-gallery">${cards}${untypedCard}</div>`;
  }

  // The three notations the modelling skills write, with one authored example each. Authored
  // fixtures, not data: the legend teaches the standard's notation set (issue #1106).
  const LEGEND = [
    {
      notation: "ArchiMate 3.2",
      example: "Business capability map — capability → outcome, one layer at a time",
    },
    {
      notation: "UML 2.5.1",
      example: "Class, package, component, use case and sequence — the five families",
    },
    {
      notation: "BPMN 2.0",
      example: "Start event → task → gateway → task → end event, flow-first",
    },
  ];
  function legend() {
    return `<ul class="diagram-legend">${LEGEND.map(
      (row) =>
        `<li><strong>${esc(row.notation)}</strong><span class="muted">${esc(row.example)}</span></li>`,
    ).join("")}</ul>`;
  }
  function gallery(standard, artifacts) {
    return (
      typeCards(standard, artifacts) +
      `<p class="rail-label">Notations the skills model in</p>` +
      legend()
    );
  }

  // ---- the work package's type card --------------------------------------------------
  // `key` is the package's `artefact`. The rework register writes it as a display form —
  // "benefits-diagram", "architecture_artifact", "user-stories" — so the match folds case and
  // separators before comparing against the standard's canonical key or name. A key that names
  // another kind, or none, is said to be not a diagram — never drawn as one.
  const fold = (value) =>
    String(value == null ? "" : value)
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "_")
      .replace(/^_+|_+$/g, "");
  function packageCard(standard, key) {
    const name = String(key == null ? "" : key).trim();
    if (!name) return "";
    const target = fold(name);
    const row = list(standard).find(
      (item) => item && (fold(item.key) === target || fold(item.name) === target),
    );
    if (row && row.artifact_kind === "diagram") {
      return (
        `<div class="diagram-package-card"><span class="rail-label">Diagram artefact</span>` +
        `<article class="diagram-type-card" data-type="${esc(row.key || row.id)}">` +
        `<h4>${esc(row.name || row.key)}</h4><p class="mono">${esc(row.key || "")}</p>` +
        `<p class="muted">phase ${esc(row.phase_code || "—")} · plateau ${esc(row.plateau || "—")}</p></article></div>`
      );
    }
    return `<p class="diagram-package-none muted">This package's artefact <span class="mono">${esc(
      name,
    )}</span> is not a standard diagram type; it produces no diagram artefact.</p>`;
  }

  return { notationOf, caption, inspector, toSvg, gallery, typeCards, legend, packageCard, LEGEND };
})();
