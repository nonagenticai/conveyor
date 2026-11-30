// Focus and announcement helpers. A sheet is a dialog: focus enters it on open, Tab stays
// inside, Escape closes, and focus returns to the opener (SPEC §8).

const FOCUSABLE =
  'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

/**
 * @param {HTMLElement} container
 * @returns {HTMLElement[]}
 */
export function focusables(container) {
  return /** @type {HTMLElement[]} */ (
    Array.from(container.querySelectorAll(FOCUSABLE)).filter(
      (node) => node instanceof HTMLElement && node.offsetParent !== null,
    )
  );
}

/**
 * Trap Tab inside a container. Returns the release function.
 * @param {HTMLElement} container
 * @param {() => void} onEscape
 */
export function trapFocus(container, onEscape) {
  const onKey = (event) => {
    if (event.key === "Escape") {
      event.preventDefault();
      onEscape();
      return;
    }
    if (event.key !== "Tab") return;
    const items = focusables(container);
    if (items.length === 0) {
      event.preventDefault();
      return;
    }
    const first = items[0];
    const last = items[items.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  };
  container.addEventListener("keydown", onKey);
  return () => container.removeEventListener("keydown", onKey);
}

/**
 * Focus the first preferred control inside `node`, else the first focusable, else the node.
 * A sheet's first focusable is its Close button; a sheet with a field should start at the field.
 * @param {HTMLElement|null} node
 * @param {string} [prefer] a CSS selector for the controls to try first
 */
export function focusFirst(node, prefer) {
  if (!node) return;
  const preferred = prefer ? node.querySelector(prefer) : null;
  const target = preferred ?? focusables(node)[0] ?? node;
  /** @type {HTMLElement} */ (target).focus();
}

/** @param {string} message */
export function announce(message) {
  const host = document.getElementById("announcer");
  if (!host) return;
  host.textContent = "";
  // A second task boundary makes repeated identical announcements audible.
  setTimeout(() => {
    host.textContent = message;
  }, 30);
}
