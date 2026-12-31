// Side-by-side reads with a ceiling. A page that needs one read per row must not walk the rows
// one round trip at a time (#4416), and must not open them all at once either.

/**
 * `run` over every item with at most `limit` in flight; the results keep the items' order. The
 * first rejection rejects the whole call, so a read that may fail alone catches it in `run`.
 * @template T, R
 * @param {T[]} items
 * @param {number} limit
 * @param {(item: T) => Promise<R>} run
 * @returns {Promise<R[]>}
 */
export async function mapLimit(items, limit, run) {
  /** @type {R[]} */
  const results = new Array(items.length);
  let next = 0;
  const worker = async () => {
    while (next < items.length) {
      const index = next++;
      results[index] = await run(items[index]);
    }
  };
  await Promise.all(Array.from({ length: Math.min(limit, items.length) }, worker));
  return results;
}
