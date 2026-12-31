import { expect, test, type APIRequestContext, type Page } from "./fixture";
import { getJson, invoke } from "./helpers";

// conveyor#4714: the question about the kind of a project or request, as a person answers it on
// the Approvals page. One click is the answer; the page then says what happens next.

type ProjectView = { project: { status: string; project_type_code: string | null } };

/** An active project without a type, which asks its question, and that question on the page. */
async function askedProject(page: Page, request: APIRequestContext, idea: string) {
  const { id } = await invoke<{ id: string }>(request, "projects.draft", {
    title: `e2e question ${Date.now()}`,
    description: idea,
    test_row: true,
  });
  await invoke(request, "projects.activate", { id });
  return { id, card: await openQuestion(page, idea) };
}

const shot = async (name: string, target: Page | ReturnType<Page["locator"]>) =>
  console.log(`SHOT ${name} ${(await target.screenshot()).toString("base64")} END`);

async function openQuestion(page: Page, idea: string) {
  await page.goto("/approvals");
  const card = page.getByTestId("type-question").filter({ hasText: idea });
  await expect(card).toBeVisible({ timeout: 40_000 });
  return card;
}

test.only("@verify=ASKTYPE.18 one click answers the question about a project", async ({ page, request }) => {
  const idea = `Neighbours lend each other tools ${Date.now()}`;
  const { id, card } = await askedProject(page, request, idea);

  await expect(card.getByRole("heading", { name: "What kind of project is this?" })).toBeVisible();
  await shot("1-question-page", page);
  await shot("2-question-card", card);
  // The technical lines are there for who wants them, behind "Details"; nothing has to be typed.
  await expect(card.getByText("project.clarify")).toBeHidden();
  await expect(card.getByText(/self-approval/i)).toBeHidden();
  await expect(card.locator("textarea, input")).toHaveCount(0);
  await card.getByText("Details", { exact: true }).click();
  await expect(card.getByText("project.clarify")).toBeVisible();

  // With the keyboard: the choices are buttons in one named group, each read with its explanation.
  const choices = card.getByRole("group", { name: "What kind of project is this?" });
  const choice = choices.getByRole("button", { name: /^Build something new A website/ });
  await choice.focus();
  await shot("3-details-and-focus", card);
  await page.keyboard.press("Enter");

  const told = page.getByTestId("question-told");
  await expect(told).toContainText("Your answer “Build something new” is saved.", { timeout: 30_000 });
  await expect(told).toHaveAttribute("role", "status");
  await expect(told).toBeFocused();
  await shot("4-answered", page);
  await expect(card).toHaveCount(0);
  await told.getByRole("link", { name: "Open the project" }).click();
  await expect(page).toHaveURL(new RegExp(`/projects/${id}`));
  await expect(page.getByText("active · Build something new")).toBeVisible({ timeout: 40_000 });
  await shot("5-project-after", page);
  const view = await getJson<ProjectView>(request, `/api/projects/${id}`);
  expect(view.project.project_type_code).toBe("delivery");
});

test.only("@verify=ASKTYPE.19 none of the choices fits a project", async ({ page, request }) => {
  const idea = `Something that fits nothing ${Date.now()}`;
  const { id, card } = await askedProject(page, request, idea);

  const none = card.getByRole("button", { name: "None of these fits" });
  await expect(none).toHaveAccessibleDescription(/stays saved, but it does not start/);
  await none.click();

  const told = page.getByTestId("question-told");
  await expect(told).toContainText("Your project stays saved", { timeout: 30_000 });
  await shot("6-none-fits", page);
  await expect(card).toHaveCount(0);
  await told.getByRole("link", { name: "Open the project" }).click();
  await expect(page.getByTestId("project-waiting")).toContainText("Choose its type and the project continues", {
    timeout: 40_000,
  });
  await shot("7-project-without-type", page);
  const view = await getJson<ProjectView>(request, `/api/projects/${id}`);
  expect(view.project.project_type_code).toBeNull();
});

test.only("@verify=ASKTYPE.20 one click answers the question about a request", async ({ page, request }) => {
  // The words make the decision double answer below the threshold (laya-stub.mjs).
  const idea = `A list for the tool shed ${Date.now()}, or something like that, I am not sure`;
  const { id } = await invoke<{ id: string }>(request, "project_requests.create", {
    external_ref: `e2e-question-${Date.now()}`,
    external_origin: "control-plane",
    payload: { title: "Tool shed" },
    objective: idea,
  });

  const card = await openQuestion(page, idea);
  await expect(card.getByRole("heading", { name: "What kind of request is this?" })).toBeVisible();
  await shot("8-request-question", card);
  await card.getByRole("button", { name: /^Something new/ }).click();

  const told = page.getByTestId("question-told");
  await expect(told).toContainText("Your answer “Something new” is saved.", { timeout: 30_000 });
  await expect(told).toContainText("waits until somebody approves it");
  await shot("9-request-answered", page);
  await expect(told.getByRole("link", { name: "See the requests" })).toBeVisible();
  const row = await invoke<{ payload: { classification?: string } }>(request, "project_requests.get", { id });
  expect(row.payload.classification).toBe("new_feature");
});
