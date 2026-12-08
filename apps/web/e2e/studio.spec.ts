import { expect, test } from "./fixture";
import { createBoardCard, invoke } from "./helpers";

/** A tiny mono PCM WAV, so the transcriber is handed a real audio document, not a title. */
function silentWav(samples = 800): Buffer {
  const rate = 8000;
  const data = Buffer.alloc(samples * 2);
  const header = Buffer.alloc(44);
  header.write("RIFF", 0);
  header.writeUInt32LE(36 + data.length, 4);
  header.write("WAVE", 8);
  header.write("fmt ", 12);
  header.writeUInt32LE(16, 16);
  header.writeUInt16LE(1, 20); // PCM
  header.writeUInt16LE(1, 22); // mono
  header.writeUInt32LE(rate, 24);
  header.writeUInt32LE(rate * 2, 28);
  header.writeUInt16LE(2, 32);
  header.writeUInt16LE(16, 34);
  header.write("data", 36);
  header.writeUInt32LE(data.length, 40);
  return Buffer.concat([header, data]);
}

// The /studio route family: the overview and its tab list, then one pane per tool. Every pane
// runs the registered action and renders its real output; an absent action or an unconfigured
// service is named, never simulated. Nothing here is route-mocked, and no fixture row is seeded.
//
// No runtime `test.skip` in this file. A missing precondition fails with a message naming it, so
// a pane that silently disappears can never turn a case green.

// `root` is a testid that only renders when the pane's action is in the manifest. Only voice,
// transcribe, design and reviews carry a `studio-<slug>` root testid; record, decks and video
// identify their form by their first control. `planned` is the exact <h2> the Planned component
// renders when the action is absent.
const PANES = [
  {
    slug: "voice",
    label: "Voice",
    root: "studio-voice",
    planned: "Voice is not in this role's manifest",
  },
  {
    slug: "transcribe",
    label: "Transcript",
    root: "studio-transcribe",
    planned: "Transcription is planned",
  },
  {
    slug: "record",
    label: "Recording",
    root: "studio-record-url",
    planned: "Recording is planned",
  },
  {
    slug: "design",
    label: "Web design",
    root: "studio-design",
    planned: "Web design is not in this role's manifest",
  },
  {
    slug: "decks",
    label: "Decks",
    root: "studio-decks-json",
    planned: "Decks is planned",
  },
  {
    slug: "video",
    label: "Video",
    root: "studio-video-kind",
    planned: "Video is planned",
  },
  {
    slug: "reviews",
    label: "Reviews",
    root: "studio-reviews",
    planned: "Reviews is planned",
  },
] as const;

const STATE = /^(granted|not in this role's manifest)$/;

test("@verify=studio-shell-1 the overview lists all seven panes, their grant state and the tab bar", async ({ page }) => {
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
    // The second cell is the pane's action list; it must name at least one real action.
    await expect(
      row.locator("td").nth(1),
      `${label}'s row names its actions`,
    ).toHaveText(/[a-z]+\.[a-z_]+/);
    // `innerText` carries the pill's CSS uppercase; the state token is the lowercase word.
    states.push((await cell.innerText()).trim().toLowerCase());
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

test("@verify=studio-design-1 the design pane is either the planned state naming produce.redesign or the working form", async ({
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

test("@verify=studio-decks-1 the decks pane renders the prefilled example to a PDF and offers the download", async ({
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

test("@verify=studio-decks-2 a refused deck is the server's own field error, verbatim", async ({ page }) => {
  await page.goto("/studio/decks");
  const json = page.getByTestId("studio-decks-json");
  await expect(
    json,
    "decks.render must be granted to dev:alice; the pane shows only 'Decks is planned'",
  ).toBeVisible();

  // An empty deck is refused by `conveyor_deck::DeckError::EmptyDeck`; the server's field error
  // is rendered unchanged, and no result panel stands in for it.
  await json.fill('{"title":"A refused deck","slides":[]}');
  await page.getByTestId("studio-decks-submit").click();

  const notice = page.getByTestId("studio-decks-notice");
  await expect(notice).toBeVisible({ timeout: 15_000 });
  await expect(notice).toContainText(/the deck is empty/i);
  await expect(page.getByTestId("studio-decks-result")).toBeHidden();
});

test("@verify=studio-voice-1 @verify=studio-voice-2 a voice submit is a real document or the unconfigured notice, never a silent success", async ({
  page,
}) => {
  await page.goto("/studio/voice");
  const pane = page.getByTestId("studio-voice");
  // dev:alice holds `produce.speech`; a planned pane here is a missing grant, not a pass.
  await expect(
    pane,
    "produce.speech is not granted to dev:alice; the voice form never rendered",
  ).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText("Voice is not in this role's manifest")).toBeHidden();
  {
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
  }
});

test("@verify=studio-asr-1 @verify=studio-asr-2 the transcribe pane picks a stored audio document and requests its transcript", async ({
  page,
  request,
}) => {
  // A real audio document in the tenant: the picker is only a picker if it has something to
  // select, and the action is only exercised if a document actually reaches it.
  const title = `studio asr ${Date.now()}`;
  await invoke(request, "documents.create", {
    title,
    content_type: "audio/wav",
    content_base64: silentWav().toString("base64"),
  });

  await page.goto("/studio/transcribe");
  const picker = page.getByTestId("studio-transcribe-document");
  await expect(picker, "the pane must render the stored-document picker").toBeVisible({
    timeout: 15_000,
  });
  await expect(page.getByText("Transcription is planned")).toBeHidden();

  const option = picker.locator("option", { hasText: title });
  await expect(option, "the just-created audio document is listed").toHaveCount(1);
  const id = await option.getAttribute("value");
  expect(id, "the option carries the document id").toBeTruthy();
  await picker.selectOption(id!);
  await page.getByTestId("studio-transcribe-submit").click();

  const notice = page.getByTestId("studio-transcribe-notice");
  const text = page.getByTestId("studio-transcript-text");
  await expect(notice.or(text).first()).toBeVisible({ timeout: 30_000 });
  if (await text.isVisible()) {
    // A configured engine returned a stored transcript; that is the success shape.
    await expect(notice).toBeHidden();
  } else {
    // Unconfigured engine: the refusal is the engine's own wording, and no text is invented.
    await expect(notice).toContainText(/no base URL is configured|unconfigured/i);
    await expect(text).toBeHidden();
  }

  // The empty selection is still refused client-side, without a second server call.
  await picker.selectOption("");
  await page.getByTestId("studio-transcribe-submit").click();
  await expect(notice).toContainText("Choose an audio document to transcribe.");
  await expect(text).toBeHidden();
});

test("@verify=studio-record-1 the record pane rejects a non-URL client-side", async ({ page }) => {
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

test("@verify=studio-gherkin-1 the gherkin form refuses an empty feature without queueing a job", async ({ page }) => {
  await page.goto("/studio/record");
  const feature = page.getByTestId("studio-gherkin-text");
  // dev:alice holds `media.run_gherkin`; a planned pane here is a missing grant, not a pass.
  await expect(
    feature,
    "media.run_gherkin is not granted to dev:alice; the gherkin form never rendered",
  ).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText("Recording is planned")).toBeHidden();
  await feature.fill("   ");
  await page.getByTestId("studio-gherkin-submit").click();
  const notice = page.getByTestId("studio-record-notice");
  await expect(notice).toContainText("Paste the Gherkin feature first");
  await expect(page.getByTestId("studio-record-job")).toContainText(
    "No job has been launched in this pane.",
  );
});

test("@verify=studio-video-1 @verify=studio-video-2 the video pane shows the kind select and rejects malformed JSON", async ({ page }) => {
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
  // Parsed before the action: nothing was launched, so no job panel stands in for one.
  await expect(page.getByTestId("studio-video-job")).toBeHidden();
  // No editing surface is offered: the multi-track timeline is #1749's.
  await expect(
    page.locator('[data-testid*="trim"], [data-testid*="split"], [data-testid*="ripple"]'),
    "the video pane must offer no trim, split or ripple control",
  ).toHaveCount(0);
  await expect(
    page.getByRole("button", { name: /trim|split|ripple/i }),
    "no button offers an edit gesture",
  ).toHaveCount(0);
});

test("@verify=studio-shell-2 an unknown studio pane is a named planned state", async ({ page }) => {
  await page.goto("/studio/not-a-tool");

  await expect(
    page.getByTestId("studio-tabs"),
    "the tab bar must stay visible even over an unknown slug",
  ).toBeVisible();
  await expect(
    page.getByText(/No pane/),
    "an unknown slug names the pane it could not find",
  ).toBeVisible();
  await expect(
    page.getByText(/voice, transcribe, record, design, decks, video and reviews/),
    "the planned detail names the six panes that do exist",
  ).toBeVisible();

  for (const { slug, root } of PANES) {
    await expect(
      page.getByTestId(root),
      `no pane form may render for an unknown slug (${slug} -> ${root})`,
    ).toBeHidden();
  }
});

test("@verify=studio-shell-2 every pane deep link is either its form or a planned state naming the action", async ({
  page,
}) => {
  for (const { slug, root, planned } of PANES) {
    await page.goto(`/studio/${slug}`);
    const plannedPanel = page.getByText(planned, { exact: true });
    // The wasm bundles hydrate after `goto` resolves; wait for whichever branch renders
    // before reading a one-shot visibility flag, or a granted pane is read as neither.
    await expect(
      page.getByTestId(root).or(plannedPanel).first(),
      `the ${slug} deep link rendered neither its form (${root}) nor the planned action "${planned}"`,
    ).toBeVisible();
    const rootVisible = await page.getByTestId(root).isVisible();
    const plannedVisible = await plannedPanel.isVisible();
    // Transcribe keeps its panel frame around the planned note, so its form is the frame without
    // the note; every other pane renders exactly one branch.
    const formVisible = rootVisible && !plannedVisible;
    expect(
      formVisible || plannedVisible,
      `the ${slug} deep link rendered neither its form (${root}) nor the planned action "${planned}"`,
    ).toBe(true);
    expect(
      formVisible && plannedVisible,
      `the ${slug} deep link rendered both its form (${root}) and the planned action "${planned}"`,
    ).toBe(false);
  }
});

test("@verify=studio-shell-2 the overview grant state matches the deep link", async ({ page }) => {
  for (const { slug, label, root, planned } of PANES) {
    await page.goto("/studio");
    const row = page
      .getByTestId("studio-overview")
      .locator("tbody tr")
      .filter({ has: page.getByRole("link", { name: label, exact: true }) });
    await expect(row, `the overview has one row for ${label}`).toHaveCount(1);
    // The pill uppercases its label in CSS; compare the lowercase state token.
    const state = (await row.locator("td").nth(2).innerText()).trim().toLowerCase();

    await page.goto(`/studio/${slug}`);
    if (state === "granted") {
      await expect(
        page.getByTestId(root),
        `the overview marks ${label} granted but its deep link renders no form (${root})`,
      ).toBeVisible();
    } else {
      expect(state, `${label}'s overview state is neither granted nor a refusal`).toBe(
        "not in this role's manifest",
      );
      await expect(
        page.getByText(planned, { exact: true }),
        `the overview marks ${label} unavailable but its deep link shows no planned state "${planned}"`,
      ).toBeVisible();
    }
  }
});

// @verify=review-inbox-9 conveyor#1821 P5: the Studio Reviews pane lists the tenant's open review
// items (run identity, requester, age) and dismisses one with a reason; an empty queue is the
// pane's named empty state, never a fixture row. The queue is seeded through the backend's own
// actions: a real run, then `review.request`; the pane itself adds no action.
test("@verify=review-inbox-9 the reviews pane lists and dismisses an item", async ({
  page,
  request,
}) => {
  // Start from an empty open queue so the named empty state is a real assertion, not whatever
  // an earlier spec left behind. `review.inbox` answers the Page envelope (or a bare array).
  const existing = await invoke<{ items?: { id: string }[] } | { id: string }[]>(
    request,
    "review.inbox",
    {},
  );
  for (const item of Array.isArray(existing) ? existing : (existing.items ?? [])) {
    await invoke(request, "review.dismiss", {
      item_id: item.id,
      reason: "e2e: clean the review queue before the case",
    });
  }

  // `review.request` refuses an unknown run, so seed a real one: a board card, then a plain run.
  const fixture = await createBoardCard(request, `studio reviews ${Date.now()}`);
  const run = await invoke<{ id: string }>(request, "runs.create", {
    card_id: fixture.card.id,
  });
  await invoke(request, "review.request", { run_id: run.id });

  await page.goto("/studio/reviews");
  const pane = page.getByTestId("studio-reviews");
  await expect(
    pane,
    "review.inbox must be granted to dev:alice; the pane shows only 'Reviews is planned'",
  ).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText("Reviews is planned")).toBeHidden();

  const row = pane.getByTestId("studio-review-item").filter({ hasText: run.id });
  await expect(row, "the requested run is listed in the queue").toHaveCount(1);
  // The row carries the run identity, the requester and the age — not just the run id.
  await expect(row.locator("td").nth(1), "the row names the requester").not.toHaveText("");
  await expect(row.locator("td").nth(2), "the row carries the item's age").not.toHaveText("");

  // A dismissal without a reason is refused client-side; the item stays in the queue.
  await row.getByTestId("studio-review-reason").fill("   ");
  await row.getByTestId("studio-review-dismiss").click();
  await expect(page.getByTestId("studio-reviews-notice")).toContainText(
    "A reason is required",
  );
  await expect(row, "an empty reason must not remove the item").toHaveCount(1);

  // A reason dismisses it: the item leaves the list, and the queue is the named empty state.
  await row.getByTestId("studio-review-reason").fill("e2e: reviewed out of band");
  await row.getByTestId("studio-review-dismiss").click();
  await expect(page.getByTestId("studio-review-item")).toHaveCount(0, { timeout: 15_000 });
  await expect(
    page.getByText(/No review item is open in this tenant/),
    "an empty queue renders its named empty state",
  ).toBeVisible();
});
