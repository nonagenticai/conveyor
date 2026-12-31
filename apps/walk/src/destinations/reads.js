// The reads of a page that mounts before its data (#4582). The h1 no longer proves that anything
// was read, so the section says so itself: `data-reads` is "loading" until the first reads have
// finished, successfully or not, and "settled" afterwards. The live corpus waits for "settled" and
// then asserts that no `.problem` is shown; a read that never finishes never settles.

/**
 * Mark a section whose content is final without a read (a missing grant).
 * @param {HTMLElement} section
 */
export function settle(section) {
  section.setAttribute("data-reads", "settled");
}

/**
 * Start a page's first reads. Everything `read` throws, a refused read or a render error, goes to
 * `onError`, which shows it; the section settles only after that. The caller does not await this.
 * @param {HTMLElement} section
 * @param {() => Promise<unknown>} read
 * @param {(error: unknown) => void} onError
 */
export function startReads(section, read, onError) {
  section.setAttribute("data-reads", "loading");
  const run = async () => {
    try {
      await read();
    } catch (error) {
      onError(error);
    }
    settle(section);
  };
  // Only a failing `onError` gets here. The error is not on the page, so the page stays unsettled.
  run().catch((error) => console.error("the page could not show its read error", error));
}

/**
 * Name a page after the record it loaded. The shell reads `view.title` when it mounts the view;
 * after that the document title is the page's to change only while its section is mounted.
 * @param {{element: HTMLElement, title: string}} view
 * @param {string} title
 */
export function retitle(view, title) {
  view.title = title;
  if (view.element.isConnected) document.title = `${title} · Gemba Walk`;
}
