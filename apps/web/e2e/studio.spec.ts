import { expect, test } from "./fixture";

// The /studio route family: the overview and its tab list, then one pane per tool. Every pane
// runs the registered action and renders its real output; an absent action or an unconfigured
// service is named, never simulated. Nothing here is route-mocked, and no fixture row is seeded.
//
// No runtime `test.skip` in this file. A missing precondition fails with a message naming it, so
// a pane that silently disappears can never turn a case green.

const PANES = [
  { slug: "voice", label: "Voice" },
  { slug: "transcribe", label: "Transcript" },
  { slug: "record", label: "Recording" },
  { slug: "design", label: "Web design" },
  { slug: "decks", label: "Decks" },
  { slug: "video", label: "Video" },
] as const;

const STATE = /^(granted|not in this role's manifest)$/;

test("the overview lists all six panes, their grant state and the tab bar", async ({ page }) => {
  await page.goto("/studio");
  await expect(page.getByRole("heading", { name: "Content studio" })).toBeVisible();

  const overview = page.getByTestId("studio-overview");
  await expect(overview).toBeVisible();
  await expect(overview.locator("tbody tr")).toHaveCount(PANES.length);

  const states: string[] = [];
  for (const { label } of PANES) {
    const row = overview
      .locator("tbody tr")
      .filter({ has: page.getByRole("link", { name: label, exact: true }) });
    await expect(row, `the overview has one row for ${label}`).toHaveCount(1);
    const cell = row.locator("td").nth(2);
    await expect(cell, `${label}'s state cell carries a known state`).toHaveText(STATE);
    states.push((await cell.innerText()).trim());
  }
  // dev:alice holds the admin scopes: at least one pane must open. None means the dev manifest
  // (or the PANES -> action mapping) is wrong; it is a failure, never a reason to skip.
  expect(
    states,
    "dev:alice holds the admin scopes, but no studio pane is granted — the manifest or the seed is wrong",
  ).toContain("granted");

  for (const { slug } of PANES) {
    await expect(page.getByTestId(`studio-tab-${slug}`)).toBeVisible();
  }

  // The shell's nav entry: a granted pane means the destination is in the sidebar.
  await expect(page.getByRole("link", { name: "Content studio" }).first()).toBeVisible();
});

test("the design pane is either the planned state naming produce.redesign or the working form", async ({
  page,
}) => {
  await page.goto("/studio/design");
  const form = page.getByTestId("studio-design");
  const planned = page.getByText("Web design is not in this role's manifest");
  await expect(planned.or(form).first()).toBeVisible();
  // Exactly one state, never both: the action is absent (before #1725) or it is granted.
  if (await form.isVisible()) {
    await expect(planned).toBeHidden();
  } else {
    await expect(planned).toBeVisible();
    await expect(page.getByText(/produce\.redesign/)).toBeVisible();
    await expect(form).toBeHidden();
  }
});

test("the decks pane renders the prefilled example to a PDF and offers the download", async ({
  page,
}) => {
  await page.goto("/studio/decks");
  const json = page.getByTestId("studio-decks-json");
  await expect(
    json,
    "decks.render must be granted to dev:alice; the pane shows only 'Decks is planned', so the manifest is missing decks.render",
  ).toBeVisible();
  await expect(page.getByText("Decks is planned")).toBeHidden();
  await expect(json).not.toHaveValue("");

  // The editor seeds the example deck and the format defaults to pdf; decks.render is internal.
  await page.getByTestId("studio-decks-submit").click();

  const result = page.getByTestId("studio-decks-result");
  await expect(result).toBeVisible({ timeout: 30_000 });
  await expect(page.getByTestId("studio-decks-format-out")).toHaveText("pdf");
  await expect(page.getByTestId("studio-decks-pages")).toHaveText(/\d+/);
  await expect(page.getByTestId("studio-decks-bytes")).toHaveText(/\d+/);
  await expect(page.getByTestId("studio-decks-preview")).toBeVisible();
  await expect(page.getByTestId("studio-decks-download")).toHaveAttribute("download", "deck.pdf");
  // The fake-success state: a result with a format but no bytes must never stand in for one.
  await expect(page.getByTestId("studio-decks-no-bytes")).toBeHidden();
});

test("a voice submit is a real document or the unconfigured notice, never a silent success", async ({
  page,
}) => {
  await page.goto("/studio/voice");
  const pane = page.getByTestId("studio-voice");
  const planned = page.getByText("Voice is not in this role's manifest");
  await expect(pane.or(planned).first()).toBeVisible();

  if (await pane.isVisible()) {
    await page
      .getByTestId("studio-voice-text")
      .fill("Studio spec: the unconfigured path is named, never simulated.");
    await page.getByTestId("studio-voice-submit").click();

    const notice = page.getByTestId("studio-voice-notice");
    const document = page.getByTestId("studio-voice-document");
    await expect(notice.or(document).first()).toBeVisible({ timeout: 30_000 });

    if (await document.isVisible()) {
      // A real speech response carries its media element, or at least the save link.
      await expect(document.locator("audio, video, a[download]").first()).toBeVisible();
      await expect(notice).toBeHidden();
    } else {
      // The engine's refusal detail is "no base URL is configured for service …"
      // (crates/actions/src/invoke.rs:669); a typed unconfigured wording is accepted too.
      await expect(notice).toContainText(/no base URL is configured|unconfigured/i);
      await expect(document).toBeHidden();
    }
  } else {
    await expect(planned).toBeVisible();
  }
});

test("the transcribe pane picks a document and refuses an empty selection", async ({ page }) => {
  await page.goto("/studio/transcribe");
  const picker = page.getByTestId("studio-transcribe-document");
  const noList = page.getByTestId("studio-transcribe-no-list");
  const empty = page.getByText("No document in this tenant yet");
  await expect(
    picker.or(noList).or(empty).first(),
    "media.transcribe must be granted and documents.list readable or explicitly absent; the pane rendered neither the picker, the no-list note, nor the empty-tenant message",
  ).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText("Transcription is planned")).toBeHidden();

  if (await picker.isVisible()) {
    // No selection: the client names what is missing rather than reaching the server.
    await page.getByTestId("studio-transcribe-submit").click();
    await expect(page.getByTestId("studio-transcribe-notice")).toContainText(
      "Choose an audio document to transcribe.",
    );
  } else if (await noList.isVisible()) {
    await expect(noList).toBeVisible();
    await expect(picker).toBeHidden();
  } else {
    // An empty tenant: the pane names what would create a document, never a fake picker.
    await expect(empty).toBeVisible();
    await expect(picker).toBeHidden();
  }
});

test("the record pane rejects a non-URL client-side", async ({ page }) => {
  await page.goto("/studio/record");
  const url = page.getByTestId("studio-record-url");
  await expect(
    url,
    "neither media.record_browser nor media.run_gherkin is granted to dev:alice; the pane shows only 'Recording is planned'",
  ).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText("Recording is planned")).toBeHidden();

  await url.fill("not a public url");
  await page.getByTestId("studio-record-submit").click();
  await expect(page.getByTestId("studio-record-notice")).toContainText(
    "A public URL starts with http:// or https://",
  );
});

test("the video pane shows the kind select and rejects malformed JSON", async ({ page }) => {
  await page.goto("/studio/video");
  const kind = page.getByTestId("studio-video-kind");
  await expect(
    kind,
    "none of media.produce_video, media.compile_video, media.thumbnail or media.probe_video is granted to dev:alice",
  ).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText("Video is planned")).toBeHidden();

  await page.getByTestId("studio-video-json").fill("{ this is not json");
  await page.getByTestId("studio-video-submit").click();

  // Parsed locally first: the malformed input is a notice and never reaches the server.
  const notice = page.getByTestId("studio-video-notice");
  await expect(notice).toBeVisible();
  await expect(notice).toContainText("JSON");
});
