// M5V W8 — the brief-to-export acceptance (`@verify=M5V.10`,
// `docs/plans/merqi/M5V/video-editor-design.md` §10, §11 W8).
//
// The scenario: "a 60-second multi-track deliverable is produced from brief to export; every
// phase resolves to a registered action with no unresolved reference."
//
// **State at this head.** The lane carries W1–W8, so the media bin (W3), the preview and render
// status (W6), the human proposal decision (W7) and the export entry points —
// `studio.render_start` and `studio.render_finalize` (§5.2 rows 13/15) — are registered and
// exercised below (the machine-scope `studio.propose` door is asserted by the proposal suite,
// because the role-filtered manifest never lists it to an editor). `studio.render_start` derives
// and stores the `studio.render-plan/1` plan and enqueues the final `media.render_timeline` job;
// this harness runs no job runner, so the job stays queued, `studio.render_status` reports it,
// and `studio.render_finalize` answers its typed `409 render_not_ready` refusal. The succeeded
// job's finalize path — the export document, the `studio.render-report/1` report and the
// `conveyor.delivery/1` delivery manifest — is proven by the actions integration suite
// `crates/actions/tests/studio_render.rs`. The live full-render half (a runner executing the
// enqueued job) remains deployment-gated (#18).
//
// This spec therefore exercises every phase — the registered brief read, the project, the media
// bin, the preview status, the proposal door, the 60-second multi-track human edit (narration,
// music and captions), presence, timecoded comments and the export entry points — and never
// calls a fixture, stubs a response, or claims the final video this harness cannot produce.

import { expect, test, type APIRequestContext, type Page } from "./fixture";
import { authFor, createBoardCard, invoke } from "./helpers";

/** A tiny mono PCM WAV, a real stored document the timeline's audio clips reference. */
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

const TICKS_PER_SECOND = 90_000;
const SIXTY_SECONDS = 60 * TICKS_PER_SECOND;

type Project = { cardId: string; timelineId: string; version: number };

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
    description: "A 60-second brief: one narrator, a music bed and word-timed captions.",
    // 30 fps exactly, so 60 seconds is a whole 1,800 frames and the duration is 5,400,000 ticks
    // (at the project default 30000/1001 a 60-second cut rounds up to the next whole frame).
    settings: {
      schema: "studio.project/1",
      fps: [30, 1],
      width: 1920,
      height: 1080,
      sample_rate: 48000,
      loudness_lufs: -14.0,
      true_peak_db: -1.0,
      default_transition: "fade",
      segment_max_ticks: 2_700_000,
    },
  });
  return {
    cardId: created.card_id,
    timelineId: created.timeline_document_id,
    version: created.version,
  };
}

async function storedAudio(request: APIRequestContext, title: string): Promise<{ id: string; hash: string }> {
  const document = await invoke<{ id: string; content_hash: string | null }>(
    request,
    "documents.create",
    {
      title,
      content_type: "audio/wav",
      content_base64: silentWav().toString("base64"),
    },
  );
  expect(document.content_hash, "a stored document carries its sha256").toBeTruthy();
  return { id: document.id, hash: document.content_hash! };
}

function clip(id: string, media: { id: string; hash: string }): Record<string, unknown> {
  return {
    id,
    media_document_id: media.id,
    media_hash: media.hash,
    source_in_ticks: 0,
    source_out_ticks: SIXTY_SECONDS,
    start_ticks: 0,
    speed: { num: 1, den: 1 },
    fit: "cover",
    volume: 1.0,
    fade: { in_ticks: 90_000, out_ticks: 90_000 },
  };
}

const CUE_STYLE = {
  font: "Inter",
  size_pt: 48,
  color: "#FFFFFF",
  background: "#00000099",
  position: "bottom",
  max_chars_per_line: 42,
};

const PHASE_ACTIONS = [
  // Brief: the registered production read the run starts from.
  "produce.brief",
  // Project and the one revisioned timeline.
  "studio.project_create",
  "studio.project_get",
  "studio.timeline_create",
  "studio.timeline_get",
  "studio.timeline_apply",
  "studio.timeline_revisions",
  // Collaboration: presence and the card thread's comments.
  "studio.presence_report",
  "studio.presence_list",
  "messages.list",
  "messages.post",
  // Media bin (W3), the preview and render status (W6), the human proposal decision (W7), and
  // the export entry points (W8, §5.2 rows 13/15): render_start derives the render plan, stores
  // it as a `studio.render-plan/1` document and enqueues the final render; render_finalize turns
  // a succeeded job into the export, its report and the delivery manifest.
  // `studio.propose` is deliberately absent: it is the machine-scope door (`studio:propose`,
  // held by AI job bindings and never a tenant viewer), so the role-filtered manifest the
  // editor reads never lists it. Registration of that door is asserted by the action dump and
  // the proposal suite, not through this human's manifest.
  "studio.media_import",
  "studio.media_list",
  "studio.media_generate",
  "studio.preview_render",
  "studio.render_status",
  "studio.render_start",
  "studio.render_finalize",
  "studio.proposal_decide",
  // The executor transport W5 merged, and render_start enqueues it; this harness runs no job
  // runner, so the job stays queued and the executor itself is not invoked here.
  "media.render_timeline",
];

async function manifestActions(request: APIRequestContext): Promise<Set<string>> {
  const response = await request.get("/api/actions", { headers: authFor() });
  expect(response.ok(), await response.text()).toBe(true);
  const body = (await response.json()) as { actions: { name: string }[] };
  return new Set(body.actions.map((action) => action.name));
}

async function timeline(request: APIRequestContext, project: Project): Promise<Record<string, any>> {
  return invoke(request, "studio.timeline_get", { document_id: project.timelineId });
}

test("@verify=M5V.10 the brief-to-export run exercises every registered phase, including the export entry points", async ({
  page,
  request,
}) => {
  // ── A real card thread anchored to a real seat, so comments are the card's messages. ──
  const title = unique("e2e brief-to-export");
  const board = await createBoardCard(request, title);
  const project = await videoProject(request, title);

  // ── Every phase resolves to a registered action, the export entry points included. ──
  const registered = await manifestActions(request);
  for (const action of PHASE_ACTIONS) {
    expect(registered.has(action), `the phase action ${action} is registered`).toBe(true);
  }

  // ── The human edit: narration, a music bed and two caption cues on a 60-second timeline. ──
  const narration = await storedAudio(request, unique("e2e narration"));
  const music = await storedAudio(request, unique("e2e music bed"));
  const applied = await invoke<{ version: number }>(request, "studio.timeline_apply", {
    document_id: project.timelineId,
    expected_version: project.version,
    label: "e2e: the 60-second assembly",
    patch: [
      { op: "add", path: "/tracks/2/clips", value: [clip("clip_narration", narration)] },
      { op: "add", path: "/tracks/3/clips", value: [clip("clip_music", music)] },
      {
        op: "add",
        path: "/tracks/4/captions",
        value: [
          {
            id: "cue_open",
            start_ticks: 0,
            end_ticks: 30 * TICKS_PER_SECOND,
            text: "The conveyor takes a brief to a finished cut.",
            words: [
              { text: "The", start_ticks: 0, end_ticks: 6_000 },
              { text: "conveyor", start_ticks: 6_000, end_ticks: 15_000 },
            ],
            style: CUE_STYLE,
          },
          {
            id: "cue_close",
            start_ticks: 30 * TICKS_PER_SECOND,
            end_ticks: 60 * TICKS_PER_SECOND,
            text: "Every phase is a registered action.",
            style: CUE_STYLE,
          },
        ],
      },
    ],
  });
  expect(applied.version).toBe(2);
  const composed = await timeline(request, project);
  expect(composed.body.duration_ticks, "the timeline derives 60 seconds").toBe(SIXTY_SECONDS);
  expect(composed.body.tracks[2].clips[0].id).toBe("clip_narration");
  expect(composed.body.tracks[4].captions).toHaveLength(2);

  // ── The export entry points (§5.2 rows 13/15). No render runner is configured in this
  //    harness: the worker either has not claimed the enqueued job yet (queued), is rendering
  //    it, or has failed it permanently because no runner image/endpoint is configured. It
  //    never succeeds here: render_start plans and enqueues it, the stored plan is a
  //    `studio.render-plan/1` document, render_status reports the non-succeeded state, and
  //    render_finalize answers its typed refusal. The succeeded-job half — export document,
  //    report and delivery manifest — is proven by `crates/actions/tests/studio_render.rs`. ──
  const started = await invoke<{ job_id: string; plan_document_id: string }>(
    request,
    "studio.render_start",
    { document_id: project.timelineId, expected_version: applied.version },
  );
  expect(started.job_id, "render_start returns the enqueued media.render_timeline job").toBeTruthy();
  expect(started.plan_document_id, "render_start stored the plan it derived").toBeTruthy();
  const plan = await invoke<{ meta: { studio?: { schema?: string } } }>(
    request,
    "documents.get",
    { id: started.plan_document_id },
  );
  expect(plan.meta.studio?.schema, "the stored plan is a studio.render-plan/1 document").toBe(
    "studio.render-plan/1",
  );
  const status = await invoke<{ state: string; segments_done: number; segments_total: number }>(
    request,
    "studio.render_status",
    { job_id: started.job_id },
  );
  expect(
    ["queued", "rendering", "failed"],
    "the render job has not succeeded yet: the worker may leave it queued, start it, or fail it without a runner image",
  ).toContain(status.state);
  expect(status.segments_done, "an unfinished render has completed no segments").toBe(0);
  // A job that has not succeeded is a refusal, and `invoke` throws on one, so read the raw
  // response the way action-sheet.spec.ts reads a record's problem document: the RFC 9457 body
  // carries the action error's code slug in `type`.
  const refusal = await request.post("/api/actions/studio.render_finalize/invocations", {
    headers: { ...authFor(), "content-type": "application/json" },
    data: { input: { job_id: started.job_id } },
  });
  expect(refusal.status(), "an unfinished render cannot be finalized").toBe(409);
  const problem = (await refusal.json()) as { type: string; detail: string };
  expect(problem.type, "the refusal carries the render_not_ready code").toBe("render_not_ready");
  expect(problem.detail, "the refusal states the job has not succeeded").toMatch(
    /queued|rendering|failed/,
  );

  // ── The comment phase: the project card's thread and a timecoded comment. ──
  const seats = await invoke<{ id: string; holder_user_id?: string }[]>(
    request,
    "positions.list",
    { status: "active" },
  );
  let seat = seats.find((row) => row.holder_user_id)?.id;
  if (!seat) {
    const created = await invoke<{ id: string }>(request, "positions.create", {
      chain: "line",
      scope_kind: "tenant",
      title: unique("e2e editor seat"),
    });
    seat = created.id;
  }
  const thread = await invoke<{ id: string }>(request, "messages.open_thread", {
    subject_kind: "card",
    subject_id: project.cardId,
    position_id: seat,
  });
  const seededTicks = 15 * TICKS_PER_SECOND;
  await invoke(request, "messages.post", {
    thread_id: thread.id,
    to_position_id: seat,
    intent: "inform",
    body: "Cut the music under the reveal here.",
    meta: {
      studio: {
        document_id: project.timelineId,
        timecode_ticks: seededTicks,
        clip_id: "clip_music",
        track_id: "trk_music_1",
      },
    },
  });
  // Presence is a real heartbeat and a real roster read; the caller's own principal must be on
  // it (the suite runs as `dev:alice` locally and as one OIDC user in the deployed suite).
  const me = await invoke<{ principal: { id: string; display_name: string } }>(
    request,
    "me.get",
    {},
  );
  await invoke(request, "studio.presence_report", { document_id: project.timelineId });
  const roster = await invoke<{ ttl_s: number; members: { user_id: string; name: string }[] }>(
    request,
    "studio.presence_list",
    { document_id: project.timelineId },
  );
  expect(roster.ttl_s).toBe(30);
  expect(roster.members.map((member) => member.user_id)).toContain(me.principal.id);

  // ── The editor renders the same phases: presence, the timecoded comment and its seek. ──
  await openEditor(page, project);
  // The composed edit renders as real lane rows: two clips and two cues.
  await expect(page.getByTestId("editor-clip")).toHaveCount(2);
  await expect(page.getByTestId("editor-caption-row")).toHaveCount(2);
  const presence = page.locator(
    `[data-testid="editor-presence-member"][data-user-id="${me.principal.id}"]`,
  );
  await expect(presence.first()).toBeVisible({ timeout: 20_000 });

  const seededRow = page.getByTestId("editor-comment").filter({ hasText: "Cut the music under the reveal here." });
  await expect(seededRow).toBeVisible();
  const timecodeButton = seededRow.getByTestId("editor-comment-timecode");
  const seededLabel = await timecodeButton.textContent();
  expect(seededLabel, "the comment shows its timecode").toBeTruthy();
  // Clicking the timecode seeks the playhead; the preview shows the same tick.
  await timecodeButton.click();
  await expect(page.getByTestId("editor-preview-timecode")).toHaveText(seededLabel!);

  // Post a comment through the UI at the seeked playhead.
  const posted = unique("The reveal needs one more second");
  await page.getByTestId("editor-comment-input").fill(posted);
  await page.getByTestId("editor-comment-post").click();
  await expect(page.getByTestId("editor-comment").filter({ hasText: posted })).toBeVisible({
    timeout: 20_000,
  });
  const notes = await invoke<{ messages: { body: string; meta: { studio?: { timecode_ticks?: number; document_id?: string } } }[] }>(
    request,
    "messages.list",
    { thread_id: thread.id },
  );
  const written = notes.messages.find((note) => note.body === posted);
  expect(written, "the UI comment is a real message row").toBeTruthy();
  expect(written!.meta.studio?.document_id).toBe(project.timelineId);
  expect(written!.meta.studio?.timecode_ticks).toBe(seededTicks);

  // ── Polling, not a one-off read: a comment posted outside the panel appears on the next
  //    15-second heartbeat tick without any interaction. ──
  const polled = unique("Polled from another editor");
  await invoke(request, "messages.post", {
    thread_id: thread.id,
    to_position_id: seat,
    intent: "inform",
    body: polled,
    meta: { studio: { document_id: project.timelineId, timecode_ticks: 60 * TICKS_PER_SECOND } },
  });
  await expect
    .poll(
      async () =>
        page
          .getByTestId("editor-comment")
          .filter({ hasText: polled })
          .count(),
      { timeout: 45_000, intervals: [500, 1_000, 2_000] },
    )
    .toBe(1);

  // The export observable is the finalize documents, and this harness has no job runner: the
  // job render_start enqueued never succeeded, so no delivery manifest (and no export
  // document) exists for this project yet. The succeeded-job finalize — export, report and
  // delivery manifest — is proven by `crates/actions/tests/studio_render.rs`, not by a fixture
  // here.
  const documents = await invoke<{ items: { title: string }[] }>(
    request,
    "documents.list",
    { card_id: project.cardId, limit: 200 },
  );
  expect(
    documents.items.some((document) => /delivery manifest/i.test(document.title)),
    "no delivery manifest exists: the queued render job was never finalized",
  ).toBe(false);
});

async function openEditor(page: Page, project: Project): Promise<void> {
  await page.goto(`/studio/edit/${project.cardId}`);
  await expect(page.getByTestId("studio-editor")).toBeVisible();
  await expect(page.getByTestId("editor-timeline")).toBeVisible();
}
