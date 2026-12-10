// The Settings destination (S3): the five tabs — admin, inference, members, roles and services —
// as the app reads them, each write behind its action sheet, and every state the server can
// return. The tab is the pathname's last segment; `/settings` alone lands on admin.

import { el, clear } from "../dom.js";

const TABS = ["admin", "inference", "members", "roles", "services"];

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

/** @param {any} row @param {string[]} keys @returns {string} */
function first(row, keys) {
  for (const key of keys) {
    const shown = text(row, key);
    if (shown !== "—") return shown;
  }
  return "—";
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

/** The tab the pathname names; anything unknown falls back to admin. @returns {string} */
function currentTab() {
  const parts = window.location.pathname.split("/").filter((part) => part !== "");
  const last = parts.length > 0 ? parts[parts.length - 1] : "";
  return TABS.includes(last) ? last : "admin";
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  if (!ctx.hasAction("tenants.get")) {
    return {
      element: el(
        "section",
        { class: "destination" },
        el("p", { class: "eyebrow", text: "Utilities" }),
        el("h1", { text: "Settings is planned" }),
        el("p", {
          class: "field-hint",
          text: "tenants.get is not in this role's manifest; the settings tabs appear when the tenant read is granted.",
        }),
      ),
      title: "Settings is planned",
    };
  }

  const tab = currentTab();
  const actions = el("div", { class: "destination-actions" });
  const status = el("p", { class: "loading", role: "status", text: "Loading settings…" });
  const body = el("div", { class: "destination-body" });
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Utilities" }),
    el("h1", { text: "Settings" }),
    el("p", {
      class: "lede",
      text: "The tenant, its approval policies, its members and their roles. Every write goes through the action registry and refetches.",
    }),
    actions,
    status,
    body,
  );

  /**
   * @param {string} name
   * @param {string} label
   * @param {Record<string, unknown>} [initial]
   * @param {number|string} [ifMatch]
   */
  function button(name, label, initial = {}, ifMatch = undefined) {
    return el("button", {
      class: "button",
      type: "button",
      text: label,
      onClick: () => ctx.shell.openAction(name, { title: label, initial, ifMatch, onDone: load }),
    });
  }

  async function loadAdmin() {
    const tenant = (await ctx.api.invoke("tenants.get", {})).output;
    const settings = tenant?.settings === undefined ? undefined : JSON.stringify(tenant.settings, null, 2);
    body.append(
      el("div", { "data-testid": "settings-tenant" },
        el("h2", { text: "Tenant" }),
        el("dl", { class: "facts" },
          el("dt", { text: "Name" }), el("dd", { text: text(tenant, "name") }),
          el("dt", { text: "Slug" }), el("dd", { text: text(tenant, "slug") }),
          el("dt", { text: "Settings" }),
          el("dd", {}, el("pre", { class: "mono", text: settings ?? "—" })),
        ),
      ),
    );
    if (ctx.hasAction("tenants.update_settings")) {
      actions.append(button("tenants.update_settings", "Update settings", { settings }, tenant?.version));
    }
    // #1457 P2: the admin panels §4.2 names are named affordances on the admin tab.
    if (ctx.hasAction("audit.list")) actions.append(button("audit.list", "Audit log"));
    if (ctx.hasAction("licences.get")) actions.append(button("licences.get", "Licence"));
    if (ctx.hasAction("billing.summary")) actions.append(button("billing.summary", "Billing summary"));
    if (ctx.hasAction("billing.rollup")) actions.append(button("billing.rollup", "Billing rollup"));
    await loadRuntime();
  }

  /**
   * The application-runtime read (#1317): the live leases and the build answering. Its absence
   * or refusal is named here, and never blanks the tenant above it.
   */
  async function loadRuntime() {
    const block = el("div", { "data-testid": "settings-runtime" }, el("h2", { text: "Runtime" }));
    body.append(block);
    if (!ctx.hasAction("workers.leases")) {
      block.append(el("p", { class: "field-hint", text: "workers.leases is not in this principal's manifest" }));
      return;
    }
    try {
      const output = (await ctx.api.invoke("workers.leases", {})).output ?? {};
      const build = output.build ?? {};
      block.append(
        el(
          "p",
          { class: "field-hint" },
          el("span", { text: "Build " }),
          el("span", { class: "mono", text: build.git_sha ?? "not stamped" }),
          el("span", { text: ` · ${build.build_time ?? "—"}` }),
        ),
      );
      const leases = rows(output);
      if (leases.length === 0) {
        block.append(el("p", { class: "field-hint", text: "No live lease. This is the empty state, not an error." }));
      } else {
        block.append(
          table(
            "Live leases",
            ["Job", "Kind", "Status", "Attempts", "Lease until", "Runner", "Run"],
            leases.map((lease) => [
              text(lease, "id"),
              text(lease, "kind"),
              text(lease, "status"),
              `${text(lease, "attempts")}/${text(lease, "max_attempts")}`,
              text(lease, "lease_until"),
              lease.runner
                ? `${text(lease.runner, "image")} · ${text(lease.runner, "job_name")} · ${text(lease.runner, "status")}`
                : "—",
              lease.run_id ?? "—",
            ]),
            "settings-leases",
          ),
        );
      }
    } catch (error) {
      block.append(ctx.shell.problemPanel(error));
    }
  }

  async function loadInference() {
    // #1051: a missing grant is named, not a 403 problem panel.
    if (!ctx.hasAction("approval_policies.list")) {
      body.append(
        el("div", { class: "panel" },
          el("h2", { text: "Not yet live" }),
          el("p", { class: "field-hint", text: "approval_policies.list is not in this principal's manifest" }),
        ),
      );
      return;
    }
    const policies = rows((await ctx.api.invoke("approval_policies.list", {})).output);
    if (policies.length === 0) {
      body.append(
        el("div", { class: "empty" },
          el("p", { text: "No approval policy. This is the empty state, not an error." }),
        ),
      );
    } else {
      body.append(
        table(
          "Approval policies",
          ["Name", "Kind", "Status"],
          policies.map((policy) => [text(policy, "name"), text(policy, "kind"), text(policy, "status")]),
          "settings-policies",
        ),
      );
    }
    if (ctx.hasAction("approval_policies.set")) {
      actions.append(button("approval_policies.set", "Set a policy"));
    }
  }

  /** @param {any} member */
  function memberActions(member) {
    const cell = el("div", {});
    if (ctx.hasAction("members.set_role")) {
      cell.append(
        el("button", {
          class: "button ghost",
          type: "button",
          text: "Change role",
          onClick: () =>
            ctx.shell.openAction("members.set_role", {
              title: "Change role",
              initial: { user_id: member.user_id, role: member.role },
              ifMatch: member.version,
              onDone: load,
            }),
        }),
      );
    }
    if (ctx.hasAction("members.remove")) {
      cell.append(
        el("button", {
          class: "button ghost",
          type: "button",
          text: "Remove",
          onClick: () =>
            ctx.shell.openAction("members.remove", {
              title: "Remove",
              initial: { user_id: member.user_id },
              onDone: load,
            }),
        }),
      );
    }
    return cell;
  }

  async function loadMembers() {
    // #1051: a missing grant is named, not a 403 problem panel.
    if (!ctx.hasAction("members.list")) {
      body.append(
        el("div", { class: "panel" },
          el("h2", { text: "Not yet live" }),
          el("p", { class: "field-hint", text: "members.list is not in this principal's manifest" }),
        ),
      );
      return;
    }
    const members = rows((await ctx.api.invoke("members.list", { limit: 100 })).output);
    if (members.length === 0) {
      body.append(
        el("div", { class: "empty" },
          el("p", { text: "No member yet. This is the empty state, not an error." }),
        ),
      );
    } else {
      body.append(
        table(
          "Members",
          ["Label", "Role", "Status", "Actions"],
          members.map((member) => [
            first(member, ["label", "display_name", "email"]),
            text(member, "role"),
            text(member, "status"),
            memberActions(member),
          ]),
          "settings-members",
        ),
      );
    }
    // #1457 P2: the invite lifecycle is a named affordance on the members tab.
    if (ctx.hasAction("invites.create")) actions.append(button("invites.create", "Invite a member"));
    if (ctx.hasAction("invites.list")) actions.append(button("invites.list", "Invitations"));
    if (ctx.hasAction("invites.revoke")) actions.append(button("invites.revoke", "Revoke an invitation"));
  }

  async function loadRoles() {
    // #1051: the read is gated; roles.policy_get answers {scopes, roles, cells}.
    if (!ctx.hasAction("roles.policy_get")) {
      body.append(
        el("div", { class: "panel" },
          el("h2", { text: "Not yet live" }),
          el("p", { class: "field-hint", text: "roles.policy_get is not in this principal's manifest" }),
        ),
      );
      return;
    }
    const policy = (await ctx.api.invoke("roles.policy_get", {})).output;
    const cells = rows(policy?.cells);
    if (cells.length > 0) {
      body.append(
        table(
          "Role policy",
          ["Role", "Scope", "Allowed"],
          cells.map((cell) => [text(cell, "role"), text(cell, "scope"), text(cell, "allowed")]),
          "settings-roles",
        ),
      );
    } else {
      body.append(
        el("div", { class: "empty" },
          el("p", { text: "No role policy override. This is the empty state, not an error." }),
        ),
      );
    }
    if (ctx.hasAction("roles.policy_set")) {
      actions.append(button("roles.policy_set", "Set the policy"));
    }
    if (ctx.hasAction("roles.policy_reset")) {
      actions.append(button("roles.policy_reset", "Reset the policy"));
    }
  }

  async function loadServices() {
    if (!ctx.hasAction("service_endpoint.list")) {
      body.append(
        el("div", { class: "panel" },
          el("h2", { text: "Not yet live" }),
          el("p", { class: "field-hint", text: "service_endpoint.list is not in this principal's manifest" }),
        ),
      );
      return;
    }
    const page = (await ctx.api.invoke("service_endpoint.list", {})).output;
    const services = rows(page?.items ?? page);
    if (services.length > 0) {
      body.append(
        table(
          "Service endpoints",
          ["Service", "URL", "Credential", "Probe"],
          services.map((row) => [
            text(row, "service"),
            text(row, "url"),
            text(row, "credential_present"),
            ctx.hasAction("service_endpoint.test")
              ? button("service_endpoint.test", "Test", { service: row.service })
              : el("span", { class: "field-hint", text: "—" }),
          ]),
          "settings-services",
        ),
      );
    } else {
      body.append(
        el("div", { class: "empty" },
          el("p", { text: "No service endpoint registered. This is the empty state, not an error." }),
        ),
      );
    }
    if (ctx.hasAction("service_endpoint.set")) {
      actions.append(button("service_endpoint.set", "Register an endpoint"));
    }
    if (ctx.hasAction("service_endpoint.delete")) {
      actions.append(button("service_endpoint.delete", "Remove the endpoint"));
    }
  }

  async function load() {
    status.textContent = "Loading settings…";
    clear(actions);
    clear(body);
    try {
      if (tab === "inference") await loadInference();
      else if (tab === "members") await loadMembers();
      else if (tab === "roles") await loadRoles();
      else if (tab === "services") await loadServices();
      else await loadAdmin();
      status.textContent = "";
    } catch (error) {
      status.textContent = "";
      body.append(ctx.shell.problemPanel(error));
    }
  }

  await load();
  return { element: section, title: "Settings" };
}
