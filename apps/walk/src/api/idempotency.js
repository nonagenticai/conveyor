// The Idempotency-Key rule for the action sheet (#1028).
//
// The server claims a key before the action's transaction (`crates/actions/src/invoke.rs`), and
// the manifest tells the client which actions are safe to repeat. The old rule keyed only names
// ending `.create`, so runs.start, authoring.intake, meetings.schedule, eval_runs.start,
// process_runs.start and ops.incident — all declared `idempotent = false` — carried none.

/**
 * Whether an action needs a fresh Idempotency-Key.
 *
 * A write the manifest does not declare idempotent gets one; an action absent from the manifest
 * has never been granted, so the sheet cannot submit it and the answer is irrelevant.
 *
 * @param {{name?: string, idempotent?: boolean}[]|undefined|null} manifest
 * @param {string} name
 * @returns {boolean}
 */
export function needsIdempotencyKey(manifest, name) {
  const entry = (manifest ?? []).find((item) => item?.name === name);
  return entry !== undefined && entry.idempotent !== true;
}
