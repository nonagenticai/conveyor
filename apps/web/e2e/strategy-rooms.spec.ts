import { expect, test, type Page } from "./fixture";

import { invoke } from "./helpers";

// Merqi Wave E C3 — the three strategy rooms enabled from the S2 floor of the building directory:
// Business Model Canvas at `/strategy/business-model-canvas`, Operating Model at
// `/strategy/operating-model` and Go-To-Market at `/strategy/go-to-market`. Each room reads the
// real `strategy.set_get` (by id), `models.list` (model artefacts) and, on Go-To-Market,
// `campaign.list`; where no dedicated read exists the room's honest panel states that absence and
// invents no canvas block, operating-model element or claim.

async function stubAction(page: Page, name: string, status: number, body: unknown) {
  await page.route(`**/api/actions/${name}/invocations`, (route) =>
    route.fulfill({
      status,
      contentType: status === 200 ? "application/json" : "application/problem+json",
      body: JSON.stringify(body),
    }),
  );
}

test("[four-state][empty] an empty strategy room says so, never a fixture", async ({ page }) => {
  await stubAction(page, "models.list", 200, { output: { items: [] } });
  await stubAction(page, "campaign.list", 200, { output: { items: [] } });

  await page.goto("/strategy/business-model-canvas");
  await expect(page.getByTestId("strategy-screen")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Business Model Canvas" })).toBeVisible();
  await expect(page.getByTestId("strategy-set-idle")).toContainText(
    "Enter a strategy set id to read its positioning, ICP, personas, messaging, claims and brand identity.",
  );
  await expect(page.getByTestId("strategy-models-empty")).toContainText(
    "No architecture model exists in this tenant.",
  );
  await expect(page.getByTestId("strategy-honest")).toContainText(
    "No dedicated business-model-canvas action or table exists at HEAD.",
  );
  await expect(page.locator(".problem")).toHaveCount(0);

  await page.goto("/strategy/go-to-market");
  await expect(page.getByRole("heading", { name: "Go-To-Market" })).toBeVisible();
  await expect(page.getByTestId("strategy-gtm-campaigns-empty")).toContainText(
    "No campaign anchors a GTM plan in this tenant.",
  );
});

test("[four-state][error] a failed strategy read is the error panel, with a retry", async ({
  page,
}) => {
  await stubAction(page, "models.list", 200, { output: { items: [] } });
  await stubAction(page, "strategy.set_get", 500, { detail: "forced by the spec" });

  await page.goto("/strategy/business-model-canvas");
  await page.getByLabel("Strategy set id").fill("00000000-0000-0000-0000-000000000001");
  await page.getByTestId("strategy-set-read").click();
  const lookup = page.getByTestId("strategy-set-lookup");
  await expect(lookup.locator("div.panel.problem[role=alert]")).toBeVisible();
  await expect(lookup.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(lookup).toContainText("forced by the spec");
  await expect(lookup.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("@verify=C3UI.3 [four-state][happy] the three strategy rooms read the real strategy set, its claims and the tenant models", async ({
  page,
  request,
}) => {
  const stamp = `${Date.now()}-${Math.floor(Math.random() * 1000)}`;
  const title = `Strategy room set ${stamp}`;
  const marker = `positioning marker ${stamp}`;
  const set = await invoke<{ id: string; title: string; subject: string }>(
    request,
    "strategy.set_create",
    {
      subject: "conveyor",
      title,
      positioning: { text: marker },
      icp: { segment: "operator teams" },
      personas: [{ name: "Buyer" }],
      messaging: { headline: "the work, not the workflow" },
    },
  );
  const modelTitle = `Strategy room model ${stamp}`;
  await invoke(request, "models.create", {
    title: modelTitle,
    language: "archimate",
    language_version: "3.2",
  });

  await page.goto("/strategy/business-model-canvas");
  await expect(page.getByRole("heading", { name: "Business Model Canvas" })).toBeVisible();
  await expect(page.getByTestId("strategy-models-table")).toContainText(modelTitle);
  await page.getByLabel("Strategy set id").fill(set.id);
  await page.getByTestId("strategy-set-read").click();
  const detail = page.getByTestId("strategy-set-detail");
  await expect(detail).toContainText(title);
  await expect(detail).toContainText("conveyor");
  await expect(page.getByTestId("strategy-positioning")).toContainText(marker);
  await expect(page.getByTestId("strategy-claims-empty")).toContainText(
    "No claim recorded on this strategy set.",
  );
  await expect(page.getByTestId("strategy-brand-identity-empty")).toContainText(
    "No brand identity recorded on this strategy set.",
  );

  await page.goto("/strategy/operating-model");
  await expect(page.getByRole("heading", { name: "Operating Model" })).toBeVisible();
  await expect(page.getByTestId("strategy-honest")).toContainText(
    "No dedicated operating-model action or read exists at HEAD.",
  );

  await page.goto("/strategy/go-to-market");
  await expect(page.getByRole("heading", { name: "Go-To-Market" })).toBeVisible();
  await expect(page.getByTestId("strategy-gtm-campaigns")).toBeVisible();
});

test("[four-state][refusal] a refused strategy read shows the server's sentence verbatim", async ({
  page,
}) => {
  await stubAction(page, "models.list", 200, { output: { items: [] } });
  await stubAction(page, "campaign.list", 403, {
    status: 403,
    detail: "not permitted: campaign read denied",
  });
  await stubAction(page, "strategy.set_get", 404, {
    status: 404,
    detail: "such strategy set",
  });

  await page.goto("/strategy/business-model-canvas");
  await page.getByLabel("Strategy set id").fill("00000000-0000-0000-0000-000000000002");
  await page.getByTestId("strategy-set-read").click();
  await expect(page.getByTestId("strategy-set-refusal")).toContainText(
    "Refused · 404: such strategy set",
  );

  await page.goto("/strategy/go-to-market");
  await expect(page.getByTestId("strategy-gtm-campaigns-error")).toContainText(
    "Refused · 403: not permitted: campaign read denied",
  );
});
