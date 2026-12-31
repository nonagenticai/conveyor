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

  /* ------------------------------------------------------- programme hierarchy */

  const PHASE_WORDS = ["Open", "Claimed", "In review", "Completed", "Not planned"];

  const emptyPhases = () => {
    const out = {};
    PHASE_WORDS.forEach((word) => {
      out[word] = 0;
    });
    return out;
  };

  /** The declared tranche number, or null when the value names no tranche. */
  function trancheNumber(value) {
    if (value == null || value === "" || typeof value === "boolean") return null;
    const number = Number(value);
    return Number.isFinite(number) ? number : null;
  }

  /** A work.progress entry (`project` or `card`) in one shape; null when absent. */
  function normalizeProgress(entry) {
    if (!entry || typeof entry !== "object") return null;
    const total = Number(entry.total || 0);
    const state = entry.state || (total > 0 ? "in_progress" : "empty");
    const scenarios =
      entry.scenarios && typeof entry.scenarios === "object"
        ? {
            evidenced: Number(entry.scenarios.evidenced || 0),
            total: Number(entry.scenarios.total || 0),
          }
        : null;
    const specs =
      entry.specs && typeof entry.specs === "object"
        ? { authored: Number(entry.specs.authored || 0), total: Number(entry.specs.total || 0) }
        : null;
    return {
      done: Number(entry.done || 0),
      total,
      state,
      scenarios,
      specs,
      unproven: Number(entry.unproven || 0),
      inconsistent: Number(entry.inconsistent || 0),
      measured: state !== "empty" && total > 0,
    };
  }

  const compactIssue = (issue) =>
    issue && typeof issue === "object" && issue.number != null
      ? {
          number: issue.number,
          title: issue.title || "",
          phase: phase(issue),
          state: issue.state || "",
          url: issue.url || null,
        }
      : null;

  function makeTranche(source, fallback, number, unassigned) {
    const from = source || {};
    const base = fallback || {};
    return {
      id:
        from.id ||
        base.id ||
        (unassigned || number == null ? "unassigned" : `tranche-${number}`),
      number: unassigned || number == null ? null : number,
      name:
        from.name ||
        base.name ||
        (unassigned || number == null ? "Unassigned" : `Tranche ${number}`),
      state: from.state != null ? from.state : base.state != null ? base.state : null,
      review_at:
        from.review_at != null
          ? from.review_at
          : base.review_at != null
            ? base.review_at
            : null,
      declared: false,
      unassigned: Boolean(unassigned),
    };
  }

  /**
   * The programme's declared structure: tranche -> project -> work package, with the evidence
   * progress the snapshot derives and every gap named rather than hidden.
   *
   * `record` is the published snapshot shape (`programme`, `msp`, `work`). When the snapshot
   * carries a derived hierarchy section (`programme.hierarchy` / `msp.hierarchy`) its membership
   * is used and normalised; otherwise projects are grouped by `meta.tranche` and a project with
   * no or invalid tranche is placed in the unassigned bucket — membership is never invented.
   */
  function programmeHierarchy(record, issues) {
    const root = record || {};
    const programme = root.programme || {};
    const msp = root.msp || {};
    const work = root.work || {};
    const allIssues = list(issues);
    const allProjects =
      list(programme.projects).length > 0
        ? list(programme.projects)
        : list(root.projects);
    const declaredTranches =
      list(msp.tranches).length > 0 ? list(msp.tranches) : list(root.tranches);
    const wbsNodes = list(
      msp.wbs_nodes || msp.wbs || root.wbs_nodes || root.wbs,
    );
    const progressRoot = work.progress || root.progress || {};
    const progressProjects = progressRoot.project || {};
    const progressCards = progressRoot.card || {};
    const hierarchySection =
      (programme && programme.hierarchy) || root.hierarchy || (msp && msp.hierarchy) || null;

    const declaredByNumber = new Map();
    declaredTranches.forEach((row) => {
      if (!row) return;
      const number = trancheNumber(row.number != null ? row.number : row.tranche);
      if (number != null && !declaredByNumber.has(number)) declaredByNumber.set(number, row);
    });
    const byId = new Map();
    const byKey = new Map();
    allProjects.forEach((row) => {
      if (!row) return;
      if (row.id != null) byId.set(String(row.id), row);
      if (row.key != null && row.key !== "") byKey.set(String(row.key), row);
    });
    const byNumber = new Map(allIssues.map((row) => [String(row && row.number), row]));

    const issueEntry = (value) => {
      if (value && typeof value === "object") return compactIssue(value);
      const row = byNumber.get(String(value));
      if (row) return compactIssue(row);
      return value == null
        ? null
        : { number: value, title: "", phase: "Unknown", state: "", url: null };
    };

    function buildProject(project, given, tranche, unassigned) {
      const ptree = tree(project, allIssues, wbsNodes, allProjects);
      const givenWps =
        given &&
        (given.workPackages ||
          given.work_packages ||
          given.wbs_work_packages ||
          (Array.isArray(given.wbs) ? given.wbs : null) ||
          (Array.isArray(given.wbs_nodes) ? given.wbs_nodes : null));

      let workPackages;
      if (Array.isArray(givenWps)) {
        workPackages = givenWps
          .filter((wp) => wp && typeof wp === "object")
          .map((wp) => {
            const id = wp.id != null ? wp.id : wp.node_id != null ? wp.node_id : "";
            const rawStatus = wp.status != null ? String(wp.status) : wp.accepted === true ? "accepted" : "open";
            const accepted = wp.accepted === true || rawStatus === "accepted";
            const cardId =
              wp.card_id != null ? wp.card_id : wp.cardId != null ? wp.cardId : null;
            const rawIssues =
              wp.issues !== undefined
                ? wp.issues
                : wp.issue_numbers !== undefined
                  ? wp.issue_numbers
                  : wp.issue !== undefined
                    ? wp.issue
                    : undefined;
            let entries;
            if (rawIssues !== undefined) {
              entries = list(rawIssues).map(issueEntry).filter(Boolean);
            } else {
              const row = ptree.rows.find((entry) => String(entry.node.id) === String(id));
              entries = row ? row.issues.map(compactIssue).filter(Boolean) : [];
            }
            const cardProgress =
              cardId != null && cardId !== ""
                ? normalizeProgress(progressCards[String(cardId)])
                : null;
            return {
              id,
              title: wp.title || wp.name || "",
              status: accepted ? "accepted" : "open",
              rawStatus,
              accepted,
              card_id: cardId == null || cardId === "" ? null : cardId,
              cardProgress,
              issues: entries,
              issueNumbers: entries.map((entry) => entry.number),
              gap: entries.length === 0 ? "no issue" : null,
            };
          });
      } else {
        workPackages = ptree.rows
          .filter((row) => row.isWorkPackage)
          .map((row) => {
            const rawStatus = row.node.status || "open";
            const accepted = rawStatus === "accepted";
            const cardId =
              row.node.card_id != null && row.node.card_id !== "" ? row.node.card_id : null;
            const entries = row.issues.map(compactIssue).filter(Boolean);
            return {
              id: row.node.id,
              title: row.node.title || row.node.name || "",
              status: accepted ? "accepted" : "open",
              rawStatus,
              accepted,
              card_id: cardId,
              cardProgress: cardId != null ? normalizeProgress(progressCards[String(cardId)]) : null,
              issues: entries,
              issueNumbers: entries.map((entry) => entry.number),
              gap: entries.length === 0 ? "no issue" : null,
            };
          });
      }

      const acceptedCount = workPackages.filter((wp) => wp.accepted).length;
      const openCount = workPackages.length - acceptedCount;

      let progressEntry;
      if (given && Object.prototype.hasOwnProperty.call(given, "progress")) {
        progressEntry = given.progress;
      } else if (given && Object.prototype.hasOwnProperty.call(given, "evidence_progress")) {
        progressEntry = given.evidence_progress;
      } else if (given && Object.prototype.hasOwnProperty.call(given, "evidence")) {
        progressEntry = given.evidence;
      } else {
        progressEntry =
          progressProjects[String(project.id)] || progressProjects[project.id] || null;
      }
      const progress = normalizeProgress(progressEntry);
      const measured = Boolean(progress && progress.measured);

      const wpNumbers = new Set();
      workPackages.forEach((wp) => {
        wp.issues.forEach((entry) => wpNumbers.add(String(entry.number)));
      });
      const projectLevelIssues = ptree.projectLevel
        .filter((entry) => !wpNumbers.has(String(entry && entry.number)))
        .map(compactIssue)
        .filter(Boolean);
      const issueCounts = emptyPhases();
      workPackages.forEach((wp) => {
        wp.issues.forEach((entry) => {
          if (Object.prototype.hasOwnProperty.call(issueCounts, entry.phase)) {
            issueCounts[entry.phase] += 1;
          }
        });
      });
      projectLevelIssues.forEach((entry) => {
        if (Object.prototype.hasOwnProperty.call(issueCounts, entry.phase)) {
          issueCounts[entry.phase] += 1;
        }
      });

      const workPackagesWithoutIssue = workPackages.filter(
        (wp) => wp.issues.length === 0,
      ).length;

      return {
        id: project.id,
        key: project.key || "",
        name: project.name || "",
        status: project.status || "",
        tranche: unassigned ? null : tranche,
        trancheId: null,
        trancheName: null,
        unassigned: Boolean(unassigned),
        workPackages,
        workPackagesTotal: workPackages.length,
        workPackagesAccepted: acceptedCount,
        workPackagesOpen: openCount,
        progress,
        measured,
        issueCounts,
        projectLevelIssues,
        delivery: ptree.delivery,
        gaps: {
          noWorkPackages: workPackages.length === 0,
          workPackagesWithoutIssue,
        },
      };
    }

    /* First: the membership (derived hierarchy when present, rows otherwise). */
    let rawBuckets = [];
    let rawUnassigned = [];

    function consumeMember(member, claimed) {
      let given = null;
      let row = null;
      if (member && typeof member === "object" && !Array.isArray(member)) {
        given = member;
        const id = member.id != null ? member.id : member.project_id;
        const key = member.key != null ? member.key : member.project_key;
        row =
          (id != null && byId.get(String(id))) ||
          (key != null && byKey.get(String(key))) ||
          null;
      } else if (member != null && member !== "") {
        const token = String(member);
        row = byId.get(token) || byKey.get(token) || null;
        if (!row) given = { id: token, key: token, name: token, status: "", meta: {} };
      }
      if (!row && !given) return null;
      if (
        row &&
        (claimed.has("id:" + row.id) ||
          (row.key != null && row.key !== "" && claimed.has("key:" + row.key)))
      ) {
        return null;
      }
      if (row) {
        if (row.id != null) claimed.add("id:" + row.id);
        if (row.key != null && row.key !== "") claimed.add("key:" + row.key);
      }
      const base =
        row ||
        {
          id: given.id != null ? given.id : given.project_id || "",
          key: given.key || "",
          name: given.name || "",
          status: given.status || "",
          meta: {},
        };
      const project = given
        ? Object.assign({}, base, {
            meta: Object.assign({}, base.meta || {}, given.meta || {}),
          })
        : base;
      return { project, given, row };
    }

    const hierarchyResult = (() => {
      const section = Array.isArray(hierarchySection)
        ? { tranches: hierarchySection }
        : hierarchySection;
      if (!section || typeof section !== "object") return null;
      const rows = Array.isArray(section.tranches)
        ? section.tranches
        : section.programme && Array.isArray(section.programme.tranches)
          ? section.programme.tranches
          : Array.isArray(section.projects)
            ? null
            : undefined;
      if (rows === undefined) return null;
      const claimed = new Set();
      const buckets = [];
      const unassigned = [];
      const bucketFor = (number, source) => {
        let bucket = buckets.find((item) => item.tranche.number === number);
        if (bucket) return bucket;
        const declared = declaredByNumber.get(number) || {};
        const tranche = makeTranche(source, declared, number, false);
        tranche.declared = declaredByNumber.has(number);
        bucket = {
          tranche,
          members: [],
          declared: declaredByNumber.has(number),
        };
        buckets.push(bucket);
        return bucket;
      };
      if (rows) {
        rows.forEach((entry) => {
          if (!entry || typeof entry !== "object") return;
          const rawNumber =
            entry.number != null ? entry.number : entry.tranche != null ? entry.tranche : null;
          const number = trancheNumber(rawNumber);
          const members = list(
            entry.projects || entry.members || entry.children || entry.work_packages,
          );
          if (number == null) {
            members.forEach((member) => {
              const consumed = consumeMember(member, claimed);
              if (consumed) unassigned.push(consumed);
            });
          } else {
            const bucket = bucketFor(number, entry);
            members.forEach((member) => {
              const consumed = consumeMember(member, claimed);
              if (consumed) bucket.members.push(consumed);
            });
          }
        });
      } else {
        list(section.projects).forEach((entry) => {
          const consumed = consumeMember(entry, claimed);
          if (!consumed) return;
          const given = entry && typeof entry === "object" ? entry : null;
          const raw =
            given && given.tranche != null
              ? given.tranche
              : given && given.tranche_number != null
                ? given.tranche_number
                : given && given.meta && given.meta.tranche != null
                  ? given.meta.tranche
                  : consumed.project && consumed.project.meta
                    ? consumed.project.meta.tranche
                    : null;
          const number = trancheNumber(raw);
          if (number == null) {
            unassigned.push(consumed);
            return;
          }
          bucketFor(number, {}).members.push(consumed);
        });
      }
      const unassignedRows = Array.isArray(section.unassigned)
        ? section.unassigned
        : section.unassigned && typeof section.unassigned === "object"
          ? list(section.unassigned.projects || section.unassigned.members)
          : [];
      unassignedRows.forEach((member) => {
        const consumed = consumeMember(member, claimed);
        if (consumed) unassigned.push(consumed);
      });
      allProjects.forEach((row) => {
        if (!row) return;
        if (
          claimed.has("id:" + row.id) ||
          (row.key != null && row.key !== "" && claimed.has("key:" + row.key))
        ) {
          return;
        }
        unassigned.push({ project: row, given: null, row });
      });
      return { buckets, unassigned };
    })();

    if (hierarchyResult) {
      rawBuckets = hierarchyResult.buckets;
      rawUnassigned = hierarchyResult.unassigned;
      const seenNumbers = new Set(rawBuckets.map((bucket) => bucket.tranche.number));
      declaredByNumber.forEach((row, number) => {
        if (seenNumbers.has(number)) return;
        rawBuckets.push({
          tranche: Object.assign(makeTranche({}, row, number, false), { declared: true }),
          members: [],
          declared: true,
        });
      });
    } else {
      const bucketsByNumber = new Map();
      declaredByNumber.forEach((row, number) => {
        bucketsByNumber.set(number, {
          tranche: Object.assign(makeTranche({}, row, number, false), { declared: true }),
          members: [],
          declared: true,
        });
      });
      allProjects.forEach((project) => {
        if (!project) return;
        const given = null;
        const raw =
          project.meta && project.meta.tranche != null
            ? project.meta.tranche
            : project.tranche != null
              ? project.tranche
              : null;
        const number = trancheNumber(raw);
        if (number == null) {
          rawUnassigned.push({ project, given, row: project });
          return;
        }
        if (!bucketsByNumber.has(number)) {
          bucketsByNumber.set(number, {
            tranche: Object.assign(makeTranche({}, null, number, false), { declared: false }),
            members: [],
            declared: false,
          });
        }
        bucketsByNumber.get(number).members.push({ project, given, row: project });
      });
      rawBuckets = [...bucketsByNumber.values()];
    }

    const buckets = rawBuckets
      .map((bucket) => {
        const projects = bucket.members
          .map(({ project, given }) =>
            buildProject(
              project,
              given,
              bucket.tranche.number,
              false,
            ),
          )
          .sort(
            (a, b) =>
              String(a.key || "").localeCompare(String(b.key || "")) ||
              String(a.id || "").localeCompare(String(b.id || "")),
          );
        projects.forEach((project) => {
          project.tranche = bucket.tranche.number;
          project.trancheId = bucket.tranche.id;
          project.trancheName = bucket.tranche.name;
        });
        return Object.assign({}, bucket.tranche, {
          projects,
          totals: bucketTotals(projects),
        });
      })
      .sort((a, b) => {
        if (a.number == null && b.number == null) return 0;
        if (a.number == null) return 1;
        if (b.number == null) return -1;
        return a.number - b.number;
      });

    if (rawUnassigned.length) {
      const projects = rawUnassigned
        .map(({ project, given }) => buildProject(project, given, null, true))
        .sort(
          (a, b) =>
            String(a.key || "").localeCompare(String(b.key || "")) ||
            String(a.id || "").localeCompare(String(b.id || "")),
        );
      projects.forEach((project) => {
        project.tranche = null;
        project.trancheId = "unassigned";
        project.trancheName = "Unassigned";
      });
      const bucket = Object.assign(makeTranche({}, null, null, true), {
        projects,
        totals: bucketTotals(projects),
      });
      buckets.push(bucket);
    }

    function bucketTotals(projects) {
      const totals = {
        projects: projects.length,
        workPackages: 0,
        workPackagesAccepted: 0,
        workPackagesOpen: 0,
        workPackagesWithoutIssue: 0,
        measuredProjects: 0,
        unmeasuredProjects: 0,
        evidenceDone: 0,
        evidenceTotal: 0,
        issues: 0,
      };
      projects.forEach((project) => {
        totals.workPackages += project.workPackagesTotal;
        totals.workPackagesAccepted += project.workPackagesAccepted;
        totals.workPackagesOpen += project.workPackagesOpen;
        totals.workPackagesWithoutIssue += project.gaps.workPackagesWithoutIssue;
        if (project.measured) totals.measuredProjects += 1;
        else totals.unmeasuredProjects += 1;
        if (project.progress) {
          totals.evidenceDone += project.progress.done;
          totals.evidenceTotal += project.progress.total;
        }
        totals.issues += Object.values(project.issueCounts).reduce((sum, n) => sum + n, 0);
      });
      return totals;
    }

    const flatProjects = buckets.flatMap((bucket) => bucket.projects);
    const numericBuckets = buckets.filter((bucket) => !bucket.unassigned);
    const unassignedBucket = buckets.find((bucket) => bucket.unassigned) || null;

    const globalTree = tree(
      allProjects[0] || { id: "__programme__", key: "", meta: {} },
      allIssues,
      wbsNodes,
      allProjects,
    );
    const issuesWithoutProject = globalTree.programmeLevel.map((row) => row && row.number);
    const malformedWpLabels = wpLabelProblems(wbsNodes, allIssues, allProjects);

    const noWorkPackages = flatProjects
      .filter((project) => project.workPackagesTotal === 0)
      .map((project) => project.key || project.id);
    const workPackagesWithoutIssue = [];
    flatProjects.forEach((project) => {
      project.workPackages.forEach((wp) => {
        if (wp.issues.length) return;
        workPackagesWithoutIssue.push({
          projectId: project.id,
          projectKey: project.key || project.id,
          wpId: wp.id,
          title: wp.title,
        });
      });
    });
    const projectsWithoutTranche = flatProjects
      .filter((project) => project.unassigned)
      .map((project) => project.key || project.id);

    const gapCounts = {
      noWorkPackages: noWorkPackages.length,
      workPackagesWithoutIssue: workPackagesWithoutIssue.length,
      projectsWithoutTranche: projectsWithoutTranche.length,
      issuesWithoutProject: issuesWithoutProject.length,
      malformedWpLabels: malformedWpLabels.length,
    };
    const totalGaps = Object.values(gapCounts).reduce((sum, n) => sum + n, 0);

    const gapClasses = [
      {
        key: "noWorkPackages",
        label: "Projects with no WBS work packages",
        count: gapCounts.noWorkPackages,
        samples: noWorkPackages.slice(0, 8),
      },
      {
        key: "workPackagesWithoutIssue",
        label: "Work packages with no issue",
        count: gapCounts.workPackagesWithoutIssue,
        samples: workPackagesWithoutIssue
          .slice(0, 8)
          .map((item) => `${item.projectKey}: ${item.title || item.wpId}`),
      },
      {
        key: "projectsWithoutTranche",
        label: "Projects with no tranche",
        count: gapCounts.projectsWithoutTranche,
        samples: projectsWithoutTranche.slice(0, 8),
      },
      {
        key: "issuesWithoutProject",
        label: "Issues with no project (programme-level)",
        count: gapCounts.issuesWithoutProject,
        samples: issuesWithoutProject.slice(0, 8).map((number) => `#${number}`),
      },
      {
        key: "malformedWpLabels",
        label: "Malformed or orphan wp: labels",
        count: gapCounts.malformedWpLabels,
        samples: malformedWpLabels
          .slice(0, 8)
          .map((item) => `#${item.number} ${item.label} (${item.reason})`),
      },
    ];

    const issuePhases = emptyPhases();
    flatProjects.forEach((project) => {
      PHASE_WORDS.forEach((word) => {
        issuePhases[word] += project.issueCounts[word] || 0;
      });
    });

    const totals = {
      tranches: numericBuckets.length,
      declaredTranches: declaredByNumber.size,
      buckets: buckets.length,
      projects: flatProjects.length,
      projectsWithWorkPackages: flatProjects.filter((p) => p.workPackagesTotal > 0).length,
      projectsWithoutWorkPackages: gapCounts.noWorkPackages,
      unassignedProjects: projectsWithoutTranche.length,
      workPackages: totalWorkPackages(flatProjects),
      workPackagesAccepted: flatProjects.reduce((sum, p) => sum + p.workPackagesAccepted, 0),
      workPackagesOpen: flatProjects.reduce((sum, p) => sum + p.workPackagesOpen, 0),
      workPackagesWithIssue:
        totalWorkPackages(flatProjects) - gapCounts.workPackagesWithoutIssue,
      workPackagesWithoutIssue: gapCounts.workPackagesWithoutIssue,
      measuredProjects: flatProjects.filter((p) => p.measured).length,
      unmeasuredProjects: flatProjects.filter((p) => !p.measured).length,
      evidenceDone: flatProjects.reduce(
        (sum, p) => sum + (p.progress ? p.progress.done : 0),
        0,
      ),
      evidenceTotal: flatProjects.reduce(
        (sum, p) => sum + (p.progress ? p.progress.total : 0),
        0,
      ),
      issuesLinked: Object.values(issuePhases).reduce((sum, n) => sum + n, 0),
      issuePhases,
      gaps: totalGaps,
    };

    function totalWorkPackages(projects) {
      return projects.reduce((sum, project) => sum + project.workPackagesTotal, 0);
    }

    return {
      source: hierarchyResult ? "hierarchy" : "derived",
      tranches: buckets,
      unassigned: unassignedBucket,
      projects: flatProjects,
      totals,
      issuePhases,
      gaps: {
        noWorkPackages: { count: gapCounts.noWorkPackages, projects: noWorkPackages },
        workPackagesWithoutIssue: {
          count: gapCounts.workPackagesWithoutIssue,
          items: workPackagesWithoutIssue,
        },
        projectsWithoutTranche: {
          count: gapCounts.projectsWithoutTranche,
          projects: projectsWithoutTranche,
        },
        issuesWithoutProject: {
          count: gapCounts.issuesWithoutProject,
          numbers: issuesWithoutProject,
        },
        malformedWpLabels: {
          count: gapCounts.malformedWpLabels,
          items: malformedWpLabels,
        },
      },
      gapCounts,
      gapClasses,
      totalGaps,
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
    programmeHierarchy,
  };
})();
