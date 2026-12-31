//! The action sheet and the record sheet, driven against the real server.
//!
//! The palette's raw textarea is gone: an action opens its `actions.describe` schema as typed
//! controls, with a labelled JSON fallback that sends the same payload. A detail route wears one
//! record sheet — head, version, available actions, and the pending and problem regions in one
//! fixed order — and an action opened from it is pre-bound to the record's id and version.
//!
//! Every scenario is a real call: fixtures are created through the actions, the refusals are the
//! server's own problem documents, and nothing here stubs a response.

import { expect, test } from "./fixture";
import type { APIRequestContext, Page } from "@playwright/test";

import { authFor, createBoardCard, getJson, invoke } from "./helpers";

/** `actions.describe`, as the sheet itself reads it. */
async function describeAction(
  request: APIRequestContext,
  name: string,
): Promise<{ effect: string; confirm: string; input: { properties?: Record<string, unknown> } }> {
  return invoke(request, "actions.describe", { name });
}

/** Open one action's sheet from the root palette (the banner's Search control). */
async function openAction(page: Page, name: string) {
  await page.getByRole("button", { name: /^Search/ }).first().click();
  const search = page.getByPlaceholder("Search screens and actions…");
  await expect(search).toBeVisible();
  await search.fill(name);
  await page.getByRole("button", { name, exact: true }).first().click();
  await expect(page.getByTestId("action-sheet")).toBeVisible();
}

/** Open one of the record's available actions (the sheet's labelled select). */
async function openRecordAction(page: Page, name: string) {
  const available = page.getByTestId("record-actions");
  await expect(available).toBeVisible();
  await available.selectOption(name);
  await expect(page.getByTestId("action-sheet")).toBeVisible();
}

const invokeButton = (page: Page) =>
  page.getByTestId("action-sheet").getByRole("button", { name: "Invoke" });

test("action-sheet.1 an action opened from the palette renders its schema form", async ({
  page,
  request,
}) => {
  // The Given: an action whose describe input has a string and a number property.
  const spec = await describeAction(request, "evals.draw_split");
  expect(Object.keys(spec.input.properties ?? {})).toEqual(
    expect.arrayContaining(["eval_id", "train_ratio"]),
  );

  await page.goto("/");
  await openAction(page, "evals.draw_split");
  const sheet = page.getByTestId("action-sheet");
  await expect(sheet.getByLabel("eval_id")).toBeVisible();
  await expect(sheet.getByLabel("train_ratio")).toBeVisible();
  await expect(sheet.locator('input[type="number"]')).toHaveCount(1);
  // The raw payload textarea is gone: the only textarea in the DOM is the collapsed fallback.
  await expect(sheet.locator("textarea")).toBeHidden();
});

test("action-sheet.2 every declared field kind renders its control", async ({ page, request }) => {
  // The richest seeded schema: string, integer, boolean, array and date-time. Enum and
  // schemars 1.2.3 `$defs`/`anyOf`/`oneOf` shapes are covered by the schema.rs unit tests and
  // the WEBSCHEMA.3 scenario below.
  const spec = await describeAction(request, "approvals.request");
  const properties = Object.values(spec.input.properties ?? {}) as {
    type?: string | string[];
    format?: string;
    enum?: unknown[];
  }[];
  const kinds = new Set<string>();
  for (const property of properties) {
    if (property.enum) kinds.add("enum");
    const type = Array.isArray(property.type)
      ? property.type.find((name) => name !== "null")
      : property.type;
    if (type === "string" && property.format === "date-time") kinds.add("date-time");
    else if (type) kinds.add(type);
  }
  expect(kinds).toEqual(new Set(["string", "integer", "boolean", "array", "date-time"]));

  await page.goto("/");
  await openAction(page, "approvals.request");
  const sheet = page.getByTestId("action-sheet");
  await expect(sheet.locator('input[type="text"]').first()).toBeVisible();
  await expect(sheet.locator('input[type="number"]').first()).toBeVisible();
  await expect(sheet.locator('input[type="checkbox"]').first()).toBeVisible();
  await expect(sheet.locator('input[type="datetime-local"]').first()).toBeVisible();
  // An array/object property is its own labelled JSON control.
  await expect(sheet.locator("textarea:visible").first()).toBeVisible();
});

test("@verify=WEBSCHEMA.3 schemars 1.2.3 Option<enum> and Option<struct> render typed controls", async ({
  page,
  request,
}) => {
  // `media.render_segment` declares an Option<enum> (`quality`: anyOf [$ref, null]) and
  // Option<struct> fields (`settings`, and the required `segment`) through $defs/$ref.
  const spec = await describeAction(request, "media.render_segment");
  const properties = spec.input.properties as unknown as Record<string, { anyOf?: unknown[] }>;
  expect(properties.quality.anyOf).toBeDefined();

  await page.goto("/");
  await openAction(page, "media.render_segment");
  const sheet = page.getByTestId("action-sheet");

  // Option<enum> → a select of the enum's string values, never a literal "null" option.
  const quality = sheet.getByLabel("quality");
  await expect(quality).toBeVisible();
  const options = await quality
    .locator("option")
    .evaluateAll((rows) => rows.map((row) => (row as HTMLOptionElement).value));
  expect(options).toEqual(["", "final", "preview"]);

  // Option<struct> and the $ref'd required struct are labelled JSON textareas.
  for (const field of ["settings", "segment"]) {
    const control = sheet.getByLabel(field);
    await expect(control).toBeVisible();
    expect(await control.evaluate((element) => element.tagName)).toBe("TEXTAREA");
  }
});

test("action-sheet.3 a 422 field error renders beside the field verbatim", async ({ page }) => {
  await page.goto("/");
  await openAction(page, "evals.create");
  const sheet = page.getByTestId("action-sheet");
  await sheet.getByLabel("name").fill("e2e action sheet");
  await sheet.getByLabel("entry_action").fill("completions.create");
  await sheet.getByLabel("subject_kind").fill("bogus");
  await invokeButton(page).click();

  // The server's own sentence, beside the field it names, while the sheet keeps the entry.
  await expect(
    sheet
      .locator(".field-error")
      .filter({ hasText: "must be completions, copilot, process, external, agent_run or prompt" }),
  ).toBeVisible();
  await expect(sheet).toBeVisible();
  await expect(sheet.getByLabel("name")).toHaveValue("e2e action sheet");
});

test("action-sheet.4 the JSON fallback sends the same payload once", async ({ page, request }) => {
  const fixture = await createBoardCard(request, `sheet fallback ${Date.now()}`);
  await page.goto("/");
  await openAction(page, "boards.get");
  const sheet = page.getByTestId("action-sheet");
  await sheet.getByLabel("id").fill(fixture.boardId);

  await sheet.getByText("JSON fallback").click();
  const fallback = sheet.locator("textarea");
  await expect(fallback).toBeVisible();
  // The details toggle event is queued by the browser; the payload appears on its own task.
  await expect(fallback).not.toHaveValue("");
  expect(JSON.parse(await fallback.inputValue())).toEqual({ id: fixture.boardId });

  const invocations: string[] = [];
  page.on("request", (request_) => {
    if (request_.url().includes("/api/actions/boards.get/invocations")) {
      invocations.push(request_.url());
    }
  });
  await invokeButton(page).click();
  await expect(sheet.getByRole("status")).toContainText("ok · request");
  expect(invocations).toHaveLength(1);
});

test("action-sheet.5 the record sheet renders every region on a detail route", async ({
  page,
  request,
}) => {
  const fixture = await createBoardCard(request, `sheet record ${Date.now()}`);
  await page.goto(`/card/${fixture.card.id}`);

  await expect(page.getByTestId("record-title")).toHaveText(fixture.card.name);
  await expect(page.getByTestId("record-headline")).toBeVisible();
  await expect(page.getByTestId("record-version")).toBeVisible();
  const available = page.getByTestId("record-actions");
  await expect(available).toBeVisible();
  await expect(available.locator("option")).not.toHaveCount(0);

  const pending = page.getByTestId("record-pending");
  const problem = page.getByTestId("record-problem");
  await expect(pending).toBeAttached();
  await expect(problem).toBeAttached();
  const pendingBeforeProblem = await page.evaluate(() => {
    const head = document.querySelector('[data-testid="record-pending"]');
    const tail = document.querySelector('[data-testid="record-problem"]');
    if (!head || !tail) return false;
    return Boolean(
      head.compareDocumentPosition(tail) & Node.DOCUMENT_POSITION_FOLLOWING,
    );
  });
  expect(pendingBeforeProblem).toBe(true);
});

test("action-sheet.6 an action opened from the record sheet is pre-bound to the record", async ({
  page,
  request,
}) => {
  const fixture = await createBoardCard(request, `sheet bound ${Date.now()}`);
  await page.goto(`/card/${fixture.card.id}`);

  await openRecordAction(page, "cards.claim");
  const sheet = page.getByTestId("action-sheet");
  await expect(sheet.getByTestId("sheet-binding")).toContainText(fixture.card.id);
  await invokeButton(page).click();
  await expect(sheet.getByRole("status")).toContainText("ok · request");

  const view = await getJson<{ card: { assignee_id: string | null } }>(
    request,
    `/api/cards/${fixture.card.id}`,
  );
  const me = await getJson<{ principal: { id: string } }>(request, "/api/me");
  expect(view.card.assignee_id).toBe(me.principal.id);
});

test("action-sheet.7 a refusal renders in the record's problem region verbatim", async ({
  page,
  request,
}) => {
  const fixture = await createBoardCard(request, `sheet refusal ${Date.now()}`);
  // The exact refusal this record action is answered with, captured from the same call.
  const missingList = crypto.randomUUID();
  const response = await request.post(`/api/actions/cards.move/invocations`, {
    headers: { ...authFor(), "if-match": String(fixture.card.version) },
    data: { input: { id: fixture.card.id, list_id: missingList } },
  });
  expect(response.ok()).toBe(false);
  const problem = (await response.json()) as { detail: string };

  await page.goto(`/card/${fixture.card.id}`);
  await openRecordAction(page, "cards.move");
  const sheet = page.getByTestId("action-sheet");
  await sheet.getByLabel("list_id").fill(missingList);
  await invokeButton(page).click();

  await expect(page.getByTestId("record-problem")).toHaveText(problem.detail);
  await expect(page.getByTestId("record-title")).toBeVisible();
});

test("action-sheet.8 a gated destructive action states its effect and demands an approval", async ({
  page,
}) => {
  await page.goto("/");
  await openAction(page, "evals.retire");
  const sheet = page.getByTestId("action-sheet");
  await expect(sheet.getByTestId("sheet-effect")).toContainText("destructive");
  await expect(sheet.getByTestId("sheet-policy")).toContainText("policy required");
  await expect(invokeButton(page)).toBeDisabled();
});

test("action-sheet.9 a stale version is refused with both versions named", async ({
  page,
  request,
}) => {
  const fixture = await createBoardCard(request, `sheet stale ${Date.now()}`);
  // Model a missed live frame: the sheet's version is the one the page loaded, not the one a
  // refetch would bring. The cockpit's own spec treats a missed frame the same way.
  await page.route("**/api/events**", (route) => route.abort());
  await page.goto(`/card/${fixture.card.id}`);

  await openRecordAction(page, "cards.update");
  const sheet = page.getByTestId("action-sheet");
  // The record moves behind the open sheet.
  await invoke(
    request,
    "cards.update",
    { id: fixture.card.id, name: `${fixture.card.name} bumped` },
    fixture.card.version,
  );
  await sheet.getByLabel("name").fill(`${fixture.card.name} stale`);
  await invokeButton(page).click();

  const problem = page.getByTestId("record-problem");
  await expect(problem).toContainText(`sent version ${fixture.card.version}`);
  await expect(problem).toContainText(`server now at ${fixture.card.version + 1}`);
  await expect(page.getByTestId("record-title")).toBeVisible();
});

test("action-sheet.10 a non-idempotent write carries an Idempotency-Key and an idempotent read sends none", async ({
  page,
  request,
}) => {
  // I1.1 — the key comes from the manifest's `idempotent` flag, not the action name.
  const manifest = await getJson<{
    actions: { name: string; idempotent?: boolean }[];
  }>(request, "/api/actions");
  const byName = new Map(manifest.actions.map((action) => [action.name, action]));
  expect(byName.get("evals.create")?.idempotent).toBe(false);
  expect(byName.get("boards.get")?.idempotent).toBe(true);

  const fixture = await createBoardCard(request, `sheet idempotency ${Date.now()}`);
  const sent: { url: string; key: string | undefined }[] = [];
  page.on("request", (request_) => {
    if (request_.url().includes("/invocations")) {
      sent.push({
        url: request_.url(),
        key: request_.headers()["idempotency-key"],
      });
    }
  });

  await page.goto("/");
  await openAction(page, "evals.create");
  const writeSheet = page.getByTestId("action-sheet");
  await writeSheet.getByLabel("name").fill(`idempotency-${Date.now()}`);
  await writeSheet.getByLabel("entry_action").fill("boards.get");
  await writeSheet.getByLabel("subject_kind").fill("completions");
  await invokeButton(page).click();
  await expect(writeSheet.getByRole("status")).toContainText("ok · request");
  const write = sent.find((row) => row.url.includes("/api/actions/evals.create/invocations"));
  expect(write, "the non-idempotent write reached the invocation route").toBeTruthy();
  expect(write?.key, "the non-idempotent write carries an Idempotency-Key").toMatch(/^[0-9a-f]{32}$/);

  await page.goto("/");
  await openAction(page, "boards.get");
  const readSheet = page.getByTestId("action-sheet");
  await readSheet.getByLabel("id").fill(fixture.boardId);
  await invokeButton(page).click();
  await expect(readSheet.getByRole("status")).toContainText("ok · request");
  const read = sent.find((row) => row.url.includes("/api/actions/boards.get/invocations"));
  expect(read, "the idempotent read reached the invocation route").toBeTruthy();
  expect(read?.key, "the idempotent read sends no Idempotency-Key").toBeUndefined();
});
