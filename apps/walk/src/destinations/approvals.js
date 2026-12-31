// The Approvals destination (S3): `approvals.list` and `approval_policies.list` as the app reads
// them, the principal's own decide and request sheets, and the states the server can return.
// The walk never decides for the principal: a decision is only ever what the person submits.

import { el, clear } from "../dom.js";

/** @param {any} value @returns {any[]} */
function rows(value) {
  if (Array.isArray(value?.items)) return value.items;
  return Array.isArray(value) ? value : [];
}

/** @param {any} row @param {string} key @returns {string} */
function text(row, key) {
  const value = row?.[key];
  if (typeof value === "string" && value !== "") return value;
  if (typeof value === "number" || typeof value === "boolean") return String(value);
  return "—";
}

/**
 * The question the gate stored for its approver, one line per line of its text. For a missing one,
 * a new gate is the way forward only while the gate is pending and no run waits on it: it would
 * not resume the run.
 * @param {any} approval
 */
export function question(approval) {
  const missing = "The question of this gate is missing, so it cannot be decided here.";
  const next = "Request a new gate for the same change with a description.";
  const asked = readable(approval)
    ? String(approval?.description ?? "—")
    : approval?.status === "pending" && !approval?.run_id
      ? `${missing} ${next}`
      : missing;
  return el("div", { class: "approval-question" }, ...asked.split("\n").map((line) => el("div", { text: line })));
}

/**
 * Whether the gate may be offered for a decision. An approved change covers the ids its question
 * names, so a change gate without that question is not.
 * @param {any} approval
 */
export function readable(approval) {
  return approval?.gate !== "change" || String(approval?.description ?? "").trim() !== "";
}

/**
 * @param {string} title
 * @param {string[]} labels
 * @param {Array<Array<Node|string>>} bodyRows
 * @param {string} testId
 */
function table(title, labels, bodyRows, testId) {
  const block = el("section", {}, el("h2", { text: title }));
  const node = el("table", { class: "table", "data-testid": testId });
  node.append(el("thead", {}, el("tr", {}, ...labels.map((label) => el("th", { text: label })))));
  const tbody = el("tbody");
  for (const cells of bodyRows) {
    tbody.append(
      el("tr", {}, ...cells.map((cell) => (cell instanceof Node ? el("td", {}, cell) : el("td", { text: String(cell) })))),
    );
  }
  node.append(tbody);
  block.append(node);
  return block;
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const canList = ctx.hasAction("approvals.list");
  const canDecide = ctx.hasAction("approvals.decide");
  const canRequest = ctx.hasAction("approvals.request");
  const canReadPolicies = ctx.hasAction("approval_policies.list");
  // D77: a one-human tenant records the sole-holder waiver on a governance gate. The server is
  // the judge; the sheet shows its refusal when the tenant is not eligible.
  const canWritePolicies = ctx.hasAction("approval_policies.set");
  if (!canList && !canDecide && !canRequest && !canReadPolicies) {
    return {
      element: el(
        "section",
        { class: "destination" },
        el("p", { class: "eyebrow", text: "Utilities" }),
        el("h1", { text: "Approvals is planned" }),
        el("p", {
          class: "field-hint",
          text: "approvals.list is not in this role's manifest; the screen appears when the approval family is granted.",
        }),
      ),
      title: "Approvals is planned",
    };
  }

  const actions = el("div", { class: "destination-actions" });
  const status = el("p", { class: "loading", role: "status", text: "Loading approvals…" });
  const body = el("div", { class: "destination-body" });
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Utilities" }),
    el("h1", { text: "Approvals" }),
    el("p", {
      class: "lede",
      text: "The gates waiting for a person, the policy that governs each action, and the principal's own decision. The walk never acquires an approval on your behalf.",
    }),
    actions,
    status,
    body,
  );

  /**
   * @param {any} approval
   * @param {"approve"|"reject"} decision
   * @param {string} label
   */
  function decideButton(approval, decision, label) {
    return el("button", {
      class: "button ghost",
      type: "button",
      text: label,
      onClick: () =>
        ctx.shell.openAction("approvals.decide", {
          title: label,
          initial: { approval_id: approval.id, decision },
          onDone: load,
        }),
    });
  }

  async function load() {
    status.textContent = "Loading approvals…";
    clear(actions);
    clear(body);
    if (canRequest) {
      actions.append(
        el("button", {
          class: "button primary",
          type: "button",
          text: "Request an approval",
          onClick: () =>
            ctx.shell.openAction("approvals.request", {
              title: "Request an approval",
              onDone: load,
            }),
        }),
      );
    }
    if (!canList) {
      status.textContent = "";
      body.append(
        el("p", {
          class: "field-hint",
          text: "approvals.list is not in this role's manifest; the list appears when the read is granted.",
        }),
      );
      return;
    }
    try {
      const approvals = rows((await ctx.api.invoke("approvals.list", { limit: 100 })).output);
      const policies = ctx.hasAction("approval_policies.list")
        ? rows((await ctx.api.invoke("approval_policies.list", {})).output)
        : [];
      status.textContent = approvals.length === 0 ? "" : `${approvals.length} approval${approvals.length === 1 ? "" : "s"}`;
      if (approvals.length === 0) {
        body.append(
          el("div", { class: "empty" },
            el("p", { text: "No approval yet. This is the empty state, not an error." }),
          ),
        );
      } else {
        body.append(
          table(
            "Gates",
            ["Gate", "Question", "Kind", "Status", "Decisions", "Requested by", "Actions"],
            approvals.map((approval) => [
              text(approval, "gate"),
              question(approval),
              text(approval, "kind"),
              text(approval, "status"),
              text(approval, "required_decisions"),
              text(approval, "requested_by_label"),
              ctx.hasAction("approvals.decide") && approval.status === "pending" && readable(approval)
                ? el("div", {},
                    decideButton(approval, "approve", "Approve"),
                    decideButton(approval, "reject", "Reject"),
                  )
                : "—",
            ]),
            "approvals-list",
          ),
        );
      }
      if (policies.length > 0) {
        body.append(
          table(
            "Approval policies",
            ["Action", "Approval", "Self-approval", "Decisions", "Actions"],
            policies.map((policy) => [
              text(policy, "action"),
              text(policy, "approval"),
              text(policy, "self_approval"),
              text(policy, "required_decisions"),
              canWritePolicies && policy.self_approval !== "allowed"
                ? el("button", {
                    class: "button ghost",
                    type: "button",
                    text: "Record the sole-holder waiver",
                    "data-testid": "record-sole-holder-waiver",
                    onClick: () =>
                      ctx.shell.openAction("approval_policies.set", {
                        title: "Record the sole-holder waiver",
                        initial: {
                          action: policy.action,
                          approval: "required",
                          self_approval: "allowed",
                        },
                        onDone: load,
                      }),
                  })
                : "—",
            ]),
            "approvals-policies",
          ),
        );
      }
    } catch (error) {
      status.textContent = "";
      body.append(ctx.shell.problemPanel(error));
    }
  }

  await load();
  return { element: section, title: "Approvals" };
}
