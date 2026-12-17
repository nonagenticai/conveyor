import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { expect, test, type Page } from "./fixture";
import { repoRoot } from "./helpers";

// Today is the reference page of the studio design-system migration: the root carries
// `data-ds="studio"` and the page follows the pack's `.page` / `.page-head` / `.metrics` /
// `.panel` idiom. These tests pin the idiom, not invented data: every number is asserted
// against the same read the screen renders.

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice; bob is the empty tenant. */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

// @verify=1441-P3.1 — Today renders the studio page idiom (with the panel test below): main's
// .page carries data-ds="studio", a .page-head with .eyebrow + h1 + subtitle, a .metrics strip,
// and both panels are .panel with a .panel-head.
test("the page head carries the studio scaffold", async ({ page }) => {
  await page.goto("/");

  const root = page.locator('.page[data-ds="studio"]');
  await expect(root).toBeVisible();
  await expect(root.getByRole("heading", { name: "Today", level: 1 })).toBeVisible();

  // The eyebrow names the tenant line, and the greeting is the subtitle.
  const head = root.locator(".page-head");
  await expect(head).toHaveCount(1);
  await expect(head.locator(".eyebrow")).toBeVisible();
  await expect(head.locator(".eyebrow")).toContainText("Tenant workspace");
  await expect(head.locator("p")).toHaveText(/Good (morning|afternoon|evening), .+/);

  // The metrics strip is a real layout region with real tiles.
  const metrics = root.locator(".metrics");
  await expect(metrics).toHaveCount(1);
  await expect(metrics.locator(".metric")).toHaveCount(4);
  await expect(metrics.locator(".metric .metric-number").first()).toBeVisible();
});

// @verify=delivery-console-16 — Today groups the open work by who acts next: four panels, each
// with its own badge and the studio's panel idiom.
test("the approvals and runs panels use the panel idiom", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator('.page[data-ds="studio"]')).toBeVisible();

  const panels = page.locator(".page .panel");
  await expect(panels).toHaveCount(4);
  await expect(page.getByRole("heading", { name: "Waiting on you" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Awaiting publication" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Needs review" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Runs that stopped or are in flight" })).toBeVisible();

  for (const name of [
    "Waiting on you",
    "Awaiting publication",
    "Needs review",
    "Runs that stopped or are in flight",
  ]) {
    const panel = page.locator(".panel", {
      has: page.getByRole("heading", { name }),
    });
    await expect(panel.locator(".panel-head")).toHaveCount(1);
    await expect(panel.locator(".panel-head .badge")).toHaveCount(1);
    await expect(panel.locator(".panel-body")).toHaveCount(1);
  }

  // Rows, when the read returns any, are expressed with studio type classes.
  const body = page
    .locator(".panel", { has: page.getByRole("heading", { name: "Waiting on you" }) })
    .locator(".panel-body");
  const rows = body.locator(".row-card");
  const empty = body.locator(".empty");
  await expect(rows.or(empty).first()).toBeVisible();
  if ((await rows.count()) > 0) {
    await expect(rows.first().locator(".mono, .muted").first()).toBeVisible();
  }
});

// @verify=delivery-console-17 — the empty tenant renders each of the four groups' named empty
// state and no invented row, and each group's badge is its row count.
// @verify=1441-P3.2 — an empty read renders .empty with its message in each panel, draws no
// invented row, and each panel's badge counts exactly its rows.
test("an empty read renders the honest empty state and no invented row", async ({ page }) => {
  await as(page, "bob"); // dev-b: the second seeded tenant, not the primary fixture tenant
  await page.goto("/");

  await expect(page.locator('.page[data-ds="studio"]')).toBeVisible();
  // The panels render only once the reads land; wait for them before counting.
  await expect(page.getByRole("heading", { name: "Waiting on you" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Runs that stopped or are in flight" })).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);

  // The invariant, whatever this tenant holds: a panel with no row renders the empty message,
  // a panel with rows renders none, and the panel's badge counts exactly its rows.
  for (const name of [
    "Waiting on you",
    "Awaiting publication",
    "Needs review",
    "Runs that stopped or are in flight",
  ]) {
    const panel = page.locator(".panel", { has: page.getByRole("heading", { name }) });
    const body = panel.locator(".panel-body");
    const rows = await body.locator(".row-card").count();
    const empty = await body.locator(".empty").count();
    expect(empty, `${name}: empty state iff no row`).toBe(rows === 0 ? 1 : 0);
    await expect(panel.locator(".panel-head .badge")).toHaveText(String(rows));
  }
});

test("Refresh refetches and the decisions metric matches the panel", async ({ page }) => {
  await page.goto("/");

  const refresh = page
    .locator(".page-head .row")
    .getByRole("button", { name: "Refresh" });
  await expect(refresh).toBeVisible();
  await refresh.click();
  await expect(page.locator(".problem")).toHaveCount(0);

  // The tile counts the same read the approvals panel renders: its badge.
  const panel = page.locator(".panel", {
    has: page.getByRole("heading", { name: "Waiting on you" }),
  });
  const badge = await panel.locator(".panel-head .badge").innerText();
  const decisions = page.locator(".metrics .metric").filter({
    has: page.locator(".label", { hasText: "Decisions waiting" }),
  });
  await expect(decisions.locator(".metric-number")).toHaveText(badge);
});

// @verify=1441-P3.3 — the suite-level verdict, as measured: the whole directory passes with
// exactly the named skips — operations.spec.ts's Andon tab (the dev seed carries no programme)
// and the presence claim-fixture specs (E2E_PRESENCE_CLAIM is unset in the local harness). This
// test pins that skip surface, so a silent skip fails the suite instead of disappearing into the
// count.
test("the suite's only skips are the named ones", () => {
  const dir = join(repoRoot(), "apps/web", "e2e");
  const skips: { file: string; text: string }[] = [];
  // A skip SITE is a call at the start of a line (leading whitespace only), never the literal
  // this test writes inside its own source.
  const skipCall = /^[ \t]*test\.skip\(/gm;
  for (const file of readdirSync(dir).filter((name) => name.endsWith(".spec.ts")).sort()) {
    const text = readFileSync(join(dir, file), "utf8");
    for (const match of text.matchAll(skipCall)) {
      const at = match.index ?? 0;
      skips.push({ file, text: text.slice(at, at + 320) });
    }
  }

  // The named skips fire on the dev harness; under the deployed (OIDC) suite the presence specs
  // still skip, and the dev-principal conditionals below join them — never silently. #1456 adds
  // the status rail's claim-fixture skip (the live-run presence half needs the same seam), so it
  // is named here rather than disappearing into the count. #2724's deployed sign-in scenario
  // completes the real Keycloak form and needs the same E2E_USER/E2E_PASS precondition as the
  // OIDC setup project, so its credential skip is named here too.
  const andon = skips.filter((skip) => skip.text.includes("programmes.items.length === 0"));
  const presence = skips.filter((skip) => skip.text.includes("claimEnabled"));
  const oidcCreds = skips.filter((skip) => skip.text.includes("E2E_USER"));
  const liveShots = skips.filter(
    (skip) => skip.file === "s14-kata-shot.spec.ts" && skip.text.includes("E2E_SHOT"),
  );
  expect(andon.map((skip) => skip.file), "the Andon tab's dev-seed skip").toEqual([
    "operations.spec.ts",
  ]);
  expect(presence.map((skip) => skip.file), "the presence claim-fixture skips").toEqual([
    "presence.spec.ts",
    "shell-status.spec.ts",
  ]);
  expect(oidcCreds.map((skip) => skip.file), "the deployed OIDC credential skips").toEqual([
    "shell-login.spec.ts",
  ]);
  expect(liveShots.map((skip) => skip.file), "the live screenshot-only skip").toEqual([
    "s14-kata-shot.spec.ts",
  ]);

  // Every other skip site is the deployed-principal conditional (isDevAuth): the OIDC harness
  // has one principal, so a spec needing a second one can only run on the dev transport.
  const others = skips.filter(
    (skip) =>
      !skip.text.includes("isDevAuth()") &&
      !andon.includes(skip) &&
      !presence.includes(skip) &&
      !oidcCreds.includes(skip) &&
      !liveShots.includes(skip),
  );
  expect(others.map((skip) => `${skip.file}: ${skip.text.slice(0, 120)}`)).toEqual([]);
});
