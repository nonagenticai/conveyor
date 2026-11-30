// The write outcome for the action sheet (#1028).
//
// A write has two halves: the invoke and the view refresh (`onDone`). The refresh is part of the
// outcome — the sheet must not close and toast plain success before it has run, because a failed
// read-back then leaves the user with a success message and stale data.

/**
 * Run a write, then its refresh, then report. A rejected refresh is an error, never a success;
 * a rejected invoke is left to the caller (the form shows it and stays open).
 *
 * @param {{name: string, invoke: () => Promise<any>, onDone?: (result: any) => (Promise<any>|void), notify: (message: string, kind: "success"|"error") => void}} spec
 * @returns {Promise<any>} the invoke's result
 */
export async function runWrite({ name, invoke, onDone, notify }) {
  const result = await invoke();
  let refreshError = null;
  try {
    await onDone?.(result);
  } catch (error) {
    refreshError = error;
  }
  if (refreshError) {
    const detail = refreshError instanceof Error ? refreshError.message : String(refreshError);
    notify(`${name} succeeded, but the view did not refresh: ${detail}`, "error");
  } else {
    notify(`${name} succeeded`, "success");
  }
  return result;
}
