import { expect, test } from "../fixture";

import { invoke } from "../helpers";

// conveyor#1981 D2 — the programme domain. The proof walks one real chain and, at each hop,
// asks the next layer: the action's output is the record (a baseline row with its own id), the
// screen at `/programme` renders the server's `programmes.list` rows (the table's first cell is
// the name), and the gate's refusal is the store's own 409 when the taker tries to approve.

type ProgrammeOut = { id: string; name: string };
type BaselineOut = { id: string; programme_id: string; kind: string; taken_by: string };

test("@verify=D2.programme.1 a programme is listed and its taker's self-approval is refused", async ({
  page,
  request,
}) => {
  const stamp = Date.now();
  const name = `Domain proof programme ${stamp}`;

  // 1. The programme exists because `programmes.create` wrote it (dev:alice is the taker).
  const programme = await invoke<ProgrammeOut>(request, "programmes.create", { name });
  expect(programme.name).toBe(name);

  // 2. Freeze a management baseline. `kind` is the enum `management | governance | boundary`;
  // the action answers with the baseline row, whose `id` is what approval names.
  const baseline = await invoke<BaselineOut>(request, "programmes.baseline", {
    programme_id: programme.id,
    kind: "management",
  });
  expect(baseline.id).toBeTruthy();
  expect(baseline.programme_id).toBe(programme.id);
  expect(baseline.kind).toBe("management");
  // `taken_by` is the acting principal, so the next call is provably the self-approval case.
  expect(baseline.taken_by).toBeTruthy();

  // 3. UI read-back: `/programme` renders `programmes.list` into a `.table`, one row per
  //    programme, the name in its first cell — the row the action just created is on screen.
  await page.goto("/programme");
  await expect(page.getByRole("heading", { name: "Programme", exact: true })).toBeVisible();
  await expect(page.getByRole("cell", { name })).toBeVisible();

  // 4. Real refusal: the SAME actor who took the baseline approves it. The store answers
  //    `409 self_approval` with its sentence, and `invoke` throws with the problem body —
  //    so the assertion is on the server's words, not a client-side guard.
  await expect(
    invoke(request, "programmes.baseline_approve", { baseline_id: baseline.id }),
  ).rejects.toThrow(
    /409[\s\S]*self_approval[\s\S]*distinct approver|409[\s\S]*distinct approver[\s\S]*self_approval/,
  );
});
