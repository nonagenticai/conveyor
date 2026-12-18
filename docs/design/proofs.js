/* The proof tier's studio renderer (#3026).
 *
 * Pure string builders, shared by the studio Proofs page (`v2.js` `proofsPage`) and the
 * offline check (`docs/design/scripts/check-proofs.cjs`). The page reads the published
 * snapshot's `proofs` section (`certificates` and, when present, `gaps`); a named gap is
 * rendered in its own section and is never presented as a proof certificate.
 */
"use strict";
(function () {
  const esc = (value) =>
    String(value == null ? "" : value).replace(
      /[&<>"']/g,
      (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c],
    );
  const list = (value) => (Array.isArray(value) ? value : []);
  const text = (value, fallback = "—") => {
    const raw = value == null ? "" : String(value);
    return raw.trim() ? esc(raw) : fallback;
  };
  const linkCell = (link) => {
    if (link == null) return "—";
    if (typeof link === "string") return link.trim() ? `<span class="mono">${esc(link)}</span>` : "—";
    if (typeof link === "object" && Object.keys(link).length === 0) return "—";
    return `<span class="mono">${esc(JSON.stringify(link))}</span>`;
  };
  // Newest first by created_at; an unparseable or absent timestamp sorts after dated rows,
  // preserving input order for equal times.
  const sorted = (certificates) =>
    list(certificates)
      .map((certificate, index) => ({
        certificate,
        index,
        at: Date.parse(certificate && certificate.created_at) || 0,
      }))
      .sort((a, b) => b.at - a.at || a.index - b.index)
      .map((entry) => entry.certificate);

  function certificatesPanel(certificates) {
    const rows = sorted(certificates)
      .map(
        (c) =>
          `<tr data-proof-theorem="${esc(c && c.theorem)}" data-link-grade="${esc(c && c.link_grade)}"><td><span class="mono">${text(c && c.theorem)}</span></td><td>${text(c && c.verdict)}</td><td><span class="mono">${text(c && c.link_grade)}</span></td><td>${text(c && c.trust)}</td><td>${text(c && c.subject_type)}<br><span class="mono muted">${text(c && c.subject_id)}</span></td><td>${text(c && c.spec_name)}<br><span class="mono muted">${text(c && c.spec_sha256)}</span></td><td><span class="mono">${text(c && c.created_at)}</span></td><td>${linkCell(c && c.link)}</td></tr>`,
      )
      .join("");
    const count = list(certificates).length;
    const body = count
      ? `<div class="e-table-scroll"><table class="e-table" data-proofs-certificates><thead><tr><th>Theorem</th><th>Verdict</th><th>Link grade</th><th>Trust</th><th>Subject</th><th>Specification</th><th>Created</th><th>Link</th></tr></thead><tbody>${rows}</tbody></table></div>`
      : `<div class="v2-gate" data-proofs-empty>No published proof certificates are loaded in this snapshot.</div>`;
    return `<section class="e-panel" id="proofs-certificates" data-proofs-panel="certificates"><div class="e-panel-head"><h2>Proof certificates</h2><span class="badge">${count} certificate${count === 1 ? "" : "s"}</span></div><div class="v2-panel-body">${body}</div></section>`;
  }

  function gapsPanel(gaps) {
    const rows = list(gaps)
      .map((gap) => {
        const record = gap && typeof gap === "object" ? gap : { detail: String(gap) };
        const classification =
          record.classification || record.kind || record.status || "gap";
        const subject =
          record.subject || record.id || record.subject_id || record.verify || record.unit || "—";
        const detail =
          record.reason || record.detail || record.message || record.summary || JSON.stringify(record);
        return `<tr data-named-gap="${esc(subject)}"><td>${text(classification)}</td><td><span class="mono">${text(subject)}</span></td><td>${text(detail)}</td></tr>`;
      })
      .join("");
    const count = list(gaps).length;
    const body = count
      ? `<div class="e-table-scroll"><table class="e-table" data-proofs-gaps><thead><tr><th>Classification</th><th>Subject</th><th>Reason</th></tr></thead><tbody>${rows}</tbody></table></div>`
      : `<div class="v2-gate" data-proofs-gaps-empty>No named gaps are published in this snapshot.</div>`;
    return `<section class="e-panel" id="proofs-named-gaps" data-proofs-panel="gaps"><div class="e-panel-head"><h2>Named gaps</h2><span class="badge">${count} gap${count === 1 ? "" : "s"}</span></div><div class="v2-panel-body">${body}<div class="v2-gate" data-proofs-gaps-note>Named gaps are not proofs: a gap lists what has no certificate yet and is never rendered as a proof.</div></div></section>`;
  }

  function renderProofs(certificates, gaps, generatedAt) {
    const generated = generatedAt
      ? `<p class="muted mono" data-proofs-generated>generated ${esc(generatedAt)}</p>`
      : "";
    return `${generated}${certificatesPanel(certificates)}${gapsPanel(gaps)}`;
  }

  const ProofsPack = { renderProofs, certificatesPanel, gapsPanel };
  if (typeof window !== "undefined") window.ProofsPack = ProofsPack;
  if (typeof module !== "undefined" && module.exports) module.exports = ProofsPack;
})();
