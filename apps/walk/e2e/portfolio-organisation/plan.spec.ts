import { expect, test } from "@playwright/test";

// Plan and the board: the project's WBS/baselines/registers, the real change_rationale_required
// refusal, the board's lanes and cards, an If-Match move, the destructive archive gate, and the
// empty/loading/error/gate states.

test.describe.configure({ mode: "serial" });

const PROJECT = {
  id: "00000000-0000-4000-8000-000000000080",
  key: "S1-PLAN",
  name: "S1 plan project",
  status: "active",
};
const BOARD_ID = "00000000-0000-4000-8000-000000000081";
const LANE_ID = "00000000-0000-4000-8000-000000000082";
const CARD = {
  id: "00000000-0000-4000-8000-000000000083",
  name: "S1 board card",
  list_id: LANE_ID,
  card_type_code: "feature",
  status: "ready",
  version: 5,
};

function json(route: any, body: unknown) {
  return route.fulfill({
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({ output: body }),
  });
}

test("the plan lists the projects and the selected project's plan", async ({ page }) => {
  await page.route(/\/api\/projects\?limit=200$/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ items: [PROJECT] }),
    }),
  );
  await page.route("**/api/actions/wbs.list/invocations", (route) =>
    json(route, { items: [{ title: "S1 WBS item", kind: "deliverable", status: "open", version: 1 }] }),
  );
  await page.route("**/api/actions/baselines.list/invocations", (route) =>
    json(route, { items: [{ name: "S1 baseline", status: "taken", version: 1 }] }),
  );
  await page.route("**/api/actions/registers.list/invocations", (route) =>
    json(route, { items: [{ title: "S1 risk", kind: "risk", status: "open" }] }),
  );

  await page.goto("/plan");
  await expect(page.getByRole("heading", { name: "Plan", level: 1 })).toBeVisible();
  await page.getByTestId("plan-projects").getByRole("button", { name: "Open" }).click();
  await expect(page.getByTestId("plan-wbs")).toContainText("S1 WBS item");
  await expect(page.getByTestId("plan-baselines")).toContainText("S1 baseline");
  await expect(page.getByTestId("plan-registers")).toContainText("S1 risk");
  await expect(page.getByRole("button", { name: "Request change" })).toBeVisible();
});

test("a change without a rationale is the server's change_rationale_required", async ({ page }) => {
  await page.route(/\/api\/projects\?limit=200$/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ items: [PROJECT] }),
    }),
  );
  await page.route("**/api/actions/wbs.list/invocations", (route) => json(route, { items: [] }));
  await page.route("**/api/actions/baselines.list/invocations", (route) => json(route, { items: [] }));
  await page.route("**/api/actions/registers.list/invocations", (route) => json(route, { items: [] }));

  await page.goto("/plan");
  await page.getByTestId("plan-projects").getByRole("button", { name: "Open" }).click();
  await page.getByRole("button", { name: "Request change" }).click();
  const dialog = page.getByRole("dialog", { name: "Request change" });
  await expect(dialog).toBeVisible();

  await dialog.getByLabel(/^Job binding id/).fill("00000000-0000-4000-8000-000000000084");
  await dialog.getByLabel(/^Baseline id/).fill("00000000-0000-4000-8000-000000000085");
  await dialog.getByLabel(/^Title/).fill("S1 change");
  await dialog.getByLabel(/^Impact/).fill("3");
  await dialog.getByRole("button", { name: "Submit" }).click();

  await expect(dialog.locator(".form-error")).toContainText("change_rationale_required");
  await dialog.getByRole("button", { name: "Close" }).click();
});

test("the board renders its lanes and cards, and a move carries If-Match", async ({ page }) => {
  await page.route(`**/api/boards/${BOARD_ID}`, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        board: { id: BOARD_ID, name: "S1 board" },
        lists: [{ list: { id: LANE_ID, name: "Queue", kind: "queue", version: LANE_VERSION } }],
        labels: [],
        fields: [],
      }),
    }),
  );
  await page.route(`**/api/boards/${BOARD_ID}/cards?limit=200`, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ items: [CARD] }),
    }),
  );
  let sentIfMatch: string | undefined;
  await page.route("**/api/actions/cards.move/invocations", async (route) => {
    sentIfMatch = route.request().headers()["if-match"];
    await json(route, {});
  });

  await page.goto(`/board/${BOARD_ID}`);
  await expect(page.getByRole("heading", { name: "S1 board" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Queue" })).toBeVisible();
  await expect(page.getByText("S1 board card")).toBeVisible();
  // #1031: the Type column reads the server's card_type_code, not card_type.
  await expect(page.getByText("feature", { exact: true })).toBeVisible();

  // `exact` because this unit adds a per-lane "Move lane" control: Playwright's `name` matches a
  // substring by default, so the card's "Move" and the lane's "Move lane" both resolved here.
  await page.getByRole("button", { name: "Move", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "Move card" });
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Submit" }).click();
  await expect.poll(() => sentIfMatch).toBe("5");
});

test("archive is destructive and requires an approval id", async ({ page }) => {
  await page.route(`**/api/boards/${BOARD_ID}`, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        board: { id: BOARD_ID, name: "S1 board" },
        lists: [{ list: { id: LANE_ID, name: "Queue", kind: "queue", version: LANE_VERSION } }],
        labels: [],
        fields: [],
      }),
    }),
  );
  await page.route(`**/api/boards/${BOARD_ID}/cards?limit=200`, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ items: [CARD] }),
    }),
  );
  await page.goto(`/board/${BOARD_ID}`);
  await page.getByRole("button", { name: "Archive" }).click();
  const dialog = page.getByRole("dialog", { name: "Archive card" });
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Submit with approval" }).click();
  await expect(dialog.locator(".form-error")).toContainText(
    "an approval id is required for a destructive action",
  );
  await dialog.getByRole("button", { name: "Close" }).click();
});

test("the empty project list is the app's own message", async ({ page }) => {
  await page.route(/\/api\/projects\?limit=200$/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ items: [] }),
    }),
  );
  await page.goto("/plan");
  await expect(page.getByText("No project in this tenant yet.", { exact: true })).toBeVisible();
});

test("the loading state is shown while the projects read is in flight", async ({ page }) => {
  await page.route(/\/api\/projects\?limit=200$/, async (route) => {
    await new Promise((resolve) => setTimeout(resolve, 800));
    await route.continue();
  });
  await page.goto("/plan");
  await expect(page.getByText("Loading…", { exact: true })).toBeVisible();
});

test("a read failure is the problem panel", async ({ page }) => {
  await page.route(/\/api\/projects\?limit=200$/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Internal Server Error",
        status: 500,
        detail: "the plan read failed",
      }),
    }),
  );
  await page.goto("/plan");
  await expect(page.locator(".problem")).toContainText("the plan read failed");
});

test("a signed-out visit is the sign-in gate", async ({ page }) => {
  await page.goto("/plan");
  await page.evaluate(() => {
    document.cookie = "conveyor_dev=; Max-Age=0; Path=/";
  });
  await page.goto("/plan");
  await expect(page.getByRole("heading", { name: "Sign in" })).toBeVisible();
});

// #912. The seven write verbs apps/web carries and the walk did not: a lane's name and position,
// a card's labels, its custom-field values, and an archived card. Each is manifest-gated and each
// sends the input keys its action declares.
const LABEL_ID = "00000000-0000-4000-8000-000000000084";
const LANE_VERSION = 1;
const FIELD_ID = "00000000-0000-4000-8000-000000000085";

/**
 * Ensure these actions are in the role's manifest, so the screen renders their controls. Measured on
 * #910: a control whose action the CI role does not hold simply does not render, and the assertion
 * then fails as a missing element rather than as a wrong body.
 */
/**
 * Fulfil only when the caller sent If-Match, and answer 412 when it did not — the server's own
 * behaviour (`board/mod.rs:require_precondition_with`). A mock that always returns 200 lets a
 * control that forgets the header pass, which is how five of these verbs first shipped.
 */
function requireIfMatch(route: any, seen: { value?: string }, body: unknown = {}) {
  const header = route.request().headers()["if-match"];
  if (header === undefined) {
    return route.fulfill({
      status: 412,
      contentType: "application/problem+json",
      body: JSON.stringify({ title: "Precondition Required", status: 412, detail: "If-Match is required" }),
    });
  }
  seen.value = header;
  return json(route, body);
}

async function grant(page: any, ...names: string[]) {
  await page.route(/\/api\/actions$/, async (route: any) => {
    const response = await route.fetch();
    const body = await response.json();
    const present = new Set((body.actions ?? []).map((entry: any) => entry.name));
    for (const name of names) {
      if (!present.has(name)) body.actions = [...(body.actions ?? []), { name, kind: "internal" }];
    }
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
}

async function boardRoutes(page: any, opts: { labels?: any[]; fields?: any[] } = {}) {
  await page.route(`**/api/boards/${BOARD_ID}`, (route: any) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        board: { id: BOARD_ID, name: "S1 board" },
        lists: [{ list: { id: LANE_ID, name: "Queue", kind: "queue", version: LANE_VERSION } }],
        labels: opts.labels ?? [],
        fields: opts.fields ?? [],
      }),
    }),
  );
  await page.route(`**/api/boards/${BOARD_ID}/cards?limit=200`, (route: any) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ items: [CARD] }),
    }),
  );
}

test("a lane can be renamed and moved, and each sends the lane id", async ({ page }) => {
  await grant(page, "lists.update", "lists.move");
  await boardRoutes(page);
  const sent: Record<string, any> = {};
  const laneHeaders: Record<string, { value?: string }> = { update: {}, move: {} };
  await page.route("**/api/actions/lists.update/invocations", async (route: any) => {
    sent.update = route.request().postDataJSON();
    await requireIfMatch(route, laneHeaders.update);
  });
  await page.route("**/api/actions/lists.move/invocations", async (route: any) => {
    sent.move = route.request().postDataJSON();
    await requireIfMatch(route, laneHeaders.move);
  });
  await page.goto(`/board/${BOARD_ID}`);

  await page.getByRole("button", { name: "Rename lane" }).click();
  const rename = page.getByRole("dialog", { name: "Rename lane" });
  await expect(rename.locator('input[name="name"]')).toHaveValue("Queue");
  await rename.getByRole("button", { name: "Submit" }).click();
  await expect.poll(() => sent.update?.input?.id).toBe(LANE_ID);
  await expect.poll(() => laneHeaders.update.value).toBe(String(LANE_VERSION));

  await page.getByRole("button", { name: "Move lane" }).click();
  const move = page.getByRole("dialog", { name: "Move lane" });
  await move.getByRole("button", { name: "Submit" }).click();
  await expect.poll(() => sent.move?.input?.id).toBe(LANE_ID);
  await expect.poll(() => laneHeaders.move.value).toBe(String(LANE_VERSION));
});

test("a card's label is added and removed with the board's own label", async ({ page }) => {
  await grant(page, "cards.add_label", "cards.remove_label");
  await boardRoutes(page, { labels: [{ id: LABEL_ID, name: "bug", colour: "red" }] });
  const sent: Record<string, any> = {};
  const labelHeaders: Record<string, { value?: string }> = {};
  for (const verb of ["cards.add_label", "cards.remove_label"]) {
    labelHeaders[verb] = {};
    await page.route(`**/api/actions/${verb}/invocations`, async (route: any) => {
      sent[verb] = route.request().postDataJSON();
      await requireIfMatch(route, labelHeaders[verb]);
    });
  }
  await page.goto(`/board/${BOARD_ID}`);

  await page.getByRole("button", { name: "Add label" }).click();
  await page.getByRole("dialog", { name: "Add label" }).getByRole("button", { name: "Submit" }).click();
  await expect
    .poll(() => [sent["cards.add_label"]?.input?.card_id, sent["cards.add_label"]?.input?.label_id])
    .toEqual([CARD.id, LABEL_ID]);
  await expect.poll(() => labelHeaders["cards.add_label"].value).toBe(String(CARD.version));

  await page.getByRole("button", { name: "Remove label" }).click();
  await page
    .getByRole("dialog", { name: "Remove label" })
    .getByRole("button", { name: "Submit" })
    .click();
  await expect
    .poll(() => [sent["cards.remove_label"]?.input?.card_id, sent["cards.remove_label"]?.input?.label_id])
    .toEqual([CARD.id, LABEL_ID]);
  await expect.poll(() => labelHeaders["cards.remove_label"].value).toBe(String(CARD.version));
});

test("a field value is set, and clearing it is destructive", async ({ page }) => {
  await grant(page, "custom_fields.set_value", "custom_fields.clear_value");
  await boardRoutes(page, { fields: [{ id: FIELD_ID, name: "points", kind: "number" }] });
  let set: any = null;
  await page.route("**/api/actions/custom_fields.set_value/invocations", async (route: any) => {
    set = route.request().postDataJSON();
    await json(route, {});
  });
  await page.goto(`/board/${BOARD_ID}`);

  await page.getByRole("button", { name: "Set value" }).click();
  const setDialog = page.getByRole("dialog", { name: "Set field value" });
  // `content` is required and is the point of the action; the form correctly refuses an empty one.
  await setDialog.getByLabel(/^Content/).fill("3");
  await setDialog.getByRole("button", { name: "Submit" }).click();
  await expect
    .poll(() => [set?.input?.card_id, set?.input?.custom_field_id, set?.input?.content])
    .toEqual([CARD.id, FIELD_ID, 3]);

  // `custom_fields.clear_value` is effect = "destructive": the sheet demands an approval id.
  await page.getByRole("button", { name: "Clear value" }).click();
  const clear = page.getByRole("dialog", { name: "Clear field value" });
  await clear.getByRole("button", { name: "Submit with approval" }).click();
  await expect(clear.locator(".form-error")).toContainText(
    "an approval id is required for a destructive action",
  );
});

test("a card archived in this session is offered for unarchive", async ({ page }) => {
  await grant(page, "cards.archive", "cards.unarchive");
  await boardRoutes(page);
  const archiveHeader: { value?: string } = {};
  // The archive bumps the version: the control that unarchives must send the NEW one.
  // The real response is 204 with no body (cards.rs: `HandlerOutput::no_content`). Mocking a body
  // here is what hid the defect: the client must derive the new version, not read it.
  await page.route("**/api/actions/cards.archive/invocations", async (route: any) => {
    const header = route.request().headers()["if-match"];
    if (header === undefined) {
      return route.fulfill({ status: 412, contentType: "application/problem+json",
        body: JSON.stringify({ title: "Precondition Required", status: 412, detail: "If-Match is required" }) });
    }
    archiveHeader.value = header;
    return route.fulfill({ status: 204, body: "" });
  });
  let unarchived: any = null;
  const unarchiveHeader: { value?: string } = {};
  await page.route("**/api/actions/cards.unarchive/invocations", async (route: any) => {
    unarchived = route.request().postDataJSON();
    await requireIfMatch(route, unarchiveHeader);
  });
  await page.goto(`/board/${BOARD_ID}`);

  await page.getByRole("button", { name: "Archive" }).click();
  const archive = page.getByRole("dialog", { name: "Archive card" });
  await archive.getByLabel("Approval id").fill("00000000-0000-4000-8000-0000000000aa");
  await archive.getByRole("button", { name: "Submit with approval" }).click();

  // The server has no archived-card read, so the list is this session's own — as apps/web keeps it.
  await expect(page.getByRole("heading", { name: "Archived this session" })).toBeVisible();
  await page.getByRole("button", { name: "Unarchive" }).click();
  await page
    .getByRole("dialog", { name: "Unarchive card" })
    .getByRole("button", { name: "Submit" })
    .click();
  await expect.poll(() => unarchived?.input?.id).toBe(CARD.id);
  await expect.poll(() => archiveHeader.value).toBe(String(CARD.version));
  await expect.poll(() => unarchiveHeader.value).toBe(String(CARD.version + 1));
});

test("with the verbs absent from the manifest, none of the new controls render", async ({ page }) => {
  await boardRoutes(page, { labels: [{ id: LABEL_ID, name: "bug" }], fields: [{ id: FIELD_ID, name: "points" }] });
  await page.route(/\/api\/actions$/, async (route: any) => {
    const response = await route.fetch();
    const body = await response.json();
    const hidden = new Set([
      "lists.update",
      "lists.move",
      "cards.add_label",
      "cards.remove_label",
      "custom_fields.set_value",
      "custom_fields.clear_value",
      "cards.unarchive",
    ]);
    body.actions = (body.actions ?? []).filter((entry: any) => !hidden.has(entry.name));
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto(`/board/${BOARD_ID}`);
  await expect(page.getByRole("heading", { name: "Queue" })).toBeVisible();
  for (const name of ["Rename lane", "Move lane", "Add label", "Remove label", "Set value", "Clear value"]) {
    await expect(page.getByRole("button", { name })).toHaveCount(0);
  }
});

// P1.2 — a fresh board has nothing archived, so no session-only list is offered.
test("a fresh board offers no archived card", async ({ page }) => {
  await grant(page, "cards.archive", "cards.unarchive");
  await boardRoutes(page);
  await page.goto(`/board/${BOARD_ID}`);
  await expect(page.getByRole("heading", { name: "Queue" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Archived this session" })).toHaveCount(0);
});

// P4.1 — the value's JSON type follows the field's kind; a text field must send a string.
test("a text field value is set with a string", async ({ page }) => {
  await grant(page, "custom_fields.set_value");
  await boardRoutes(page, { fields: [{ id: FIELD_ID, name: "note", kind: "text" }] });
  let set: any = null;
  await page.route("**/api/actions/custom_fields.set_value/invocations", async (route: any) => {
    set = route.request().postDataJSON();
    await json(route, {});
  });
  await page.goto(`/board/${BOARD_ID}`);
  await page.getByRole("button", { name: "Set value" }).click();
  const dialog = page.getByRole("dialog", { name: "Set field value" });
  // `content` is a JSON Value in the schema, so a text value must be entered as a JSON string.
  await dialog.getByLabel(/^Content/).fill('"a string value"');
  await dialog.getByRole("button", { name: "Submit" }).click();
  await expect.poll(() => set?.input?.content).toBe("a string value");
});

// P4.2 — a server refusal reaches the user verbatim, not the client's guess.
test("a refused lane update is the server's own words", async ({ page }) => {
  await grant(page, "lists.update");
  await boardRoutes(page);
  await page.route("**/api/actions/lists.update/invocations", (route: any) =>
    route.fulfill({
      status: 409,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Conflict",
        status: 409,
        detail: "a change that would strand a stamped card is refused",
      }),
    }),
  );
  await page.goto(`/board/${BOARD_ID}`);
  await page.getByRole("button", { name: "Rename lane" }).click();
  const dialog = page.getByRole("dialog", { name: "Rename lane" });
  await dialog.getByRole("button", { name: "Submit" }).click();
  await expect(dialog.locator(".form-error")).toContainText("a change that would strand a stamped card is refused");
});
