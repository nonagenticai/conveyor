// The Operations destination (S3): the cluster and host reads of the `ops.*` family, and the
// gated acts the operations job performs. Every read names a closed operation and answers with
// what the estate's own integration returned; a read the role cannot call is skipped and named,
// and one refused read never blanks its siblings.

import { el, clear } from "../dom.js";
import { opsGate, unavailableProblem } from "./ops-gate.js";

/**
 * @typedef {{title: string, action: string,
 *            input: Record<string, unknown> | (() => Record<string, unknown>),
 *            requiresHost?: boolean, empty: string,
 *            labels: string[], testId: string, cells: (item: any) => Array<Node|string>,
 *            pick?: (output: any) => any[]}} OperationSection
 */

/** @param {any} value @returns {any[]} */
function rows(value) {
  if (Array.isArray(value?.items)) return value.items;
  return Array.isArray(value) ? value : [];
}

/** @param {any} row @param {string} key */
function text(row, key) {
  const value = row?.[key];
  return typeof value === "string" && value !== "" ? value : "—";
}

/** @param {string[]} labels @param {Array<Array<Node|string>>} bodyRows @param {string} testId */
function grid(labels, bodyRows, testId) {
  const node = el("table", { class: "table", "data-testid": testId });
  node.append(el("thead", {}, el("tr", {}, ...labels.map((label) => el("th", { text: label })))));
  const tbody = el("tbody");
  for (const cells of bodyRows) {
    tbody.append(
      el("tr", {}, ...cells.map((cell) => (cell instanceof Node ? el("td", {}, cell) : el("td", { text: String(cell) })))),
    );
  }
  node.append(tbody);
  return el("div", {}, node);
}

/** @param {any} event */
function involved(event) {
  const object = event?.involvedObject;
  if (!object || typeof object !== "object") return "—";
  const kind = typeof object.kind === "string" && object.kind !== "" ? object.kind : "—";
  const name = typeof object.name === "string" && object.name !== "" ? object.name : "—";
  return `${kind}/${name}`;
}

/** @param {any} deployment */
function ready(deployment) {
  const status = deployment?.status;
  const spec = deployment?.spec;
  const readyCount = typeof status?.readyReplicas === "number" ? status.readyReplicas : 0;
  const total =
    typeof status?.replicas === "number"
      ? status.replicas
      : typeof spec?.replicas === "number"
        ? spec.replicas
        : null;
  return total === null ? "—" : `${readyCount}/${total}`;
}

/** @param {any} kustomization */
function fluxCondition(kustomization) {
  const conditions = kustomization?.status?.conditions;
  if (!Array.isArray(conditions)) return null;
  return conditions.find((condition) => condition?.type === "Ready") ?? null;
}

/** @returns {{element: HTMLElement, title: string}} */
function planned() {
  return {
    element: el(
      "section",
      { class: "destination" },
      el("h1", { text: "Operations is planned" }),
      el("p", {
        class: "field-hint",
        text: "ops.k8s_pods is not in this role's manifest; the screen appears when the operations family is granted.",
      }),
    ),
    title: "Operations is planned",
  };
}

/**
 * The first unconfigured refusal this load saw. When set, the destination renders one honest gate
 * in place of the per-read problem panels (issue 981).
 * @type {{code?: string, detail?: string}|null}
 */
let unconfigured = null;

/**
 * One section's read: the absent action, the loading line, the empty state and the refusal are
 * all states of this block alone.
 * @param {any} ctx
 * @param {HTMLElement} host
 * @param {OperationSection} spec
 */
async function loadSection(ctx, host, spec) {
  clear(host);
  if (!ctx.hasAction(spec.action)) {
    host.append(
      el("p", {
        class: "field-hint",
        text: `${spec.action} is not in this role's manifest; this section appears when the action is granted.`,
      }),
    );
    return;
  }
  const input = typeof spec.input === "function" ? spec.input() : spec.input;
  if (spec.requiresHost && input?.host === "") {
    host.append(
      el(
        "div",
        { class: "empty" },
        el("p", { text: "Name a host in host_registry to read its metrics." }),
      ),
    );
    return;
  }
  host.append(el("p", { class: "loading", role: "status", text: `Loading ${spec.title.toLowerCase()}…` }));
  try {
    const result = await ctx.api.invoke(spec.action, input);
    const items = spec.pick ? spec.pick(result.output) : rows(result.output);
    clear(host);
    if (items.length === 0) {
      host.append(el("div", { class: "empty" }, el("p", { text: spec.empty })));
      return;
    }
    host.append(grid(spec.labels, items.map(spec.cells), spec.testId));
  } catch (error) {
    clear(host);
    const problem = unavailableProblem(error);
    if (problem) {
      unconfigured = unconfigured ?? problem;
      return;
    }
    host.append(ctx.shell.problemPanel(error));
  }
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const anyOps = [
    "ops.incident",
    "ops.mitigate",
    "ops.postmortem",
    "ops.resolve",
    "ops.host_restart_unit",
    "ops.k8s_pods",
    "ops.k8s_events",
    "ops.git_ci_status",
    "ops.k8s_deployments",
    "ops.k8s_flux_status",
    "ops.host_metrics",
    "ops.dependency_health",
    "ops.stack",
    "incidents.list",
    "runbooks.list",
  ];
  if (!anyOps.some((name) => ctx.hasAction(name))) return planned();

  const section = el("section", { class: "destination" });
  const actions = el("div", { class: "destination-actions" });
  const body = el("div", { class: "destination-body" });
  // #1444: the host the Host metrics read covers. An empty value is not invoked; the section
  // renders its named-empty state instead.
  const hostField = { value: "" };
  const hostControl = el(
    "div",
    { class: "field" },
    el("label", { class: "field-label", for: "operations-host", text: "Host metrics host" }),
    el("input", {
      class: "inp",
      id: "operations-host",
      type: "text",
      placeholder: "a host_registry name, e.g. example",
      value: "",
      onInput: (/** @type {Event} */ event) => {
        const target = /** @type {HTMLInputElement|null} */ (event.target);
        hostField.value = target?.value ?? "";
      },
    }),
    el("button", {
      class: "button",
      type: "button",
      text: "Read the metrics",
      onClick: () => load(),
    }),
    el("p", {
      class: "field-hint",
      text: "Names the host the Host metrics read covers; leave it empty to leave that section empty.",
    }),
  );
  section.append(
    el("p", { class: "eyebrow", text: "Operations" }),
    el("h1", { text: "Operations" }),
    el("p", {
      class: "lede",
      text: "Incidents, the cluster and host reads, and the gated acts. Every write is an engine action; a destructive one opens its approval gate and changes nothing until that gate is approved.",
    }),
    actions,
    hostControl,
    body,
  );

  /** @param {string} name @param {string} label */
  function button(name, label) {
    return el("button", {
      class: "button",
      type: "button",
      text: label,
      onClick: () => ctx.shell.openAction(name, { title: label, onDone: load }),
    });
  }

  for (const [name, label] of [
    ["ops.incident", "Open an incident"],
    ["ops.mitigate", "Mitigate"],
    ["ops.postmortem", "Postmortem"],
    ["ops.resolve", "Resolve"],
    ["ops.triage", "Triage an interruption"],
    ["ops.k8s_flag_flip", "Flip a flag"],
    ["ops.host_restart_unit", "Restart a unit"],
  ]) {
    if (ctx.hasAction(name)) actions.append(button(name, label));
  }

  /** @type {OperationSection[]} */
  const specs = [
    {
      // #1388: the tenant's incidents across every board — the desk's queue. A card-scoped
      // write still takes the incident id its sheet carries.
      title: "Incident queue",
      action: "incidents.list",
      input: { limit: 50 },
      empty: "No incident in this tenant.",
      labels: ["Service", "Severity", "State", "Detected"],
      testId: "operations-incidents",
      cells: (incident) => [
        text(incident, "service"),
        text(incident, "severity"),
        text(incident, "state"),
        text(incident, "detected_at"),
      ],
    },
    {
      // #1388: the published procedures a triage may select as its remedy (SPEC_V2 §9.2).
      title: "Runbooks",
      action: "runbooks.list",
      input: { limit: 50 },
      empty: "No published runbook in this tenant.",
      labels: ["Title", "Key", "Version"],
      testId: "operations-runbooks",
      cells: (runbook) => [text(runbook, "title"), text(runbook, "key"), String(runbook?.version ?? "—")],
    },
    {
      title: "Pods",
      action: "ops.k8s_pods",
      input: { namespace: "conveyor", limit: 50 },
      empty: "No pod in the conveyor namespace.",
      labels: ["Name", "Phase"],
      testId: "operations-pods",
      cells: (pod) => [text(pod?.metadata, "name"), text(pod?.status, "phase")],
    },
    {
      title: "Events",
      action: "ops.k8s_events",
      input: { namespace: "conveyor", limit: 50 },
      empty: "No event in the conveyor namespace.",
      labels: ["Reason", "Object", "Message"],
      testId: "operations-events",
      cells: (event) => [text(event, "reason"), involved(event), text(event, "message")],
    },
    {
      title: "CI",
      action: "ops.git_ci_status",
      input: {},
      empty: "No CI run came back.",
      labels: ["Run", "Branch", "Status", "Conclusion"],
      testId: "operations-ci",
      pick: (output) => (Array.isArray(output?.runs) ? output.runs : []),
      cells: (run) => [
        text(run, "name"),
        text(run, "head_branch"),
        text(run, "status"),
        text(run, "conclusion"),
      ],
    },
    {
      title: "Deployments",
      action: "ops.k8s_deployments",
      input: { namespace: "conveyor" },
      empty: "No deployment in the conveyor namespace.",
      labels: ["Name", "Ready"],
      testId: "operations-deployments",
      cells: (deployment) => [text(deployment?.metadata, "name"), ready(deployment)],
    },
    {
      title: "Flux",
      action: "ops.k8s_flux_status",
      input: {},
      empty: "No Kustomization came back.",
      labels: ["Kustomization", "Ready", "Message"],
      testId: "operations-flux",
      cells: (kustomization) => {
        const condition = fluxCondition(kustomization);
        return [
          text(kustomization?.metadata, "name"),
          text(condition, "status"),
          text(condition, "message"),
        ];
      },
    },
    {
      // #1444: the CPU, memory and disk the estate read reports for the host named above the
      // sections. An empty name renders the section's empty state instead of invoking.
      title: "Host metrics",
      action: "ops.host_metrics",
      input: () => ({ host: hostField.value }),
      requiresHost: true,
      empty: "No metrics came back for that host.",
      labels: ["Host", "CPU load (1m)", "Memory used", "Disk available"],
      testId: "operations-host-metrics",
      pick: (output) => [output],
      cells: (metric) => [
        text(metric, "host"),
        String(metric?.cpu?.load_1 ?? "—"),
        String(metric?.memory?.used_bytes ?? "—"),
        String(metric?.disk?.available_bytes ?? "—"),
      ],
    },
    {
      // #1444: the dependency registry's health, one row per registered dependency.
      title: "Dependency health",
      action: "ops.dependency_health",
      input: {},
      empty: "No dependency registered in this tenant.",
      labels: ["Key", "Kind", "Status", "Reason"],
      testId: "operations-dependencies",
      pick: (output) => (Array.isArray(output?.dependencies) ? output.dependencies : []),
      cells: (dependency) => [
        text(dependency, "key"),
        text(dependency, "kind"),
        text(dependency, "status"),
        text(dependency, "reason"),
      ],
    },
    {
      // #1444: the whole stack as one row — app version, tier, the dependency summary and pods.
      title: "Whole stack",
      action: "ops.stack",
      input: {},
      empty: "No stack read came back.",
      labels: ["App version", "Tier", "Dependencies", "Pods"],
      testId: "operations-stack",
      pick: (output) => [output],
      cells: (stack) => {
        const summary = stack?.dependencies?.summary;
        const dependencyRows = Array.isArray(stack?.dependencies?.dependencies)
          ? stack.dependencies.dependencies.length
          : null;
        const dependencies =
          typeof summary?.total === "number"
            ? `${summary.up ?? 0}/${summary.down ?? 0} of ${summary.total}`
            : dependencyRows === null
              ? "—"
              : `${dependencyRows} rows`;
        const podState = text(stack?.pods, "state");
        const podReason =
          typeof stack?.pods?.reason === "string" && stack.pods.reason !== ""
            ? ` — ${stack.pods.reason}`
            : "";
        return [
          text(stack?.app, "version"),
          text(stack, "tier"),
          dependencies,
          `${podState}${podReason}`,
        ];
      },
    },
  ];

  const hosts = specs.map((spec) => {
    const block = el("section", {}, el("h2", { text: spec.title }));
    const host = el("div", {});
    block.append(host);
    body.append(block);
    return { spec, host };
  });

  async function load() {
    unconfigured = null;
    await Promise.all(hosts.map(({ spec, host }) => loadSection(ctx, host, spec)));
    if (unconfigured) {
      clear(body);
      body.append(opsGate("Operations", unconfigured));
    }
  }

  await load();
  return { element: section, title: "Operations" };
}
