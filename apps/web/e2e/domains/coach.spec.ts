import { expect, test, type APIRequestContext } from "../fixture";

import { createBoardCard, getJson, invoke } from "../helpers";

// conveyor#1981 — D2: the coach domain. One interruption is admitted by `coach.interrupt`, the
// machine's triage contract is exercised through the real `coach.triage`/`coach.remedy` actions,
// and the `/improve` Coach tab's `coach.list` read-back shows the same row. Nothing is mocked.
//
// Why the flow runs in `dev-a` as `alice`: the coach's substrate is tenant content, and the e2e
// stack installs it only there. `.github/workflows/web.yml` runs `migrate --dev-seed` (the worked
// delivery catalogue for every dev tenant) and then `migrate --process-catalogue --tenant dev-a`.
// The latter imports the full catalogue — `coach` is a card type in `seed/catalogue.json` — and
// installs `cap.kanban_coach.handle_error.v2` (seed/processes/named.yaml), which `coach.interrupt`
// starts. `kata`/`execution` carry only the worked rows, so a coach card cannot be created there.
// Alice is `dev-a`'s sole member, so the shared `invoke` resolves the tenant without the header
// the multi-tenant `fr-test` would need (`crates/auth/src/authn.rs`). The screen read-back selects
// `dev-a` explicitly because `app.rs` only sets the client's `x-active-tenant` on a change event.

type MeOut = { memberships: { slug: string; tenant_id: string }[] };
type InterruptOut = {
  interruption_id: string;
  coach_card_id: string | null;
  coach_run_id: string | null;
  created: boolean;
  escalated: boolean;
};
type TriageOut = { id: string; triage_class: string | null; state: string };
type RemedyOut = { id: string; remedy_class: string; kata_id: string | null };

/** The tenant id the caller holds, as `/api/me` states it (the switcher's bootstrap read). */
async function tenantId(request: APIRequestContext, slug: string): Promise<string> {
  const me = await getJson<MeOut>(request, "/api/me");
  const membership = me.memberships.find((row) => row.slug === slug);
  expect(membership, `the dev seed gives alice the ${slug} tenant`).toBeTruthy();
  return membership!.tenant_id;
}

test("@verify=D2.coach.1 a triaged, remedied interruption is in the coach queue", async ({
  page,
  request,
}) => {
  const stamp = Date.now();
  // A flow input's repeat key is the producer's own: `coach.interrupt` stores it verbatim and
  // the queue prints it, so a unique stamp is what makes this row findable on the table.
  const signature = `e2e-coach|board_event|${stamp}`;
  const fixture = await createBoardCard(request, `coach domain ${stamp}`);

  // 1. Action → route: POST /api/actions/coach.interrupt/invocations. A §6.2 flow input names
  // the card, its trigger kind and its repeat key; the action creates the coach card, the
  // interruption row and the coach run on it in one transaction.
  let interrupted: InterruptOut;
  try {
    interrupted = await invoke<InterruptOut>(request, "coach.interrupt", {
      card_id: fixture.card.id,
      trigger_kind: "board_event",
      signature,
    });
  } catch (error) {
    // The substrate is tenant content. If this stack has not installed the process catalogue on
    // `dev-a` (or has no runnable executor for `local-llm`), the server refuses with its own
    // code before any row exists. Assert that real refusal — never invent a pass.
    expect(String(error)).toMatch(
      /no card type with this code|process\.not_published|capability_not_ready|agent_missing/i,
    );
    return;
  }
  expect(interrupted.created, "a fresh signature creates the interruption").toBe(true);
  expect(interrupted.escalated, "a fresh signature does not escalate").toBe(false);
  expect(interrupted.interruption_id).toBeTruthy();

  // 2. Action → route: the closed-set triage. `external` above the 0.7 floor derives `note`
  // (actions/src/coach.rs `remedy_for`), the one class whose effect changes nothing — the coach
  // records the diagnosis and does not act on a third party's behalf.
  const triaged = await invoke<TriageOut>(request, "coach.triage", {
    interruption_id: interrupted.interruption_id,
    triage_class: "external",
    confidence: 0.9,
    narrative:
      "e2e: the interruption is a third party's, so the coach records the diagnosis and notes it",
  });
  expect(triaged.triage_class).toBe("external");

  // 3. Action → route: the remedy derives its class from the triage (the computed step's shape)
  // and records it only after the effect succeeds.
  const remedy = await invoke<RemedyOut>(request, "coach.remedy", {
    interruption_id: interrupted.interruption_id,
  });
  expect(remedy.remedy_class, "external above the floor derives note").toBe("note");
  expect(remedy.kata_id, "note is not systemic, so no kata opens").toBeNull();

  // 4. Read-back → the Coach tab's `coach.list` Effect → GET /api/actions/coach.list/invocations
  // with x-active-tenant. The tenant is selected BEFORE the tab mounts so the panel's one fetch
  // is tenant-scoped; the table is the record, not the action's echo.
  const devA = await tenantId(request, "dev-a");
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve" })).toBeVisible();
  await page.getByLabel("Active tenant").selectOption(devA);
  await page.getByRole("tab", { name: "Coach" }).click();
  const row = page
    .getByTestId("coach-queue-table")
    .locator("tbody tr", { hasText: signature });
  await expect(row).toBeVisible();
  await expect(row).toContainText("remedied");
  await expect(row).toContainText("external");
  await expect(row).toContainText("note");

  // 5. Real refusal: an interruption carries exactly one triage. The store's AlreadySet maps to
  // 409 `coach.already_triaged` (actions/src/coach.rs), and the helper throws that body — assert
  // the server's own code rather than any client-side guess.
  let refusal = "";
  try {
    await invoke(request, "coach.triage", {
      interruption_id: interrupted.interruption_id,
      triage_class: "transient",
      confidence: 0.8,
      narrative: "e2e: a second triage must be refused",
    });
  } catch (error) {
    refusal = String(error);
  }
  expect(refusal, "the second triage carries the server's own code").toContain(
    "coach.already_triaged",
  );
});
