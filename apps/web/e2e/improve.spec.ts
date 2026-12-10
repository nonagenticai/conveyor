// @verify=UI.4 — the improve spec asserts all four states.
import { expect, test, type APIRequestContext, type Page } from "./fixture";

import { authFor, isDevAuth } from "./helpers";

// T18-4 (#565) P3.2 — Improve. A kata opens only with a named instrument and a success
// threshold; without them the server refuses `422 kata_not_measurable` and the queue says why.
//
// conveyor#975: a kata opens only in tenant `kata` (the row and every Get live there), and the
// open form names the tenant it coaches. The dev seed's `fr-test` is the admin of `kata` (and
// `execution`), so it acts there; `execution` is the target tenant the form names. The
// unmeasurable refusal fires before any binding or instrument read, so the binding id below
// need not exist — the assertion is still the kata's own sentence, not a missing parent.

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice; bob is the empty tenant. */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

/** The caller's memberships as the dev API states them: the tenants the test may name. */
async function memberships(
  request: APIRequestContext,
): Promise<{ slug: string; tenant_id: string }[]> {
  const me = await request.get("/api/me", { headers: authFor("fr-test") });
  expect(me.ok(), `GET /api/me as dev:fr-test: ${me.status()}`).toBeTruthy();
  const document = (await me.json()) as {
    memberships: { slug: string; tenant_id: string }[];
  };
  return document.memberships;
}

/** Swap the dev cookie: the file's storageState is alice, who holds no kata membership. */
async function asFrTest(page: Page): Promise<void> {
  const host = new URL(process.env.BASE_URL ?? "http://127.0.0.1:8931").hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: "fr-test", domain: host, path: "/" },
  ]);
}

test("(refusal) an unmeasurable kata is not opened", async ({ page, request }) => {
  const members = await memberships(request);
  const kata = members.find((membership) => membership.slug === "kata");
  const coached = members.find((membership) => membership.slug === "execution");
  expect(kata, "the dev seed gives fr-test the kata tenant").toBeTruthy();
  expect(coached, "the dev seed gives fr-test a second tenant to coach").toBeTruthy();

  await asFrTest(page);
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve" })).toBeVisible();
  // The client sends x-active-tenant from the remembered selection: the kata tenant must be
  // the active one before any invoke.
  await page.getByLabel("Active tenant").selectOption(kata!.tenant_id);

  // The refusal precedes any binding read, so this id need not exist.
  await page.getByLabel("Job binding id").fill("0190a5f0-0000-7000-8000-000000000000");
  await page.getByLabel("Signature").fill(unique("e2e-unmeasurable"));
  await page.getByLabel("Kata title").fill("An unmeasurable kata");
  await page.getByLabel("Target reference").fill("process:e2e-unmeasurable");
  await page.getByLabel("Target tenant id").fill(coached!.tenant_id);
  // Deliberately no instrument and no threshold.
  await page.getByRole("button", { name: "Open the kata" }).click();

  // The server's own sentence, naming both missing pieces; no kata view is rendered.
  const notice = page.getByTestId("improve-notice");
  await expect(notice).toContainText(
    "a kata opens only with a named instrument and a success threshold",
  );
  await expect(notice).toContainText("instrument_version_id");
  await expect(notice).toContainText("threshold");
  await expect(page.getByTestId("kata-view")).toHaveCount(0);
});

test("the improve screen has no horizontal page scroll at 1280 and 390", async ({ page }) => {
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve" })).toBeVisible();
  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 900 });
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, `width ${width}`).toBeLessThanOrEqual(0);
  }
});

/** The base fields every open needs; the kind's own fields are each test's subject. */
async function fillBase(page: Page, coachedTenant: string): Promise<void> {
  await page.getByLabel("Job binding id").fill("0190a5f0-0000-7000-8000-000000000118");
  await page.getByLabel("Signature").fill(unique("e2e-instrument-kind"));
  await page.getByLabel("Kata title").fill("A kata with a selected instrument kind");
  await page.getByLabel("Target reference").fill("process:e2e-instrument-kind");
  await page.getByLabel("Target tenant id").fill(coachedTenant);
}

/** Swap to fr-test and select the kata tenant, which the screen's own copy requires. */
async function kataScreen(
  page: Page,
  request: APIRequestContext,
): Promise<{ coached: string }> {
  const members = await memberships(request);
  const kata = members.find((membership) => membership.slug === "kata");
  const coached = members.find((membership) => membership.slug === "execution");
  expect(kata, "the dev seed gives fr-test the kata tenant").toBeTruthy();
  expect(coached, "the dev seed gives fr-test a second tenant to coach").toBeTruthy();
  await asFrTest(page);
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve" })).toBeVisible();
  await page.getByLabel("Active tenant").selectOption(kata!.tenant_id);
  return { coached: coached!.tenant_id };
}

test("(happy) the kind selects its own fields", async ({ page, request }) => {
  await kataScreen(page, request);

  // eval is the default and keeps its two fields.
  await expect(page.getByLabel("Instrument version id")).toBeVisible();
  await expect(page.getByLabel("Benchmark suite id")).toHaveCount(0);
  await expect(page.getByLabel("Contract tool id")).toHaveCount(0);

  await page.getByLabel("Instrument kind").selectOption("benchmark");
  await expect(page.getByLabel("Benchmark suite id")).toBeVisible();
  await expect(page.getByLabel("Dataset revision")).toBeVisible();
  await expect(page.getByLabel("Split sha256")).toBeVisible();
  await expect(page.getByLabel("Prediction")).toBeVisible();
  await expect(page.getByLabel("Instrument version id")).toHaveCount(0);
  await expect(page.getByLabel("Contract tool id")).toHaveCount(0);

  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 900 });
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, `width ${width}`).toBeLessThanOrEqual(0);
  }

  await page.getByLabel("Instrument kind").selectOption("contract");
  await expect(page.getByLabel("Contract tool id")).toBeVisible();
  await expect(page.getByLabel("Threshold text")).toBeVisible();
  await expect(page.getByLabel("Benchmark suite id")).toHaveCount(0);
  await expect(page.getByLabel("Instrument version id")).toHaveCount(0);
});

test("the benchmark kind sends the suite pin", async ({ page, request }) => {
  const { coached } = await kataScreen(page, request);
  await fillBase(page, coached);
  await page.getByLabel("Instrument kind").selectOption("benchmark");
  const suite = "0190a5f0-0000-7000-8000-000000000b01";
  const revision = "revision-7";
  const sha = "ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789";
  await page.getByLabel("Benchmark suite id").fill(suite);
  await page.getByLabel("Dataset revision").fill(revision);
  await page.getByLabel("Split sha256").fill(sha);
  await page
    .getByLabel("Prediction")
    .fill('{"statement":"the suite pin is sent","threshold":0.5}');
  await page.getByLabel("Threshold").fill("0.5");

  const requestPromise = page.waitForRequest("**/api/actions/kata.open/invocations");
  await page.getByRole("button", { name: "Open the kata" }).click();
  const sent = (await requestPromise).postDataJSON() as {
    input: Record<string, unknown>;
  };
  expect(sent.input.instrument_kind).toBe("benchmark");
  expect(sent.input.instrument_id).toBe(suite);
  expect(sent.input.instrument_version).toBe(revision);
  expect(sent.input.split).toBe("test");
  expect(sent.input.split_sha256).toBe(sha.toLowerCase());
  expect(sent.input.prediction).toEqual({
    statement: "the suite pin is sent",
    threshold: 0.5,
  });
  expect(sent.input.threshold).toBe(0.5);
  expect(sent.input.instrument_version_id).toBeUndefined();
  expect(sent.input.threshold_text).toBeUndefined();
});

test("the contract kind sends the tool and its threshold text", async ({ page, request }) => {
  const { coached } = await kataScreen(page, request);
  await fillBase(page, coached);
  await page.getByLabel("Instrument kind").selectOption("contract");
  const tool = "0190a5f0-0000-7000-8000-000000000c01";
  await page.getByLabel("Contract tool id").fill(tool);
  await page.getByLabel("Threshold text").fill("the invoice total is within 0.01");

  const requestPromise = page.waitForRequest("**/api/actions/kata.open/invocations");
  await page.getByRole("button", { name: "Open the kata" }).click();
  const sent = (await requestPromise).postDataJSON() as {
    input: Record<string, unknown>;
  };
  expect(sent.input.instrument_kind).toBe("contract");
  expect(sent.input.instrument_id).toBe(tool);
  expect(sent.input.threshold_text).toBe("the invoice total is within 0.01");
  for (const key of [
    "split",
    "split_sha256",
    "prediction",
    "threshold",
    "instrument_version",
    "instrument_version_id",
  ]) {
    expect(sent.input[key], `${key} is not a contract field`).toBeUndefined();
  }
});

// #1308 (U10): the queue and the lessons are reads now, not gaps the panel names.
test("the coach queue and the lessons are readable", async ({ page }) => {
  await asFrTest(page);
  await page.route("**/api/actions/coach.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          items: [
            {
              id: "00000000-0000-4000-8000-0000000000c1",
              coach_card_id: "00000000-0000-4000-8000-0000000000c2",
              interrupted_card_id: "00000000-0000-4000-8000-0000000000c3",
              signature: "card|conveyor_defect|run|step",
              triage_class: "conveyor_defect",
              state: "open",
              remedy: {
                id: "00000000-0000-4000-8000-0000000000c4",
                remedy_class: "retry",
                detail: {},
                created_at: "2026-12-02T10:01:00Z",
              },
              window_ends_at: "2026-12-03T10:00:00Z",
              created_at: "2026-12-02T10:00:00Z",
            },
          ],
          next_cursor: null,
        },
      }),
    }),
  );
  await page.route("**/api/actions/lessons.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          items: [
            {
              id: "00000000-0000-4000-8000-0000000000d1",
              statement: "pull before assigning",
              state: "promoted",
              independent_count: 2,
              version: 1,
            },
          ],
          next_cursor: null,
        },
      }),
    }),
  );
  await page.goto("/improve");
  await page.getByRole("tab", { name: "Coach" }).click();
  await expect(page.getByTestId("coach-queue-table")).toContainText("conveyor_defect");
  await expect(page.getByTestId("coach-queue-table")).toContainText("retry");
  await page.getByRole("tab", { name: "Lessons" }).click();
  await expect(page.getByTestId("lessons-table")).toContainText("pull before assigning");
});

test("without coach.list the queue panel names the read", async ({ page }) => {
  await asFrTest(page);
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions = (body.actions ?? []).filter((entry) => entry.name !== "coach.list");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/improve");
  await page.getByRole("tab", { name: "Coach" }).click();
  await expect(page.getByText(/coach\.list is not in this role's manifest/)).toBeVisible();
});

// #2115 UI.4 — the four states: the empty tenant, the failed read, the happy path and a refusal.
test("(empty) an empty tenant says so, never a fixture", async ({ page }) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; bob is a dev seed");
  await as(page, "bob");
  await page.goto("/improve");
  await page.getByRole("tab", { name: "Coach" }).click();
  await expect(
    page.getByText("The coach queue is empty: no flow interruption is recorded."),
  ).toBeVisible();
});

test("(error) a failed coach read is the error notice, not a silent empty queue", async ({
  page,
}) => {
  await page.route(/\/api\/actions\/coach\.list\/invocations/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/improve");
  await page.getByRole("tab", { name: "Coach" }).click();
  const notice = page.locator("p.notice[role=alert]");
  await expect(notice).toContainText("coach.list refused");
  await expect(notice).toContainText("forced by the spec");
});
