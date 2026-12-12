import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

import { invoke } from "./helpers";

// Screen — services (M5T P6, conveyor#2106). One row per tenant-registrable content service.
// The destination is ordinary configuration and is shown; the credential is write-only end to
// end, so the screen reads the server's `credential_present` badge and never the secret itself.
// `video_gen` also carries its provider dialect and model beside the destination.

type ServiceRow = {
  service: string;
  source: string;
  resolved_url?: string | null;
  credential_present: boolean;
  platform_default_url?: string | null;
  settings?: Record<string, string> | null;
};

const REGISTRABLE = [
  "inference",
  "tts",
  "asr",
  "image_gen",
  "video_gen",
  "vlm",
  "ocr",
  "laya",
];
const SECRET = "e2e-credential-must-never-be-rendered";
const PROBE_STATES = [
  "reachable",
  "unauthorized",
  "unexpected_status",
  "unreachable",
  "destination_not_allowed",
  "unconfigured",
];

/** `service_endpoint.list` as the screen reads it; follows the page (`items`) or a row list. */
async function listRows(request: APIRequestContext): Promise<ServiceRow[]> {
  const output = await invoke<
    ServiceRow[] | { items?: ServiceRow[]; rows?: ServiceRow[]; services?: ServiceRow[] }
  >(request, "service_endpoint.list", {});
  if (Array.isArray(output)) return output;
  return output.items ?? output.rows ?? output.services ?? [];
}

function row(page: Page, service: string) {
  return page.locator(`[data-testid="service-row"][data-service="${service}"]`);
}

/** The destination the row shows for a server row, mirroring the screen's own precedence. */
function shownUrl(item: ServiceRow): string {
  return item.resolved_url || item.platform_default_url || "unconfigured";
}

// @verify=CONN.P5.1 — the screen renders one row per registrable service (eight), with the
// server's source, destination and credential badge; video_gen offers provider and model inputs
// and no credential is rendered back.
test("every registrable service is one row showing its server-reported source and destination", async ({
  page,
  request,
}) => {
  const listed = await listRows(request);
  expect(listed.map((item) => item.service)).toEqual(REGISTRABLE);
  expect(REGISTRABLE).toHaveLength(8);

  await page.goto("/settings/services");
  await expect(page.getByRole("heading", { name: "Services" })).toBeVisible();
  await expect(page.getByTestId("service-row")).toHaveCount(REGISTRABLE.length);
  await expect(page.locator(".problem")).toHaveCount(0);

  for (const item of listed) {
    const element = row(page, item.service);
    await expect(element).toBeVisible();
    await expect(element).toHaveAttribute("data-source", item.source);
    await expect(element.getByTestId("source-badge")).toHaveText(item.source);
    await expect(element.getByTestId("resolved-url")).toHaveAttribute("data-url", shownUrl(item));
    await expect(element.getByTestId("credential-badge")).toHaveText(
      item.credential_present ? "credential set" : "no credential set",
    );
    if (item.platform_default_url) {
      await expect(element.getByTestId("platform-hint")).toContainText(item.platform_default_url);
    }
  }

  // The video row offers the dialect and model inputs; vlm and ocr are ordinary rows with the
  // model input and no platform hint (no verified public route at the baseline).
  const video = row(page, "video_gen");
  await expect(video.getByTestId("setting-provider")).toBeVisible();
  await expect(video.getByTestId("setting-model")).toBeVisible();
  for (const service of ["vlm", "ocr"]) {
    const element = row(page, service);
    await expect(element.getByTestId("setting-model")).toBeVisible();
    await expect(element.getByTestId("platform-hint")).toHaveCount(0);
  }
});

test("a set URL and credential show the tenant source and a credential badge, and reset restores the default", async ({
  page,
  request,
}) => {
  const before = (await listRows(request)).find((item) => item.service === "tts");
  expect(before, "the seed serves tts as a registrable row").toBeTruthy();

  await page.goto("/settings/services");
  const element = row(page, "tts");
  await expect(element).toBeVisible();

  const url = "https://tts.e2e.example/v1";
  await element.getByTestId("destination").fill(url);
  await element.getByTestId("credential").fill(SECRET);
  await element.getByTestId("save").click();

  // The screen's write is the action's own write: prove it at the server first.
  await expect
    .poll(async () => (await listRows(request)).find((item) => item.service === "tts"))
    .toMatchObject({ source: "tenant", resolved_url: url, credential_present: true });

  await expect(element).toHaveAttribute("data-source", "tenant");
  await expect(element.getByTestId("source-badge")).toHaveText("tenant");
  await expect(element.getByTestId("resolved-url")).toHaveAttribute("data-url", url);
  await expect(element.getByTestId("credential-badge")).toHaveText("credential set");

  // Write-only end to end: the secret is never rendered back, not in the row and not anywhere
  // on the page, even though the credential is now present on the server.
  await expect(element).not.toContainText(SECRET);
  await expect(page.getByText(SECRET, { exact: true })).toHaveCount(0);

  await element.getByTestId("reset").click();

  await expect
    .poll(async () => (await listRows(request)).find((item) => item.service === "tts"))
    .toMatchObject({ credential_present: false });
  const after = (await listRows(request)).find((item) => item.service === "tts")!;
  expect(after.source).not.toBe("tenant");

  await expect(element).toHaveAttribute("data-source", after.source);
  await expect(element.getByTestId("source-badge")).toHaveText(after.source);
  await expect(element.getByTestId("resolved-url")).toHaveAttribute("data-url", shownUrl(after));
  await expect(element.getByTestId("credential-badge")).toHaveText("no credential set");
  await expect(element).not.toContainText(SECRET);
  await expect(page.getByText(SECRET, { exact: true })).toHaveCount(0);

  // CONN.P2.1/CONN.P5.1: the video destination carries its provider dialect and model, and an
  // unknown dialect is refused by name (the screen surfaces the server's field error).
  const video = row(page, "video_gen");
  await expect(video).toBeVisible();
  const videoUrl = "https://video.e2e.example/v1";
  await video.getByTestId("destination").fill(videoUrl);
  await video.getByTestId("credential").fill(SECRET);
  await video.getByTestId("setting-provider").fill("runway");
  await video.getByTestId("setting-model").fill("gen-3");
  await video.getByTestId("save").click();
  await expect
    .poll(async () => (await listRows(request)).find((item) => item.service === "video_gen"))
    .toMatchObject({
      source: "tenant",
      resolved_url: videoUrl,
      credential_present: true,
      settings: { provider: "runway", model: "gen-3" },
    });
  await expect(video.getByTestId("settings")).toContainText("provider=runway");
  await expect(video.getByTestId("settings")).toContainText("model=gen-3");
  await expect(video.getByTestId("credential-badge")).toHaveText("credential set");
  await expect(video).not.toContainText(SECRET);
  await expect(page.getByText(SECRET, { exact: true })).toHaveCount(0);

  await video.getByTestId("setting-provider").fill("kling-pro");
  await video.getByTestId("save").click();
  await expect(page.getByTestId("notice")).toContainText("settings.provider");
  await expect
    .poll(async () => (await listRows(request)).find((item) => item.service === "video_gen")?.settings)
    .toMatchObject({ provider: "runway" });

  await video.getByTestId("reset").click();
  await expect
    .poll(async () => (await listRows(request)).find((item) => item.service === "video_gen"))
    .toMatchObject({ credential_present: false });
  expect((await listRows(request)).find((item) => item.service === "video_gen")!.source).not.toBe(
    "tenant",
  );
});

// @verify=CONN.8 — the tenant proves, tunes and clears the connection from the screen.
test("test, tune and clear: the probe result is typed, the voice setting persists, and the credential clears without losing the endpoint", async ({
  page,
  request,
}) => {
  // Every response body is kept so the credential can be proven absent from the wire too.
  const bodies: string[] = [];
  page.on("response", async (response) => {
    try {
      bodies.push(await response.text());
    } catch {
      // A redirect or a failed fetch has no body; nothing to search.
    }
  });

  await page.goto("/settings/services");
  const element = row(page, "tts");
  await expect(element).toBeVisible();

  const url = "https://tts.probe.e2e.example/v1";
  await element.getByTestId("destination").fill(url);
  await element.getByTestId("credential").fill(SECRET);
  await element.getByTestId("save").click();
  await expect
    .poll(async () => (await listRows(request)).find((item) => item.service === "tts"))
    .toMatchObject({ source: "tenant", resolved_url: url, credential_present: true });
  await expect(element.getByTestId("clear-credential")).toBeVisible();

  // The closed setting rides the registration and is shown back.
  await element.getByTestId("setting-voice").fill("alloy");
  await element.getByTestId("setting-model").fill("tts-1");
  await element.getByTestId("save").click();
  await expect
    .poll(async () => (await listRows(request)).find((item) => item.service === "tts")?.settings)
    .toMatchObject({ voice: "alloy", model: "tts-1" });
  await expect(element.getByTestId("settings")).toContainText("voice=alloy");
  await expect(element.getByTestId("settings")).toContainText("model=tts-1");

  // Test runs the live probe and the screen shows the typed result (never an internal error).
  await element.getByTestId("probe").click();
  await expect(element.getByTestId("probe-result")).toBeVisible();
  const state = await element.getByTestId("probe-result").getAttribute("data-state");
  expect(PROBE_STATES).toContain(state);

  // The credential is never rendered, and never travels in a response body.
  await expect(element).not.toContainText(SECRET);
  await expect(page.getByText(SECRET, { exact: true })).toHaveCount(0);
  expect(bodies.some((body) => body.includes(SECRET))).toBe(false);

  // Clear keeps the destination and flips the credential badge to absent.
  await element.getByTestId("clear-credential").click();
  await expect
    .poll(async () => (await listRows(request)).find((item) => item.service === "tts"))
    .toMatchObject({ source: "tenant", resolved_url: url, credential_present: false });
  await expect(element.getByTestId("credential-badge")).toHaveText("no credential set");
  await expect(element.getByTestId("resolved-url")).toHaveAttribute("data-url", url);
  await expect(page.getByText(SECRET, { exact: true })).toHaveCount(0);

  await element.getByTestId("reset").click();
  await expect
    .poll(async () => (await listRows(request)).find((item) => item.service === "tts"))
    .toMatchObject({ credential_present: false });
});
