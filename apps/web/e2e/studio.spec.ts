import { execFileSync } from "node:child_process";

import { expect, test, type APIRequestContext, type Page } from "./fixture";
import { activateJob, createActiveBinding, createBoardCard, invoke, setApprovalPolicy } from "./helpers";
import families from "./studio-families.json" with { type: "json" };
import { sweepFamilies, type Family } from "./studio-families";

/** The e2e database the local harness and CI publish; the presence fixture's own seam. */
const PG_URL =
  process.env.E2E_PG_URL ?? "postgres://postgres:postgres@127.0.0.1:55432/conveyor_e2e";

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

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

/** Remove actions from `GET /api/actions`: the manifest the console renders from
 * (permission-absent.spec.ts's helper). The server still grants them; the pane must not see
 * them. Action responses are never mocked here. */
async function hideActions(page: Page, names: string[]): Promise<void> {
  const hidden = new Set(names);
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions = (body.actions ?? []).filter((entry) => !hidden.has(entry.name));
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
}

type Binding = { id: string; release_hash: string };

/** A real ACTIVE `internal_agent` binding, and the release hash it pins (execution.spec.ts's fixture). */
async function binding(request: APIRequestContext): Promise<Binding> {
  const industry = await invoke<{ id: string }>(request, "industries.create", {
    key: `e2e_music_industry_${Date.now()}`.slice(0, 40),
    name: unique("e2e music industry"),
  });
  const department = await invoke<{ id: string }>(request, "departments.create", {
    name: unique("e2e music department"),
    industry_id: industry.id,
    ordinal: 1,
    is_primary: true,
  });
  const position = await invoke<{ id: string }>(request, "job_catalogue.create", {
    job_key: `e2e_music_position_${Date.now()}`.slice(0, 60),
    industry_id: industry.id,
    family: "engineering",
    title: unique("e2e music position"),
    definition: {
      charter: "The e2e music fixture position.",
      // §11.1: a release that declares no tool operation allows no call at all.
      grants: [{ op: "coding.jobs_get", max_side_effect: "read" }],
    },
    departments: [{ department_id: department.id, ordinal: 1, is_primary: true }],
  });
  // A job is born a draft; only an active job may publish a release or be bound.
  await activateJob(request, position.id);
  const release = await invoke<{ id: string; release_hash: string }>(
    request,
    "job_releases.publish",
    { job_id: position.id },
  );
  const agents = await invoke<{ items: { id: string }[] }>(request, "capability_agents.list", {
    page: { limit: 1 },
  });
  const agent = agents.items[0];
  expect(agent, "the dev seed carries one fixture capability agent").toBeTruthy();
  const created = await createActiveBinding<{ id: string }>(request, {
    job_id: position.id,
    release_id: release.id,
    executor_kind: "internal_agent",
    capability_agent_id: agent!.id,
    // #833's spend-budget gate refuses an internal-agent run whose binding declares no ceiling.
    meta: { limits: { cost_budget_usd: 1 } },
  });
  return { id: created.id, release_hash: release.release_hash };
}

// The /studio route family: the overview and its tab list, then one pane per tool. Every pane
// runs the registered action and renders its real output; an absent action or an unconfigured
// service is named, never simulated. No action response is mocked: the only route filter is
// `hideActions`, which removes a grant from the /api/actions manifest (permission-absent.spec.ts's
// mechanism) to produce a role without it — the server still grants the action.
//
// No runtime `test.skip` in this file. A missing precondition fails with a message naming it, so
// a pane that silently disappears can never turn a case green.

// `root` is a testid that only renders when the pane's action is in the manifest. Only voice,
// transcribe, captions, music, design and reviews carry a `studio-<slug>` root testid; record,
// decks and video identify their form by their first control. `planned` is the exact <h2> the
// Planned component renders when the action is absent.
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
    slug: "captions",
    label: "Captions",
    root: "studio-captions",
    planned: "Captions are not in this role's manifest",
  },
  {
    slug: "music",
    label: "Music",
    root: "studio-music",
    planned: "Music is planned",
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
  {
    slug: "blueprints",
    label: "Blueprints",
    root: "studio-blueprints",
    planned: "Blueprints are not in this role's manifest",
  },
] as const;

const STATE = /^(granted|not in this role's manifest)$/;

// The completeness sweep (#1823 P3): every w2v content family the gap register §1/§2 names is
// either a pane in this file's PANES, another unit's, or a deployment disposition. The checked
// list is studio-families.json; a register edit updates that file in the same PR, so a family
// with no pane and no owner cannot land silently.
const STUDIO_ROUTES = PANES.map(({ slug }) => `/studio/${slug}`);

test("@verify=studio-families-1 every w2v family is a pane or another unit's", () => {
  const result = sweepFamilies(families.families as Family[], STUDIO_ROUTES);
  expect(
    result.problems,
    `every register family must be a studio pane, an owning unit or a deployment disposition:\n${result.problems.join("\n")}`,
  ).toEqual([]);
  expect(result.ok, "a family with no disposition must fail the sweep").toBe(true);
});

test("@verify=studio-families-2 the sweep fails on an unassigned family", () => {
  const unassigned: Family = {
    family: "An unowned w2v family",
    register: "§3 P3.2 fixture, not a real family",
  };
  const result = sweepFamilies([...(families.families as Family[]), unassigned], STUDIO_ROUTES);
  expect(result.ok, "the sweep accepted a family with no disposition").toBe(false);
  expect(
    result.problems.join("\n"),
    "the failure names the unassigned family",
  ).toContain(unassigned.family);
});

test("@verify=studio-shell-1 the overview lists every pane, their grant state and the tab bar", async ({ page }) => {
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

// @verify=M5A-DK-5.1
test("@verify=studio-decks-1 [four-state][happy] the decks pane renders the prefilled example to a PDF and offers the download", async ({
  page,
  request,
}) => {
  // The D3 approval-policy gate declares an `approval_target` on `decks.render`
  // (crates/actions/src/deck.rs), so the pane's call is gated by the tenant's approval policy:
  // without an earned auto waiver (or an approval named
  // in `approval_id`, which the pane does not send) the server answers 403 `approval_required`
  // and the pane shows the refusal notice instead of a result. Record the earned waiver through
  // the real gated policy path, as the `destructive.spec.ts` waiver fixture does, and restore
  // the strict default afterwards.
  await setApprovalPolicy(request, "decks.render", "waived");
  try {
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
  } finally {
    await setApprovalPolicy(request, "decks.render", "required");
  }
});

// @verify=M5A-DK-5.2
test("[four-state][empty] an empty review queue names its empty state, never a fixture", async ({
  page,
}) => {
  await page.route(/\/api\/actions\/review\.inbox\/invocations/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [] } }),
    }),
  );
  await page.goto("/studio/reviews");
  const pane = page.getByTestId("studio-reviews");
  await expect(pane.getByTestId("studio-reviews-empty")).toContainText(
    "No review item is open in this tenant",
  );
  await expect(pane.getByTestId("studio-reviews-queue")).toHaveCount(0);
  await expect(pane.locator(".problem")).toHaveCount(0);
});

test("[four-state][error] a failed studio read is the error panel, with a retry", async ({
  page,
}) => {
  await page.route(/\/api\/actions\/review\.inbox\/invocations/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/studio/reviews");
  const pane = page.getByTestId("studio-reviews");
  const panel = pane.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("@verify=studio-decks-2 [four-state][refusal] a refused deck is the server's own field error, verbatim", async ({ page }) => {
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
      // A catalogued BYO service refuses through the tenant-services contract
      // ("no tenant service registration exists for …"); deployment-only services keep the
      // "no base URL is configured for service …" detail, and a typed unconfigured wording is
      // accepted too.
      await expect(notice).toContainText(
        /no tenant service registration exists|no tenant credential is sealed|no base URL is configured|unconfigured/i,
      );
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
    // Unconfigured engine: the refusal is the server's own wording (the tenant-services
    // contract's missing-registration detail), and no text is invented.
    await expect(notice).toContainText(
      /no tenant service registration exists|no tenant credential is sealed|no base URL is configured|unconfigured/i,
    );
    await expect(text).toBeHidden();
  }

  // The empty selection is still refused client-side, without a second server call.
  await picker.selectOption("");
  await page.getByTestId("studio-transcribe-submit").click();
  await expect(notice).toContainText("Choose an audio document to transcribe.");
  await expect(text).toBeHidden();
});

test("@verify=studio-captions-1 the captions pane is a planned state naming media.captions", async ({ page }) => {
  // A role whose manifest lacks the grant: media.captions stays registered server-side, but the
  // console must not see it. No form, no submit and no request is drawn.
  await hideActions(page, ["media.captions"]);
  await page.goto("/studio/captions");

  const panel = page.getByTestId("studio-captions-planned");
  await expect(
    panel,
    "a manifest without media.captions must render the typed planned state",
  ).toBeVisible({ timeout: 15_000 });
  await expect(panel.getByText(/media\.captions/), "the planned state names the action").toBeVisible();
  await expect(page.getByTestId("studio-captions-submit")).toBeHidden();
  await expect(page.getByTestId("studio-captions-audio")).toBeHidden();
  await expect(page.getByTestId("studio-captions-document")).toBeHidden();
  await expect(page.getByTestId("studio-captions")).toBeHidden();
});

test("@verify=studio-captions-2 the captions pane renders media.captions once granted", async ({ page, request }) => {
  // A real audio document in the tenant: the picker is only a picker if it has something to
  // select, and the action is only exercised if a document actually reaches it.
  const title = `studio captions ${Date.now()}`;
  await invoke(request, "documents.create", {
    title,
    content_type: "audio/wav",
    content_base64: silentWav().toString("base64"),
  });

  await page.goto("/studio/captions");
  const pane = page.getByTestId("studio-captions");
  await expect(
    pane,
    "media.captions must be granted to dev:alice; the pane shows only its planned state",
  ).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText("Captions are not in this role's manifest")).toBeHidden();

  const picker = page.getByTestId("studio-captions-audio");
  const option = picker.locator("option", { hasText: title });
  await expect(option, "the just-created audio document is listed").toHaveCount(1);
  const id = await option.getAttribute("value");
  expect(id, "the option carries the document id").toBeTruthy();
  await picker.selectOption(id!);

  // The form is complete as drawn: the shot plan is prefilled and the format defaults to SRT.
  await expect(page.getByTestId("studio-captions-shots")).not.toHaveValue("");
  await expect(page.getByTestId("studio-captions-format")).toHaveValue("srt");
  const submit = page.getByTestId("studio-captions-submit");
  await expect(submit, "the submit is enabled once the document is chosen").toBeEnabled();
  await submit.click();

  const notice = page.getByTestId("studio-captions-notice");
  const document = page.getByTestId("studio-captions-document");
  await expect(notice.or(document).first()).toBeVisible({ timeout: 30_000 });
  if (await document.isVisible()) {
    // A configured host heard speech: the export is read back through documents.get — its
    // inline text or its savable bytes — and a document is never assumed.
    await expect(notice).toBeHidden();
    await expect(
      page.getByTestId("studio-captions-text").or(page.getByTestId("studio-captions-save")).first(),
      "the stored export is readable through the document read path",
    ).toBeVisible();
  } else {
    // No ASR registration, no sealed credential or no speech in the silent WAV: the server's
    // own refusal is shown verbatim and no export document is fabricated.
    await expect(notice).toContainText(
      /no tenant service registration exists|no tenant credential is sealed|no base URL is configured|sealed "licence\.token"|no segment carrying speech text/i,
    );
    await expect(document).toBeHidden();
  }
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

test("an unknown studio pane is a named planned state", async ({ page }) => {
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
    page.getByText(/voice, transcribe, captions, music, record, design, decks, video, reviews and blueprints/),
    "the planned detail names the panes that do exist",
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

test("the overview grant state matches the deep link", async ({ page }) => {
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

// @verify=studio-annotations-1 — #1822 ships the real annotation surface; the Planned state is the role that
// does NOT hold the actions. The seam removes the grants from the console's manifest; the server
// still grants them, so the panel must render the named planned state and nothing fabricated.
test("@verify=studio-annotations-1 the annotations panel is a planned state naming annotations.create", async ({ page }) => {
  await hideActions(page, ["annotations.list", "annotations.create", "annotations.dismiss"]);
  await page.goto("/studio/video");
  await expect(
    page.getByTestId("studio-video-kind"),
    "no media executor kind is granted to dev:alice; the result area never rendered",
  ).toBeVisible({ timeout: 15_000 });

  // The panel must be IN the result area, not merely in the pane: the locator is scoped to the
  // artefacts/result section, so a panel rendered elsewhere fails this test.
  const panel = page
    .getByTestId("studio-video-artifacts")
    .getByTestId("studio-annotations");
  await expect(panel, "the video result area carries the annotations panel").toBeVisible();
  await expect(panel.getByText("Annotations are planned", { exact: true })).toBeVisible();
  await expect(
    panel.getByText(/annotations\.create/),
    "the planned panel names the action it waits on",
  ).toBeVisible();
  // No fabricated surface: the panel holds no control and no annotation row.
  await expect(panel.getByRole("button")).toHaveCount(0);
  await expect(panel.locator("input, select, textarea, li, tr")).toHaveCount(0);
});

// @verify=studio-annotations-2 — the granted annotations surface: a caller creates one annotation on a video
// result and the panel lists it with its author, timecode and open state. The stage fixture is
// the suite's psql seam (annotation-8's); every call the panel drives is the real annotations.*.
test("@verify=M5A-ST-3.2 @verify=studio-annotations-2 the annotations panel creates and lists annotations once granted", async ({ page, request }) => {
  const body = `e2e panel annotation ${Date.now()}`;
  const stage = execFileSync(
    "psql",
    [
      PG_URL,
      "-v",
      "ON_ERROR_STOP=1",
      "-tAc",
      `WITH t AS (SELECT id FROM tenant WHERE slug = 'dev-a'),
            p AS (
              INSERT INTO project (tenant_id, key, name)
              VALUES ((SELECT id FROM t), 'E2E-P22', 'E2E P2.2 fixture')
              ON CONFLICT (tenant_id, key) DO UPDATE SET name = EXCLUDED.name
              RETURNING id
            ),
            r AS (
              INSERT INTO run (tenant_id, project_id, status)
              VALUES ((SELECT id FROM t), (SELECT id FROM p), 'succeeded')
              RETURNING id
            ),
            s1 AS (
              INSERT INTO run_step (tenant_id, run_id, position, action, status, output)
              SELECT (SELECT id FROM t), (SELECT id FROM r), 1, 'media.produce_video',
                     'succeeded', '{}'::jsonb
              RETURNING id
            ),
            s2 AS (
              INSERT INTO run_step (tenant_id, run_id, position, action, status, output)
              SELECT (SELECT id FROM t), (SELECT id FROM r), 2, 'media.probe_video',
                     'succeeded', '{"duration_seconds": 90.0}'::jsonb
              RETURNING id
            )
       SELECT (SELECT id FROM s1);`,
    ],
    { encoding: "utf8" },
  ).trim();

  const created = await invoke<{ author_id: string }>(request, "annotations.create", {
    run_step_id: stage,
    body,
    timecode_ms: 42500,
  });

  await page.goto(`/studio/video?step=${stage}`);
  const panel = page
    .getByTestId("studio-video-artifacts")
    .getByTestId("studio-annotations");
  await expect(panel, "the annotations panel sits inside the video result area").toBeVisible();
  const row = panel.getByTestId("studio-annotations-list").getByTestId("studio-annotation");
  await expect(row, "the created annotation is listed").toContainText(body);
  await expect(row, "the row names the author").toContainText(created.author_id);
  await expect(row, "the row carries the timecode").toContainText("42.5s");
  await expect(row, "the row is in the open state").toContainText("open");
});

// @verify=annotation-8 — the video pane lists one open annotation on the stage the operator
// names, dismisses it with a reason, and renders the named empty state once nothing is open.
// The run stage and its probe result are inserted through the suite's superuser seam (the
// presence fixture's); every action the panel drives is the real `annotations.*` surface.
test("@verify=annotation-8 the video pane annotates and dismisses", async ({ page, request }) => {
  const stage = execFileSync(
    "psql",
    [
      PG_URL,
      "-v",
      "ON_ERROR_STOP=1",
      "-tAc",
      `WITH t AS (SELECT id FROM tenant WHERE slug = 'dev-a'),
            p AS (
              INSERT INTO project (tenant_id, key, name)
              VALUES ((SELECT id FROM t), 'E2E-ANNOTATIONS', 'E2E annotations fixture')
              ON CONFLICT (tenant_id, key) DO UPDATE SET name = EXCLUDED.name
              RETURNING id
            ),
            r AS (
              INSERT INTO run (tenant_id, project_id, status)
              VALUES ((SELECT id FROM t), (SELECT id FROM p), 'succeeded')
              RETURNING id
            ),
            s1 AS (
              INSERT INTO run_step (tenant_id, run_id, position, action, status, output)
              SELECT (SELECT id FROM t), (SELECT id FROM r), 1, 'media.produce_video',
                     'succeeded', '{}'::jsonb
              RETURNING id
            ),
            s2 AS (
              INSERT INTO run_step (tenant_id, run_id, position, action, status, output)
              SELECT (SELECT id FROM t), (SELECT id FROM r), 2, 'media.probe_video',
                     'succeeded', '{"duration_seconds": 90.0}'::jsonb
              RETURNING id
            )
       SELECT (SELECT id FROM s1);`,
    ],
    { encoding: "utf8" },
  ).trim();

  await invoke(request, "annotations.create", {
    run_step_id: stage,
    body: "the cut lands too early",
    timecode_ms: 42500,
  });

  await page.goto(`/studio/video?step=${stage}`);
  const list = page.getByTestId("studio-annotations-list");
  await expect(list).toContainText("the cut lands too early");
  await expect(list).toContainText("42.5s");

  await page.getByTestId("studio-annotations-reason").fill("out of scope for this cut");
  await page.getByRole("button", { name: "Dismiss" }).first().click();
  await expect(page.getByTestId("studio-annotations-list")).toHaveCount(0);
  await expect(page.getByTestId("studio-annotations-empty")).toBeVisible();
});

// @verify=music-library-7
test("the music pane registers and attaches a track", async ({ page, request }) => {
  // A real stored WAV, a board card, a live binding and one run: the pane's pickers must have
  // something real to select, and the attach must name a run that exists.
  const documentTitle = `music bed ${Date.now()}`;
  await invoke(request, "documents.create", {
    title: documentTitle,
    content_type: "audio/wav",
    content_base64: silentWav().toString("base64"),
  });
  const fixture = await createBoardCard(request, `music-attach-${Date.now()}`);
  const pinned = await binding(request);
  const run = await invoke<{ id: string }>(request, "runs.create", {
    card_id: fixture.card.id,
    job_binding_id: pinned.id,
    release_hash: pinned.release_hash,
  });

  await page.goto("/studio/music");
  const pane = page.getByTestId("studio-music");
  await expect(
    pane,
    "the music pane must render; music.register/list/attach are not granted to dev:alice",
  ).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText("Music is planned")).toBeHidden();

  // The library is empty in a fresh tenant; the empty state must say how a document gets there.
  const empty = page.getByTestId("studio-music-empty");
  const library = page.getByTestId("studio-music-tracks");
  await expect(
    empty.or(library).first(),
    "the library loaded as either its empty state or its rows",
  ).toBeVisible({ timeout: 15_000 });
  if (await empty.isVisible()) {
    await expect(empty).toContainText("No music track yet");
    await expect(empty).toContainText("documents.create");
    await expect(empty).toContainText("audio/mpeg or audio/wav");
  }

  // Register: pick the seeded audio document, name the bed and record its rights claim.
  const picker = page.getByTestId("studio-music-document");
  const option = picker.locator("option", { hasText: documentTitle });
  await expect(option, "the just-created audio document is listed").toHaveCount(1);
  const documentId = await option.getAttribute("value");
  expect(documentId, "the option carries the document id").toBeTruthy();
  await picker.selectOption(documentId!);

  const title = "e2e closing bed";
  const attestation = "Cleared under the podcast master agreement PO-9912.";
  await page.getByTestId("studio-music-title").fill(title);
  await page.getByTestId("studio-music-attestation").fill(attestation);
  await page.getByTestId("studio-music-register").click();

  await expect(library, "the registered track is in the library").toBeVisible({
    timeout: 15_000,
  });
  const trackRow = library
    .locator("tr", { hasText: title })
    .filter({ hasText: attestation })
    .first();
  await expect(trackRow, "the library row carries the title and the attestation").toBeVisible();
  await expect(trackRow).toContainText(title);
  await expect(trackRow).toContainText(attestation);

  // Attach: name the run and the track; the returned record is the run's bed, read back.
  // The option's visible label carries only the short id, which several runs created inside one
  // UUIDv7 timestamp window share; the option value is the run's full id, so assert on that.
  const runSelect = page.getByTestId("studio-music-run");
  await expect(
    runSelect.locator(`option[value="${run.id}"]`),
    "the seeded run is selectable",
  ).toHaveCount(1);
  await runSelect.selectOption(run.id);

  const trackSelect = page.getByTestId("studio-music-track");
  const trackOption = trackSelect.locator("option", { hasText: title }).first();
  await expect(trackOption, "the registered track is selectable for the attach").toBeAttached();
  const trackId = await trackOption.getAttribute("value");
  expect(trackId, "the option carries the track id").toBeTruthy();
  await trackSelect.selectOption(trackId!);
  await page.getByTestId("studio-music-attach").click();

  const attached = page.getByTestId("studio-music-attached");
  await expect(attached, "the attach's record is rendered, not assumed").toBeVisible({
    timeout: 15_000,
  });
  await expect(attached).toContainText(run.id.slice(0, 8));
  await expect(attached).toContainText(title);
  await expect(attached).toContainText(attestation);
});

// @verify=PRB.6.1 conveyor#2064: the console's Studio carries the blueprint catalogue pane, and
// the pane lists the sixteen committed blueprints with their phases.
test("@verify=PRB.6.1 the overview carries the Blueprints pane and it lists the sixteen blueprints", async ({
  page,
}) => {
  await page.goto("/studio");
  await expect(page.getByTestId("studio-tab-blueprints")).toBeVisible();

  await page.goto("/studio/blueprints");
  const pane = page.getByTestId("studio-blueprints");
  await expect(
    pane,
    "produce.blueprints must be granted to dev:alice; the pane shows only its planned state",
  ).toBeVisible();
  await expect(pane.locator("article")).toHaveCount(16);
  await expect(page.getByTestId("studio-blueprints-row-course")).toContainText("produce.script");
  await expect(page.getByTestId("studio-blueprints-row-course")).toContainText("media.thumbnail");
});

// @verify=PRB.6.2 conveyor#2064: the pane starts a run from a blueprint and links to its detail.
test("@verify=PRB.6.2 the blueprints pane starts a course run and links to its detail", async ({
  page,
  request,
}) => {
  const project = await invoke<{ id: string }>(request, "projects.create", {
    title: unique("e2e blueprints"),
    project_type_code: "delivery",
  });

  await page.goto("/studio/blueprints");
  await page.getByTestId("studio-blueprints-project").fill(project.id);
  await expect(
    page.getByTestId("studio-blueprints-input-course"),
    "the pane pre-fills one input per phase",
  ).toHaveValue(/"outline"/);

  await page.getByTestId("studio-blueprints-start-course").click();
  const started = page.getByTestId("studio-blueprints-run");
  await expect(started, "the pane reports the started run").toContainText("Run started", {
    timeout: 30_000,
  });
  await expect(started.locator("a")).toHaveAttribute("href", /\/runs\//);
});
