import { expect, test, type APIRequestContext, type Page } from "./fixture";

import { createBoardCard, getJson, invoke } from "./helpers";

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice; bob is the empty tenant. */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

type MeetingFixture = { id: string; title: string; cardId: string };

async function seedMeeting(request: APIRequestContext, title: string): Promise<MeetingFixture> {
  const stamp = Date.now();
  const me = await getJson<{ principal: { id: string } }>(request, "/api/me");
  const board = await createBoardCard(request, title);
  const meeting = await invoke<{ id: string; card_name: string }>(request, "meetings.schedule", {
    title,
    list_id: board.intake.id,
    meeting_type_key: `board_${stamp}`,
    policy: {
      name: "Board",
      decision_rule: "majority",
      quorum: 1,
      agenda_sources: [],
      required_participation: [],
      evidence_minimum: 0,
    },
    convener_kind: "app_user",
    convener_id: me.principal.id,
  });
  const risk = await invoke<{ id: string }>(request, "registers.create", {
    project_id: board.projectId,
    kind: "risk",
    title: `${title} risk`,
    // §8.4: a managed risk is probability, impact, owner, review date and at least one link. A
    // register row missing one is a note, and the engine refuses it `422 risk_incomplete`.
    probability: "medium",
    impact: 2,
    review_at: "2027-01-15",
    meta: { owner: "delivery lead" },
    links: { cards: [board.card.id], requirements: [], decisions: [] },
  });
  await invoke(request, "meetings.agenda_add", {
    meeting_id: meeting.id,
    resolved_kind: "register_item",
    resolved_id: risk.id,
    evidence_refs: [],
  });
  await invoke(request, "meetings.invite", {
    meeting_id: meeting.id,
    participant_kind: "app_user",
    participant_id: me.principal.id,
    seat: "chair",
  });
  await invoke(request, "meetings.respond", {
    meeting_id: meeting.id,
    participant_kind: "app_user",
    participant_id: me.principal.id,
    response: "accepted",
  });
  await invoke(request, "meetings.open", { meeting_id: meeting.id });
  const detail = await invoke<{ meeting: { card_id: string } }>(
    request,
    "meetings.get",
    { meeting_id: meeting.id },
  );
  return { id: meeting.id, title, cardId: detail.meeting.card_id };
}

test("@verify=UI.12 [four-state][happy] the Meetings destination lists the forum and the room renders its record", async ({
  page,
  request,
}) => {
  const meeting = await seedMeeting(request, `Playwright meeting ${Date.now()}`);
  await page.goto("/meetings");
  await expect(page.getByRole("heading", { name: "Meetings" })).toBeVisible();
  await expect(page.getByRole("link", { name: meeting.title })).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);

  await page.goto(`/meetings/${meeting.id}`);
  await expect(page.getByRole("heading", { name: meeting.title })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Agenda" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Participants" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Positions" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Outcome instruments" })).toBeVisible();
  await expect(page.getByText("chair · app_user")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the destination lists the forum policies", async ({ page, request }) => {
  await seedMeeting(request, `Playwright policy list ${Date.now()}`);
  await page.goto("/meetings");
  await expect(page.getByRole("heading", { name: "Forum policies" })).toBeVisible();
  await expect(page.getByText("board_", { exact: false }).first()).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][refusal] the owner seat is offered and an unseated principal sees the refusal", async ({
  page,
  request,
}) => {
  const meeting = await seedMeeting(request, `Playwright owner seat ${Date.now()}`);
  await page.goto(`/meetings/${meeting.id}`);
  await expect(page.getByRole("button", { name: "Approve the first item" })).toBeVisible();

  // dev-b is a different tenant: the meeting is not theirs, and the screen says so rather than
  // rendering an empty room.
  await as(page, "bob");
  await page.goto(`/meetings/${meeting.id}`);
  await expect(page.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(page.locator(".problem")).toContainText("not found");
  await page.goto("/meetings");
  await expect(page.getByText("No meeting in this tenant yet.")).toBeVisible();
});

test("[four-state][empty] the empty destination is honest", async ({ page }) => {
  await as(page, "bob");
  await page.goto("/meetings");
  await expect(page.getByRole("heading", { name: "Meetings" })).toBeVisible();
  await expect(page.getByText("No meeting in this tenant yet.")).toBeVisible();
  await expect(page.getByText("No forum policy in this tenant yet.")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][error] a failed meetings read is the error panel, with a retry", async ({
  page,
}) => {
  await page.route(/\/api\/actions\/meetings\.list\/invocations/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/meetings");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("the room does not overflow a phone or a tablet", async ({ page, request }) => {
  const meeting = await seedMeeting(request, `Playwright meeting layout ${Date.now()}`);
  for (const width of [1024, 390]) {
    await page.setViewportSize({ width, height: 900 });
    await page.goto(`/meetings/${meeting.id}`);
    await expect(page.getByRole("heading", { name: meeting.title })).toBeVisible();
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth > document.documentElement.clientWidth + 1,
    );
    expect(overflow, `horizontal overflow at ${width}px`).toBe(false);
  }
});

// conveyor#1702 D4 — a thread is anchored to the meeting's card, the only collaboration the
// messaging model names; the room renders the thread and its notes from messages.list.
test("@verify=D4.1 the meeting's card thread and its note render in the room", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const meeting = await seedMeeting(request, `Thread meeting ${tag}`);
  const members = await invoke<{ items: { user_id: string }[] }>(request, "members.list", {
    limit: 50,
  });
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Thread programme ${tag}`,
  });
  const seat = await invoke<{ id: string }>(request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    holder_user_id: members.items[0].user_id,
    title: `Thread seat ${tag}`,
  });
  const thread = await invoke<{ id: string }>(request, "messages.open_thread", {
    subject_kind: "card",
    subject_id: meeting.cardId,
    position_id: seat.id,
  });
  await invoke(request, "messages.post", {
    thread_id: thread.id,
    to_position_id: seat.id,
    intent: "ask",
    body: `thread note ${tag}`,
  });

  await page.goto(`/meetings/${meeting.id}`);
  const panel = page.getByTestId("collaboration-threads");
  await expect(panel).toContainText(`card ${meeting.cardId}`);
  await panel.getByRole("button", { name: "Notes" }).first().click();
  await expect(page.getByTestId("thread-notes")).toContainText(`thread note ${tag}`);
  await expect(page.locator(".problem")).toHaveCount(0);
});

// S6.1 — the destination schedules a meeting through the form: the real action creates the
// meeting's card in the named list and, for a new type key, its forum policy at version 1.
test("@verify=S6.1 the destination schedules a meeting from the form", async ({ page, request }) => {
  const tag = Date.now();
  const title = `Scheduled from the form ${tag}`;
  const board = await createBoardCard(request, `Schedule form ${tag}`);
  const me = await getJson<{ principal: { id: string } }>(request, "/api/me");
  await page.goto("/meetings");
  const form = page.getByTestId("meetings-schedule-form");
  await expect(form).toBeVisible();
  await form.getByTestId("schedule-title").fill(title);
  await form.getByTestId("schedule-list-id").fill(board.intake.id);
  await form.getByTestId("schedule-type-key").fill(`form_type_${tag}`);
  await form.getByTestId("schedule-convener-id").fill(me.principal.id);
  await form.getByTestId("schedule-new-policy").check();
  await form.getByTestId("schedule-policy-name").fill("Form board");
  await form.getByTestId("schedule-policy-rule").selectOption("majority");
  await form.getByTestId("schedule-policy-quorum").fill("1");
  await form.getByTestId("schedule-submit").click();
  await expect(page.getByTestId("meetings-notice")).toContainText("meetings.schedule: done");
  await expect(page.getByRole("link", { name: title })).toBeVisible();
});

// S6.11 — the schedule submit carries a busy guard: a second submit while the first is in flight
// is dropped and the button is disabled until the action answers, so rapid repeats cannot
// create duplicate meetings.
test("@verify=S6.11 rapid schedule submits send one meetings.schedule invocation", async ({
  page,
}) => {
  let submits = 0;
  let release!: () => void;
  const hold = new Promise<void>((resolve) => {
    release = resolve;
  });
  await page.route(/\/api\/actions\/meetings\.schedule\/invocations/, async (route) => {
    submits += 1;
    await hold;
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: { id: "00000000-0000-0000-0000-000000000001" },
      }),
    });
  });
  await page.goto("/meetings");
  const form = page.getByTestId("meetings-schedule-form");
  await expect(form).toBeVisible();
  await form.getByTestId("schedule-title").fill(`Rapid schedule ${Date.now()}`);
  const submit = form.getByTestId("schedule-submit");

  // Two submits in the same tick: the busy guard must drop the second before either answers.
  await form.evaluate((node) => {
    const formNode = node as HTMLFormElement;
    formNode.requestSubmit();
    formNode.requestSubmit();
  });
  await expect.poll(() => submits).toBe(1);
  await expect(submit).toBeDisabled();
  await expect(submit).toHaveText("Scheduling…");

  release();
  await expect(page.getByTestId("meetings-notice")).toContainText("meetings.schedule: done");
  await expect(submit).toBeEnabled();
  await expect(submit).toHaveText("Schedule meeting");
  expect(submits).toBe(1);
});

// S6.2 — a live `meeting:{id}` frame makes the room read `meetings.get` again and render the
// server's new rows, not a cached snapshot. The event stream and the second read are doubled;
// the room, the read route and the renderer are real.
test("@verify=S6.2 a live meeting frame refetches the room", async ({ page, request }) => {
  const tag = Date.now();
  const meeting = await seedMeeting(request, `Playwright live frame ${tag}`);
  let frameDelivered = false;
  let getCalls = 0;
  let resolvedFirstGet = false;
  let resolveFirstGet!: () => void;
  const firstGetSeen = new Promise<void>((resolve) => {
    resolveFirstGet = resolve;
  });
  await page.route(/\/api\/actions\/meetings\.get\/invocations/, async (route) => {
    getCalls += 1;
    const response = await route.fetch();
    const body = (await response.json()) as { output: { positions: unknown[] } };
    if (!resolvedFirstGet) {
      resolvedFirstGet = true;
      resolveFirstGet();
    }
    if (!frameDelivered) {
      await route.fulfill({ response });
      return;
    }
    body.output.positions = [
      {
        id: "00000000-0000-0000-0000-0000000000a1",
        meeting_id: meeting.id,
        agenda_item_id: "00000000-0000-0000-0000-0000000000a2",
        participant_kind: "app_user",
        participant_id: "00000000-0000-0000-0000-0000000000a3",
        stance: "reject",
        rationale: `live frame ${tag}`,
        conditions: [],
        commitment: null,
        surface: "web",
        recorded_at: "2026-12-18T00:00:00Z",
        version: 1,
      },
    ];
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(body),
    });
  });
  let framesSent = 0;
  await page.route("**/api/events*", async (route) => {
    const topics = new URL(route.request().url()).searchParams.get("topics") ?? "";
    if (!topics.includes(`meeting:${meeting.id}`) || framesSent >= 2) {
      return route.fallback();
    }
    framesSent += 1;
    await firstGetSeen;
    // Hold the frame until the first `meetings.get` snapshot is not just fulfilled but rendered:
    // the room's title heading comes from that response, so its visibility is the observable
    // barrier that the screen is on the first snapshot before the frame triggers the second read.
    await page.getByRole("heading", { name: meeting.title }).waitFor({
      state: "visible",
      timeout: 15_000,
    });
    frameDelivered = true;
    return route.fulfill({
      status: 200,
      contentType: "text/event-stream",
      body: `id: 1\nevent: meeting_position.recorded\ndata: ${JSON.stringify({
        meeting_id: meeting.id,
        stance: "reject",
      })}\n\n`,
    });
  });
  await page.goto(`/meetings/${meeting.id}`);
  await expect(page.getByRole("heading", { name: meeting.title })).toBeVisible();
  await expect(page.getByText(`live frame ${tag}`, { exact: true })).toBeVisible({ timeout: 15_000 });
  expect(getCalls).toBeGreaterThanOrEqual(2);
});

// S6.3 — an action refusal is rendered in the room, not dropped on the floor.
test("@verify=S6.3 [four-state][refusal] a refused room action is shown in the room", async ({
  page,
  request,
}) => {
  const meeting = await seedMeeting(request, `Playwright room refusal ${Date.now()}`);
  await page.route(/\/api\/actions\/meetings\.close_item\/invocations/, (route) =>
    route.fulfill({
      status: 403,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "meeting_not_permitted",
        title: "Forbidden",
        status: 403,
        detail: "only the chair may close an item",
      }),
    }),
  );
  await page.goto(`/meetings/${meeting.id}`);
  await page.getByRole("button", { name: "Close item" }).click();
  const notice = page.getByTestId("meeting-notice");
  await expect(notice).toContainText("Refused");
  await expect(notice).toContainText("only the chair may close an item");
  await expect(notice).toContainText("meeting_not_permitted");
});

// S6.4 — a refused meeting stream (403) is a refusal: it is shown and the retry loop stops.
test("@verify=S6.4 [four-state][refusal] a refused meeting stream stops retrying and says so", async ({
  page,
  request,
}) => {
  const meeting = await seedMeeting(request, `Playwright stream refusal ${Date.now()}`);
  let streamRequests = 0;
  const meetingTopic = `meeting:${meeting.id}`;
  await page.route("**/api/events*", (route) => {
    const topics = new URL(route.request().url()).searchParams.get("topics") ?? "";
    if (topics.includes(meetingTopic)) streamRequests += 1;
    return route.fulfill({
      status: 403,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "scope_denied",
        title: "Forbidden",
        status: 403,
        detail: "the principal is not granted projects:read",
      }),
    });
  });
  // Count the meeting subscription's fetches inside the page and run it on Playwright's fake
  // clock: a refused client must not issue its backoff retry, and advancing that clock proves
  // it deterministically instead of sleeping for the backoff in the test.
  await page.clock.install();
  await page.addInitScript((topic: string) => {
    const state = { count: 0 };
    (window as unknown as { __meetingEventFetches: { count: number } }).__meetingEventFetches =
      state;
    const original = window.fetch.bind(window);
    window.fetch = (input, init) => {
      const raw =
        typeof input === "string" ? input : input instanceof URL ? input.href : input.url;
      const url = new URL(raw, window.location.href);
      if (
        url.pathname === "/api/events" &&
        (url.searchParams.get("topics") ?? "").includes(topic)
      ) {
        state.count += 1;
      }
      return original(input, init);
    };
  }, meetingTopic);
  await page.goto(`/meetings/${meeting.id}`);
  const refusal = page.getByTestId("meeting-stream-refusal");
  await expect(refusal).toContainText("Live updates refused");
  await expect(refusal).toContainText("the principal is not granted projects:read");
  await expect(refusal).toContainText("scope_denied");
  await expect(page.getByTestId("meeting-stream-state")).toHaveAttribute("data-stream", "stale");
  await expect.poll(() => streamRequests).toBeGreaterThanOrEqual(1);
  const eventFetches = (): Promise<number> =>
    page.evaluate(
      () =>
        (window as unknown as { __meetingEventFetches: { count: number } }).__meetingEventFetches
          .count,
    );
  // The refusal is rendered and the stream is stale: the 403 has been processed. A client that
  // still retried would schedule the 1 s first backoff (`apps/web/src/sse.rs`); advancing past
  // it on the fake clock fires any such timer, and the page-side counter shows whether a retry
  // fetch was initiated.
  const settled = await eventFetches();
  expect(settled).toBeGreaterThanOrEqual(1);
  await expect.poll(() => streamRequests).toBe(settled);
  await page.clock.runFor(3000);
  expect(await eventFetches()).toBe(settled);
  expect(streamRequests).toBe(settled);
});

// S6.5 — the room's new controls post the exact action inputs: invite, RSVP, agenda add,
// a per-item position (stance, rationale, conditions, commitment), minutes publish, and the
// agenda item/meeting lifecycle controls (close_item, defer, close).
test("@verify=S6.5 the room's invite, RSVP, agenda, position, minutes and lifecycle controls post their actions", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const meeting = await seedMeeting(request, `Playwright controls ${tag}`);
  const detail = await invoke<{ agenda: { id: string }[] }>(request, "meetings.get", {
    meeting_id: meeting.id,
  });
  const agendaItemId = detail.agenda[0].id;
  const me = await getJson<{ principal: { id: string } }>(request, "/api/me");
  const reply = {
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({ output: { id: "00000000-0000-0000-0000-000000000099" } }),
  };
  for (const action of [
    "meetings.invite",
    "meetings.respond",
    "meetings.agenda_add",
    "meetings.position",
    "meetings.minutes_publish",
    "meetings.close_item",
    "meetings.defer",
    "meetings.close",
  ]) {
    await page.route(
      (url) => url.pathname === `/api/actions/${action}/invocations`,
      (route) => route.fulfill(reply),
    );
  }
  await page.goto(`/meetings/${meeting.id}`);
  await expect(page.getByRole("heading", { name: meeting.title })).toBeVisible();

  const expectInput = async (
    action: string,
    act: () => Promise<void>,
  ): Promise<Record<string, unknown>> => {
    const posted = page.waitForRequest(
      (request) =>
        request.method() === "POST" && request.url().includes(`/api/actions/${action}/invocations`),
    );
    await act();
    const body = (await posted).postDataJSON() as { input: Record<string, unknown> };
    await expect(page.getByTestId("meeting-notice")).toContainText(`${action}: done`);
    return body.input;
  };

  await page.getByTestId("invite-participant-id").fill(me.principal.id);
  await page.getByTestId("invite-seat").selectOption("observer");
  const invite = await expectInput("meetings.invite", () =>
    page.getByTestId("invite-submit").click(),
  );
  expect(invite).toMatchObject({
    meeting_id: meeting.id,
    participant_kind: "app_user",
    participant_id: me.principal.id,
    seat: "observer",
  });

  await page.getByTestId("respond-response").selectOption("tentative");
  const respond = await expectInput("meetings.respond", () =>
    page.getByTestId("respond-submit").click(),
  );
  expect(respond).toMatchObject({ meeting_id: meeting.id, response: "tentative" });

  await page.getByTestId("agenda-add-kind").selectOption("approval");
  await page.getByTestId("agenda-add-id").fill("00000000-0000-0000-0000-0000000000b1");
  const agenda = await expectInput("meetings.agenda_add", () =>
    page.getByTestId("agenda-add-submit").click(),
  );
  expect(agenda).toMatchObject({
    meeting_id: meeting.id,
    resolved_kind: "approval",
    resolved_id: "00000000-0000-0000-0000-0000000000b1",
    evidence_refs: [],
  });

  await page.getByTestId("position-item").selectOption(agendaItemId);
  await page.getByTestId("position-stance").selectOption("approve_with_conditions");
  await page.getByTestId("position-rationale").fill("Needs a mitigation");
  await page.getByTestId("position-conditions").fill("Add a rollback plan\nName an owner");
  await page.getByTestId("position-commitment-owner").fill("delivery lead");
  await page.getByTestId("position-commitment-due").fill("2027-01-15");
  const position = await expectInput("meetings.position", () =>
    page.getByTestId("position-submit").click(),
  );
  expect(position).toMatchObject({
    meeting_id: meeting.id,
    agenda_item_id: agendaItemId,
    stance: "approve_with_conditions",
    rationale: "Needs a mitigation",
    conditions: ["Add a rollback plan", "Name an owner"],
    commitment: { owner: "delivery lead", by: "2027-01-15" },
    surface: "web",
  });

  await page.getByTestId("minutes-approval-id").fill("00000000-0000-0000-0000-0000000000c1");
  await page.getByTestId("minutes-title").fill(`Minutes ${tag}`);
  await page.getByTestId("minutes-lines").fill(`${agendaItemId}: approved with conditions`);
  const minutes = await expectInput("meetings.minutes_publish", () =>
    page.getByTestId("minutes-submit").click(),
  );
  expect(minutes).toMatchObject({
    meeting_id: meeting.id,
    approval_id: "00000000-0000-0000-0000-0000000000c1",
    title: `Minutes ${tag}`,
    lines: [{ agenda_item_id: agendaItemId, text: "approved with conditions" }],
  });

  const closeItem = await expectInput("meetings.close_item", () =>
    page.getByRole("button", { name: "Close item" }).click(),
  );
  expect(closeItem).toMatchObject({
    meeting_id: meeting.id,
    agenda_item_id: agendaItemId,
  });

  const defer = await expectInput("meetings.defer", () =>
    page.getByRole("button", { name: "Defer" }).click(),
  );
  expect(defer).toMatchObject({
    meeting_id: meeting.id,
    agenda_item_id: agendaItemId,
    reason: "deferred from the room",
  });

  const close = await expectInput("meetings.close", () =>
    page.getByRole("button", { name: "Close meeting" }).click(),
  );
  expect(close).toMatchObject({ meeting_id: meeting.id });
});

// S6.6 — a transient stream failure (a 503, not a refusal) may show its notice while the
// stream is stale; once the backoff loop reconnects and the stream is live (or a frame lands)
// that transient refusal text is cleared, and the stream reads live again.
test("@verify=S6.6 [four-state][happy] a transient meeting stream failure recovers live and clears the refusal text", async ({
  page,
  request,
}) => {
  const meeting = await seedMeeting(request, `Playwright transient stream ${Date.now()}`);
  let attempts = 0;
  let fallbacks = 0;
  let recovered = false;
  await page.route("**/api/events*", async (route) => {
    const topics = new URL(route.request().url()).searchParams.get("topics") ?? "";
    if (!topics.includes(`meeting:${meeting.id}`)) return route.fallback();
    attempts += 1;
    // The meeting room owns the single `meeting:{id}` subscription (the rail does not open a
    // second one on the meeting subject). While the transient failure is in effect the
    // request is refused; once recovered, the room's retry falls back to the real event stream.
    if (!recovered) {
      return route.fulfill({
        status: 503,
        contentType: "application/problem+json",
        body: JSON.stringify({
          type: "overloaded",
          title: "Service Unavailable",
          status: 503,
          detail: "temporarily unavailable",
        }),
      });
    }
    fallbacks += 1;
    return route.fallback();
  });
  await page.goto(`/meetings/${meeting.id}`);
  await expect(page.getByRole("heading", { name: meeting.title })).toBeVisible();
  const refusal = page.getByTestId("meeting-stream-refusal");
  await expect(refusal).toContainText("temporarily unavailable");
  await expect(page.getByTestId("meeting-stream-state")).toHaveAttribute("data-stream", "stale");

  recovered = true;
  await expect(page.getByTestId("meeting-stream-state")).toHaveAttribute("data-stream", "live", {
    timeout: 20_000,
  });
  await expect(refusal).toHaveCount(0);
  expect(attempts).toBeGreaterThanOrEqual(2);
  // One subscription on `meeting:{id}`: only the room's stream reconnects to the real server.
  // A second (rail) subscription would reconnect as well and fall back a second time.
  expect(fallbacks).toBe(1);
});
