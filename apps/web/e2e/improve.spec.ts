import { expect, test, type APIRequestContext, type Page } from "./fixture";

import { authFor } from "./helpers";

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

test("an unmeasurable kata is not opened", async ({ page, request }) => {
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
