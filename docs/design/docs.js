/* Documents — the tracked design, plans, evidence and decisions, rendered from Markdown
   to standalone HTML by docs/design/scripts/build-docs.py. The index is a JS assignment
   (`docs/documents.js`) so the page works from file:// without a fetch. */
"use strict";
window.DocsPack = (function () {
  const esc = (value) =>
    String(value == null ? "" : value).replace(
      /[&<>"']/g,
      (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c],
    );
  const payload = () => {
    const data = window.CONVEYOR_DOCUMENTS;
    return data && data.schema === "design-docs/v1" ? data : null;
  };
  // The publishable platform outputs, rendered at publish time and indexed here. A clean
  // checkout carries the null placeholder; the group is then absent, not broken.
  const outputs = () => {
    const data = window.CONVEYOR_OUTPUTS;
    return data && data.schema === "design-outputs/v1" && Array.isArray(data.outputs)
      ? data.outputs
      : [];
  };
  // The published standards record (`data/standards.js`), served live from the publisher. Every
  // artefact carries a title, a category and a rendered page; the library indexes all of them.
  // An absent record says "index absent" below; it never breaks the tracked and output groups.
  const standards = () => {
    const data = window.CONVEYOR_STANDARDS;
    return data && Array.isArray(data.artefacts) ? data.artefacts : [];
  };
  const SECTIONS = ["Spec", "Plans", "Evidence", "Decisions", "Design", "Root"];

  function item(doc) {
    return `<li class="docs-item" data-title="${esc((doc.title + " " + doc.source).toLowerCase())}"><a href="${esc(doc.path)}"><span class="docs-title">${esc(doc.title)}</span><span class="docs-source mono">${esc(doc.source)}</span></a><span class="docs-section">${esc(doc.section)}</span></li>`;
  }

  function outputItem(doc) {
    const project = doc.project_key || doc.project_name || "";
    const when = String(doc.updated_at || "").slice(0, 10);
    return `<li class="docs-item" data-title="${esc((doc.title + " " + project).toLowerCase())}"><a href="${esc(doc.path)}"><span class="docs-title">${esc(doc.title)}</span><span class="docs-source mono">${esc(project)}${project && when ? " · " : ""}${esc(when)}</span></a><span class="docs-section">Platform output</span></li>`;
  }

  // One row per standards artefact: the title the record carries, its category, and the page the
  // publisher rendered. #1522: the library is a browser of the record, not a second summary.
  function standardsItem(artefact) {
    const subject = artefact.subject || {};
    const title = artefact.title || subject.title || artefact.id || "";
    const category = artefact.category || artefact.standard || "";
    const path = (artefact.document && artefact.document.path) || "";
    const inner = `<span class="docs-title">${esc(title)}</span><span class="docs-source mono">${esc(category)}</span>`;
    return `<li class="docs-item" data-title="${esc((title + " " + category).toLowerCase())}">${
      path ? `<a href="${esc(path)}">${inner}</a>` : inner
    }<span class="docs-section">Standards</span></li>`;
  }

  function groups(docs) {
    return SECTIONS.map((section) => {
      const rows = docs.filter((doc) => doc.section === section);
      if (!rows.length) return "";
      return `<section class="docs-group"><h2>${esc(section)}<span class="docs-count">${rows.length}</span></h2><ul class="docs-list">${rows.map(item).join("")}</ul></section>`;
    }).join("");
  }

  function page(api) {
    const data = payload();
    const docs = data ? data.documents.slice().sort((a, b) => a.source.localeCompare(b.source)) : [];
    const platform = outputs()
      .slice()
      .sort((a, b) => String(a.title).localeCompare(String(b.title)));
    const standardsRows = standards()
      .slice()
      .sort(
        (a, b) =>
          String(a.standard || "").localeCompare(String(b.standard || "")) ||
          String(a.category || "").localeCompare(String(b.category || "")) ||
          String(a.title || "").localeCompare(String(b.title || "")),
      );
    const total = docs.length + platform.length + standardsRows.length;
    const standardsGroup = standardsRows.length
      ? `<section class="docs-group" id="docs-standards"><h2>Standards<span class="docs-count">${standardsRows.length}</span></h2><ul class="docs-list">${standardsRows.map(standardsItem).join("")}</ul></section>`
      : "";
    const standardsAbsent = standardsRows.length
      ? ""
      : `<div class="v2-gate">Standards index absent — the standards record is not published in this pack.</div>`;
    const platformGroup = platform.length
      ? `<section class="docs-group"><h2>Platform outputs<span class="docs-count">${platform.length}</span></h2><ul class="docs-list">${platform.map(outputItem).join("")}</ul></section>`
      : "";
    const tracked = data
      ? groups(docs)
      : `<div class="v2-gate">No tracked document index is loaded. Run <span class="mono">python3 docs/design/scripts/build-docs.py</span> to generate <span class="mono">docs/documents.js</span>.</div>`;
    const body =
      data || total
        ? `<div class="docs-toolbar"><input id="docs-search" type="search" placeholder="Filter documents by title or path" aria-label="Filter documents" /><span class="muted" id="docs-shown">${total} ${total === 1 ? "document" : "documents"}</span></div>${tracked}${standardsAbsent}${standardsGroup}${platformGroup}`
        : tracked;
    return `<div class="page enterprise docs-page">${api.header(
      "Documents",
      "Every tracked design, plan, evidence and decision document, every published standards artefact, and the platform outputs published from the conveyor, rendered to standalone HTML at build or publish time. Links to code resolve to the repository.",
      "",
      "REFERENCE / DOCUMENTS",
    )}<div class="v2-ribbon" role="note"><strong>GENERATED</strong><span>Markdown → HTML at build or publish time; no runtime renderer and no external request. The source link on each page opens the Markdown in the repository.</span><span class="v2-src">${
      data || total ? total + (total === 1 ? " document" : " documents") : "index absent"
    }</span></div>${body}</div>`;
  }

  document.addEventListener("input", (event) => {
    const input = event.target;
    if (!input || input.id !== "docs-search") return;
    const query = input.value.trim().toLowerCase();
    let shown = 0;
    document.querySelectorAll(".docs-item").forEach((row) => {
      const hit = !query || (row.getAttribute("data-title") || "").includes(query);
      row.hidden = !hit;
      if (hit) shown += 1;
    });
    document.querySelectorAll(".docs-group").forEach((group) => {
      group.hidden = !group.querySelector(".docs-item:not([hidden])");
    });
    const counter = document.getElementById("docs-shown");
    if (counter) counter.textContent = shown + (shown === 1 ? " document" : " documents");
  });

  return { page };
})();
