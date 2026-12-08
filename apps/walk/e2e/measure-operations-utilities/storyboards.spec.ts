import { expect, test } from "@playwright/test";

// The Storyboards destination (conveyor#1804): the plan gate when storyboards.list is absent,
// the board list, and the detail's ordered panels + voice-over read through storyboards.get.
// The console owns the edits/approvals/audition; the walk proves the destination and its reads.

type Json = { output: unknown };

function json(route: any, body: unknown) {
  return route.fulfill({
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({ output: body } satisfies Json),
  });
}

const BOARD = {
  id: "00000000-0000-4000-8000-000000000180",
  key: "night-watch",
  title: "Night watch",
  status: "draft",
  version: 1,
  lock_version: 2,
  verbatim_items: [],
  scenes: [
    {
      id: "00000000-0000-4000-8000-000000000181",
      position: 0,
      title: "Scene 1",
      synopsis: "The rooftop",
      panels: [
        {
          id: "00000000-0000-4000-8000-000000000182",
          action_description: "Ada lifts the lantern",
          shot_size: "CU",
          shot_number: "12A",
          duration_seconds: 3.5,
          approved_by: null,
          vo_lines: [
            { text: "The city hums below.", seconds: 1.25, voice_pack: "af_heart", speed: 1.0 },
          ],
        },
      ],
    },
  ],
  assets: [],
  versions: [],
};

test("without storyboards.list the destination is the plan gate naming it", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => entry.name !== "storyboards.list");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/storyboards");
  await expect(page.getByRole("heading", { name: "Storyboards is planned" })).toBeVisible();
  await expect(page.getByText(/storyboards\.list is not in this role's manifest/)).toBeVisible();
});

test("the list reads storyboards.list and links the live version", async ({ page }) => {
  await page.route("**/api/actions/storyboards.list/invocations", (route: any) =>
    json(route, {
      items: [
        {
          key: "night-watch",
          title: "Night watch",
          draft: { id: BOARD.id, version: 1, status: "draft" },
          approved: null,
        },
      ],
    }),
  );

  await page.goto("/storyboards");
  await expect(page.getByRole("heading", { name: "Storyboards", level: 1 })).toBeVisible();
  const library = page.getByTestId("storyboards-library");
  await expect(library).toContainText("night-watch");
  await expect(library).toContainText("Night watch");
  await expect(library).toContainText("v1 · draft");
});

test("the detail reads storyboards.get and renders the ordered panels and voice-over", async ({
  page,
}) => {
  await page.route("**/api/actions/storyboards.get/invocations", async (route: any) => {
    const body = route.request().postDataJSON() as { input?: { id?: string } };
    expect(body.input?.id).toBe(BOARD.id);
    return json(route, BOARD);
  });

  await page.goto(`/storyboards/${BOARD.id}`);
  await expect(page.getByRole("heading", { name: /Night watch/ })).toBeVisible();
  const panels = page.getByTestId("storyboard-panels");
  await expect(panels).toContainText("Ada lifts the lantern");
  await expect(panels).toContainText("CU · 12A");
  const vo = page.getByTestId("storyboard-vo");
  await expect(vo).toContainText("The city hums below.");
  await expect(vo).toContainText("af_heart");
});
