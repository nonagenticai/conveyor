/* Portfolio — the delivery tree, the queue action and a unit's live path.

   Pure functions over rows the caller already holds: a project, its WBS nodes, the live issue
   registry and the signed-in queue. No fetch, no state, no DOM. The caller (v2.js) renders the
   HTML; `check-portfolio.cjs` exercises the same functions with fixtures.

   The three words this module refuses to invent:
   - a closed issue is **Completed**, or **Not planned** only when GitHub's `state_reason` says so;
   - an issue with no pull carries an **empty** list, never "not delivered";
   - a gap (no issue, project-level, programme-level) is **named and counted**, never hidden. */
"use strict";
window.CONVEYOR_PORTFOLIO = (function () {
  const list = (value) => (Array.isArray(value) ? value : []);
  const labelsOf = (issue) =>
    list(issue && issue.labels)
      .map((label) => (typeof label === "string" ? label : label && label.name))
      .filter(Boolean);
  const hasLabel = (issue, name) => labelsOf(issue).includes(name);
  const wireState = (issue) => String((issue && issue.state) || "").toUpperCase();

  /** The five lifecycle words the tree and its counts use. */
  function phase(issue) {
    if (!issue) return "No issue";
    const prs = list(issue.prs);
    if (wireState(issue) === "CLOSED") {
      const reason = String(issue.stateReason || issue.state_reason || "").toLowerCase();
      return reason === "not_planned" ? "Not planned" : "Completed";
    }
    if (prs.some((pull) => String(pull.state || "").toLowerCase() === "open")) return "In review";
    if (hasLabel(issue, "status:claimed")) return "Claimed";
    return wireState(issue) === "OPEN" ? "Open" : String(issue.state || "Unknown");
  }

  /** The badge tone for a phase word. */
  function tone(word) {
    if (word === "Completed" || word === "Not planned") return "";
    if (word === "In review" || word === "Claimed") return "amber";
    return "green";
  }

  /** `{"<node id>": <issue number>}` where a value may be one number or a list. */
  function linksOf(project) {
    const raw = ((project || {}).meta || {}).wbs_issues;
    return raw && typeof raw === "object" && !Array.isArray(raw) ? raw : {};
  }

  const numbersOf = (value) =>
    value == null ? [] : (Array.isArray(value) ? value : [value]).map(String);

  const WP_PREFIX = "wp:";
  const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

  /** The label an issue carries to name a work package: `wp:<node-uuid>`. */
  const wpLabel = (nodeId) => `${WP_PREFIX}${nodeId}`;

  /** The node ids an issue's `wp:` labels name (the suffix, empty ones included). */
  const wpNodeIds = (issue) =>
    labelsOf(issue)
      .filter((label) => label.startsWith(WP_PREFIX))
      .map((label) => label.slice(WP_PREFIX.length));

  /** The project keys an issue carries as labels (never `unit`, `status:*` or other labels). */
  function projectKeysOf(issue, allProjects) {
    const keys = new Set(list(allProjects).map((project) => project && project.key).filter(Boolean));
    return labelsOf(issue).filter((label) => keys.has(label));
  }

  /** Labels that name no open work package — reported, never attached. */
  function wpLabelProblems(nodes, issues, projects) {
    const problems = [];
    const byId = new Map(list(nodes).map((node) => [String(node && node.id), node]));
    const keys = list(projects).map((project) => project && project.key).filter(Boolean);
    list(issues).forEach((issue) => {
      wpNodeIds(issue).forEach((id) => {
        const number = issue && issue.number;
        if (!id) {
          problems.push({ number, label: WP_PREFIX, reason: "empty label" });
          return;
        }
        if (!UUID_RE.test(id)) {
          problems.push({ number, label: wpLabel(id), reason: "not a node UUID" });
          return;
        }
        const node = byId.get(id);
        if (!node) {
          problems.push({ number, label: wpLabel(id), reason: "unknown node" });
          return;
        }
        if (wireState(issue) === "OPEN" && node.kind !== "work_package") {
          problems.push({ number, label: wpLabel(id), reason: `open issue on a ${node.kind || "node"}` });
        }
        const project = list(projects).find((row) => row && String(row.id) === String(node.project_id));
        const issueKeys = labelsOf(issue).filter((label) => keys.includes(label));
        if (project && issueKeys.length && !issueKeys.includes(project.key)) {
          problems.push({ number, label: wpLabel(id), reason: `belongs to ${project.key}` });
        }
      });
    });
    return problems;
  }

  const ACTIVE = new Set(["Open", "Claimed", "In review"]);

  /** A project's delivery state from its work-package rows and its project-level issues. */
  function deliveryState(rows, looseIssues) {
    const work = list(rows).filter((row) => row && row.isWorkPackage);
    const loose = list(looseIssues);
    const looseActive = loose.filter((issue) => ACTIVE.has(phase(issue))).length;
    if (!work.length) {
      return {
        state: looseActive > 0 ? "In progress" : "No work packages",
        attached: 0,
        total: 0,
        inFlight: looseActive,
        done: 0,
        unattached: 0,
        unresolved: 0,
        looseActive,
      };
    }
    let attached = 0;
    let inFlight = 0;
    let done = 0;
    let unattached = 0;
    let unresolved = 0;
    work.forEach((row) => {
      const rowsOf = list(row.issues);
      if (rowsOf.length) attached += 1;
      if (list(row.unresolved).length) unresolved += 1;
      if (!rowsOf.length && !list(row.unresolved).length) unattached += 1;
      rowsOf.forEach((issue) => {
        if (ACTIVE.has(phase(issue))) inFlight += 1;
        else done += 1;
      });
    });
    let state = "Not started";
    if (inFlight > 0 || looseActive > 0) state = "In progress";
    else if (attached > 0 && unattached === 0 && unresolved === 0) state = "Complete";
    return {
      state,
      attached,
      total: work.length,
      inFlight,
      done,
      unattached,
      unresolved,
      looseActive,
    };
  }

  /**
   * One project's tree.
   *
   * `issues` is the live registry's rows; `wbs` is the project's WBS nodes; `allProjects` is the
   * programme's project rows (for the programme-level bucket). Every work package names its
   * issue or is counted as "no issue"; an issue with no node is Project-level; an issue no
   * project names is Programme-level.
   */
  function tree(project, issues, wbs, allProjects) {
    const byNumber = new Map(list(issues).map((row) => [String(row.number), row]));
    const links = linksOf(project);
    const nodes = list(wbs).filter((node) => node && node.project_id === project.id);
    const nodeIds = new Set(nodes.map((node) => String(node.id)));
    const labelled = new Map();
    list(issues).forEach((issue) => {
      wpNodeIds(issue).forEach((id) => {
        if (!nodeIds.has(id)) return;
        if (!labelled.has(id)) labelled.set(id, []);
        labelled.get(id).push(String(issue.number));
      });
    });
    const used = new Set();
    const rows = nodes.map((node) => {
      const declared = Array.from(
        new Set([...numbersOf(links[node.id]), ...(labelled.get(String(node.id)) || [])]),
      );
      declared.forEach((number) => used.add(number));
      const linked = declared.map((number) => byNumber.get(number)).filter(Boolean);
      const unresolved = declared.filter((number) => !byNumber.has(number));
      const kind = node.kind || "work_package";
      return {
        node,
        kind,
        isWorkPackage: kind === "work_package",
        planStatus: node.status || "open",
        issues: linked,
        unresolved,
        declared,
        gap: declared.length === 0 && kind === "work_package" ? "no issue" : null,
      };
    });
    const projectKey = (project || {}).key;
    const projectLevel = [];
    const seenProject = new Set();
    list(((project || {}).meta || {}).issues)
      .map((number) => byNumber.get(String(number)))
      .concat(list(issues).filter((row) => projectKey && labelsOf(row).includes(projectKey)))
      .forEach((row) => {
        if (!row || used.has(String(row.number)) || seenProject.has(String(row.number))) return;
        seenProject.add(String(row.number));
        projectLevel.push(row);
      });
    const projectKeys = new Set(list(allProjects).map((row) => row && row.key).filter(Boolean));
    const known = new Set();
    list(allProjects).forEach((row) => {
      list(((row || {}).meta || {}).issues).forEach((n) => known.add(String(n)));
      Object.values(linksOf(row)).forEach((value) =>
        numbersOf(value).forEach((n) => known.add(n)),
      );
    });
    const programmeLevel = list(issues).filter((row) => {
      if (wpNodeIds(row).length) return false;
      if (labelsOf(row).some((label) => projectKeys.has(label))) return false;
      return !known.has(String(row.number));
    });
    const knownNodeIds = new Set(list(wbs).map((node) => String(node && node.id)));
    const orphanWpLabels = [];
    list(issues).forEach((issue) => {
      wpNodeIds(issue).forEach((id) => {
        if (!knownNodeIds.has(id)) orphanWpLabels.push({ number: issue.number, label: wpLabel(id) });
      });
    });
    const counts = { Open: 0, Claimed: 0, "In review": 0, Completed: 0, "Not planned": 0 };
    [...rows.flatMap((row) => row.issues), ...projectLevel].forEach((row) => {
      const word = phase(row);
      if (Object.prototype.hasOwnProperty.call(counts, word)) counts[word] += 1;
    });
    const workPackages = rows.filter((row) => row.isWorkPackage);
    return {
      rows,
      projectLevel,
      programmeLevel,
      counts,
      delivery: deliveryState(rows, projectLevel),
      orphanWpLabels,
      gaps: {
        workPackagesWithoutIssue: workPackages.filter((row) => row.gap === "no issue").length,
        projectLevel: projectLevel.length,
        programmeLevel: programmeLevel.length,
        orphanWpLabels: orphanWpLabels.length,
      },
    };
  }

  /** The next action a queue row needs, from its GitHub facts — never from a timer. */
  function queueAction(pull) {
    if (!pull) return "—";
    const status = String(pull.mergeStateStatus || "").toUpperCase();
    if (pull.isDraft) return "ready it";
    if (status === "DIRTY") return "rebase";
    if (status === "BEHIND") return "update the branch";
    if (status === "BLOCKED") {
      const checks = pull.checks && pull.checks !== "SUCCESS" ? `checks (${pull.checks})` : "the blocker";
      return `fix ${checks}`;
    }
    if (status === "UNSTABLE") return `fix checks (${pull.checks || "failing"})`;
    if (status === "CLEAN" || String(pull.mergeable || "").toUpperCase() === "MERGEABLE") {
      return pull.armed ? "wait for the queue" : "merge now";
    }
    return "wait";
  }

  /**
   * A unit's six steps, from the issue row and (when signed in) its queue row.
   * A step GitHub does not carry is `unknown` with its reason — never a fabricated date.
   */
  function unitPath(issue, queuePull) {
    const prs = list(issue && issue.prs);
    const firstPull = prs[0] || null;
    const pull = queuePull || firstPull;
    const mergedAt = (issue && issue.mergedAt) || (prs.find((row) => row.merged) || {}).mergedAt || null;
    const checks = pull && pull.checks ? pull.checks : null;
    const steps = [
      {
        step: "Issue",
        skill: "issue-create",
        state: issue ? "done" : "unknown",
        at: (issue && issue.createdAt) || null,
        source: issue ? `#${issue.number}` : "not in the registry",
      },
      {
        step: "Claimed",
        skill: "issue-pickup",
        state: issue && (prs.length || hasLabel(issue, "status:claimed")) ? "done" : "unknown",
        at: null,
        source: "a pushed issue branch (the API carries the queue's claims, not a timestamp)",
      },
      {
        step: "PR",
        skill: "issue-deliver",
        state: pull ? "done" : issue ? "missing" : "unknown",
        at: (pull && (pull.createdAt || pull.updatedAt)) || null,
        source: (pull && pull.url) || "no pull request names this issue",
      },
      {
        step: "Checks",
        skill: "issue-deliver",
        state: checks ? (checks === "SUCCESS" ? "done" : "running") : "unknown",
        at: null,
        source: checks ? `check rollup: ${checks}` : "not carried for a closed pull",
      },
      {
        step: "Merged",
        skill: "issue-deliver",
        state: mergedAt ? "done" : wireState(issue) === "OPEN" ? "missing" : "unknown",
        at: mergedAt,
        source: mergedAt ? "mergedAt" : "no merged pull names this issue",
      },
      {
        step: "Deployed / live",
        skill: "release-manager",
        state: "unknown",
        at: null,
        source: "no receipt recorded (the release-manager's step)",
      },
    ];
    return steps;
  }

  return {
    phase,
    tone,
    tree,
    queueAction,
    unitPath,
    hasLabel,
    wpLabel,
    wpNodeIds,
    projectKeysOf,
    wpLabelProblems,
    deliveryState,
  };
})();
