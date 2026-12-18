// The Proofs destination (S1): the tenant's proof catalogue from proofs.catalogue (#3027).
// Certificates and named gaps render in separate tables; a gap is never shown as a proof.

import { el } from "../dom.js";

/** @param {any} value @returns {any[]} */
function rows(value) {
  return Array.isArray(value) ? value : [];
}

/** @param {any} row @param {string} key */
function text(row, key) {
  const value = row?.[key];
  return typeof value === "string" && value !== "" ? value : "—";
}

/** @param {any} row @param {string[]} keys */
function firstText(row, keys) {
  for (const key of keys) {
    const value = row?.[key];
    if (typeof value === "string" && value !== "") return value;
  }
  return "—";
}

/** @param {any} row */
function gapDetail(row) {
  for (const key of ["reason", "detail", "message", "summary"]) {
    const value = row?.[key];
    if (typeof value === "string" && value !== "") return value;
  }
  try {
    return JSON.stringify(row);
  } catch (_) {
    return "—";
  }
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Portfolio & plan" }),
    el("h1", { text: "Proofs" }),
    el("p", {
      class: "lede",
      text: "The tenant's proof catalogue — certificates and named gaps kept separate from proofs.",
    }),
  );
  const body = el("div", { class: "destination" });
  section.append(body);

  if (!ctx.hasAction("proofs.catalogue")) {
    body.append(
      el("div", { class: "empty" }, el("p", { text: "proofs.catalogue is not in this role's manifest." })),
    );
    return { element: section, title: "Proofs" };
  }

  let output = {};
  try {
    const response = await ctx.api.invoke("proofs.catalogue", { limit: 200 });
    output = response?.output || {};
  } catch (error) {
    body.append(
      el("div", { class: "problem", role: "alert" }, el("p", { text: error?.message || String(error) })),
    );
    return { element: section, title: "Proofs" };
  }

  const certificates = rows(output.certificates);
  const gaps = rows(output.gaps);

  const certPanel = el("section", { class: "panel", "data-testid": "proofs-certificates" });
  certPanel.append(el("h2", { text: "Proof certificates" }));
  if (certificates.length === 0) {
    certPanel.append(
      el("div", { class: "empty" }, el("p", { text: "No proof certificates are recorded in this tenant." })),
    );
  } else {
    const table = el("table", { class: "table" });
    table.append(
      el(
        "thead",
        {},
        el(
          "tr",
          {},
          el("th", { text: "Theorem" }),
          el("th", { text: "Verdict" }),
          el("th", { text: "Link grade" }),
          el("th", { text: "Trust" }),
          el("th", { text: "Subject" }),
        ),
      ),
    );
    const tbody = el("tbody");
    for (const row of certificates) {
      tbody.append(
        el(
          "tr",
          {},
          el("td", { text: text(row, "theorem") }),
          el("td", { text: text(row, "verdict") }),
          el("td", { text: text(row, "link_grade") }),
          el("td", { text: text(row, "trust") }),
          el("td", { text: `${text(row, "subject_type")} · ${text(row, "subject_id")}` }),
        ),
      );
    }
    table.append(tbody);
    certPanel.append(table);
  }
  body.append(certPanel);

  const gapPanel = el("section", { class: "panel", "data-testid": "proofs-gaps" });
  gapPanel.append(el("h2", { text: "Named gaps" }));
  if (gaps.length === 0) {
    gapPanel.append(el("div", { class: "empty" }, el("p", { text: "No named gaps are published." })));
  } else {
    const table = el("table", { class: "table" });
    table.append(
      el(
        "thead",
        {},
        el(
          "tr",
          {},
          el("th", { text: "Classification" }),
          el("th", { text: "Subject" }),
          el("th", { text: "Reason" }),
        ),
      ),
    );
    const tbody = el("tbody");
    for (const row of gaps) {
      tbody.append(
        el(
          "tr",
          {},
          el("td", { text: firstText(row, ["classification", "kind", "status"]) }),
          el("td", { text: firstText(row, ["subject", "id", "subject_id", "verify", "unit"]) }),
          el("td", { text: gapDetail(row) }),
        ),
      );
    }
    table.append(tbody);
    gapPanel.append(table);
  }
  gapPanel.append(
    el("p", { class: "muted", text: "A named gap is never rendered as a proof: it lists what has no certificate yet." }),
  );
  body.append(gapPanel);

  return { element: section, title: "Proofs" };
}
