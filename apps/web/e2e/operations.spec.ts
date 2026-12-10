import { expect, test, type APIRequestContext, type Page } from "./fixture";

import {
  answerWaiverPrompt,
  createBoardCard,
  FIXTURE_EVIDENCE_WAIVER,
  invoke,
  isDevAuth,
} from "./helpers";

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice; bob is the empty tenant. */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

// T18-4 (#565) P3.1 — Operations. A destructive write without an approved gate must change
// nothing: the console asks the tenant's policy, requests a gate naming the exact target, and
// stops. The test sets the policy it is asserting (required / self-approval forbidden), drives
// the screen, and reads the gate list through the API — the refusal is the engine's, not the UI's.

type Gate = {
  id: string;
  gate: string;
  status: string;
  target?: string;
  evidence?: { kind: string; id: string }[];
};

async function setPolicy(
  request: APIRequestContext,
  action: string,
  approval: "required" | "waived",
  selfApproval: "forbidden" | "allowed",
): Promise<void> {
  await invoke(request, "approval_policies.set", {
    action,
    approval,
    self_approval: selfApproval,
  });
}

async function pendingGates(request: APIRequestContext): Promise<Gate[]> {
  const page = await invoke<{ items: Gate[] }>(request, "approvals.list", {
    status: "pending",
    limit: 50,
  });
  return page.items;
}

function notice(page: Page) {
  return page.getByTestId("operations-notice");
}

test("a destructive write needs the approvals", async ({ page, request }) => {
  await setPolicy(request, "ops.flag_flip", "required", "forbidden");
  // SPEC_V2 §5.4: a destructive gate refuses to open with no typed evidence. This fixture's
  // subject is the gate, not a document, so the console's bridge records the explicit waiver
  // reason and the gate opens — the write is still blocked behind it.
  answerWaiverPrompt(page, [FIXTURE_EVIDENCE_WAIVER]);
  const before = (await pendingGates(request)).filter((gate) => gate.gate === "ops.flag_flip");

  await page.goto("/operations");
  await expect(page.getByRole("heading", { name: "Operations" })).toBeVisible();
  await page.getByRole("tab", { name: "Flag changes" }).click();

  await page.getByLabel("Namespace").fill("conveyor");
  await page.getByLabel("Deployment").fill("conveyor");
  await page.getByLabel("Flag (environment variable)").fill("E2E_FLAG");
  await page.getByLabel("Value", { exact: true }).fill("true");
  await page.getByRole("button", { name: "Flip the flag" }).click();

  // The request is refused at the gate: the person is told what is waiting and that nothing
  // was written; the success sentence never appears.
  await expect(notice(page)).toContainText("Blocked: a gate");
  await expect(notice(page)).toContainText("Nothing was written.");
  await expect(notice(page)).not.toContainText("The flag was flipped");

  // The gate exists, names the flag action and its target — the write is waiting, not done.
  const after = (await pendingGates(request)).filter((gate) => gate.gate === "ops.flag_flip");
  expect(after.length).toBeGreaterThan(before.length);
  const opened = after.find((gate) => !before.some((old) => old.id === gate.id));
  expect(opened, "the attempt opened exactly one new gate").toBeTruthy();
  expect(opened!.target ?? "").toContain("E2E_FLAG=true");
});

// #572 — the operator attaches the gate's typed evidence in the destructive flow, the gate
// records what it resolved, and the approver reads it on the row. The evidence is the record the
// gate protects, not a free-text paraphrase.
test("a destructive gate records the evidence the operator attached", async ({ page, request }) => {
  await setPolicy(request, "ops.flag_flip", "required", "forbidden");

  // One approved governed asset, unique enough to search and rank first.
  const title = `Console evidence ${Date.now()}`;
  const asset = await invoke<{ id: string }>(request, "requirements.create", { title });
  await invoke(request, "requirements.transition", { id: asset.id, to: "in_review" });
  await invoke(request, "requirements.transition", { id: asset.id, to: "approved" });

  await page.goto("/operations");
  await expect(page.getByRole("heading", { name: "Operations" })).toBeVisible();
  await page.getByRole("tab", { name: "Flag changes" }).click();

  await page.getByLabel("Namespace").fill("conveyor");
  await page.getByLabel("Deployment").fill("conveyor");
  await page.getByLabel("Flag (environment variable)").fill("E2E_EVIDENCE");
  await page.getByLabel("Value", { exact: true }).fill("true");

  await page.getByLabel("Evidence search").fill(title);
  await page.getByRole("button", { name: "Find approved assets" }).click();
  const hit = page.getByTestId("evidence-hits").locator("li", { hasText: title });
  await expect(hit).toBeVisible();
  await hit.getByRole("button", { name: "Attach" }).click();
  await expect(page.getByTestId("evidence-attached")).toContainText(asset.id);

  const before = (await pendingGates(request)).filter((gate) => gate.gate === "ops.flag_flip");
  await page.getByRole("button", { name: "Flip the flag" }).click();
  await expect(notice(page)).toContainText("Blocked: a gate");

  // The gate carries the evidence the operator attached, resolved by the action.
  const after = (await pendingGates(request)).filter((gate) => gate.gate === "ops.flag_flip");
  const opened = after.find((gate) => !before.some((old) => old.id === gate.id));
  expect(opened, "the attempt opened exactly one new gate").toBeTruthy();
  expect(opened!.evidence).toEqual([{ kind: "governed_asset", id: asset.id }]);

  // The approver reads it on the row, beside the target.
  await page.goto("/approvals");
  const row = page.locator(`[data-approval="${opened!.id}"]`);
  await expect(row).toBeVisible();
  await expect(row.getByTestId("approval-evidence")).toContainText(asset.id);
});

test("the operations screen has no horizontal page scroll at 1280 and 390", async ({ page }) => {
  await page.goto("/operations");
  await expect(page.getByRole("heading", { name: "Operations" })).toBeVisible();
  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 900 });
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, `width ${width}`).toBeLessThanOrEqual(0);
  }
});

// #1258 P4.1 — the operations tab hydrates the cord's state from the engine: a tenant cord
// with no row reads back the released default, and a local scope names itself and its state.
// The walk's cord is U7; this spec covers the web client.
test("the Andon tab reads the scoped cord's state and history", async ({ page, request }) => {
  const programmes = await invoke<{ items: { id: string }[] }>(request, "programmes.list", {
    limit: 1,
  });
  test.skip(programmes.items.length === 0, "the dev seed carries no programme");
  const programme = programmes.items[0];
  await page.goto("/operations");
  await page.getByRole("tab", { name: "Andon" }).click();
  const andon = page.getByTestId("operations-andon");
  await expect(andon.getByTestId("andon-scope")).toContainText("tenant (whole tenant)");
  try {
    await andon.getByLabel("Andon scope").selectOption("programme");
    await andon.getByLabel("Andon scope id").fill(programme.id);
    await andon.getByLabel("Reason").fill("e2e scoped cord");
    await andon.getByRole("button", { name: "Pull the cord" }).click();
    await expect(andon.getByTestId("andon-scope")).toContainText(`programme ${programme.id}`);
    await expect(andon.getByTestId("andon-state")).toContainText("engaged");
    await expect(andon.getByTestId("andon-history")).toContainText("andon.engaged");
    await andon.getByRole("button", { name: "Release the cord" }).click();
    await expect(andon.getByTestId("andon-state")).toContainText("released");
    await expect(andon.getByTestId("andon-history")).toContainText("andon.released");
  } finally {
    await invoke(request, "andon.release", {
      scope_kind: "programme",
      scope_id: programme.id,
    }).catch(() => undefined);
  }
});

// The cluster read is a broker-dispatched toolkit operation (#958): a direct call is refused
// 403 `internal_action` before any handler, and that server sentence is shown unchanged in the
// panel's problem state — that is Operations' error path, and the error is the server's, not a
// client guess.
test("(refusal) a refused cluster read shows the server's own problem panel", async ({ page }) => {
  await page.goto("/operations");
  await page.getByRole("tab", { name: "Cluster & host" }).click();
  const cluster = page.getByTestId("operations-cluster");
  await cluster.getByLabel("Namespace").fill("conveyor");
  await cluster.getByRole("button", { name: "Read pods" }).click();
  const panel = cluster.locator("div.panel.problem[role=alert]");
  await expect(panel).toBeVisible();
  // The server's own sentence, not a loose keyword: a 403 renders as `not permitted: <detail>
  // [internal_action]`, and the detail is the refusal's own.
  await expect(panel).toContainText(
    "not permitted: ops.pods is a cluster operation dispatched through tools.call",
  );
});

// #1388 (U9) P3.1/P3.3 — the incident desk: the tenant queue lists across boards, the
// published runbook set reads, the filters run inside the action, and a tenant whose role has
// no `ops:read`/`processes:read` names the missing read instead of inventing a queue.
test("(happy) the incident queue and the runbook set render", async ({ page, request }) => {
  // The dev seed carries only the light card types; import the shipped catalogue once so the
  // `incident` type exists (idempotent, and only when it is actually missing). Card types are
  // their own table, read by `card_types.list` — not a `catalogues.*` kind.
  const types = await invoke<{ items: { code: string }[] }>(request, "card_types.list", {
    include_inactive: true,
  });
  if (!types.items.some((row) => row.code === "incident")) {
    await invoke(request, "catalogues.import", {});
  }

  const title = `Incident desk ${Date.now()}`;
  const board = await createBoardCard(request, title);
  await invoke(request, "ops.incident", {
    board_id: board.boardId,
    list_id: board.active.id,
    service: title,
    severity: "sev2",
  });

  const runbookKey = `runbook.e2e.${Date.now()}`;
  const procedure = await invoke<{ id: string }>(request, "procedures.create", {
    key: runbookKey,
    title: `Runbook ${title}`,
    acceptance_criteria: ["the result is non-empty"],
    inspection: { kind: "checker", rule: "non_empty" },
    outputs: ["result"],
  });
  await invoke(request, "procedures.publish", { procedure_id: procedure.id });
  await invoke(request, "runbooks.mark", { procedure_id: procedure.id, runbook: true });

  await page.goto("/operations");
  const queue = page.getByTestId("operations-incident-queue");
  await expect(queue.getByTestId("incident-queue-table")).toContainText(title);
  await expect(queue.getByTestId("incident-queue-table")).toContainText("sev2");
  const runbooks = page.getByTestId("operations-runbooks");
  await expect(runbooks.getByTestId("runbook-table")).toContainText(runbookKey);

  // The filter is the action's own: a severity that matches nothing renders the empty
  // sentence, not a blank table.
  await queue.getByLabel("Incident severity filter").selectOption("sev4");
  await expect(
    queue.getByText("No incident matches this filter: the tenant's boards carry none."),
  ).toBeVisible();
});

// The queue's own failure is a panel, not a blank screen, and it never takes its siblings with
// it: the server's problem is rendered beside the healthy reads.
test("(error) a failed queue read shows its own panel", async ({ page }) => {
  await page.route("**/api/actions/incidents.list/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Internal Server Error",
        status: 500,
        detail: "the incident queue failed",
      }),
    }),
  );
  await page.goto("/operations");
  const queue = page.getByTestId("operations-incident-queue");
  await expect(queue.getByTestId("incident-queue-error")).toContainText(
    "the incident queue failed",
  );
  await expect(page.getByTestId("operations-runbooks")).toBeVisible();
});

test("without ops:read the queue and the runbooks name the missing read", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter(
      (entry: { name: string }) =>
        !["incidents.list", "runbooks.list"].includes(entry.name),
    );
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/operations");
  await expect(page.getByTestId("incident-queue-gate")).toContainText(
    "incidents.list is not in this role's manifest",
  );
  await expect(page.getByTestId("runbooks-gate")).toContainText(
    "runbooks.list is not in this role's manifest",
  );
});

// #1444 P3.1 — the three engine reads beside the cluster panel: the host's metrics (load,
// memory, disk), the dependency tier's health and the whole stack. Every value on screen is the
// action's own output, so each panel is asserted against the stubbed action result.
// @verify=OPSM.P3.1
test("the host metrics, the dependency health and the stack render", async ({ page }) => {
  await page.route("**/api/actions/ops.host_metrics/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          host: "example",
          mechanism: "ssh",
          cpu: { load_1: 0.75, load_5: 0.5, load_15: 0.25, cores: 8 },
          memory: { total_bytes: 17179869184, used_bytes: 8589934592 },
          disk: {
            mount: "/",
            total_bytes: 107374182400,
            used_bytes: 53687091200,
            available_bytes: 53687091200,
          },
          captured_at_unix_ms: 1796601600000,
        },
      }),
    }),
  );
  await page.route("**/api/actions/ops.dependency_health/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          tier: "platform",
          checked_at: "2026-12-07T00:00:00Z",
          dependencies: [
            {
              key: "estate-up",
              kind: "http",
              status: "up",
              checked_at: "2026-12-07T00:00:00Z",
            },
            {
              key: "estate-down",
              kind: "http",
              status: "down",
              checked_at: "2026-12-07T00:00:00Z",
              reason: "answered HTTP 503",
            },
          ],
        },
      }),
    }),
  );
  await page.route("**/api/actions/ops.stack/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          tier: "platform",
          checked_at: "2026-12-07T00:00:00Z",
          app: { name: "conveyor", version: "0.1.0", status: "up" },
          pods: {
            state: "withheld",
            reason:
              "no cluster credential in this process; ops.pods is dispatched through tools.call under a run's binding (#958)",
          },
          dependencies: {
            tier: "platform",
            checked_at: "2026-12-07T00:00:00Z",
            dependencies: [
              {
                key: "estate-up",
                kind: "http",
                status: "up",
                checked_at: "2026-12-07T00:00:00Z",
              },
            ],
          },
        },
      }),
    }),
  );

  await page.goto("/operations");
  await page.getByRole("tab", { name: "Cluster & host" }).click();
  await page.getByLabel("Host").fill("example");

  await page.getByRole("button", { name: "Read the metrics" }).click();
  const metrics = page.getByTestId("operations-host-metrics");
  await expect(metrics).toContainText("0.75");
  await expect(metrics).toContainText(/Cores\s*8/);

  await page.getByRole("button", { name: "Read the dependencies" }).click();
  const dependencies = page.getByTestId("operations-dependencies");
  await expect(dependencies).toContainText("estate-up");
  await expect(dependencies).toContainText("estate-down");
  await expect(dependencies).toContainText("answered HTTP 503");

  await page.getByRole("button", { name: "Read the whole stack" }).click();
  const stack = page.getByTestId("operations-stack");
  await expect(stack).toContainText("conveyor");
  await expect(stack).toContainText("0.1.0");
  await expect(stack).toContainText("withheld");
  await expect(stack).toContainText("no cluster credential in this process");
});

// #1444 P3.3 — a role whose manifest omits the three ops reads must be told which action is
// missing, from the manifest itself, instead of an empty panel or a client-side guess.
// @verify=OPSM.P3.3
test("without the three ops reads the sections name the missing action", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter(
      (entry: { name: string }) =>
        !["ops.host_metrics", "ops.dependency_health", "ops.stack"].includes(entry.name),
    );
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/operations");
  await page.getByRole("tab", { name: "Cluster & host" }).click();
  await expect(
    page.getByText(/ops\.host_metrics is not in this role's manifest/),
  ).toBeVisible();
  await expect(
    page.getByText(/ops\.dependency_health is not in this role's manifest/),
  ).toBeVisible();
  await expect(page.getByText(/ops\.stack is not in this role's manifest/)).toBeVisible();
});

// #2115 UI.5 — the empty state beside the happy, error and refusal cases.
test("(empty) an empty tenant says the incident queue is empty, never a fixture", async ({
  page,
}) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; bob is a dev seed");
  await as(page, "bob");
  await page.goto("/operations");
  await expect(
    page.getByText("No incident matches this filter: the tenant's boards carry none."),
  ).toBeVisible();
});
