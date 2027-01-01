import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";
import { pinned, sealApi } from "./fixture";

// #3639: the work-package review handoff — approval gates with reviewer decisions and
// rationale, project seats, and holder-only seat delegation at the work-package gallery.
// Driven through `window.__walkGame.ui()` with `/api/me` and every action invocation mocked.

type Rect = [number, number, number, number];

type Ui = {
  frame: number;
  modal: string | null;
  texts: Record<string, string>;
  nodes: Record<string, Rect>;
  scrolls: Record<string, number>;
};

type State = {
  floor: number;
  avatar: [number, number];
  firstPerson: boolean;
  selected: string | null;
  sheetOpen: boolean;
  frame: number;
};

type ShellPlatform = {
  status: string;
  manifestCount: number;
  route?: { hash?: string };
};

declare global {
  interface Window {
    __walkGame: {
      state: () => State;
      ui: () => Ui;
      platform: () => ShellPlatform;
    };
  }
}

const TENANT = {
  tenant_id: "a1",
  slug: "nonagentic",
  name: "Nonagentic",
  role: "member",
};
const ALICE = "a1000000-0000-4000-8000-000000000001";
const BOB = "b2000000-0000-4000-8000-000000000002";
const CAROL = "c3000000-0000-4000-8000-000000000003";
const PRINCIPAL = { id: ALICE, display_name: "Alice", subject: "dev:alice" };
const PROJECT = "f6000000-0000-4000-8000-000000000001";
const SEAT_PM = "d4000000-0000-4000-8000-000000000001";
const SEAT_REVIEWER = "e5000000-0000-4000-8000-000000000002";
const DELEGATION_PM = "a7000000-0000-4000-8000-000000000001";
const DELEGATION_NEW = "b8000000-0000-4000-8000-000000000002";
const DELEGATION_REVIEWER = "c9000000-0000-4000-8000-000000000001";

async function snapshot(page: Page): Promise<Ui> {
  return page.evaluate(() => window.__walkGame.ui());
}

async function waitNode(page: Page, key: string): Promise<void> {
  await page.waitForFunction(
    (key) => {
      const game = window.__walkGame;
      return game !== undefined && game.ui !== undefined && key in game.ui().nodes;
    },
    key,
    { timeout: t(20_000) },
  );
}

async function nodeRect(page: Page, key: string): Promise<Rect> {
  const rect = await page.evaluate((key) => {
    const game = window.__walkGame;
    return game ? (game.ui().nodes[key] ?? null) : null;
  }, key);
  expect(rect, `node ${key} is on screen`).not.toBeNull();
  return rect as Rect;
}

async function clickNode(page: Page, key: string): Promise<void> {
  let rect = await nodeRect(page, key);
  for (let attempt = 0; attempt < 8; attempt += 1) {
    await page.waitForTimeout(80);
    const next = await nodeRect(page, key);
    if (next.every((value, index) => value === rect[index])) break;
    rect = next;
  }
  const x = rect[0] + rect[2] / 2;
  const y = rect[1] + rect[3] / 2;
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  if (x < 0 || x >= canvas!.width || y < 0 || y >= canvas!.height) {
    throw new Error(
      `refusing a click outside the canvas: node=${key} rect=${JSON.stringify(rect)} point=(${x},${y})`,
    );
  }
  await page.mouse.move(canvas!.x + x, canvas!.y + y);
  await page.waitForTimeout(120);
  await page.mouse.down();
  await page.waitForTimeout(80);
  await page.mouse.up();
  await page.waitForTimeout(120);
}

/** Scrolls the destination screen until the keyed node sits inside the viewport. */
async function bringIntoView(page: Page, key: string): Promise<void> {
  for (let attempt = 0; attempt < 16; attempt += 1) {
    const rect = await nodeRect(page, key);
    const y = rect[1] + rect[3] / 2;
    if ((y >= 40 || pinned(key)) && y <= 690) return;
    await page.mouse.move(640, 400);
    await page.mouse.wheel(0, y > 690 ? 220 : -220);
    await page.waitForTimeout(260);
  }
  throw new Error(`cannot bring ${key} into view: ${JSON.stringify(await nodeRect(page, key))}`);
}

async function clickVisible(page: Page, key: string): Promise<void> {
  await bringIntoView(page, key);
  await clickNode(page, key);
}

async function typeVisible(page: Page, key: string, text: string): Promise<void> {
  await clickVisible(page, key);
  await page.keyboard.type(text);
}

type ActionCall = { action: string; input: Record<string, unknown> };
type Failure = { action: string; status: number; body: unknown };

type DelegationRow = {
  id: string;
  position_id: string;
  from_user_id: string;
  to_user_id: string;
  authority_class: string;
  starts_at: string;
  ends_at: string;
  revoked_at?: string;
  created_at: string;
};

type SeatRow = {
  id: string;
  title: string;
  status: string;
  holder_user_id: string;
  scope_kind: string;
  scope_id: string;
  meta: Record<string, unknown>;
  version: number;
  created_at: string;
  updated_at: string;
};

/**
 * Signs a page into a mocked tenant where the work-package station opens project `PROJECT`'s
 * `WP-101` gallery with one approval decision, two project seats and one delegation on each.
 */
async function handoffFixture(
  page: Page,
): Promise<{ calls: ActionCall[]; failNext: (failure: Failure) => void }> {
  const calls: ActionCall[] = [];
  const manifest = [
    "runs.list",
    "cards.spec_get",
    "search.query",
    "approvals.list",
    "positions.list",
    "positions.get",
    "positions.delegate",
    "positions.revoke_delegation",
  ];
  const seats: SeatRow[] = [
    {
      id: SEAT_PM,
      title: "Project manager",
      status: "active",
      holder_user_id: ALICE,
      scope_kind: "project",
      scope_id: PROJECT,
      meta: {},
      version: 1,
      created_at: "2026-12-24T04:00:00Z",
      updated_at: "2026-12-24T04:00:00Z",
    },
    {
      id: SEAT_REVIEWER,
      title: "Reviewer",
      status: "active",
      holder_user_id: BOB,
      scope_kind: "project",
      scope_id: PROJECT,
      meta: {},
      version: 1,
      created_at: "2026-12-24T04:00:00Z",
      updated_at: "2026-12-24T04:00:00Z",
    },
  ];
  const delegations: Record<string, DelegationRow[]> = {
    [SEAT_PM]: [
      {
        id: DELEGATION_PM,
        position_id: SEAT_PM,
        from_user_id: ALICE,
        to_user_id: CAROL,
        authority_class: "approve",
        starts_at: "2026-12-24T00:00:00Z",
        ends_at: "2026-12-31T00:00:00Z",
        created_at: "2026-12-24T04:10:00Z",
      },
    ],
    [SEAT_REVIEWER]: [
      {
        id: DELEGATION_REVIEWER,
        position_id: SEAT_REVIEWER,
        from_user_id: BOB,
        to_user_id: CAROL,
        authority_class: "review",
        starts_at: "2026-12-24T00:00:00Z",
        ends_at: "2026-12-31T00:00:00Z",
        created_at: "2026-12-24T04:10:00Z",
      },
    ],
  };
  let failure: Failure | null = null;
  await sealApi(page);
  await page.context().addCookies([
    { name: "conveyor_dev", value: "handoff-fixture", url: "http://127.0.0.1:8977" },
  ]);
  await page.route("**/config.json", (route) =>
    route.fulfill({ json: { client_id: "conveyor-game", dev_auth: true, issuer: "" } }),
  );
  await page.route("**/__dev/login", (route) => route.fulfill({ json: { ok: true } }));
  await page.route("**/api/me", (route) =>
    route.fulfill({
      json: { principal: PRINCIPAL, memberships: [TENANT], active_tenant: TENANT },
    }),
  );
  await page.route("**/api/actions", (route) =>
    route.fulfill({
      json: { actions: manifest.map((name) => ({ name, idempotent: true })) },
    }),
  );
  // The route answers `{project, boards, repositories}` — the nested project record, never a
  // flat project at the top of the body (#4772).
  await page.route(`**/api/projects/${PROJECT}`, (route) =>
    route.fulfill({
      json: {
        project: { id: PROJECT, name: "Delivery", key: "PRJ-1", status: "active" },
        boards: [],
        repositories: [],
      },
    }),
  );
  await page.route("**/api/actions/*/invocations", async (route) => {
    const request = route.request();
    const action = new URL(request.url()).pathname.split("/")[3];
    const body = request.postDataJSON() as { input?: Record<string, unknown> } | null;
    const input = body?.input ?? {};
    calls.push({ action, input });
    if (failure && failure.action === action) {
      const answer = failure;
      failure = null;
      await route.fulfill({ status: answer.status, json: answer.body });
      return;
    }
    let output: unknown = { items: [] };
    if (action === "runs.list") {
      output = {
        items: [{ id: "r1", card_id: "WP-101", project_id: PROJECT, status: "succeeded" }],
        next_cursor: null,
      };
    } else if (action === "cards.spec_get") {
      output = {
        spec: {
          card_id: "WP-101",
          story_persona: "gemba walker",
          story_action: "open a work package from its station",
          story_benefit: "delivery evidence is visible in the building",
          feature: "a work package is browsable from its O1 station",
          dor: {
            independent: { met: true, evidence: "new files only" },
            negotiable: { met: true, evidence: "outcome fixed" },
            valuable: { met: true, evidence: "named gap" },
            estimable: { met: true, evidence: "files named" },
            small: { met: false, evidence: "one issue" },
            testable: { met: true, evidence: "BGG.9" },
          },
          version: 1,
        },
        scenarios: [],
        dod: [],
        evidence_waiver: null,
      };
    } else if (action === "approvals.list") {
      output = {
        items: [
          {
            id: "a1",
            run_id: null,
            card_id: "WP-101",
            project_id: PROJECT,
            gate: "cards.update",
            kind: "action",
            status: "pending",
            target: "card:WP-101",
            description: "Update the card",
            requested_by: BOB,
            requested_by_label: "Bob",
            required_decisions: 1,
            approvals: 1,
            version: 1,
            created_at: "2026-12-24T05:00:00Z",
            decisions: [
              {
                approver_id: BOB,
                approver: "Bob",
                decision: "approve",
                note: "Evidence reviewed.",
                decided_by_kind: "human",
                decided_at: "2026-12-24T06:00:00Z",
              },
            ],
          },
        ],
        next_cursor: null,
      };
    } else if (action === "positions.list") {
      output = seats;
    } else if (action === "positions.get") {
      const seat = seats.find((row) => row.id === input.id);
      output = seat ? { ...seat, delegations: [...delegations[seat.id ?? ""]] } : {};
    } else if (action === "positions.delegate") {
      const positionId = String(input.position_id);
      const created: DelegationRow = {
        id: DELEGATION_NEW,
        position_id: positionId,
        from_user_id: ALICE,
        to_user_id: String(input.to_user_id),
        authority_class: String(input.authority_class),
        starts_at: String(input.starts_at),
        ends_at: String(input.ends_at),
        created_at: "2026-12-25T00:00:00Z",
      };
      delegations[positionId] = [...(delegations[positionId] ?? []), created];
      output = created;
    } else if (action === "positions.revoke_delegation") {
      for (const rows of Object.values(delegations)) {
        const found = rows.find((row) => row.id === input.id);
        if (found) {
          found.revoked_at = "2026-12-25T01:00:00Z";
          output = found;
          break;
        }
      }
    }
    await route.fulfill({ json: { output } });
  });
  return {
    calls,
    failNext: (next) => {
      failure = next;
    },
  };
}

async function openWorkPackage(page: Page): Promise<void> {
  await page.goto("/#/floor/5/room/cellWP-101");
  await page.waitForFunction(() => {
    const game = (
      window as unknown as {
        __walkGame?: {
          platform?: () => ShellPlatform;
          ui?: () => Ui;
          state?: () => { sheetOpen: boolean };
        };
      }
    ).__walkGame;
    if (game === undefined || game.ui === undefined || game.state === undefined) return false;
    const platform = game.platform?.();
    return game.ui().frame > 10 && platform?.status === "signed-in" && game.state().sheetOpen;
  });
  await waitNode(page, "world.workstation");
  await clickNode(page, "world.workstation");
  await expect
    .poll(async () => page.url(), { timeout: t(30_000) })
    .toContain(`/dest/projects/${PROJECT}/wp/WP-101`);
  await waitNode(page, "wp.story");
}

test("the work-package gallery shows approval decisions with rationale and project seats", async ({
  page,
}) => {
  test.setTimeout(t(150_000));
  const fixture = await handoffFixture(page);
  await openWorkPackage(page);
  // The gallery names the nested project from the answer the real route gives (#4772).
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.project"] ?? "")
    .toBe("Project - Delivery");
  await waitNode(page, "wp.approval.0");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.approval.0"] ?? "")
    .toContain("cards.update");
  const ui = await snapshot(page);
  expect(ui.texts["wp.approval.0"]).toContain("pending");
  expect(ui.texts["wp.approval.0"]).toContain("1/1 approvals");
  expect(ui.texts["wp.approval.0"]).toContain("requested by Bob");
  expect(ui.texts["wp.approval.target.0"]).toContain("card:WP-101");
  expect(ui.texts["wp.decision.0.0"]).toContain("Bob");
  expect(ui.texts["wp.decision.0.0"]).toContain("approve");
  expect(ui.texts["wp.decision.0.0"]).toContain("human");
  expect(ui.texts["wp.decision.0.0"]).toContain("2026-12-24T06:00:00Z");
  expect(ui.texts["wp.decision.note.0.0"]).toContain("Evidence reviewed.");
  expect(ui.texts["wp.seat.0"]).toContain("Project manager");
  expect(ui.texts["wp.seat.0"]).toContain("held by a1000000");
  expect(ui.texts["wp.seat.1"]).toContain("Reviewer");
  expect(ui.texts["wp.seat.1"]).toContain("held by b2000000");
  expect(
    fixture.calls.some(
      (call) =>
        call.action === "approvals.list" &&
        call.input.card_id === "WP-101" &&
        call.input.limit === 50,
    ),
  ).toBe(true);
  expect(
    fixture.calls.some(
      (call) =>
        call.action === "positions.list" &&
        call.input.scope_kind === "project" &&
        call.input.scope_id === PROJECT &&
        call.input.status === "active",
    ),
  ).toBe(true);
});

test("a seat holder delegates and revokes authority, and a non-holder sees no write controls", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  const fixture = await handoffFixture(page);
  await openWorkPackage(page);
  await waitNode(page, "wp.seat.open.0");
  await clickVisible(page, "wp.seat.open.0");
  await waitNode(page, "wp.delegation.0");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.delegation.0"] ?? "")
    .toContain("approve");
  const opened = await snapshot(page);
  expect(opened.texts["wp.delegation.0"]).toContain("a1000000 → c3000000");
  expect(opened.texts["wp.delegation.0"]).toContain("2026-12-24T00:00:00Z to 2026-12-31T00:00:00Z");
  expect(opened.nodes["wp.delegate.send"]).toBeDefined();
  expect(opened.nodes["wp.delegation.revoke.0"]).toBeDefined();

  // Empty input is refused before any request leaves the client.
  await clickVisible(page, "wp.delegate.send");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.handoff.outcome"])
    .toBe("Enter the delegate user id.");
  expect(fixture.calls.some((call) => call.action === "positions.delegate")).toBe(false);

  // A server refusal is shown verbatim, field errors included.
  fixture.failNext({
    action: "positions.delegate",
    status: 422,
    body: {
      type: "action-invalid-input",
      title: "Unprocessable Entity",
      status: 422,
      detail: "the input does not match the action schema",
      request_id: "r1",
      instance: "/api/actions/positions.delegate/invocations",
      errors: [{ field: "to_user_id", code: "invalid_value", detail: "not a user in this tenant" }],
    },
  });
  await typeVisible(page, "wp.delegate.to", CAROL);
  await typeVisible(page, "wp.delegate.class", "approve");
  await typeVisible(page, "wp.delegate.starts", "2026-12-25T00:00:00Z");
  await typeVisible(page, "wp.delegate.ends", "2026-12-31T00:00:00Z");
  await clickVisible(page, "wp.delegate.send");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.handoff.outcome"] ?? "")
    .toContain("to_user_id: not a user in this tenant");

  // The submitted draft survives the refusal; retrying sends the delegation.
  await clickVisible(page, "wp.delegate.send");
  await expect
    .poll(async () => {
      const call = fixture.calls.find(
        (item) => item.action === "positions.delegate" && item.input.authority_class === "approve",
      );
      return call?.input.to_user_id;
    })
    .toBe(CAROL);
  const delegated = fixture.calls.find(
    (call) => call.action === "positions.delegate" && call.input.authority_class === "approve",
  );
  expect(delegated?.input.position_id).toBe(SEAT_PM);
  expect(delegated?.input.starts_at).toBe("2026-12-25T00:00:00Z");
  expect(delegated?.input.ends_at).toBe("2026-12-31T00:00:00Z");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.handoff.outcome"])
    .toBe("Delegation recorded.");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.delegation.1"] ?? "")
    .toContain("2026-12-25T00:00:00Z");

  // Revoke the original delegation; the refreshed list marks it revoked.
  await clickVisible(page, "wp.delegation.revoke.0");
  await expect
    .poll(async () => {
      const call = fixture.calls.find((item) => item.action === "positions.revoke_delegation");
      return call?.input.id;
    })
    .toBe(DELEGATION_PM);
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.handoff.outcome"])
    .toBe("Delegation revoked.");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.delegation.0"] ?? "")
    .toContain("revoked");

  // A non-holder (Alice viewing Bob's seat) gets the delegation lines only: no write controls.
  await clickVisible(page, "wp.seat.open.1");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.seat.detail"] ?? "")
    .toContain("Reviewer");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.delegation.0"] ?? "")
    .toContain("review");
  const nonHolder = await snapshot(page);
  expect(nonHolder.texts["wp.delegate.not_holder"]).toContain("Only the seat's holder");
  expect(nonHolder.nodes["wp.delegate.send"]).toBeUndefined();
  expect(nonHolder.nodes["wp.delegation.revoke.0"]).toBeUndefined();
});
