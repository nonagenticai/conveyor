import { expect, test } from "../fixture";

import { invoke } from "../helpers";

// conveyor#1981 — the portfolio domain: the row an action writes is the row the portfolio
// screen reads. `PortfolioScreen` (`apps/web/src/screens/v2.rs`) loads `portfolios.list` (limit
// 200, newest `updated_at` first) and renders the first table under the `#portfolios` heading;
// `portfolios.create` and `portfolios.update` are the only writers of that row. The update is
// `If-Match`-guarded: the version is carried as the header, never as a body field.

type PortfolioOut = {
  id: string;
  key: string;
  name: string;
  status: string;
  version: number;
};

test("@verify=D2.portfolio.1 a renamed portfolio is the row the portfolio screen shows", async ({
  page,
  request,
}) => {
  const stamp = Date.now();
  const originalName = `domain proof portfolio ${stamp}`;
  const renamedName = `domain proof portfolio renamed ${stamp}`;

  // The write action: a first-class portfolio whose key and name are unique per tenant for this
  // run, so a re-run or a sibling spec cannot collide with the tenant's uniqueness constraints.
  const created = await invoke<PortfolioOut>(request, "portfolios.create", {
    key: `e2e-domain-portfolio-${stamp}`,
    name: originalName,
  });
  expect(created.name).toBe(originalName);

  // The edit action: the version `portfolios.create` returned is the `If-Match` precondition
  // (the helper sends it as the header). The body carries only `id` + the new `name`.
  const updated = await invoke<PortfolioOut>(
    request,
    "portfolios.update",
    { id: created.id, name: renamedName },
    created.version,
  );
  expect(updated.name).toBe(renamedName);
  expect(updated.version).toBe(created.version + 1);

  // The read-back: `/portfolio` renders `portfolios.list`, and the table directly under the
  // `#portfolios` heading has the Key/Name/Status/Owner/Version cells. The renamed row is the
  // newest-updated, so it is on that page, and its Name cell is the name the screen shows.
  await page.goto("/portfolio");
  await page.getByTestId("portfolio-tab-programme").click();
  await expect(page.getByRole("heading", { name: "Portfolios", exact: true })).toBeVisible();
  const portfolioTable = page.locator("#portfolios").locator("xpath=following::table[1]");
  await expect(
    portfolioTable.getByRole("cell", { name: renamedName, exact: true }),
  ).toBeVisible();
  await expect(
    portfolioTable.getByRole("cell", { name: originalName, exact: true }),
  ).toHaveCount(0);

  // The real refusal: replay the update with the version `portfolios.create` carried. The row
  // has moved on, so the server answers `412` with its own `precondition-failed` type and names
  // the version it is actually at; the helper rethrows that problem body verbatim.
  const stale = invoke<PortfolioOut>(
    request,
    "portfolios.update",
    { id: created.id, name: `${renamedName} stale ${stamp}` },
    created.version,
  );
  await expect(stale).rejects.toThrow(/portfolios\.update: 412/);
  await expect(stale).rejects.toThrow(/"type":"precondition-failed"/);
  await expect(stale).rejects.toThrow(
    new RegExp(
      `the portfolio is at version ${updated.version}, not the version the caller supplied`,
    ),
  );
});
