// M5V W4 — the video editor (`/studio/edit/:card_id`), video-editor-design §7.
//
// Every read and write is a real action: the project is `studio.project_create`, the clip and
// cue are `studio.timeline_apply`, and the save is the inspector's own autosave at the version
// the panel loaded. No action response is mocked. The media document is a real stored WAV via
// `documents.create`; W3's `studio.media_import`/`studio.media_list` are in this build's
// manifest, so the bin's empty state is what the first test asserts (this test imports nothing).

import { expect, test, type APIRequestContext, type Page } from "./fixture";
import { createBoardCard, invoke } from "./helpers";

/** A tiny mono PCM WAV, the media document a clip references (studio.spec.ts's fixture). */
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

type Project = {
  cardId: string;
  timelineId: string;
  version: number;
};

/** A `video_project` card and its revision-1 timeline, through the real actions. */
async function videoProject(request: APIRequestContext, title: string): Promise<Project> {
  const board = await createBoardCard(request, title);
  const created = await invoke<{
    card_id: string;
    timeline_document_id: string;
    version: number;
  }>(request, "studio.project_create", {
    board_id: board.boardId,
    list_id: board.intake.id,
    name: title,
  });
  return {
    cardId: created.card_id,
    timelineId: created.timeline_document_id,
    version: created.version,
  };
}

/** A stored WAV document and the exact hash a clip must name. */
async function media(request: APIRequestContext): Promise<{ id: string; hash: string }> {
  const document = await invoke<{ id: string; content_hash: string | null }>(
    request,
    "documents.create",
    {
      title: unique("e2e video editor media"),
      content_type: "audio/wav",
      content_base64: silentWav().toString("base64"),
    },
  );
  expect(document.content_hash, "a stored document carries its sha256").toBeTruthy();
  return { id: document.id, hash: document.content_hash! };
}

/** A 1×1 red PNG: the picture a preview clip references. */
const RED_PNG = Buffer.from(
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==",
  "base64",
);

/** A stored PNG document and the exact hash a clip must name. */
async function picture(request: APIRequestContext): Promise<{ id: string; hash: string }> {
  const document = await invoke<{ id: string; content_hash: string | null }>(
    request,
    "documents.create",
    {
      title: unique("e2e video editor picture"),
      content_type: "image/png",
      content_base64: RED_PNG.toString("base64"),
    },
  );
  expect(document.content_hash, "a stored document carries its sha256").toBeTruthy();
  return { id: document.id, hash: document.content_hash! };
}

/** A §4.3 clip referencing the stored media. */
function clip(
  id: string,
  mediaId: string,
  hash: string,
  start = 0,
  sourceOut = 90_000,
): Record<string, unknown> {
  return {
    id,
    media_document_id: mediaId,
    media_hash: hash,
    source_in_ticks: 0,
    source_out_ticks: sourceOut,
    start_ticks: start,
    speed: { num: 1, den: 1 },
    fit: "cover",
    volume: 1.0,
  };
}

async function addClip(
  request: APIRequestContext,
  project: Project,
  trackIndex: number,
  value: Record<string, unknown>,
): Promise<void> {
  await invoke(request, "studio.timeline_apply", {
    document_id: project.timelineId,
    expected_version: project.version,
    patch: [{ op: "add", path: `/tracks/${trackIndex}/clips/-`, value }],
    label: "e2e: add a clip",
  });
}

type TimelineOut = { body: Record<string, any>; version: number };

async function timeline(request: APIRequestContext, project: Project): Promise<TimelineOut> {
  return invoke<TimelineOut>(request, "studio.timeline_get", {
    document_id: project.timelineId,
  });
}

async function openEditor(page: Page, project: Project): Promise<void> {
  await page.goto(`/studio/edit/${project.cardId}`);
  await expect(page.getByTestId("studio-editor")).toBeVisible();
  await expect(page.getByTestId("editor-timeline")).toBeVisible();
}

test("@verify=M5V.2 the editor renders the timeline document, saves an inspector edit and undoes it", async ({
  page,
  request,
}) => {
  const title = unique("e2e editor");
  const project = await videoProject(request, title);
  const asset = await media(request);
  await addClip(request, project, 2, clip("clip_e2e_audio", asset.id, asset.hash));

  await openEditor(page, project);
  await expect(page.getByRole("heading", { name: title })).toBeVisible();

  // The five-track standard timeline renders one clip on the audio lane.
  const grid = page.getByRole("grid", { name: /Timeline/ });
  await expect(grid).toBeVisible();
  await expect(page.getByTestId("editor-track")).toHaveCount(5);
  const clipCell = page.getByTestId("editor-clip").first();
  await expect(clipCell).toBeVisible();
  await expect(clipCell).toHaveAttribute("aria-label", /Clip clip_e2e_audio on Narration/);

  // W3's media bin is live (the import/generate actions are in the manifest), and this project
  // imported nothing. W6's preview is live too: this timeline carries only an audio clip, so
  // the panel shows the real action's refusal ("no picture at this time"), never a fake frame.
  await expect(page.getByTestId("editor-media-empty")).toContainText("The bin is empty");
  await expect(page.getByTestId("editor-preview-state")).toContainText("refused");
  await expect(page.getByTestId("editor-preview-planned")).toHaveCount(0);

  // Select the clip and edit its gain through the inspector's autosave.
  await clipCell.click();
  await expect(page.getByTestId("editor-inspector-clip-id")).toHaveText("clip_e2e_audio");
  await page.getByTestId("editor-inspector-volume").fill("0.5");

  await expect
    .poll(
      async () => {
        const current = await timeline(request, project);
        return current.body.tracks[2].clips[0].volume as number;
      },
      { timeout: 20_000 },
    )
    .toBe(0.5);
  const saved = await timeline(request, project);
  expect(saved.version, "the autosave is one revision").toBeGreaterThan(project.version);
  expect(saved.body.tracks[2].clips[0].id, "the clip id is stable").toBe("clip_e2e_audio");

  // Wait for the panel to re-read the saved head: an undo sent at the pre-save version is a
  // 409 (the conflict path), not the undo this test proves.
  await expect(page.getByTestId("editor-timeline-summary")).toContainText(
    `revision ${saved.version}`,
  );

  // Undo is a real revision through studio.timeline_revert.
  await page.keyboard.press("Control+z");
  await expect
    .poll(
      async () => {
        const current = await timeline(request, project);
        return current.body.tracks[2].clips[0].volume as number;
      },
      { timeout: 20_000 },
    )
    .toBe(1.0);
  const undone = await timeline(request, project);
  expect(undone.version).toBeGreaterThan(saved.version);
  await expect(page.getByTestId("editor-history-row").first()).toBeVisible();

  // The bench route family is untouched by the nested editor route.
  await page.goto("/studio/voice");
  await expect(page.getByRole("heading", { name: "Content studio" })).toBeVisible();
});

test("@verify=M5V.3 the preview panel requests the composed frame through studio.preview_render", async ({
  page,
  request,
}) => {
  const title = unique("e2e editor preview");
  const project = await videoProject(request, title);
  const asset = await picture(request);
  await addClip(request, project, 0, clip("clip_e2e_picture", asset.id, asset.hash));

  await openEditor(page, project);

  // The panel names the real job the action enqueued and the ledger state it reads back. This
  // harness runs no executor, so the ledger may stay queued/rendering or fail the dispatch; the
  // observable that matters is the enqueued job id and a named state, never a fake frame.
  await expect(page.getByTestId("editor-preview-job")).toContainText("preview job:");
  await expect(page.getByTestId("editor-preview-state")).toHaveText(
    /queued|rendering|held|refused/i,
  );
  await expect(page.getByTestId("editor-preview-planned")).toHaveCount(0);
});

test("@verify=studio-editor-captions-1 a caption cue renders, edits through timeline_apply and shows its timing and style", async ({
  page,
  request,
}) => {
  const project = await videoProject(request, unique("e2e editor captions"));
  const cue = {
    id: "cue_e2e_1",
    start_ticks: 0,
    end_ticks: 45_000,
    text: "The first cue",
    words: [
      { text: "The", start_ticks: 0, end_ticks: 15_000 },
      { text: "first", start_ticks: 15_000, end_ticks: 30_000 },
    ],
    style: {
      font: "Inter",
      size_pt: 48,
      color: "#FFFFFF",
      background: "#00000099",
      position: "bottom",
      max_chars_per_line: 42,
    },
  };
  // The standard body omits an empty caption list (`skip_serializing_if`), so the first cue
  // creates the member; an append (`/-`) would have no array to append to.
  await invoke(request, "studio.timeline_apply", {
    document_id: project.timelineId,
    expected_version: project.version,
    patch: [{ op: "add", path: "/tracks/4/captions", value: [cue] }],
    label: "e2e: add a cue",
  });

  await openEditor(page, project);
  const row = page.getByTestId("editor-caption-row").first();
  await expect(row).toBeVisible();
  await expect(row).toHaveAttribute("data-cue-id", "cue_e2e_1");
  await expect(row).toContainText("2 word timing(s)");
  await expect(row).toContainText("Inter 48pt");

  const text = page.getByTestId("editor-caption-text-4-0");
  await expect(text).toHaveValue("The first cue");
  await text.fill("A reworded cue");
  await expect
    .poll(
      async () => {
        const current = await timeline(request, project);
        return current.body.tracks[4].captions[0].text as string;
      },
      { timeout: 20_000 },
    )
    .toBe("A reworded cue");
});

test("@verify=studio-editor-conflict-1 a stale save shows the conflict banner and rebase applies both edits", async ({
  page,
  request,
}) => {
  const project = await videoProject(request, unique("e2e editor conflict"));
  const asset = await media(request);
  await addClip(request, project, 2, clip("clip_e2e_conflict", asset.id, asset.hash));
  const loaded = await timeline(request, project);

  // Load the editor at the head, then move the head from outside the panel. The clip must
  // render first: the project pointer arrives before the timeline body, and the conflict this
  // test proves needs the panel to have read the version that is about to go stale.
  await openEditor(page, project);
  await expect(page.getByTestId("editor-clip").first()).toBeVisible();
  await invoke(request, "studio.timeline_apply", {
    document_id: project.timelineId,
    expected_version: loaded.version,
    patch: [{ op: "replace", path: "/tracks/2/name", value: "Narration external" }],
    label: "e2e: an external rename",
  });

  await page.getByTestId("editor-clip").first().click();
  await page.getByTestId("editor-inspector-volume").fill("0.5");

  const banner = page.getByTestId("editor-conflict");
  await expect(banner).toBeVisible({ timeout: 20_000 });
  await expect(banner).toContainText("head version 3");
  const rows = page.getByTestId("editor-conflict-row");
  await expect(rows.first()).toBeVisible();
  await expect(rows.first()).toContainText("/tracks/2/clips/0/volume");

  await page.getByTestId("editor-conflict-rebase").click();
  await expect(banner).toBeHidden({ timeout: 20_000 });
  await expect
    .poll(
      async () => {
        const current = await timeline(request, project);
        return {
          name: current.body.tracks[2].name as string,
          volume: current.body.tracks[2].clips[0].volume as number,
          version: current.version,
        };
      },
      { timeout: 20_000 },
    )
    .toEqual({ name: "Narration external", volume: 0.5, version: 4 });
});

test("@verify=studio-editor-a11y-1 the timeline exposes grid semantics and its clips are keyboard-movable", async ({
  page,
  request,
}) => {
  const project = await videoProject(request, unique("e2e editor a11y"));
  const asset = await media(request);
  // Ten seconds, so the play/pause assertions cannot race a one-second timeline ending.
  await addClip(request, project, 2, clip("clip_e2e_keys", asset.id, asset.hash, 0, 900_000));

  await openEditor(page, project);
  const grid = page.getByRole("grid", { name: /Timeline/ });
  await expect(grid).toHaveAttribute("aria-rowcount", "5");
  await expect(page.getByTestId("editor-track")).toHaveCount(5);
  await expect(page.getByRole("gridcell", { name: /Narration lane/ })).toBeVisible();
  const cell = page.getByRole("button", { name: /Clip clip_e2e_keys/ });
  await expect(cell).toHaveAttribute("tabindex", "0");
  await cell.focus();
  await page.keyboard.press("ArrowRight");

  // One frame at 30000/1001 is 3003 ticks (§4.1).
  await expect
    .poll(
      async () => {
        const current = await timeline(request, project);
        return current.body.tracks[2].clips[0].start_ticks as number;
      },
      { timeout: 20_000 },
    )
    .toBe(3003);

  // Space is the play/pause map: the transport button reflects the state. The playhead
  // re-renders the lanes while playing, so focus the clip again for the stop key.
  await cell.focus();
  await page.keyboard.press("Space");
  await expect(page.getByTestId("editor-preview-play")).toHaveText("Pause");
  await cell.focus();
  await page.keyboard.press("Space");
  await expect(page.getByTestId("editor-preview-play")).toHaveText("Play");
});

test("@verify=studio-editor-proposals-1 the proposal panel previews a diff, accepts as a human revision and rejects without one", async ({
  page,
  request,
}) => {
  const project = await videoProject(request, unique("e2e editor proposals"));
  const asset = await media(request);
  await addClip(request, project, 0, clip("clip_e2e_proposal", asset.id, asset.hash));
  const loaded = await timeline(request, project);

  /** A `proposal` document, written through the real compose action (AI = the proposer field). */
  const composeProposal = async (baseVersion: number, volume: number) => {
    const body = {
      schema: "studio.proposal/1",
      timeline: {
        document_id: project.timelineId,
        base_version: baseVersion,
        base_hash: "0".repeat(64),
      },
      proposer: { binding_id: "e2e-ai-binding", actor_kind: "agent" },
      intent: "drop the opening gain",
      patch: [{ op: "replace", path: "/tracks/0/clips/0/volume", value: volume }],
      rationale: "The line lands on the beat; the A-roll drops 6 dB under it.",
      affected_range: { start_ticks: 0, end_ticks: 90_000 },
      created_at: new Date().toISOString(),
    };
    return invoke<{ id: string }>(request, "documents.compose", {
      title: unique("e2e proposal"),
      card_id: project.cardId,
      body: JSON.stringify(body),
      meta: {
        studio: {
          role: "proposal",
          schema: "studio.proposal/1",
          timeline_document_id: project.timelineId,
          base_version: baseVersion,
          decision: null,
        },
      },
    });
  };

  const first = await composeProposal(loaded.version, 0.25);
  await openEditor(page, project);

  // studio.propose is a machine scope: a person's session sees the request form disabled and
  // the note that names the AI binding, never a control that would 403.
  await expect(page.getByTestId("editor-proposals-machine-note")).toBeVisible();
  await expect(page.getByTestId("editor-proposal-request")).toBeDisabled();

  const row = page.locator(`[data-proposal-id="${first.id}"]`);
  await expect(row).toBeVisible();
  await expect(row).toContainText("pending");

  // Preview returns the exact diff and writes nothing.
  await row.getByTestId("editor-proposal-preview").click();
  await expect(page.getByTestId("editor-proposal-diff")).toBeVisible();
  const diffRow = page.getByTestId("editor-proposal-diff-row").first();
  await expect(diffRow).toContainText("/tracks/0/clips/0/volume");
  await expect(diffRow).toContainText("0.25");
  expect((await timeline(request, project)).version, "a preview writes no revision").toBe(
    loaded.version,
  );

  // Accept is one normal revision attributed to the human decision.
  await row.getByTestId("editor-proposal-accept").click();
  await expect
    .poll(
      async () => {
        const current = await timeline(request, project);
        return {
          volume: current.body.tracks[0].clips[0].volume as number,
          version: current.version,
        };
      },
      { timeout: 20_000 },
    )
    .toEqual({ volume: 0.25, version: loaded.version + 1 });
  await expect(page.getByTestId("editor-history-row").first()).toContainText(
    "accept proposal",
  );
  await expect(row).toContainText("accepted");

  // Reject writes no timeline revision.
  const accepted = await timeline(request, project);
  const second = await composeProposal(accepted.version, 1.0);
  await page.getByTestId("editor-proposals-refresh").click();
  const secondRow = page.locator(`[data-proposal-id="${second.id}"]`);
  await expect(secondRow).toBeVisible();
  await secondRow.getByTestId("editor-proposal-reject").click();
  await expect(secondRow).toContainText("rejected");
  expect(
    (await timeline(request, project)).version,
    "a rejection writes no timeline revision",
  ).toBe(accepted.version);
  expect((await timeline(request, project)).body.tracks[0].clips[0].volume).toBe(0.25);
});
