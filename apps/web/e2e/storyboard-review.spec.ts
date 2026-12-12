import { expect, test, type Page } from "./fixture";

import { invoke } from "./helpers";

// #1804 P4 — one review screen over the panel artefact and the per-line voice-over. Every
// write is the P1/P2 action the screen itself calls; the fixtures and the reads that prove a
// write landed go through `invoke`, so a green assertion is the server's row, never the DOM.

/** A refusal is the server's sentence; `invoke` throws `<action>: <status> <body>`. */
type Attempt<T> =
  | { ok: true; value: T }
  | { ok: false; status: number; detail: string };

async function attempt<T>(run: () => Promise<T>): Promise<Attempt<T>> {
  try {
    return { ok: true, value: await run() };
  } catch (error) {
    // `invoke` throws an `Error`; `String(error)` would prefix the server's sentence with
    // "Error: " and the anchored match below would never see `<action>: <status> <body>`.
    const text = error instanceof Error ? error.message : String(error);
    const match = text.match(/^[\w.]+: (\d{3}) ([\s\S]*)$/);
    if (!match) throw error;
    const body = match[2];
    let detail = body;
    try {
      const problem = JSON.parse(body) as { detail?: string; title?: string };
      detail = problem.detail ?? problem.title ?? body;
    } catch {
      // a non-JSON refusal body is its own text
    }
    return { ok: false, status: Number(match[1]), detail };
  }
}

/**
 * Set a control whose element the screen decides: a `<select>` is chosen by value, an
 * `<input>` is filled. The feedback form's version control is one or the other across the
 * screen's revisions; the action it must carry is the same either way.
 */
async function setControl(page: Page, testId: string, value: string): Promise<void> {
  const control = page.getByTestId(testId);
  const tag = await control.evaluate((element) => element.tagName);
  if (tag === "SELECT") {
    await expect
      .poll(async () => control.locator(`option[value="${value}"]`).count())
      .toBeGreaterThan(0);
    await control.selectOption(value);
    return;
  }
  await control.fill(value);
}

// #1804 P4.1 — the board is reviewed through the panel artefact. A direct update makes the
// UI's cached lock stale; the server's 409 is shown verbatim and the screen re-reads. The
// version is then finalised and its author is visible after the reload.
// @verify=t15-review-panel-board
test("@verify=M5A-ST-5.2 panel_board_edit_reorder_approve", async ({ page, request }) => {
  test.setTimeout(120_000);
  const stamp = Date.now();

  type Panel = {
    id: string;
    action_description: string;
    lock_version: number;
    approved_by?: string | null;
  };
  type Board = {
    id: string;
    key: string;
    title: string;
    status: string;
    lock_version: number;
    approved_by?: string | null;
    scenes: { title: string; panels: Panel[] }[];
    versions?: { version: number; status: string; approved_by?: string | null }[];
  };

  const created = await invoke<Board>(request, "storyboards.create", {
    key: `e2e-board-${stamp}`,
    title: `e2e board ${stamp}`,
    scenes: [
      {
        title: "Scene 1",
        synopsis: "e2e",
        panels: [
          { action_description: `first ${stamp}` },
          { action_description: `second ${stamp}` },
          { action_description: `third ${stamp}` },
        ],
      },
    ],
  });
  const ids = created.scenes[0].panels.map((panel) => panel.id);
  expect(ids, "the fixture creates three ordered panels").toHaveLength(3);

  // The list is the screen's own destination; then the review route.
  await page.goto("/storyboards");
  await expect(page.getByTestId("storyboard-list")).toContainText(created.key);
  await page.goto(`/storyboards/${created.id}`);
  await expect(page.getByRole("heading", { name: "Storyboard review" })).toBeVisible();

  const order = () =>
    page
      .getByTestId("board-panels")
      .getByTestId("panel-row")
      .evaluateAll((rows) => rows.map((row) => row.getAttribute("data-panel-id")));
  const row = (panelId: string) =>
    page.locator(`[data-testid="panel-row"][data-panel-id="${panelId}"]`);
  const board = () => invoke<Board>(request, "storyboards.get", { id: created.id });

  await expect(page.getByTestId("panel-row")).toHaveCount(3);
  expect(await order()).toEqual(ids);

  // Edit one panel. The screen's own write must land on the server.
  const first = row(ids[0]);
  const edited = `edited ${stamp}`;
  // The edit form is an explicit open/close control on the row.
  await first.getByTestId("panel-edit-toggle").click();
  await first.getByTestId("panel-edit-action_description").fill(edited);
  await first.getByTestId("panel-edit-save").click();
  await expect
    .poll(async () => (await board()).scenes[0].panels.find((panel) => panel.id === ids[0])?.action_description)
    .toBe(edited);

  // Reorder: move panel 1 down one, so the order is 2,1,3.
  await first.getByTestId("panel-down").click();
  const reordered = [ids[1], ids[0], ids[2]];
  await expect.poll(async () => (await board()).scenes[0].panels.map((panel) => panel.id)).toEqual(reordered);
  await expect.poll(order).toEqual(reordered);

  // Approve one panel: the approved writer is recorded and the row shows it.
  const third = row(ids[2]);
  await third.getByTestId("panel-approve").click();
  await expect
    .poll(async () => (await board()).scenes[0].panels.find((panel) => panel.id === ids[2])?.approved_by ?? "")
    .not.toBe("");
  await expect(third).toContainText("approved");

  // Make the UI's cached lock stale: a direct update at the version it holds bumps the server.
  // The panels carry their ids, so the rows update in place and keep their ids/locks.
  const before = await board();
  const bumped = `server refresh ${stamp}`;
  const scenes = before.scenes.map((scene) => ({
    title: scene.title,
    synopsis: "e2e",
    panels: scene.panels.map((panel) => ({
      id: panel.id,
      action_description: panel.id === ids[2] ? bumped : panel.action_description,
    })),
  }));
  await invoke(request, "storyboards.update", { id: created.id, scenes }, before.lock_version);

  // The UI's next panel save carries its stale If-Match: the server's 412 sentence, measured
  // independently, is what the screen must show verbatim (CONTRACT §3's precondition).
  const conflict = await attempt(() =>
    invoke(request, "storyboards.update", { id: created.id, scenes }, before.lock_version),
  );
  expect(conflict.ok, "the stale re-send is refused").toBe(false);
  if (conflict.ok) throw new Error("unreachable");
  expect(conflict.status).toBe(412);
  expect(conflict.detail.length, "the 412 carries the server's sentence").toBeGreaterThan(0);

  // The per-panel lock contract (P1.2) is the reorder's 409: the update above bumped the
  // edited panel's lock, so the pre-update order is stale.
  const oldOrder = before.scenes[0].panels.map((panel) => ({
    id: panel.id,
    lock_version: panel.lock_version,
  }));
  const staleReorder = await attempt(() =>
    invoke(request, "storyboards.reorder", { id: created.id, panels: oldOrder }),
  );
  expect(staleReorder.ok, "a stale per-panel lock refuses the reorder").toBe(false);
  if (staleReorder.ok) throw new Error("unreachable");
  expect(staleReorder.status).toBe(409);

  // The UI's next write carries its stale lock: the refusal is verbatim, then the screen
  // re-reads the board and shows what the server actually holds.
  const stale = row(ids[1]);
  await stale.getByTestId("panel-edit-toggle").click();
  await stale.getByTestId("panel-edit-action_description").fill(`stale ${stamp}`);
  await stale.getByTestId("panel-edit-save").click();
  await expect(page.getByTestId("storyboard-refusal")).toContainText(conflict.detail);
  await expect(row(ids[2])).toContainText(bumped);

  // Finalising requires every panel approved; the direct update above cleared them all, so
  // approve each one through the UI first.
  for (const id of ids) {
    const approve = row(id).getByTestId("panel-approve");
    if ((await approve.count()) > 0) await approve.first().click();
  }
  await expect
    .poll(async () => (await board()).scenes[0].panels.every((panel) => Boolean(panel.approved_by)))
    .toBe(true);

  // Finalise: the version is approved and its author is visible after the reload.
  await page.getByTestId("board-finalize").click();
  await expect
    .poll(async () => {
      const current = await board();
      return Boolean(
        current.approved_by ||
          current.status === "approved" ||
          current.versions?.some((version) => version.status === "approved"),
      );
    })
    .toBe(true);
  const finalized = await board();
  const author =
    finalized.approved_by ??
    finalized.versions?.find((version) => version.status === "approved")?.approved_by ??
    null;
  expect(author, "finalising records approved_by").toBeTruthy();

  await page.reload();
  await expect(page.getByTestId("board-versions")).toContainText("approved");
  await expect(page.getByText(author!, { exact: false }).first()).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

// #1804 P4.2 — the per-line voice-over editor. Exact text inside the 0.5–2.0 window, a
// missing verbatim item refused verbatim, an ephemeral audition that persists nothing, and
// reviewer feedback that lands as a production-source eval case for that step.
// @verify=t15-review-vo-feedback-case
test("vo_editor_audition_and_feedback_becomes_a_case", async ({ page, request }) => {
  test.setTimeout(120_000);
  const stamp = Date.now();
  const phrase = `Verbatim Phrase ${stamp}`;
  const feedback = `The cut clipped the payoff ${stamp}`;

  type VoLine = {
    id: string;
    text: string;
    seconds: number;
    voice_pack?: string | null;
    speed?: number | null;
  };
  type Board = {
    id: string;
    scenes: { panels: { id: string; vo_lines?: VoLine[] }[] }[];
  };

  const created = await invoke<Board>(request, "storyboards.create", {
    key: `e2e-vo-${stamp}`,
    title: `e2e vo ${stamp}`,
    verbatim_items: [phrase],
    scenes: [{ title: "Scene 1", panels: [{ action_description: `vo panel ${stamp}` }] }],
  });
  const panelId = created.scenes[0].panels[0].id;

  // The eval and its version are the feedback's destination; create them before the screen
  // reads its version control.
  const evalCreated = await invoke<{ id: string }>(request, "evals.create", {
    name: `e2e storyboard feedback ${stamp}`,
    subject_kind: "completions",
    entry_action: "inference.chat",
  });
  const version = await invoke<{ id: string }>(request, "eval_versions.create", {
    eval_id: evalCreated.id,
  });

  const board = () => invoke<Board>(request, "storyboards.get", { id: created.id });
  const lines = async () =>
    (await board()).scenes[0].panels.find((panel) => panel.id === panelId)?.vo_lines ?? [];
  const lineCount = async () => (await lines()).length;

  await page.goto(`/storyboards/${created.id}`);
  await expect(page.getByRole("heading", { name: "Storyboard review" })).toBeVisible();
  const editor = page.getByTestId("vo-editor").first();

  // Deterministic refusal: a line that drops the configured verbatim item is refused 422.
  const missing = await attempt(() =>
    invoke(request, "vo_lines.set", {
      panel_id: panelId,
      lines: [{ text: `no verbatim ${stamp}`, seconds: 2 }],
    }),
  );
  expect(missing.ok, "the missing verbatim item is refused").toBe(false);
  if (missing.ok) throw new Error("unreachable");
  expect(missing.status).toBe(422);
  expect(missing.detail.length).toBeGreaterThan(0);
  expect(await lineCount()).toBe(0);

  await editor.getByTestId("vo-line-text").fill(`no verbatim ${stamp}`);
  await editor.getByTestId("vo-line-seconds").fill("2");
  await editor.getByTestId("vo-save").click();
  await expect(page.getByTestId("storyboard-refusal")).toContainText(missing.detail);
  await expect.poll(lineCount).toBe(0);

  // The exact line at the floor of the window is stored byte-for-byte and shown as saved.
  // It is deliberately longer than the audition's 240-character preview bound.
  const longLine = `${phrase} ${"preview filler ".repeat(20)}`;
  expect(longLine.length).toBeGreaterThan(240);
  await editor.getByTestId("vo-line-text").fill(longLine);
  await editor.getByTestId("vo-line-seconds").fill("1.5");
  await editor.getByTestId("vo-line-voice").fill("e2e-voice");
  await editor.getByTestId("vo-line-speed").fill("0.5");
  await editor.getByTestId("vo-save").click();
  await expect.poll(lineCount).toBe(1);
  const [saved] = await lines();
  expect(saved.text).toBe(longLine);
  expect(saved.speed).toBe(0.5);
  await expect(editor).toContainText(phrase);

  // The preview bound is a product rule proved WITHOUT a configured speech host: the control
  // says a long saved line is previewed, so removing the bound/label reds this assertion
  // whether or not TTS answers in CI.
  await expect(page.getByTestId("audition-bound").first()).toContainText(
    "preview: first 240 of",
  );

  // Audition: a BOUNDED preview (first 240 characters) of the saved line, and no row written.
  const beforeAudition = await lineCount();
  const probe = await attempt(() =>
    invoke(request, "produce.speech", { text: longLine.slice(0, 240), speed: 0.5 }),
  );
  await editor.getByTestId("vo-audition").first().click();
  if (probe.ok) {
    // The screen labels the preview, which only a bounded (truncated) line produces.
    await expect(page.getByTestId("storyboard-audition")).toContainText(
      "preview: first 240 characters",
    );
  } else {
    await expect(page.locator("body")).toContainText(probe.detail);
  }
  await expect.poll(lineCount).toBe(beforeAudition);

  // An out-of-range speed cannot be submitted: the control bounds it, and no stored line ever
  // carries a speed above the ceiling.
  const speed = editor.getByTestId("vo-line-speed");
  await expect(speed).toHaveAttribute("max", /^2(\.0)?$/);
  await editor.getByTestId("vo-line-text").fill(phrase);
  await editor.getByTestId("vo-line-seconds").fill("1.5");
  await speed.fill("2.5");
  await editor.getByTestId("vo-save").click();
  // The clamp is announced (not silently applied) and the stored line is at the ceiling.
  await expect(page.getByTestId("storyboard-refusal")).toContainText("0.5–2.0 bound");
  // A save with no line selected APPENDS, so the clamped line is the last one, not the first.
  await expect.poll(async () => (await lines()).at(-1)?.speed).toBe(2);

  // Feedback: a production case tagged with the step, for the version the form names.
  await page.getByTestId("feedback-step").selectOption("storyboard");
  // The version control lists the selected eval's versions, so the eval is chosen first.
  await setControl(page, "feedback-eval", evalCreated.id);
  await setControl(page, "feedback-version", version.id);
  await page.getByTestId("feedback-text").fill(feedback);
  await page.getByTestId("feedback-submit").click();
  await expect
    .poll(async () => {
      const listed = await invoke<{
        items: { input: string; tags: string[]; source?: string }[];
      }>(request, "eval_cases.list", { version_id: version.id });
      return listed.items.some(
        (row) =>
          row.source === "production" &&
          row.tags[0] === "storyboard" &&
          row.input === feedback,
      );
    })
    .toBe(true);

  // The 2.5 attempt is behind us: whatever the save did, it never stored an out-of-range rate.
  expect((await lines()).every((line) => (line.speed ?? 0) <= 2)).toBe(true);
  await expect(page.locator(".problem")).toHaveCount(0);
});

// ── #2064 P7: branches ──────────────────────────────────────────────────────────────────────

type BranchBoard = {
  id: string;
  key: string;
  title: string;
  lock_version: number;
  scenes: { title: string; panels: { id: string; action_description: string }[] }[];
};

type Branch = {
  id: string;
  name: string;
  head_storyboard_id: string;
  merged_into_storyboard_id?: string | null;
};

/** The whole row-set with one description everywhere: `storyboards.update` replaces the set. */
function replacementScenes(board: BranchBoard, description: string) {
  return board.scenes.map((scene) => ({
    title: scene.title,
    synopsis: "e2e branches",
    panels: scene.panels.map((panel) => ({
      id: panel.id,
      action_description: description,
    })),
  }));
}

async function branchBoard(request: Parameters<typeof invoke>[0], id: string): Promise<BranchBoard> {
  return invoke<BranchBoard>(request, "storyboards.get", { id });
}

// @verify=PRB.7.1 conveyor#2064: the storyboard screen forks, lists, diffs and merges a branch
// through the four actions #1953 landed.
test("@verify=PRB.7.1 the branches panel forks, lists, diffs and merges", async ({ page, request }) => {
  test.setTimeout(120_000);
  const stamp = Date.now();
  const created = await invoke<BranchBoard>(request, "storyboards.create", {
    key: `e2e-branch-${stamp}`,
    title: `e2e branch ${stamp}`,
    scenes: [
      {
        title: "Scene 1",
        synopsis: "e2e branches",
        panels: [{ action_description: `branch fixture ${stamp}` }],
      },
    ],
  });

  await page.goto(`/storyboards/${created.id}`);
  const panel = page.getByTestId("storyboard-branches");
  await expect(panel, "the branches panel is rendered").toBeVisible();

  const name = `cut ${stamp}`;
  await page.getByTestId("storyboard-branch-name").fill(name);
  await page.getByTestId("storyboard-branch-fork").click();
  await expect(page.getByTestId("storyboard-branches-notice")).toContainText("Branch forked.");

  const row = page.getByTestId("storyboard-branch-row").filter({ hasText: name }).first();
  await expect(row, "the fork is listed").toBeVisible();
  const branchId = (await row.locator("td").nth(1).innerText()).trim();
  expect(branchId, "the branch row carries its id").toMatch(/^[0-9a-f-]{36}$/);

  // Diff against its base: nothing changed, so the result is clean with zero counts.
  await page.getByTestId("storyboard-branch-id").fill(branchId);
  await page.getByTestId("storyboard-branch-diff").click();
  const diff = page.getByTestId("storyboard-branch-diff-result");
  await expect(diff).toContainText("clean true");
  await expect(diff).toContainText("added 0");
  await expect(diff).toContainText("changed 0");
  await expect(diff).toContainText("removed 0");

  // Merge back into this board: a clean merge answers 201 with the merge record.
  await page.getByTestId("storyboard-branch-merge").click();
  await expect(page.getByTestId("storyboard-branches-notice")).toContainText("Merged.");
  await expect(page.getByTestId("storyboard-branch-merge-result")).toContainText("merged");
});

// @verify=PRB.7.2 conveyor#2064: a conflicting merge is the server's typed refusal, on screen.
test("@verify=PRB.7.2 a conflicting merge shows the typed refusal", async ({ page, request }) => {
  test.setTimeout(120_000);
  const stamp = Date.now();
  const created = await invoke<BranchBoard>(request, "storyboards.create", {
    key: `e2e-conflict-${stamp}`,
    title: `e2e conflict ${stamp}`,
    scenes: [
      {
        title: "Scene 1",
        synopsis: "e2e conflict",
        panels: [{ action_description: `conflict fixture ${stamp}` }],
      },
    ],
  });

  // Fork through the API so the fixture controls the two edits that make the conflict.
  const branch = await invoke<Branch>(request, "storyboards.fork", {
    storyboard_id: created.id,
    name: `conflicting ${stamp}`,
  });

  const head = await branchBoard(request, branch.head_storyboard_id);
  await invoke(
    request,
    "storyboards.update",
    { id: head.id, scenes: replacementScenes(head, `branch edit ${stamp}`) },
    head.lock_version,
  );
  const root = await branchBoard(request, created.id);
  await invoke(
    request,
    "storyboards.update",
    { id: root.id, scenes: replacementScenes(root, `root edit ${stamp}`) },
    root.lock_version,
  );

  await page.goto(`/storyboards/${created.id}`);
  await expect(page.getByTestId("storyboard-branches")).toBeVisible();
  await page.getByTestId("storyboard-branch-id").fill(branch.id);
  await page.getByTestId("storyboard-branch-merge").click();

  const notice = page.getByTestId("storyboard-branches-notice");
  await expect(notice).toBeVisible({ timeout: 30_000 });
  await expect(notice).toContainText(/conflict/i);
  await expect(notice).not.toContainText("Merged.");
  // Only the server's 409 envelope carries the conflicting panel; the fallback copy is
  // "conflict: the merge was refused", so these two assertions prove the record path.
  await expect(notice).not.toContainText("the merge was refused");
  // Scene and panel positions are 0-based in the store (`insert_scene_set_tx`), so the
  // fixture's single panel conflicts at scene 0 panel 0.
  await expect(notice).toContainText("scene 0 panel 0");
  await expect(page.getByTestId("storyboard-branch-merge-result")).toBeHidden();
});
