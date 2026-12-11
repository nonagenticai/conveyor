import { expect, test } from "@playwright/test";

// The Studio destination (conveyor#1814): the plan gate when no pane action is granted, the
// nine-pane overview the console's PANES table declares (#2064), the transcript pane's
// documents.list read, and the refusal panel. The pane submit forms are the console's; the walk
// proves the destination and its read.

type Json = { output: unknown };

function json(route: any, body: unknown) {
  return route.fulfill({
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({ output: body } satisfies Json),
  });
}

// apps/web/src/screens/studio/shell.rs `PANES` — every action that opens a pane.
const PANE_ACTIONS = [
  "produce.speech",
  "media.transcribe",
  "media.captions",
  "music.register",
  "music.list",
  "music.attach",
  "media.record_browser",
  "media.run_gherkin",
  "produce.redesign",
  "decks.render",
  "media.produce_video",
  "media.compile_video",
  "media.thumbnail",
  "media.probe_video",
  "review.inbox",
  "produce.blueprints",
  "produce.run",
];

/** Keep exactly the pane actions named in `keep` in the role-filtered manifest. */
async function grant(page: any, keep: string[]) {
  await page.route(/\/api\/actions$/, async (route: any) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter(
      (entry: any) => !PANE_ACTIONS.includes(entry.name) || keep.includes(entry.name),
    );
    for (const name of keep) {
      if (!body.actions.some((entry: any) => entry.name === name)) body.actions.push({ name });
    }
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
}

const DOC = {
  id: "00000000-0000-4000-8000-000000000181",
  title: "Field notes",
  kind: "document",
  content_type: "audio/wav",
  status: "draft",
};

test("without any pane action the studio is the plan gate naming them", async ({ page }) => {
  await grant(page, []);
  await page.goto("/studio");
  await expect(
    page.getByRole("heading", { name: "The content studio is not in this role's manifest" }),
  ).toBeVisible();
  await expect(page.getByText(/produce\.speech, media\.transcribe/)).toBeVisible();
});

// @verify=PRB.3.1 conveyor#2064: the walk's Studio lists the panes the console's PANES table
// declares, so a role granted captions/music/reviews/blueprints reaches them in the game client.
test("the overview lists every pane the console offers and marks the ungranted ones unavailable", async ({ page }) => {
  await grant(page, ["produce.speech", "media.transcribe", "media.captions", "review.inbox", "produce.blueprints"]);
  await page.goto("/studio");
  const overview = page.getByTestId("studio-overview");
  await expect(overview).toContainText("Voice");
  await expect(overview).toContainText("produce.speech");
  await expect(page.getByTestId("studio-tab-voice")).toBeVisible();
  await expect(page.getByTestId("studio-tab-decks")).toContainText("Decks (unavailable)");
  // The panes the console has carried since #1819/#1820/#1821/#2064 and the walk did not.
  for (const slug of ["captions", "music", "reviews", "blueprints"]) {
    await expect(page.getByTestId(`studio-tab-${slug}`)).toBeVisible();
  }
  await expect(page.getByTestId("studio-tab-reviews")).toContainText("Reviews");
});

test("a granted captions pane opens", async ({ page }) => {
  await grant(page, ["media.captions"]);
  await page.goto("/studio/captions");
  // The pane's own h1 names it; the generic panel below repeats the label as an h2, so the
  // assertion names the level rather than matching both headings under strict mode.
  await expect(page.getByRole("heading", { name: "Captions", level: 1 })).toBeVisible();
  await expect(page.getByText(/media.captions/)).toBeVisible();
});

test("transcribe reads documents.list and renders the selector; a refusal is shown verbatim", async ({
  page,
}) => {
  await grant(page, ["media.transcribe", "documents.list"]);
  await page.route("**/api/actions/documents.list/invocations", async (route: any) => {
    const body = route.request().postDataJSON() as { input?: { page?: { limit?: number } } };
    expect(body.input?.page?.limit).toBe(100);
    return json(route, { items: [DOC], next_cursor: null });
  });
  await page.goto("/studio/transcribe");
  await expect(page.getByTestId("studio-transcribe-document")).toContainText("Field notes");

  await page.unroute("**/api/actions/documents.list/invocations");
  await page.route("**/api/actions/documents.list/invocations", (route: any) =>
    route.fulfill({
      status: 403,
      contentType: "application/problem+json",
      body: JSON.stringify({ code: "forbidden", detail: "documents.list is not granted" }),
    }),
  );
  await page.goto("/studio/transcribe");
  await expect(page.getByRole("alert")).toContainText("forbidden");
  await expect(page.getByRole("alert")).toContainText("documents.list is not granted");
});

// conveyor#1749 W4: the video editor route is mapped in the census; the walk renders the
// disposition that names the console, never a second editor.
test("the video editor route is a web-only disposition", async ({ page }) => {
  await page.goto("/studio/edit/00000000-0000-4000-8000-000000000174");
  await expect(page.getByRole("heading", { name: "Video editor", level: 1 })).toBeVisible();
  const panel = page.getByTestId("studio-editor-planned");
  await expect(panel).toContainText("web-only surface");
  await expect(panel).toContainText("/studio/edit/<card_id>");
});

// conveyor#2064 P6: the walk's Blueprints pane reads the committed catalogue.
test("the blueprints pane reads produce.blueprints and lists the blueprint's phases", async ({ page }) => {
  await grant(page, ["produce.blueprints"]);
  await page.route("**/api/actions/produce.blueprints/invocations", (route: any) =>
    json(route, {
      blueprints: [
        {
          key: "course",
          title: "A multi-lesson course",
          family: "production",
          phases: [
            { id: "outline", action: "produce.script", params: {} },
            { id: "thumbnail", action: "media.thumbnail", params: {} },
          ],
        },
      ],
      unresolved: [],
    }),
  );
  await page.goto("/studio/blueprints");
  const table = page.getByTestId("studio-blueprints");
  await expect(table, "the catalogue is rendered").toBeVisible();
  await expect(table).toContainText("course");
  await expect(table).toContainText("outline → produce.script");
});
