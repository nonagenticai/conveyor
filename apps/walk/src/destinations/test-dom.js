// The stubbed DOM the destination unit tests share (the `ops-gate.test.js` pattern, widened so a
// whole `render` can run under `node --test`). Nothing here is server data; the tests assert the
// grant states, never a fixture.

class FakeNode {
  /** @param {string} [tag] */
  constructor(tag = "node") {
    this.tag = tag;
    this.className = "";
    this.textContent = "";
    this.dataset = {};
    this.attrs = {};
    this.children = [];
    this.handlers = {};
    this.id = "";
    this.value = "";
    this.type = "";
    this.firstChild = null;
    this.parent = null;
  }

  _first() {
    this.firstChild = this.children[0] ?? null;
  }

  /** @param {...any} kids */
  append(...kids) {
    for (const kid of kids) {
      this.children.push(kid);
      if (kid && typeof kid === "object") kid.parent = this;
    }
    this._first();
  }

  /** @param {any} kid */
  appendChild(kid) {
    this.append(kid);
  }

  /** @param {any} kid */
  removeChild(kid) {
    this.children = this.children.filter((child) => child !== kid);
    if (kid) kid.parent = null;
    this._first();
  }

  /** @param {...any} kids */
  replaceChildren(...kids) {
    this.children = [];
    this.firstChild = null;
    this.append(...kids);
  }

  remove() {
    if (this.parent) this.parent.removeChild(this);
  }

  /** @param {string} name @param {any} value */
  setAttribute(name, value) {
    this.attrs[name] = String(value);
  }

  /** @param {string} name */
  getAttribute(name) {
    return this.attrs[name];
  }

  /** @param {string} name @param {any} handler */
  addEventListener(name, handler) {
    this.handlers[name] = handler;
  }
}

if (typeof globalThis.document === "undefined") {
  globalThis.Node = /** @type {any} */ (FakeNode);
  globalThis.document = /** @type {any} */ ({
    /** @param {string} tag */
    createElement(tag) {
      return new FakeNode(tag);
    },
    /** @param {string} value */
    createTextNode(value) {
      const node = new FakeNode("text");
      node.textContent = String(value);
      return node;
    },
    getElementById() {
      return null;
    },
  });
}

if (typeof globalThis.window === "undefined") {
  globalThis.window = /** @type {any} */ ({ location: { pathname: "/feedback" } });
}

/**
 * A destination context whose manifest is exactly `actions`.
 * @param {string[]} actions
 * @param {{invoke?: (name: string, input: any) => any}} [options]
 */
export function makeCtx(actions, options = {}) {
  const available = new Set(actions);
  /** @type {any[]} */
  const calls = [];
  return {
    calls,
    /** @param {string} name */
    hasAction: (name) => available.has(name),
    api: {
      /**
       * @param {string} name
       * @param {any} input
       */
      invoke: async (name, input) => {
        calls.push(["invoke", name, input]);
        if (options.invoke) return options.invoke(name, input);
        return { output: { items: [] } };
      },
    },
    shell: {
      /**
       * @param {string} name
       * @param {any} options
       */
      openAction: (name, options) => {
        calls.push(["open", name, options]);
      },
      /** @param {any} error */
      problemPanel: (error) => {
        const panel = document.createElement("div");
        panel.className = "problem";
        panel.setAttribute("role", "alert");
        panel.textContent = String(error?.message ?? error ?? "");
        return panel;
      },
    },
  };
}

/**
 * Every text in the tree, in document order.
 * @param {any} node
 * @param {string[]} [out]
 * @returns {string[]}
 */
export function texts(node, out = []) {
  if (!node) return out;
  if (typeof node === "string") {
    out.push(node);
    return out;
  }
  if (node.tag === "text") {
    if (node.textContent) out.push(node.textContent);
    return out;
  }
  if (node.textContent) out.push(node.textContent);
  for (const child of node.children ?? []) texts(child, out);
  return out;
}

/** @param {any} node */
export function allText(node) {
  return texts(node).join(" ");
}

/**
 * The first button whose text is `label`.
 * @param {any} node
 * @param {string} label
 * @returns {any|null}
 */
export function findButton(node, label) {
  if (!node || typeof node !== "object") return null;
  if (node.tag === "button" && node.textContent === label) return node;
  for (const child of node.children ?? []) {
    const found = findButton(child, label);
    if (found) return found;
  }
  return null;
}

/** @param {any} node */
export async function click(node) {
  assertClickable(node);
  await node.handlers.click?.();
}

/** @param {any} node */
function assertClickable(node) {
  if (!node || typeof node.handlers?.click !== "function") {
    throw new Error("the control has no click handler");
  }
}
