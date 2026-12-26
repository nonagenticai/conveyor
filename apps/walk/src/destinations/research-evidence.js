// The Research evidence destination (R10, conveyor#3423): the evidence → observation → claim
// spine, the first claim's trace (claim → evidence → source → document hash) and the
// evidence/observation/claim/mapping actions.

import { el } from "../dom.js";
import { buttons, call, firstText, problem, rowsOf, table, text } from "./research-common.js";

/** @type {Array<[string, string]>} */
const ACTIONS = [
  ["research.evidence_capture", "Capture evidence"],
  ["research.evidence_snapshot", "Snapshot evidence spine"],
  ["research.object_revise", "Revise object"],
  ["research.observation_propose", "Propose observation"],
  ["research.observation_accept", "Accept observation"],
  ["research.observation_reject", "Reject observation"],
  ["research.observation_supersede", "Supersede observation"],
  ["research.claim_propose", "Propose claim"],
  ["research.claim_accept", "Accept claim"],
  ["research.claim_reject", "Reject claim"],
  ["research.claim_supersede", "Supersede claim"],
  ["research.claim_link_evidence", "Link evidence"],
  ["research.mapping_propose", "Propose mapping"],
  ["research.mapping_accept", "Accept mapping"],
  ["research.mapping_list", "Mappings"],
  ["research.mapping_get", "Mapping"],
  ["research.mapping_for_term", "Mappings for term"],
];

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const actions = el("div", { class: "destination-actions" });
  const status = el("p", { class: "loading", role: "status" });
  const body = el("div", { class: "destination-body" });
  const section = el(
    "section",
    { class: "destination", "data-testid": "walk-research-evidence" },
    el("p", { class: "eyebrow", text: "Research" }),
    el("h1", { text: "Research evidence" }),
    el("p", {
      class: "lede",
      text: "The evidence → observation → claim spine, the terminology mappings and the claim trace: claim → evidence → source → document hash.",
    }),
    actions,
    status,
    body,
  );
  async function load() {
    status.textContent = "Loading the evidence…";
    actions.replaceChildren(...buttons(ctx, ACTIONS, load));
    body.replaceChildren();
    try {
      const claims = await call(ctx, "research.claim_list", { limit: 100 });
      const evidence = await call(ctx, "research.evidence_list", { limit: 100 });
      const observations = await call(ctx, "research.observation_list", { limit: 100 });
      status.textContent = "";
      const claimRows = rowsOf(claims, "claims");
      body.append(
        table(
          "Claims",
          ["Claim", "Kind", "Statement", "State", "Interpretation"],
          claimRows.map((row) => [
            text(row, "id"),
            text(row, "kind"),
            text(row, "statement"),
            text(row, "state"),
            firstText(row, ["interpretation_state"]),
          ]),
          "walk-research-evidence-claims",
        ),
      );
      const firstClaim = claimRows[0];
      if (firstClaim && firstClaim.id) {
        const protocolVersionId = firstClaim.protocol_version_id;
        if (protocolVersionId) {
          const snapshots = await call(ctx, "research.evidence_snapshot_list", {
            protocol_version_id: protocolVersionId,
          });
          const snapshotRows = rowsOf(snapshots, "items");
          body.append(
            table(
              "Evidence snapshots",
              ["Snapshot", "Content hash", "Members", "Created"],
              snapshotRows.map((row) => [
                text(row, "id"),
                text(row, "content_hash"),
                text(row, "member_count"),
                text(row, "created_at"),
              ]),
              "walk-research-evidence-snapshots",
            ),
          );
          const firstSnapshot = snapshotRows[0];
          if (firstSnapshot && firstSnapshot.id) {
            const snapshot = await call(ctx, "research.evidence_snapshot_get", {
              snapshot_id: firstSnapshot.id,
            });
            body.append(
              table(
                "Evidence snapshot",
                ["Snapshot", "Content hash", "Members"],
                [
                  [
                    text(snapshot, "id"),
                    text(snapshot, "content_hash"),
                    text(snapshot, "member_count"),
                  ],
                ],
                "walk-research-evidence-snapshot-detail",
              ),
            );
          }
        }
        const trace = await call(ctx, "research.claim_trace", { claim_id: firstClaim.id });
        const traceClaim = trace?.claim ?? {};
        body.append(
          table(
            "Claim trace",
            ["Claim", "Statement", "Resolvable", "Interpretation"],
            [
              [
                text(traceClaim, "id"),
                text(traceClaim, "statement"),
                text(trace, "resolvable"),
                firstText(traceClaim, ["interpretation_state"]),
              ],
            ],
            "walk-research-evidence-trace",
          ),
        );
        const links = rowsOf(trace, "evidence").map((link) => {
          const row = link?.evidence ?? {};
          const resolution = link?.resolution ?? {};
          return [
            text(link, "relation"),
            text(row, "id"),
            firstText(row, ["research_source_id", "source_id"]),
            text(row, "document_id"),
            firstText(resolution, ["document_hash"]),
          ];
        });
        body.append(
          table(
            "Trace evidence",
            ["Relation", "Evidence", "Source", "Document", "Document hash"],
            links,
            "walk-research-evidence-trace-evidence",
          ),
        );
      }
      const evidenceRows = rowsOf(evidence, "evidence");
      body.append(
        table(
          "Evidence",
          ["Evidence", "Source", "Document", "Locator", "Content hash"],
          evidenceRows.map((row) => [
            text(row, "id"),
            firstText(row, ["research_source_id", "source_id"]),
            text(row, "document_id"),
            text(row, "locator"),
            text(row, "content_hash"),
          ]),
          "walk-research-evidence-list",
        ),
      );
      const firstEvidence = evidenceRows[0];
      if (firstEvidence && firstEvidence.id) {
        const detail = await call(ctx, "research.evidence_get", { evidence_id: firstEvidence.id });
        body.append(
          table(
            "Evidence detail",
            ["Evidence", "Content hash", "Locator"],
            [[text(detail, "id"), text(detail, "content_hash"), text(detail, "locator")]],
            "walk-research-evidence-detail",
          ),
        );
      }
      body.append(
        table(
          "Observations",
          ["Observation", "Subject", "Field", "State"],
          rowsOf(observations, "observations").map((row) => [
            text(row, "id"),
            text(row, "subject"),
            text(row, "field"),
            text(row, "state"),
          ]),
          "walk-research-evidence-observations",
        ),
      );
    } catch (error) {
      status.textContent = "";
      body.append(problem(error));
    }
  }
  if (!ctx.hasAction("research.claim_list")) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", { text: "research.claim_list is not in this role's manifest." }),
      ),
    );
    return { element: section, title: "Research evidence" };
  }
  await load();
  return { element: section, title: "Research evidence" };
}
