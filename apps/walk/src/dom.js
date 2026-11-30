// Small DOM helpers. Everything server-derived is set as text: no innerHTML of server data
// (SPEC §9). Attributes are set through setAttribute, never by string concatenation.

/**
 * @param {string} tag
 * @param {Record<string, unknown>} [props]
 * @param {...(Node|string|null|undefined)} children
 * @returns {HTMLElement}
 */
export function el(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(props)) {
    if (value === undefined || value === null || value === false) continue;
    if (name === "class") node.className = String(value);
    else if (name === "text") node.textContent = String(value);
    else if (name === "dataset") {
      for (const [key, item] of Object.entries(/** @type {Record<string, unknown>} */ (value))) {
        if (item !== undefined && item !== null) node.dataset[key] = String(item);
      }
    } else if (name.startsWith("on") && typeof value === "function") {
      node.addEventListener(name.slice(2).toLowerCase(), /** @type {EventListener} */ (value));
    } else if (name in node) {
      // Properties like `disabled`, `value`, `href` (on anchors), `role` fall through.
      node[name] = value;
    } else {
      node.setAttribute(name, String(value));
    }
  }
  for (const child of children) {
    if (child === undefined || child === null) continue;
    node.append(typeof child === "string" ? document.createTextNode(child) : child);
  }
  return node;
}

/** @param {Element} node */
export function clear(node) {
  while (node.firstChild) node.removeChild(node.firstChild);
}

/**
 * A labelled field wrapper.
 * @param {string} label
 * @param {HTMLElement} control
 * @param {{hint?: string, id?: string}} [options]
 */
export function field(label, control, options = {}) {
  const id = options.id ?? `f-${Math.random().toString(36).slice(2, 10)}`;
  control.id = id;
  const parts = [el("label", { class: "field-label", for: id }, label)];
  if (options.hint) parts.push(el("p", { class: "field-hint", text: options.hint }));
  parts.push(control);
  return el("div", { class: "field" }, ...parts);
}

/** @param {string} message @param {"info"|"error"|"success"} [kind] */
export function toast(message, kind = "info") {
  const host = document.getElementById("toasts");
  if (!host) return;
  const item = el("div", { class: `toast toast-${kind}`, role: "status", text: message });
  host.append(item);
  setTimeout(() => item.remove(), 6000);
}

// ── the shared read projections the destinations used to copy (#1028) ─────────────────────
// `rows`, `text` and `int` were redefined in 38 destination files and `table` in several. These
// are the common semantics; a wing adopts them as it touches its own screens.

/**
 * The array a list read carries, whatever its envelope.
 * @param {any} value
 * @returns {any[]}
 */
export function rows(value) {
  if (Array.isArray(value?.items)) return value.items;
  return Array.isArray(value) ? value : [];
}

/**
 * A server string, or the em dash the walk's tables use for an absent value.
 * @param {any} row @param {string} key
 * @returns {string}
 */
export function text(row, key) {
  const value = row?.[key];
  return typeof value === "string" && value !== "" ? value : "—";
}

/**
 * A server integer, or the em dash for an absent/non-numeric value.
 * @param {any} row @param {string} key
 * @returns {string}
 */
export function int(row, key) {
  const value = Number(row?.[key]);
  return Number.isFinite(value) ? String(Math.trunc(value)) : "—";
}

/**
 * A titled table block. A cell that is a Node is placed in the cell; anything else is text.
 * @param {string} title @param {string[]} labels @param {any[][]} bodyRows @param {string} [testId]
 * @returns {HTMLElement}
 */
export function table(title, labels, bodyRows, testId) {
  const block = el("section", {}, el("h2", { text: title }));
  const node = el("table", {
    class: "table",
    ...(testId ? { "data-testid": testId } : {}),
  });
  node.append(el("thead", {}, el("tr", {}, ...labels.map((label) => el("th", { text: label })))));
  const tbody = el("tbody");
  for (const cells of bodyRows) {
    tbody.append(
      el(
        "tr",
        {},
        ...cells.map((cell) =>
          cell instanceof Node ? el("td", {}, cell) : el("td", { text: String(cell ?? "—") }),
        ),
      ),
    );
  }
  node.append(tbody);
  block.append(node);
  return block;
}
