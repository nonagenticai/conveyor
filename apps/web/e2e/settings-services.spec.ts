import type { Route } from "@playwright/test";

import { expect, test, type Page } from "./fixture";

// Screen — tenant services (conveyor#3209 P3; contract docs/contracts/tenant-services/v1).
//
// Every canonical service is BYO. The screen groups the catalogue into LLM tiers, Decision
// model, Models and Data plane (strata last), renders the catalogue formats/providers/closed
// settings, and keeps the token write-only: reads expose only `token_present`, the token input
// starts blank, a blank save preserves the stored token and Clear token sends
// `clear_token: true`. The `service_endpoint.*` actions are route doubles carrying an in-memory
// contract-shaped store, so the spec never depends on a live provider or the backend slice's
// deployment state; the app shell and credentials are the suite's existing fixtures.

type ServiceSource = "tenant" | "standard_dependency" | "unconfigured";

type ServiceView = {
  service: string;
  source: ServiceSource;
  destination_url: string | null;
  provider: string | null;
  api_format: string | null;
  model: string | null;
  token_present: boolean;
  settings: Record<string, unknown>;
};

type ProbePayload = {
  state: string;
  http_status: number | null;
  status_class: string | null;
  latency_ms: number | null;
  detail: string | null;
};

type RecordedCall = { action: string; input: Record<string, unknown> };

const CATALOGUE_KEYS = [
  "llm_small",
  "llm_medium",
  "llm_large",
  "decision_model",
  "embedding",
  "reranker",
  "vlm",
  "ocr",
  "asr",
  "tts",
  "image_gen",
  "video_gen",
  "unlimited_svg",
  "jeveration",
  "docling",
  "media_discovery",
  "strata_rag",
  "strata_ingest",
] as const;

const GROUPS: { title: string; services: string[] }[] = [
  { title: "LLM tiers", services: ["llm_small", "llm_medium", "llm_large"] },
  { title: "Decision model", services: ["decision_model"] },
  {
    title: "Models",
    services: [
      "embedding",
      "reranker",
      "vlm",
      "ocr",
      "asr",
      "tts",
      "image_gen",
      "video_gen",
      "unlimited_svg",
      "jeveration",
      "docling",
      "media_discovery",
    ],
  },
  { title: "Data plane", services: ["strata_rag", "strata_ingest"] },
];

const PROBE_RESPONSES: Record<string, ProbePayload> = {
  reachable: {
    state: "reachable",
    http_status: 200,
    status_class: "2xx",
    latency_ms: 42,
    detail: null,
  },
  unauthorized: {
    state: "unauthorized",
    http_status: 401,
    status_class: "4xx",
    latency_ms: 12,
    detail: null,
  },
  unexpected_status: {
    state: "unexpected_status",
    http_status: 307,
    status_class: "3xx",
    latency_ms: 8,
    detail: "redirects are not followed",
  },
  unreachable: {
    state: "unreachable",
    http_status: null,
    status_class: null,
    latency_ms: null,
    detail: "connect failed after destination-policy admission",
  },
  destination_not_allowed: {
    state: "destination_not_allowed",
    http_status: null,
    status_class: null,
    latency_ms: null,
    detail: "destination refused by policy",
  },
  unconfigured: {
    state: "unconfigured",
    http_status: null,
    status_class: null,
    latency_ms: null,
    detail: "no tenant row is registered",
  },
};

const PROBE_DEFINITIONS: Record<string, string> = {
  reachable: "HTTP 2xx",
  unauthorized: "HTTP 401 or 403",
  unexpected_status: "any other HTTP status, including 3xx; redirects are never followed",
  unreachable: "DNS, connect, TLS or timeout failure after destination-policy admission",
  destination_not_allowed: "destination-policy.json refused the URL or a resolved address",
  unconfigured: "no tenant row for a model service; no request is made",
};

/** The contract's ServiceView rows, one per canonical service, in catalogue order. */
function baseRows(overrides: Record<string, Partial<ServiceView>> = {}): ServiceView[] {
  return CATALOGUE_KEYS.map((service) => {
    const source: ServiceSource = service.startsWith("strata_")
      ? "standard_dependency"
      : "unconfigured";
    return {
      service,
      source,
      destination_url: null,
      provider: null,
      api_format: null,
      model: null,
      token_present: false,
      settings: {},
      ...overrides[service],
    };
  });
}

/** A row locator for one service key. */
function row(page: Page, service: string) {
  return page.locator(`[data-testid="service-row"][data-service="${service}"]`);
}

/**
 * Install the in-memory `service_endpoint.*` route doubles. Every request and response body is
 * captured so the spec can assert the contract input shape and that no response carries a
 * token. The store only ever holds `token_present`, never the secret value.
 */
async function installServicesMock(page: Page, initial: ServiceView[]) {
  const rows = initial.map((entry) => ({ ...entry, settings: { ...entry.settings } }));
  const calls: RecordedCall[] = [];
  const responses: string[] = [];
  let probeState = "reachable";

  const respond = async (route: Route, output: unknown) => {
    const body = JSON.stringify({ output });
    responses.push(body);
    await route.fulfill({ status: 200, contentType: "application/json", body });
  };

  await page.route(
    /\/api\/actions\/service_endpoint\.(list|get|set|delete|test)\/invocations$/,
    async (route) => {
      const url = new URL(route.request().url());
      const action = url.pathname.split("/")[3].replace("service_endpoint.", "");
      const payload = (route.request().postDataJSON() ?? {}) as {
        input?: Record<string, unknown>;
      };
      const input = payload.input ?? {};
      calls.push({ action, input });

      if (action === "list") {
        await respond(route, { services: rows });
        return;
      }
      if (action === "get") {
        const found = rows.find((entry) => entry.service === input.service) ?? null;
        await respond(route, found);
        return;
      }
      if (action === "set") {
        const service = String(input.service);
        let found = rows.find((entry) => entry.service === service);
        if (!found) {
          found = baseRows().find((entry) => entry.service === service);
          if (found) rows.push(found);
        }
        if (!found) {
          await route.fulfill({
            status: 422,
            contentType: "application/json",
            body: JSON.stringify({
              type: "unknown_service",
              title: "invalid input",
              status: 422,
              detail: `${service} is not a canonical service`,
            }),
          });
          return;
        }
        const clearToken = input.clear_token === true;
        const token = typeof input.token === "string" ? input.token : "";
        if (clearToken && token.trim() !== "") {
          await route.fulfill({
            status: 422,
            contentType: "application/json",
            body: JSON.stringify({
              type: "clear_token_conflict",
              title: "invalid input",
              status: 422,
              detail: "clear_token cannot be combined with a non-blank token",
            }),
          });
          return;
        }
        found.source = "tenant";
        if (typeof input.destination_url === "string") {
          found.destination_url = input.destination_url;
        }
        if (typeof input.provider === "string") found.provider = input.provider;
        if (typeof input.api_format === "string") found.api_format = input.api_format;
        if (typeof input.model === "string") found.model = input.model;
        if (input.settings && typeof input.settings === "object") {
          found.settings = input.settings as Record<string, unknown>;
        }
        if (clearToken) found.token_present = false;
        else if (token.trim() !== "") found.token_present = true;
        await respond(route, { ...found });
        return;
      }
      if (action === "delete") {
        const service = String(input.service);
        const found = rows.find((entry) => entry.service === service);
        if (found) {
          found.source = service.startsWith("strata_") ? "standard_dependency" : "unconfigured";
          found.destination_url = null;
          found.provider = null;
          found.api_format = null;
          found.model = null;
          found.token_present = false;
          found.settings = {};
        }
        await respond(route, found ? { ...found } : null);
        return;
      }
      if (action === "test") {
        const service = String(input.service);
        const found = rows.find((entry) => entry.service === service);
        const probe = PROBE_RESPONSES[probeState];
        const draftKeys = Object.keys(input).filter((key) => key !== "service");
        await respond(route, {
          service,
          source:
            probe.state === "unconfigured"
              ? "unconfigured"
              : draftKeys.length > 0
                ? "draft"
                : (found?.source ?? "unconfigured"),
          destination_url:
            typeof input.destination_url === "string"
              ? input.destination_url
              : (found?.destination_url ?? null),
          state: probe.state,
          http_status: probe.http_status,
          status_class: probe.status_class,
          latency_ms: probe.latency_ms,
          detail: probe.detail,
        });
        return;
      }
      await route.fulfill({
        status: 404,
        contentType: "application/json",
        body: JSON.stringify({ detail: `unmocked service_endpoint action ${action}` }),
      });
    },
  );

  return {
    calls,
    responses,
    rows: () => rows,
    setProbe: (state: string) => {
      probeState = state;
    },
  };
}

// @verify=TSVC.P3.1 @verify=services-page-saves-and-tests — an administrator saves and tests a
// service without exposing its token: the row shows its source and probe state, the write body
// is the contract shape, a blank token save preserves the stored token, and no response nor
// rendered text carries the secret.
test("@verify=TSVC.P3.1 @verify=services-page-saves-and-tests services-page-saves-and-tests saves and tests a service without exposing its token", async ({
  page,
}) => {
  const SECRET = "e2e-write-only-secret-must-never-render";
  const DRAFT_SECRET = "e2e-draft-secret-must-never-render";
  const mock = await installServicesMock(page, baseRows());

  await page.goto("/settings/services");
  await expect(page.getByRole("heading", { name: "Services", exact: true })).toBeVisible();
  await expect(page.getByTestId("service-row")).toHaveCount(18);

  const llm = row(page, "llm_small");
  await expect(llm).toHaveAttribute("data-source", "unconfigured");
  await expect(llm.getByTestId("source-badge")).toHaveText("unconfigured");
  await expect(llm.getByTestId("token")).toHaveValue("");
  await expect(llm.getByTestId("token-status")).toHaveText("no token present");

  await llm.getByTestId("destination").fill("https://provider.example/v1");
  await llm.getByTestId("provider").fill("acme");
  await llm.getByTestId("format").selectOption("openai_chat");
  await llm.getByTestId("model").fill("model-name");
  await llm.getByTestId("token").fill(SECRET);
  await llm.getByTestId("save").click();

  await expect(llm).toHaveAttribute("data-source", "tenant");
  await expect(llm.getByTestId("source-badge")).toHaveText("tenant");
  await expect(llm.getByTestId("token-status")).toHaveText("token present");
  // The stored token is never loaded into the field or rendered anywhere.
  await expect(llm.getByTestId("token")).toHaveValue("");
  await expect(llm.getByTestId("token")).toHaveAttribute("placeholder", /token present/);
  await expect(llm).not.toContainText(SECRET);
  await expect(page.getByText(SECRET, { exact: true })).toHaveCount(0);

  const saves = mock.calls.filter((call) => call.action === "set");
  expect(saves).toHaveLength(1);
  expect(saves[0].input).toEqual({
    service: "llm_small",
    destination_url: "https://provider.example/v1",
    provider: "acme",
    api_format: "openai_chat",
    model: "model-name",
    token: SECRET,
  });

  // A blank token save omits `token`, preserving the stored one; the new model lands.
  await llm.getByTestId("model").fill("model-name-2");
  await llm.getByTestId("token").fill("");
  await llm.getByTestId("save").click();
  await expect.poll(() => mock.calls.filter((call) => call.action === "set").length).toBe(2);
  const secondSave = mock.calls.filter((call) => call.action === "set")[1].input;
  expect(secondSave).toEqual({
    service: "llm_small",
    destination_url: "https://provider.example/v1",
    provider: "acme",
    api_format: "openai_chat",
    model: "model-name-2",
  });
  expect(secondSave).not.toHaveProperty("token");
  await expect(llm.getByTestId("token-status")).toHaveText("token present");
  await expect(llm).toHaveAttribute("data-source", "tenant");

  // Test sends the draft form without a token (the stored token is used server-side) and shows
  // the contract's typed probe state and definition.
  await llm.getByTestId("probe").click();
  const probe = llm.getByTestId("probe-result");
  await expect(probe).toBeVisible();
  await expect(probe).toHaveAttribute("data-state", "reachable");
  await expect(probe).toContainText("reachable");
  await expect(probe).toContainText("HTTP 200");
  await expect(probe).toContainText("42 ms");
  await expect(probe).toContainText(PROBE_DEFINITIONS.reachable);
  const firstTest = mock.calls.filter((call) => call.action === "test")[0].input;
  expect(firstTest).toEqual({
    service: "llm_small",
    destination_url: "https://provider.example/v1",
    provider: "acme",
    api_format: "openai_chat",
    model: "model-name-2",
  });
  expect(firstTest).not.toHaveProperty("token");

  // A draft token travels only in the test request and is never persisted or echoed.
  await llm.getByTestId("token").fill(DRAFT_SECRET);
  await llm.getByTestId("probe").click();
  await expect.poll(() => mock.calls.filter((call) => call.action === "test").length).toBe(2);
  const draftTest = mock.calls.filter((call) => call.action === "test")[1].input;
  expect(draftTest.token).toBe(DRAFT_SECRET);
  await expect(llm).not.toContainText(DRAFT_SECRET);
  await expect(page.getByText(DRAFT_SECRET, { exact: true })).toHaveCount(0);
  await expect(llm.getByTestId("token-status")).toHaveText("token present");

  // No response body (list, set or probe) ever carried either secret; the flat ServiceView has
  // no token field at all.
  expect(mock.responses.some((body) => body.includes(SECRET))).toBe(false);
  expect(mock.responses.some((body) => body.includes(DRAFT_SECRET))).toBe(false);
  expect(mock.responses.some((body) => body.includes('"token"'))).toBe(false);
});

// @verify=TSVC.P3.1 — the four contract groups, catalogue order, provider/format selects, closed
// settings, decision defaults and the strata optional override/standard dependency.
test("@verify=TSVC.P3.1 the services page renders the four contract groups and the catalogue controls", async ({
  page,
}) => {
  const rows = baseRows({
    llm_medium: {
      source: "tenant",
      destination_url: "https://llm.example/v1",
      provider: "acme",
      api_format: "anthropic_messages",
      model: "claude-model",
      token_present: true,
    },
    video_gen: {
      source: "tenant",
      destination_url: "https://video.example/v1",
      provider: "runway",
      api_format: "/v1/videos",
      model: "gen-3",
      token_present: true,
    },
  });
  await installServicesMock(page, rows);

  await page.goto("/settings/services");
  await expect(page.getByRole("heading", { name: "Services", exact: true })).toBeVisible();

  const groups = page.getByTestId("service-group");
  await expect(groups).toHaveCount(GROUPS.length);
  for (const [index, group] of GROUPS.entries()) {
    await expect(groups.nth(index).locator("h2")).toHaveText(group.title);
    const services = await groups
      .nth(index)
      .getByTestId("service-row")
      .evaluateAll((nodes) => nodes.map((node) => node.getAttribute("data-service")));
    expect(services).toEqual(group.services);
  }

  // BYO: no platform-default wording or fallback for model rows.
  await expect(page.locator("body")).not.toContainText(/platform default/i);

  const medium = row(page, "llm_medium");
  await expect(medium).toHaveAttribute("data-source", "tenant");
  await expect(medium.getByTestId("destination")).toHaveValue("https://llm.example/v1");
  await expect(medium.getByTestId("provider")).toHaveValue("acme");
  await expect(medium.getByTestId("format")).toHaveValue("anthropic_messages");
  await expect(medium.getByTestId("model")).toHaveValue("claude-model");
  await expect(medium.getByTestId("token")).toHaveValue("");
  await expect(medium.getByTestId("token")).toHaveAttribute("placeholder", /token present/);
  // LLM format select comes from the catalogue and offers every tier format.
  await expect(
    medium.getByTestId("format").locator("option"),
  ).toHaveText(["openai_chat", "inference_router", "anthropic_messages", "google_generate_content"]);

  const decision = row(page, "decision_model");
  await expect(decision.getByTestId("format")).toHaveValue("systemone_jev");
  await expect(decision.getByTestId("model")).toHaveValue("jev-latest");
  await expect(decision.getByTestId("format").locator("option")).toHaveText([
    "openai_chat",
    "inference_router",
    "anthropic_messages",
    "google_generate_content",
    "systemone_jev",
  ]);

  // video_gen's provider is the closed catalogue select, not a free-text field.
  const video = row(page, "video_gen");
  const provider = video.getByTestId("provider");
  await expect(provider).toHaveJSProperty("tagName", "SELECT");
  await expect(provider).toHaveValue("runway");
  await expect(provider.locator("option")).toHaveText([
    "Choose provider",
    "kling",
    "runway",
    "veo",
    "sora",
    "seedance",
  ]);

  // Closed settings render only the catalogue schema properties.
  await expect(row(page, "embedding").getByTestId("setting-dimensions")).toBeVisible();
  await expect(row(page, "tts").getByTestId("setting-voice")).toBeVisible();
  await expect(row(page, "tts").getByTestId("setting-language")).toBeVisible();
  await expect(row(page, "tts").getByTestId("setting-dimensions")).toHaveCount(0);
  await expect(row(page, "tts").getByTestId("provider")).toHaveCount(0);
  await expect(row(page, "unlimited_svg").getByTestId("model")).toHaveCount(0);

  // Strata rows show the standard dependency when no override exists and offer an optional
  // base/token override; model rows carry no standard-dependency note.
  for (const service of ["strata_rag", "strata_ingest"]) {
    const strata = row(page, service);
    await expect(strata).toHaveAttribute("data-source", "standard_dependency");
    await expect(strata.getByTestId("source-badge")).toHaveText("standard_dependency");
    await expect(strata.getByTestId("standard-dependency-note")).toContainText(
      "Standard dependency",
    );
    await expect(strata.getByTestId("destination")).toHaveValue("");
    await expect(strata.getByLabel("Destination URL (optional override)")).toBeVisible();
  }
  await expect(row(page, "llm_small").getByTestId("standard-dependency-note")).toHaveCount(0);
});

// @verify=TSVC.P3.1 — every contract probe state renders with its definition; Clear token sends
// clear_token without a token, and Clear deletes the registration / restores standard_dependency.
test("@verify=TSVC.P3.1 the services page shows every probe state and clears tokens and registrations", async ({
  page,
}) => {
  const SECRET = "e2e-clear-secret-must-never-render";
  const mock = await installServicesMock(page, baseRows());

  await page.goto("/settings/services");
  await expect(page.getByRole("heading", { name: "Services", exact: true })).toBeVisible();

  const tts = row(page, "tts");
  await tts.getByTestId("destination").fill("https://tts.example/v1");
  await tts.getByTestId("setting-voice").fill("alloy");
  await tts.getByTestId("setting-language").fill("en");
  await tts.getByTestId("model").fill("tts-1");
  await tts.getByTestId("token").fill(SECRET);
  await tts.getByTestId("save").click();
  await expect(tts).toHaveAttribute("data-source", "tenant");
  await expect(tts.getByTestId("token-status")).toHaveText("token present");
  await expect(tts.getByTestId("clear-token")).toBeVisible();

  for (const state of Object.keys(PROBE_RESPONSES)) {
    mock.setProbe(state);
    await tts.getByTestId("probe").click();
    const probe = tts.getByTestId("probe-result");
    await expect(probe).toHaveAttribute("data-state", state);
    await expect(probe).toContainText(state);
    await expect(probe).toContainText(PROBE_DEFINITIONS[state]);
  }

  await tts.getByTestId("clear-token").click();
  await expect.poll(() => mock.calls.filter((call) => call.action === "set").length).toBe(2);
  const clearTokenCall = mock.calls.filter((call) => call.action === "set")[1].input;
  expect(clearTokenCall).toMatchObject({
    service: "tts",
    destination_url: "https://tts.example/v1",
    api_format: "/api/tts/synthesize",
    model: "tts-1",
    clear_token: true,
  });
  expect(clearTokenCall).not.toHaveProperty("token");
  await expect(tts.getByTestId("token-status")).toHaveText("no token present");
  await expect(tts).toHaveAttribute("data-source", "tenant");
  await expect(tts.getByTestId("clear-token")).toHaveCount(0);

  await tts.getByTestId("clear").click();
  await expect(tts).toHaveAttribute("data-source", "unconfigured");
  await expect(tts.getByTestId("source-badge")).toHaveText("unconfigured");
  await expect(tts.getByTestId("destination")).toHaveValue("");
  const deleteCall = mock.calls.find((call) => call.action === "delete");
  expect(deleteCall?.input).toEqual({ service: "tts" });

  // Clear on a strata override restores the deployment's standard dependency.
  const strata = row(page, "strata_rag");
  await strata.getByTestId("destination").fill("https://strata.example/v1");
  await strata.getByTestId("token").fill(SECRET);
  await strata.getByTestId("save").click();
  await expect(strata).toHaveAttribute("data-source", "tenant");
  await expect(strata.getByTestId("standard-dependency-note")).toContainText("Tenant override");
  await strata.getByTestId("clear").click();
  await expect(strata).toHaveAttribute("data-source", "standard_dependency");
  await expect(strata.getByTestId("standard-dependency-note")).toContainText("Standard dependency");
  await expect(strata.getByTestId("destination")).toHaveValue("");

  await expect(page.getByText(SECRET, { exact: true })).toHaveCount(0);
  expect(mock.responses.some((body) => body.includes(SECRET))).toBe(false);
});
