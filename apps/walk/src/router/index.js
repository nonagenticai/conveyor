// Clean URLs and HTML5 history on the game host's root. Back/forward restores the path; a
// signed-out deep link is kept by the auth module and restored after the callback.

import { resolve } from "./registry.js";

export class Router {
  /**
   * @param {(found: {row: any, params: Record<string,string>}|null, path: string) => void} onRoute
   */
  constructor(onRoute) {
    this.onRoute = onRoute;
    this.handlePop = () => this.resolve();
    this.handleClick = (event) => this.intercept(event);
  }

  start() {
    window.addEventListener("popstate", this.handlePop);
    // #1028: the client's own anchors are plain `<a href>`; without this a detail link hard-loads
    // the document and, on the game host, the memory-only token means the sign-in gate returns.
    document.addEventListener("click", this.handleClick);
    this.resolve();
  }

  stop() {
    window.removeEventListener("popstate", this.handlePop);
    document.removeEventListener("click", this.handleClick);
  }

  /**
   * Intercept a plain left click on an internal route anchor and navigate inside the SPA.
   * External origins, `target`, `download`, modifier clicks and unregistered paths are left alone.
   * @param {MouseEvent} event
   */
  intercept(event) {
    if (
      event.defaultPrevented ||
      event.button !== 0 ||
      event.metaKey ||
      event.ctrlKey ||
      event.shiftKey ||
      event.altKey
    ) {
      return;
    }
    const target = event.target;
    const anchor = target instanceof Element ? target.closest("a[href]") : null;
    if (!anchor || anchor.hasAttribute("download")) return;
    const linkTarget = anchor.getAttribute("target");
    if (linkTarget && linkTarget !== "_self") return;
    const next = new URL(/** @type {HTMLAnchorElement} */ (anchor).href, window.location.href);
    if (next.origin !== window.location.origin) return;
    if (!resolve(next.pathname)) return;
    const here = window.location.pathname + window.location.search;
    if (next.pathname + next.search === here) {
      // A fragment link is the browser's own job (the skip link focuses #screen); only a
      // same-page link with no fragment is a no-op to swallow.
      if (!next.hash) event.preventDefault();
      return;
    }
    event.preventDefault();
    this.navigate(next.pathname + next.search + next.hash);
  }

  /** @param {string} [path] */
  resolve(path = window.location.pathname) {
    this.onRoute(resolve(path), path);
  }

  /**
   * @param {string} path
   * @param {{replace?: boolean}} [options]
   */
  navigate(path, options = {}) {
    if (options.replace) history.replaceState(null, "", path);
    else history.pushState(null, "", path);
    this.resolve(path);
  }
}
