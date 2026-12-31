// The Modes destination (#2377 U2): the autonomy dial over the seven capability domains. Reads
// `capability_domains.list`, `capabilities.list` and `authority.autonomy`; the ceiling write is
// the schema sheet for `authority.autonomy_set`, never a second control.

import { mapLimit } from "../api/limit.js";
import { el, rows, text } from "../dom.js";

/** The most dial reads in flight at once: one capability is one read, and a tenant has dozens. */
const DIAL_READS = 6;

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
      el(
        "tr",
        {},
        ...cells.map((cell) =>
          cell instanceof Node ? el("td", {}, cell) : el("td", { text: String(cell) }),
        ),
      ),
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
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Govern & design" }),
    el("h1", { text: "Modes" }),
    el("p", {
      class: "lede",
      text: "Each capability's derived autonomy mode: Prohibited, Off, Assist, Approval or Automatic, set by the stored ceiling and the grant above write.",
    }),
  );

  const reads = ["capability_domains.list", "capabilities.list", "authority.autonomy"];
  if (!reads.some((name) => ctx.hasAction(name))) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "capability_domains.list is not in this role's manifest; the autonomy dial appears when the capability family is granted.",
        }),
      ),
    );
    return { element: section, title: "Modes" };
  }

  const body = el("div", {});
  section.append(body);

  try {
    /** @param {string} name @param {Record<string, unknown>} input */
    const list = async (name, input) =>
      ctx.hasAction(name) ? rows((await ctx.api.invoke(name, input)).output) : [];
    const [domains, capabilities] = await Promise.all([
      list("capability_domains.list", {}),
      list("capabilities.list", { limit: 200 }),
    ]);

    const modes = new Map();
    if (ctx.hasAction("authority.autonomy")) {
      await mapLimit(capabilities, DIAL_READS, async (capability) => {
        const id = text(capability, "id");
        if (id === "—") return;
        try {
          const answer = await ctx.api.invoke("authority.autonomy", { capability_id: id });
          modes.set(id, answer.output ?? {});
        } catch {
          // One capability's dial read failing leaves the others visible.
        }
      });
    }

    if (domains.length > 0) {
      const counts = new Map();
      for (const capability of capabilities) {
        const domainId = capability?.domain_id;
        if (typeof domainId === "string" && domainId !== "") {
          counts.set(domainId, (counts.get(domainId) ?? 0) + 1);
        }
      }
      body.append(
        table(
          "Capability domains",
          ["Code", "Label", "Capabilities"],
          domains.map((domain) => [
            text(domain, "code"),
            text(domain, "label"),
            String(counts.get(text(domain, "id")) ?? 0),
          ]),
          "modes-domains",
        ),
      );
    }

    if (capabilities.length > 0) {
      const canSet = ctx.hasAction("authority.autonomy_set");
      body.append(
        table(
          "Capabilities",
          ["Code", "Label", "Mode", "Ceiling", "Decided by", "Change"],
          capabilities.map((capability) => {
            const id = text(capability, "id");
            const mode = modes.get(id) ?? {};
            const change = canSet
              ? el("button", {
                  class: "button small",
                  type: "button",
                  text: "Set autonomy",
                  onClick: () =>
                    ctx.shell.openAction("authority.autonomy_set", {
                      title: `Set autonomy for ${text(capability, "label")}`,
                      initial: { capability_id: id, ceiling: typeof mode?.ceiling === "string" && mode.ceiling ? mode.ceiling : "assist" },
                    }),
                })
              : "—";
            return [
              text(capability, "code"),
              text(capability, "label"),
              text(mode, "mode"),
              text(mode, "ceiling"),
              text(mode, "decided_by"),
              change,
            ];
          }),
          "modes-capabilities",
        ),
      );
    }

    if (domains.length === 0 && capabilities.length === 0) {
      body.append(el("p", { class: "empty", text: "No capability domain is defined for this tenant yet." }));
    }
  } catch (error) {
    body.append(ctx.shell.problemPanel(error));
  }
  return { element: section, title: "Modes" };
}
