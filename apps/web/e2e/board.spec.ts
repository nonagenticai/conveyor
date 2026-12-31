import { expect, test } from "./fixture";

import {
  archiveTarget,
  confirmWithWaiver,
  createBoardCard,
  decideAsReviewer,
  invoke,
  isDevAuth,
  pendingGateFor,
  recordGateRequests,
  setApprovalPolicy,
  submitUntil,
} from "./helpers";

// The board is the first screen where a write matters: `cards.move` carries the card's
// version as If-Match, and the lane is the state. Both pointer and keyboard paths are real.

test("keyboard moves a card between lanes and the move survives a reload", async ({
  page,
  request,
}) => {
  const title = `e2e keyboard ${Date.now()}`;
  const fixture = await createBoardCard(request, title);

  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  await expect(
    page.locator(".lane", { hasText: "Intake" }).locator(".card", { hasText: title }),
  ).toBeVisible();

  await card.focus();
  await card.press("ArrowRight");
  // The gesture is the action; prove its effect on the board's own rows before the screen read.
  // Under full-suite load the refetch can outlast a DOM wait (#733, the #512 family), and a
  // screen read that fails first tells you nothing about whether the move happened.
  await expect
    .poll(
      async () => {
        const view = await request
          .get(`/api/boards/${fixture.boardId}/cards?limit=200`)
          .then((r) => r.json());
        const row = (view.items ?? []).find(
          (entry: { id: string }) => entry.id === fixture.card.id,
        );
        return row?.list_id;
      },
      { timeout: 30_000 },
    )
    .toBe(fixture.active.id);
  await expect(
    page.locator(".lane", { hasText: "Active" }).locator(".card", { hasText: title }),
  ).toBeVisible({ timeout: 30_000 });

  // The move is persisted, not just a local re-render.
  await page.reload();
  await expect(
    page.locator(".lane", { hasText: "Active" }).locator(".card", { hasText: title }),
  ).toBeVisible();
});

test("@verify=drag-waits-persisted a pointer drag moves a card into another lane", async ({
  page,
  request,
}) => {
  const title = `e2e drag ${Date.now()}`;
  const fixture = await createBoardCard(request, title);

  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  // The gesture posts `cards.move`; holding its response makes a drag that never reached the
  // wire fail by name instead of as a screen-read timeout (measured 2026-12-09: one full-suite
  // run red on this spec, the identical rerun green). A board refetch can rebuild the tile
  // mid-gesture and swallow the dragstart (#733, the #512 family), so the gesture is re-driven
  // until the wire carries an accepted move — the same re-drive the file's forms use.
  const moveRequest = (response: import("@playwright/test").Response) =>
    response.request().method() === "POST" &&
    new URL(response.url()).pathname === "/api/actions/cards.move/invocations";
  let moved: import("@playwright/test").Response | null = null;
  await expect(async () => {
    const pending = page.waitForResponse(moveRequest, { timeout: 10_000 }).catch(() => null);
    await card.dragTo(page.locator(".lane", { hasText: "Active" }));
    moved = await pending;
    expect(moved, "the pointer drag reached the wire (cards.move)").not.toBeNull();
    expect(moved!.ok(), `cards.move answered ${moved!.status()}: ${await moved!.text()}`).toBe(
      true,
    );
  }).toPass({ timeout: 30_000 });

  // The move's effect is proved on the board's own rows before the screen read: under
  // full-suite load the SSE refetch and the board rebuild can outlast a DOM wait (#733, the
  // #512 family), which is the same 30 s API-poll guard the other board tests carry.
  await expect
    .poll(
      async () => {
        const view = await request
          .get(`/api/boards/${fixture.boardId}/cards?limit=200`)
          .then((r) => r.json());
        const row = (view.items ?? []).find(
          (entry: { id: string }) => entry.id === fixture.card.id,
        );
        return row?.list_id;
      },
      { timeout: 30_000 },
    )
    .toBe(fixture.active.id);
  await expect(
    page.locator(".lane", { hasText: "Active" }).locator(".card", { hasText: title }),
  ).toBeVisible({ timeout: 30_000 });
});

test("the New project form offers the tenant's project types", async ({ page, request }) => {
  const catalogue = await invoke<{ items: { code: string; label: string }[] }>(
    request,
    "catalogues.list",
    { kind: "project_type", include_inactive: false },
  );
  const codes = catalogue.items.map((row) => row.code);
  expect(codes.length).toBeGreaterThan(0);

  await page.goto("/boards");
  const select = page.getByLabel("Project type");
  await expect(select).toBeVisible();
  await expect(select.locator("option")).toHaveCount(codes.length);
  const offered = await select
    .locator("option")
    .evaluateAll((options) => options.map((option) => option.value));
  expect(offered).toEqual(codes);
  const selected = await select.inputValue();
  expect(codes).toContain(selected);

  // The default is one the server accepts: create through the form and see the row.
  const title = `Playwright type ${Date.now()}`;
  await page.getByLabel("Project title").fill(title);
  await page.getByRole("button", { name: "Create project" }).click();
  const project = page.locator(".project", { hasText: title });
  const loadMore = page.getByRole("button", { name: "Load more projects" });
  await expect(page.locator(".project").first()).toBeVisible();
  for (let attempt = 0; attempt < 10 && !(await project.isVisible()); attempt += 1) {
    if (!(await loadMore.isVisible())) break;
    await loadMore.click();
    await expect(loadMore).toBeEnabled({ timeout: 10_000 }).catch(() => {});
  }
  await expect(project).toBeVisible();
});

test("one page: the board index reads its projects without per-project detail reads", async ({
  page,
}) => {
  const detailRequests: string[] = [];
  page.on("request", (request) => {
    const path = new URL(request.url()).pathname;
    if (/^\/api\/projects\/[^/]+$/.test(path)) detailRequests.push(path);
  });

  const listReady = page.waitForResponse(
    (response) =>
      response.request().method() === "GET" &&
      new URL(response.url()).pathname === "/api/projects" &&
      new URL(response.url()).searchParams.get("include") === "boards",
  );
  await page.goto("/boards");
  await listReady;
  await expect(page.locator(".project").first()).toBeVisible();
  // The boards come with the page; a project with none would still render, so assert one.
  await expect(page.locator(".project .board-link").first()).toBeVisible();
  // The index's other boot read (the project-type picker) has also resolved, so the initial
  // render is complete rather than mid-load. A screen that read project details would have
  // issued them from this render; settle one rendering frame before asserting none was made.
  await expect(page.getByLabel("Project type")).toBeEnabled();
  await page.evaluate(
    () => new Promise<void>((resolve) => requestAnimationFrame(() => resolve())),
  );
  expect(detailRequests).toEqual([]);
});

test("a project, its card, an edit and an archive round-trip through the UI", async ({
  page,
  request,
}) => {
  const stamp = Date.now();
  const projectTitle = `AAA Playwright board ${stamp}`;
  const cardName = `Playwright card ${stamp}`;

  // #285: archiving is destructive and runs only behind a gate. §5.4 makes the requester's
  // exclusion an invariant, so the gate is decided by the seed's second principal, and each
  // archive confirms the explicit audited waiver in the evidence dialog.
  await setApprovalPolicy(request, "cards.archive", "required");

  await page.goto("/boards");
  await expect(page.getByRole("heading", { name: "Board", exact: true })).toBeVisible();

  // The project is created by the form under test, not by the helper. The form's default type
  // is the catalogue's first, `architecture`, and a card on an architecture-governed board is
  // refused without a trace link to an approved requirement (v1-w2c-6) — which this round-trip
  // is not about. State the type explicitly, as the helper's fixtures do.
  await page.getByLabel("Project title").fill(projectTitle);
  await page.getByLabel("Project type").selectOption("delivery");
  await page.getByRole("button", { name: "Create project" }).click();

  // The index is a keyset page. This title derives an early key, but a long-lived dev
  // database can still push it past page one, so page until it is on screen.
  const project = page.locator(".project", { hasText: projectTitle });
  const loadMore = page.getByRole("button", { name: "Load more projects" });
  await expect(page.locator(".project").first()).toBeVisible();
  for (let attempt = 0; attempt < 10 && !(await project.isVisible()); attempt += 1) {
    if (!(await loadMore.isVisible())) break;
    await loadMore.click();
    await expect(loadMore).toBeEnabled({ timeout: 10_000 }).catch(() => {});
  }
  await expect(project).toBeVisible();

  await project.getByRole("link", { name: "Board" }).click();

  const intake = page.locator(".lane", { hasText: "Intake" });
  await expect(intake).toBeVisible();

  // The action's effect is proved on the board's own rows before the screen read: under the
  // full suite the screen's refetch can be delayed past a DOM wait (measured in CI 2026-11-20).
  const boardId = page.url().split("/").pop();
  const cardNames = async (): Promise<string[]> => {
    const view = await request
      .get(`/api/boards/${boardId}/cards?limit=200`)
      .then((r) => r.json());
    return (view.items ?? []).map((row: { name: string }) => row.name);
  };

  // The board re-renders whenever its own refetch lands, and the form is recreated with it —
  // so a click dispatched in that window posts nothing (measured 2026-11-27: `projects.create`
  // 201, no `cards.create` on the wire). The start run's coach card arrives seconds later, so
  // the window is real here. The assertion below is still the board's own rows.
  await submitUntil(
    async () => {
      await intake.getByLabel("Card name").fill(cardName);
      await intake.getByRole("button", { name: "Add card" }).click();
    },
    async () => (await cardNames()).includes(cardName),
  );
  await expect.poll(cardNames, { timeout: 30_000 }).toContain(cardName);
  await page.reload();

  const card = page.locator(".card", { hasText: cardName });
  await expect(card).toBeVisible();

  const editedName = `${cardName} edited`;
  // The save is the same re-render window as the add: measured in CI 2026-11-27 as the board
  // still carrying the unedited name after the click, so it is re-driven the same way.
  await submitUntil(
    async () => {
      if ((await card.getByLabel("Card name").count()) === 0) {
        await card.getByRole("button", { name: "Edit" }).click();
      }
      await card.getByLabel("Card name").fill(editedName);
      await card.getByLabel("Card description").fill("Edited through the board screen");
      await card.getByRole("button", { name: "Save" }).click();
    },
    async () => (await cardNames()).includes(editedName),
  );

  // Same proof-then-read as the add: the save's effect on the board's own rows, then the screen.
  await expect.poll(cardNames, { timeout: 30_000 }).toContain(editedName);
  // The edited row's id is the gate target's subject; the name already proves the row exists.
  const boardCards = await request
    .get(`/api/boards/${boardId}/cards?limit=200`)
    .then((r) => r.json());
  const editedRow = (boardCards.items ?? []).find(
    (row: { id: string; name: string }) => row.name === editedName,
  ) as { id: string } | undefined;
  expect(editedRow, "the edited card's row").toBeTruthy();
  await page.reload();

  const edited = page.locator(".card", { hasText: editedName });
  await expect(edited).toBeVisible();
  await expect(edited.locator(".card-title")).toHaveText(editedName);
  await expect(page.getByText(cardName, { exact: true })).toHaveCount(0);

  // The first click asks for the gate; the requester cannot decide it, so a distinct approver
  // does, and the requester's retry spends that approval.
  await edited.getByRole("button", { name: "Archive" }).click();
  await confirmWithWaiver(page);
  await expect(page.locator(".toast")).toContainText("Waiting for approval");
  test.skip(!isDevAuth(), "the deployed suite has one principal, so nobody else can decide");
  const gate = await pendingGateFor(request, archiveTarget(editedRow!.id));
  await decideAsReviewer(request, "approvals.decide", gate.id);
  await edited.getByRole("button", { name: "Archive" }).click();
  await confirmWithWaiver(page);
  // Prove the archive on the board's own read before the screen: the destructive path's
  // refetch can be delayed past the default auto-wait under the full suite.
  await expect
    .poll(
      async () => {
        const view = await request
          .get(`/api/boards/${boardId}/cards?limit=200`)
          .then((r) => r.json());
        return (view.items ?? []).map((row: { name: string }) => row.name);
      },
      { timeout: 30_000 },
    )
    .not.toContain(editedName);
  await expect(page.locator(".card", { hasText: editedName })).toHaveCount(0, {
    timeout: 30_000,
  });
  await expect(page.locator(".archived")).toContainText(editedName, { timeout: 30_000 });
});

test("a board beyond 200 cards pages instead of hiding the tail", async ({ page, request }) => {
  const stamp = Date.now();
  const fixture = await createBoardCard(request, `paging-${stamp}`);
  // Page one holds 200 cards; the 202nd is only reachable through the board's card cursor.
  for (let index = 0; index < 200; index += 1) {
    await invoke(request, "cards.create", {
      board_id: fixture.boardId,
      list_id: fixture.active.id,
      name: `bulk ${stamp} ${index}`,
      card_type_code: "bug",
    });
  }
  await invoke(request, "cards.create", {
    board_id: fixture.boardId,
    list_id: fixture.active.id,
    name: `tail card ${stamp}`,
    card_type_code: "bug",
  });

  await page.goto(`/board/${fixture.boardId}`);
  const tail = page.locator(".card", { hasText: `tail card ${stamp}` });
  await expect(page.getByRole("button", { name: "Load more cards" })).toBeVisible();
  await page.getByRole("button", { name: "Load more cards" }).click();
  await expect(tail).toBeVisible({ timeout: 10_000 });
  await expect(page.locator(".problem")).toHaveCount(0);
});

// P2.1: the index is a keyset page too. 51 real projects put the index past its 50-row page,
// and the tail is one cursor away — never silently dropped.
test("more than 50 projects page instead of hiding the tail", async ({ page, request }) => {
  const stamp = Date.now();
  for (let index = 0; index < 51; index += 1) {
    await invoke(request, "projects.create", {
      title: `e2e paging project ${stamp} ${index}`,
      project_type_code: "delivery",
      // v1-e2e-1: the 51 paging rows are fixtures, not programme work.
      test_row: true,
    });
  }

  await page.goto("/boards");
  await expect(page.getByRole("heading", { name: "Board", exact: true })).toBeVisible();
  const projects = page.locator(".project");
  await expect(projects).toHaveCount(50);
  const loadMore = page.getByRole("button", { name: "Load more projects" });
  await expect(loadMore).toBeVisible();
  await loadMore.click();
  await expect.poll(async () => projects.count()).toBeGreaterThan(50);
  await expect(page.locator(".problem")).toHaveCount(0);
});

// S12 empty/error: the index is the only board screen with an empty text. The detail board
// always renders its lanes (a card-less board shows empty lanes, not a message), so there is
// no detail empty state to assert; its failure path is the shell's error panel below.
test("a tenant with no projects says so instead of an empty board index", async ({ page }) => {
  // The index reads one page of projects over REST (`load_projects`), not an action: an empty
  // page is what a tenant with no project work receives.
  await page.route(
    (url) => url.pathname === "/api/projects" && url.searchParams.get("include") === "boards",
    (route) =>
      route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ items: [], next_cursor: null }),
      }),
  );

  await page.goto("/boards");
  await expect(page.getByRole("heading", { name: "Board", exact: true })).toBeVisible();
  await expect(page.getByText("No projects yet.")).toBeVisible();
  await expect(page.locator(".project")).toHaveCount(0);
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a failed project read is the board index's error panel", async ({ page }) => {
  // The same REST page read, failing: the resource surfaces it through `ErrorPanel`.
  await page.route(
    (url) => url.pathname === "/api/projects" && url.searchParams.get("include") === "boards",
    (route) =>
      route.fulfill({
        status: 503,
        contentType: "application/problem+json",
        body: JSON.stringify({
          type: "internal",
          title: "Service Unavailable",
          status: 503,
          detail: "the project store is unavailable",
        }),
      }),
  );

  await page.goto("/boards");
  await expect(page.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(page.locator(".panel.problem")).toContainText("the project store is unavailable");
});

// P2.2: the authoring verbs the board declares — a label, a lane and an unarchive — each
// round-trip through their actions. The card row has no label pill, so the label's proof is
// the card's own API row; the lane and the unarchive are visible on the screen.
test("a label, a lane and an unarchive round-trip through the UI", async ({ page, request }) => {
  const stamp = Date.now();
  const title = `e2e authoring ${stamp}`;
  const fixture = await createBoardCard(request, title);
  // The archive below is a real gate: the requester cannot decide it, and the evidence dialog
  // records the explicit audited waiver reason because the row, not a document, is its subject.
  await setApprovalPolicy(request, "cards.archive", "required");

  await page.goto(`/board/${fixture.boardId}`);
  // The screen's heading is the board's name, not the project's; the fixture's card is the mark.
  await expect(page.locator(".card", { hasText: title })).toBeVisible();

  // A label: created through the panel's form, then attached to the start card's row. The same
  // re-render window applies to this form, so the click is re-driven while the board's own read
  // carries no such label.
  const label = `e2e-label-${stamp}`;
  const labelNames = async (): Promise<string[]> => {
    const board = await request.get(`/api/boards/${fixture.boardId}`).then((r) => r.json());
    return (board.labels ?? []).map((entry: { name: string }) => entry.name);
  };
  await submitUntil(
    async () => {
      await page.getByLabel("Label name").fill(label);
      await page.getByLabel("Label color").fill("teal");
      await page.getByRole("button", { name: "Create label" }).click();
    },
    async () => (await labelNames()).includes(label),
  );
  // Prove the label on the board's own read before waiting on the screen; the refetch can be
  // delayed past the default DOM wait under the full suite.
  await expect.poll(labelNames, { timeout: 30_000 }).toContain(label);
  await expect(page.locator(".label", { hasText: label })).toBeVisible({ timeout: 30_000 });

  // The panel's per-card rows, scoped to the labels panel: an unscoped `div` filter reaches the
  // card's own selects first.
  const labelsPanel = page.locator("section.panel", { hasText: "Board labels" });
  const row = labelsPanel
    .locator("div")
    .filter({ hasText: title })
    .filter({ has: page.locator("select") })
    .last();
  await row.locator("select").selectOption({ label });
  await row.getByRole("button", { name: "Add label" }).click();
  await expect
    .poll(async () => {
      const view = await request.get(`/api/cards/${fixture.card.id}`).then((r) => r.json());
      return (view.labels ?? []).map((entry: { name: string }) => entry.name);
    })
    .toContain(label);

  // A lane: appended through the form. The action's effect is proved on the board's own row —
  // under the full suite the burst of start-process jobs from the >50-project case can delay the
  // screen's refetch past a DOM wait — and the screen then renders it from the server on reload.
  const lane = `e2e lane ${stamp}`;
  await page.getByLabel("New lane name").fill(lane);
  await page.getByRole("button", { name: "Create lane" }).click();
  await expect
    .poll(
      async () => {
        const board = await request.get(`/api/boards/${fixture.boardId}`).then((r) => r.json());
        return (board.lists ?? []).map((entry: { list: { name: string } }) => entry.list.name);
      },
      { timeout: 30_000 },
    )
    .toContain(lane);
  await page.reload();
  await expect(page.locator(".lane", { hasText: lane })).toBeVisible();

  // Archive, then unarchive from the panel: the button reads the card's current version first.
  // The card is a `feature`: the seeded delivery matrix gives `bug` no archive→intake edge, so
  // a bug card's unarchive is refused by the type, not by the screen.
  const featureName = `e2e feature ${stamp}`;
  const feature = await invoke<{ id: string }>(request, "cards.create", {
    board_id: fixture.boardId,
    list_id: fixture.intake.id,
    name: featureName,
    card_type_code: "feature",
  });
  await page.reload();
  const card = page.locator(".card", { hasText: featureName });
  // The first click asks for the gate; a distinct approver decides it, then the retry archives.
  await card.getByRole("button", { name: "Archive" }).click();
  await confirmWithWaiver(page);
  await expect(page.locator(".toast")).toContainText("Waiting for approval");
  test.skip(!isDevAuth(), "the deployed suite has one principal, so nobody else can decide");
  const gate = await pendingGateFor(request, archiveTarget(feature.id));
  await decideAsReviewer(request, "approvals.decide", gate.id);
  await card.getByRole("button", { name: "Archive" }).click();
  await confirmWithWaiver(page);
  // Prove the write on the card's own row before reading the screen (#733, the #512 family):
  // under the full suite the panel's refetch can outlast a DOM wait.
  await expect
    .poll(
      async () => {
        const view = await request.get(`/api/cards/${feature.id}`).then((r) => r.json());
        return view.card?.archived_at ?? null;
      },
      { timeout: 30_000 },
    )
    .not.toBeNull();
  await expect(page.locator(".archived")).toContainText(featureName, { timeout: 30_000 });
  await page.locator(".archived").getByRole("button", { name: "Unarchive" }).click();
  await expect
    .poll(
      async () => {
        const view = await request.get(`/api/cards/${feature.id}`).then((r) => r.json());
        return view.card?.archived_at ?? null;
      },
      { timeout: 30_000 },
    )
    .toBeNull();
  await expect(page.locator(".card", { hasText: featureName })).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".problem")).toHaveCount(0);
});

// @verify=drag-refetch-1 — a board refetch that lands mid-gesture must not replace the card
// nodes. The suite's own pointer test proves the real gesture; this proves the mechanism with
// the refetch forced deterministically: the node keeps a marker, and the drop still posts.
test("a refetch during a drag does not replace the card and the drop still moves it", async ({
  page,
  request,
}) => {
  const title = `e2e drag refetch ${Date.now()}`;
  const fixture = await createBoardCard(request, title);

  // Hold the board's SSE stream so the connection's own replay cannot refetch between setting
  // the marker and starting the gesture (the race that lost the marker under suite load). The
  // frame is released only after dragstart, where the deferral must hold it.
  let streams = 0;
  let releaseFrame!: () => void;
  const frameGate = new Promise<void>((resolve) => {
    releaseFrame = resolve;
  });
  await page.route("**/api/events*", async (route) => {
    const topics = new URL(route.request().url()).searchParams.get("topics") ?? "";
    if (!topics.includes(`board:${fixture.boardId}`)) return route.fallback();
    streams += 1;
    if (streams === 1) {
      await frameGate;
      return route.fulfill({
        status: 200,
        contentType: "text/event-stream",
        body:
          'id: 1\nevent: stream.live\ndata: {"last_event_id":0}\n\n' +
          "id: 2\nevent: card.created\ndata: {}\n\n",
      });
    }
    return route.fulfill({
      status: 503,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "overloaded",
        title: "Service Unavailable",
        status: 503,
        detail: "event stream temporarily overloaded",
      }),
    });
  });

  let boardReads = 0;
  page.on("request", (req) => {
    if (
      req.method() === "GET" &&
      new URL(req.url()).pathname === `/api/boards/${fixture.boardId}`
    ) {
      boardReads += 1;
    }
  });

  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  await expect.poll(() => streams).toBe(1);

  // The marker survives only if the node is not rebuilt by the refetch. Set the marker and
  // start the drag in one page task: the board's SSE subscription sends an initial `resync`
  // that refetches the lanes, and under suite load that refetch can land between two Playwright
  // round-trips (measured on #3265: evaluate at 31.559, resync refetch completed 31.569,
  // dispatchEvent resolved the rebuilt node at 31.645). Once dragstart has set the drag signal,
  // the refetch is deferred instead of rebuilding the card.
  await card.evaluate((element) => {
    element.setAttribute("data-drag-probe", "kept");
    element.dispatchEvent(new Event("dragstart", { bubbles: true, cancelable: true }));
  });

  // A second card's creation emits `card.created`; the board's SSE handler would refetch. The
  // fix defers that refetch while the gesture is in flight.
  await invoke(request, "cards.create", {
    board_id: fixture.boardId,
    list_id: fixture.intake.id,
    name: `${title} second`,
    card_type_code: "bug",
  });
  const readsBefore = boardReads;
  releaseFrame();
  // The finite first stream ends only after the frame was handed to the board's SSE handler;
  // the reconnect is the proof that happened while the drag was still in flight.
  await expect.poll(() => streams).toBeGreaterThanOrEqual(2);
  expect(boardReads, "no board refetch while the drag is in flight").toBe(readsBefore);

  // The dragged node survived the board event; without the deferral it is rebuilt and the
  // marker is gone. This is the deterministic form of the pointer-drag flake measured
  // 2026-12-12.
  await expect(card).toHaveAttribute("data-drag-probe", "kept");

  const lane = page.locator(".lane", { hasText: "Active" });
  const moved = page.waitForResponse(
    (candidate) =>
      candidate.request().method() === "POST" &&
      new URL(candidate.url()).pathname === "/api/actions/cards.move/invocations",
    { timeout: 20_000 },
  );
  await lane.dispatchEvent("dragover");
  await lane.dispatchEvent("drop");
  const response = await moved;
  expect(response.ok(), `cards.move answered ${response.status()}`).toBe(true);
});

// @verify=drag-refetch-2 — a drag the browser cancels (dragend with no drop) clears the signal,
// so the next drop cannot move a card the operator is no longer holding.
test("a cancelled drag posts nothing and clears the signal", async ({ page, request }) => {
  const title = `e2e drag cancel ${Date.now()}`;
  const fixture = await createBoardCard(request, title);
  const boardTopic = `board:${fixture.boardId}`;

  // Hold the board's SSE stream for the gesture: an SSE-triggered refetch would otherwise
  // satisfy the cards read below. With the stream held, the only refetch that can happen is
  // `dragend`'s own, so the barrier proves the cancelled gesture cleared the signal.
  let releaseStream!: () => void;
  const streamGate = new Promise<void>((resolve) => {
    releaseStream = resolve;
  });
  const heldStreams: Promise<void>[] = [];
  await page.route("**/api/events*", (route) => {
    const topics = new URL(route.request().url()).searchParams.get("topics") ?? "";
    if (!topics.includes(boardTopic)) return route.fallback();
    const held = streamGate.then(() =>
      route.fulfill({ status: 200, contentType: "text/event-stream", body: "" }),
    );
    heldStreams.push(held.then(() => undefined, () => undefined));
    return held;
  });

  try {
    await page.goto(`/board/${fixture.boardId}`);
    const card = page.locator(".card", { hasText: title });
    await expect(card).toBeVisible();

    const moves: string[] = [];
    page.on("request", (request) => {
      if (
        request.method() === "POST" &&
        new URL(request.url()).pathname === "/api/actions/cards.move/invocations"
      ) {
        moves.push(request.url());
      }
    });

    await card.dispatchEvent("dragstart");
    // `dragend` clears the drag signal and refetches the board; the refetch's cards read is the
    // deterministic barrier that the cancelled gesture was handled. The drop is dispatched
    // before awaiting it so the drop runs against the cleared signal.
    const refetched = page.waitForResponse(
      (response) =>
        response.request().method() === "GET" &&
        new URL(response.url()).pathname === `/api/boards/${fixture.boardId}/cards`,
      { timeout: 15_000 },
    );
    await card.dispatchEvent("dragend");
    await page.locator(".lane", { hasText: "Active" }).dispatchEvent("drop");
    const afterRefetch = await refetched;
    await afterRefetch.finished();
    // One page task turn for any work spawned by the drop handler before asserting it sent no
    // `cards.move`: the refetch has already settled and nothing may be in flight.
    await page.evaluate(
      () => new Promise<void>((resolve) => requestAnimationFrame(() => resolve())),
    );
    expect(moves, "a cancelled drag posts no cards.move").toEqual([]);
  } finally {
    releaseStream();
    // Let every held handler finish its fulfill before unrouting, or Playwright disposes the
    // route first and the fulfill rejects with "Route is already handled!".
    await Promise.all(heldStreams);
    await page.unroute("**/api/events*");
  }

  // The card is still in its intake lane.
  const view = await request
    .get(`/api/boards/${fixture.boardId}/cards?limit=200`)
    .then((response) => response.json());
  const row = (view.items ?? []).find(
    (entry: { id: string }) => entry.id === fixture.card.id,
  ) as { list_id?: string } | undefined;
  expect(row?.list_id).toBe(fixture.intake.id);
});

// An SSE event that lands while the archive evidence dialog is open is deferred (a refetch
// would rebuild the card tiles and unmount the dialog). Cancelling the dialog must catch up the
// dropped event instead of leaving the board stale until another event or action.
test("cancelling the archive dialog catches up an event deferred while it was open", async ({
  page,
  request,
}) => {
  const title = `e2e dialog refetch ${Date.now()}`;
  const fixture = await createBoardCard(request, title);

  // Double the board's SSE stream so the frame's arrival is deterministic: the first response
  // carries `card.created` and ends, so the client's reconnect proves the handler already ran.
  // Later reconnects get a transient 503 and stay on the route double.
  let streams = 0;
  let releaseFrame!: () => void;
  const frameGate = new Promise<void>((resolve) => {
    releaseFrame = resolve;
  });
  await page.route("**/api/events*", async (route) => {
    const topics = new URL(route.request().url()).searchParams.get("topics") ?? "";
    if (!topics.includes(`board:${fixture.boardId}`)) return route.fallback();
    streams += 1;
    if (streams === 1) {
      await frameGate;
      return route.fulfill({
        status: 200,
        contentType: "text/event-stream",
        body:
          'id: 1\nevent: stream.live\ndata: {"last_event_id":0}\n\n' +
          "id: 2\nevent: card.created\ndata: {}\n\n",
      });
    }
    return route.fulfill({
      status: 503,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "overloaded",
        title: "Service Unavailable",
        status: 503,
        detail: "event stream temporarily overloaded",
      }),
    });
  });

  let boardReads = 0;
  page.on("request", (req) => {
    if (
      req.method() === "GET" &&
      new URL(req.url()).pathname === `/api/boards/${fixture.boardId}`
    ) {
      boardReads += 1;
    }
  });

  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  await expect.poll(() => streams).toBe(1);

  await card.getByRole("button", { name: "Archive" }).click();
  const dialog = page.getByTestId("evidence-dialog");
  await expect(dialog).toBeVisible();

  // The second card is on the server before the dropped event is delivered; only a refetch
  // after the cancelled dialog brings it onto the board.
  const secondTitle = `${title} second`;
  await invoke(request, "cards.create", {
    board_id: fixture.boardId,
    list_id: fixture.intake.id,
    name: secondTitle,
    card_type_code: "bug",
  });

  const readsBefore = boardReads;
  releaseFrame();
  // The finite first stream ends only after the frame was handed to the board's SSE handler;
  // the reconnect is the proof that happened while the dialog was still open.
  await expect.poll(() => streams).toBeGreaterThanOrEqual(2);
  expect(boardReads, "no board refetch while the dialog is open").toBe(readsBefore);

  await dialog.getByTestId("evidence-cancel").click();
  await expect(dialog).toHaveCount(0);
  await expect.poll(() => boardReads, { timeout: 30_000 }).toBeGreaterThan(readsBefore);
  await expect(page.locator(".card", { hasText: secondTitle })).toBeVisible({
    timeout: 30_000,
  });
});

test("clearing_a_custom_field_opens_the_typed_evidence_dialog_and_carries_the_waiver", async ({
  page,
  request,
}) => {
  const stamp = Date.now();
  const title = `e2e custom field ${stamp}`;
  const fixture = await createBoardCard(request, title);
  const fieldName = `field_${stamp}`;
  const field = await invoke<{ id: string }>(request, "custom_fields.create", {
    board_id: fixture.boardId,
    name: fieldName,
    kind: "text",
  });
  await invoke(request, "custom_fields.set_value", {
    card_id: fixture.card.id,
    custom_field_id: field.id,
    content: "old value",
  });
  const reason = "e2e: clearing the field value is the gate subject";
  const gates = recordGateRequests(page);

  // Hold the board's SSE stream so its initial replay cannot refetch before the row is
  // interacted with, then release it once with `resync` to force the replay refetch that used
  // to rebuild the FieldRow and drop the chosen field and typed value mid-interaction.
  let streams = 0;
  let releaseFrame!: () => void;
  const frameGate = new Promise<void>((resolve) => {
    releaseFrame = resolve;
  });
  await page.route("**/api/events*", async (route) => {
    const topics = new URL(route.request().url()).searchParams.get("topics") ?? "";
    if (!topics.includes(`board:${fixture.boardId}`)) return route.fallback();
    streams += 1;
    if (streams === 1) {
      await frameGate;
      return route.fulfill({
        status: 200,
        contentType: "text/event-stream",
        body:
          'id: 1\nevent: stream.live\ndata: {"last_event_id":0}\n\n' +
          "id: 2\nevent: resync\ndata: {}\n\n",
      });
    }
    return route.fulfill({
      status: 503,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "overloaded",
        title: "Service Unavailable",
        status: 503,
        detail: "event stream temporarily overloaded",
      }),
    });
  });

  await page.goto(`/board/${fixture.boardId}`);
  const row = page
    .locator("div.formrow", { hasText: title })
    .filter({ has: page.getByRole("button", { name: "Clear" }) });
  await expect(row).toBeVisible();
  await expect.poll(() => streams).toBe(1);
  await row.locator("select").selectOption(field.id);
  await row.locator("input").fill("replacement value");

  const refetched = page.waitForResponse(
    (response) =>
      response.request().method() === "GET" &&
      new URL(response.url()).pathname === `/api/boards/${fixture.boardId}`,
    { timeout: 30_000 },
  );
  releaseFrame();
  // The finite first stream ends only after the frame was handed to the board's SSE handler;
  // the reconnect is the proof that happened.
  await expect.poll(() => streams).toBeGreaterThanOrEqual(2);
  const refetchedResponse = await refetched;
  expect(refetchedResponse.ok()).toBe(true);
  await refetchedResponse.finished();

  // The replay refetch rebuilt the row; the chosen field and typed value must survive the
  // remount instead of silently resetting.
  await expect(row.locator("select")).toHaveValue(field.id);
  await expect(row.locator("input")).toHaveValue("replacement value");

  await row.getByRole("button", { name: "Clear" }).click();
  const dialog = page.getByTestId("evidence-dialog");
  await expect(dialog).toBeVisible();
  await expect(dialog.getByTestId("evidence-picker")).toBeVisible();
  await confirmWithWaiver(page, reason);

  await expect.poll(() => gates.length).toBeGreaterThan(0);
  const gateInput = gates[gates.length - 1].input;
  expect(gateInput.gate).toBe("custom_fields.clear_value");
  expect(gateInput.input).toMatchObject({
    card_id: fixture.card.id,
    custom_field_id: field.id,
  });
  expect(gateInput.evidence_waiver_reason).toBe(reason);
});
