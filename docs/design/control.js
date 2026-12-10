/* Build control — the build's live queue, WIP against its cap, claims, holds, terminal check
 * states, standards category coverage and canonical-vs-export record agreement.
 *
 * The data is `docs/control.json`, written by the design-pack publish from the GitHub API at
 * publish time (scripts/ci/control_snapshot.py) and served beside this page. Nothing here is a
 * fixture: an unreadable field arrives as `null` with its failure in `errors[]`, and the page
 * says "unknown" rather than inventing a number. A snapshot older than its own
 * `stale_after_seconds` is labelled STALE — the previous publish stood, and the reading is old.
 * A coverage or agreement reading that is absent or `ok: null` renders as unknown, never green.
 *
 * A cancelled check run is NOT a failure (measured 2026-12-04: four PRs' red "Check the label
 * contract" rows were cancelled runs, e.g. #1552 at 18:07Z). Runs are collapsed to the latest
 * run per check name, so a cancelled run that was re-run green reads green.
 */
"use strict";
window.ControlPack = (function () {
  const DEFAULT_STALE_SECONDS = 6 * 60 * 60;
  const BUCKETS = ["failure", "cancelled", "in-progress", "skipped", "success", "unknown"];
  // The reader-facing groups, worst first. "skipped" and "unknown" are shown only when a pull
  // request belongs to neither of the four named states.
  const GROUPS = ["failure", "cancelled", "in-progress", "success", "skipped", "unknown"];
  const GROUP_TITLE = {
    failure: "Failure",
    cancelled: "Cancelled",
    "in-progress": "In progress",
    success: "Success",
    skipped: "Skipped",
    unknown: "Unknown",
  };
  const GROUP_BLURB = {
    failure: "A check reached a failing terminal conclusion — this red is real.",
    cancelled: "Only cancelled runs are red here; a cancelled run is not a failure.",
    "in-progress": "At least one check has not reached a terminal conclusion yet.",
    success: "Every terminal check succeeded (skipped checks are listed beside it).",
    skipped: "Every check was skipped; nothing measured the pull request.",
    unknown: "No check could be read for this pull request.",
  };

  const esc = (value) =>
    String(value == null ? "" : value).replace(
      /[&<>"']/g,
      (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c],
    );
  const text = (value) => (value == null || value === "" ? "" : esc(value));

  /* ---------------------------------------------------------------- classification (pure) */

  function classify(check) {
    const status = check && check.status ? String(check.status) : "";
    const conclusion = check && check.conclusion ? String(check.conclusion) : "";
    if (status !== "completed") return "in-progress";
    if (conclusion === "success") return "success";
    if (conclusion === "cancelled") return "cancelled";
    if (
      ["failure", "timed_out", "startup_failure", "action_required"].includes(conclusion)
    )
      return "failure";
    if (["skipped", "neutral", "stale"].includes(conclusion)) return "skipped";
    return "unknown";
  }

  // Collapse repeated runs of one check to the latest run, ordered by completion, start, id —
  // a superseded cancelled run must not keep a re-run green check red.
  function latestByName(checks) {
    const latest = new Map();
    const order = (check) => [
      String(check.completed_at || ""),
      String(check.started_at || ""),
      Number(check.id || 0),
    ];
    for (const check of checks || []) {
      const key = `${check.kind || "check"}:${check.name || "unnamed"}`;
      const rank = order(check);
      const current = latest.get(key);
      if (
        !current ||
        rank[0] > current.rank[0] ||
        (rank[0] === current.rank[0] && rank[1] > current.rank[1]) ||
        (rank[0] === current.rank[0] && rank[1] === current.rank[1] && rank[2] > current.rank[2])
      )
        latest.set(key, { check, rank });
    }
    return [...latest.values()]
      .map((row) => row.check)
      .sort((a, b) => String(a.name || "").localeCompare(String(b.name || "")));
  }

  function summarise(checks) {
    const items = latestByName(checks).map((check) => ({
      ...check,
      bucket: classify(check),
    }));
    const counts = Object.fromEntries(BUCKETS.map((bucket) => [bucket, 0]));
    for (const item of items) counts[item.bucket] += 1;
    let state = "unknown";
    if (counts.failure) state = "failure";
    else if (counts["in-progress"]) state = "in-progress";
    else if (counts.cancelled) state = "cancelled";
    else if (counts.success) state = "success";
    else if (counts.skipped) state = "skipped";
    return { items, counts, state };
  }

  /* ----------------------------------------------------------------------- age (pure) */

  function parseTime(value) {
    if (!value) return null;
    const ms = Date.parse(String(value));
    return Number.isFinite(ms) ? ms : null;
  }

  function ageText(seconds) {
    if (seconds == null || !Number.isFinite(seconds) || seconds < 0) return "unknown age";
    if (seconds < 60) return "just now";
    if (seconds < 3600) return `${Math.floor(seconds / 60)} min`;
    if (seconds < 48 * 3600) return `${(seconds / 3600).toFixed(1)} h`;
    return `${Math.floor(seconds / 86400)} d`;
  }

  // `freshness(snapshot, nowMs)` -> the explicit reading age and whether it is stale. The
  // threshold travels in the snapshot so the page and its checks agree; an absent threshold
  // falls back to six hours.
  function freshness(snapshot, nowMs) {
    const measured = parseTime(snapshot && snapshot.measured_at);
    const threshold =
      snapshot && Number.isFinite(Number(snapshot.stale_after_seconds))
        ? Number(snapshot.stale_after_seconds)
        : DEFAULT_STALE_SECONDS;
    if (measured == null)
      return { measured_at: null, age_seconds: null, threshold, stale: null, text: "unknown age" };
    const age = Math.max(0, Math.floor(((nowMs == null ? Date.now() : nowMs) - measured) / 1000));
    return {
      measured_at: snapshot.measured_at,
      age_seconds: age,
      threshold,
      stale: age > threshold,
      text: ageText(age),
    };
  }

  /* ---------------------------------------------------------------------------- markup */

  const badge = (label, tone = "") => `<span class="badge ${tone}">${esc(label)}</span>`;
  const unknown = '<span class="muted">unknown — could not be read</span>';
  const mono = (value) => `<span class="mono">${esc(value)}</span>`;
  const count = (value) => (value == null ? unknown : `${Number(value)}`);
  const long = (value) =>
    `<span style="overflow-wrap:anywhere">${esc(value)}</span>`;

  function kv(pairs) {
    return `<dl class="kv">${pairs
      .map(([label, value]) => `<dt>${esc(label)}</dt><dd>${value}</dd>`)
      .join("")}</dl>`;
  }

  function panel(title, body, attr = "", right = "") {
    return `<section class="e-panel" ${attr}><div class="e-panel-head"><h2>${title}</h2>${right}</div><div class="v2-panel-body">${body}</div></section>`;
  }

  function table(heads, rows) {
    if (!rows.length) return '<div class="v2-gate">No row in this group.</div>';
    return `<div class="e-table-scroll"><table class="e-table"><thead><tr>${heads
      .map((head) => `<th>${head}</th>`)
      .join("")}</tr></thead><tbody>${rows.join("")}</tbody></table></div>`;
  }

  function checkSummary(pr) {
    if (!pr.counts) return unknown;
    const parts = [];
    for (const bucket of BUCKETS) {
      if (!pr.counts[bucket]) continue;
      const label =
        bucket === "in-progress" ? "running" : bucket === "failure" ? "failed" : bucket;
      parts.push(`${pr.counts[bucket]} ${label}`);
    }
    return parts.length ? esc(parts.join(" · ")) : unknown;
  }

  function checkNames(pr, bucket) {
    const names = (pr.checks || []).filter((check) => check.bucket === bucket).map((c) => c.name);
    if (!names.length) return "";
    return `<small class="mono" style="overflow-wrap:anywhere">${esc(bucket)}: ${esc(
      names.join(", "),
    )}</small>`;
  }

  // #2029: a claim with no open PR and no commit in seven days. An undateable claim is
  // badged "age unknown", never shown fresh.
  function staleBadge(row) {
    if (!row) return "";
    const age = Number(row.age_days);
    return row.age_days == null
      ? ` ${badge("age unknown", "amber")}`
      : ` ${badge(`stale ${Number.isFinite(age) ? age : "?"} d`, "red")}`;
  }

  function pullRow(pr) {
    const flags = [
      pr.draft ? badge("draft", "amber") : "",
      pr.hold ? badge("hold", "red") : "",
    ].join("");
    return `<tr><td><strong>#${esc(pr.number)}</strong> ${long(pr.title)} ${flags}</td><td>${mono(
      pr.head || "—",
    )}</td><td>${checkSummary(pr)}${checkNames(pr, "failure")}${checkNames(
      pr,
      "cancelled",
    )}${checkNames(pr, "in-progress")}<br /><small class="muted">${mono(
      String(pr.head_sha || "").slice(0, 9),
    )}</small></td></tr>`;
  }

  function groupSection(group, rows) {
    return panel(
      `${GROUP_TITLE[group]}<span class="mono muted" style="margin-left:8px">${rows.length}</span>`,
      `<p class="muted" style="margin-top:0">${esc(GROUP_BLURB[group])}</p>${table(
        ["Pull request", "Head", "Checks"],
        rows.map(pullRow),
      )}`,
      `id="control-group-${group}" data-control-group="${group}"`,
    );
  }

  // #1776 P4: the standards categories the seed declares against the record's artefact rows.
  // `ok: true` with the exempt zeros named (reason + owning issue); `ok: false` lists the
  // unexempt zeros; an absent or `ok: null` reading is unknown, never covered.
  function coveragePanel(coverage) {
    const attr = 'id="control-coverage" data-control-coverage="1"';
    if (!coverage || typeof coverage !== "object" || coverage.ok == null)
      return panel(
        "Category coverage",
        `<div class="v2-gate bad">${unknown} — the standards categories could not be compared with the record at publish time.</div>`,
        attr,
      );
    const exemptions =
      coverage.exemptions && typeof coverage.exemptions === "object"
        ? Object.entries(coverage.exemptions).sort(([a], [b]) => a.localeCompare(b))
        : [];
    const exemptList = exemptions.length
      ? `<ul class="muted" style="margin:8px 0 0 18px">${exemptions
          .map(
            ([category, entry]) =>
              `<li>${mono(category)} — ${esc(
                entry && entry.reason ? entry.reason : "no reason recorded",
              )} (owner ${esc(entry && entry.owner ? entry.owner : "unnamed")})</li>`,
          )
          .join("")}</ul>`
      : "";
    const verdict = coverage.ok
      ? `<div class="v2-gate ok"><strong>covered</strong> ${esc(
          coverage.in_scope,
        )} in-scope categories of ${esc(
          coverage.categories_total,
        )} declared carry at least one artefact row.</div>`
      : `<div class="v2-gate bad"><strong>ZERO CATEGORIES</strong> ${(coverage.zero || [])
          .map((category) => mono(category))
          .join(", ")} — in scope, no artefact row, no exemption.</div>`;
    return panel("Category coverage", verdict + exemptList, attr);
  }

  // #1776 P2/P4: the live route's canonical record against the pack's static export. The two
  // counts and the lag are always named; a divergence is "EXPORT LEADS" with the id deltas.
  function agreementPanel(agreement) {
    const attr = 'id="control-agreement" data-control-agreement="1"';
    if (!agreement || typeof agreement !== "object" || agreement.ok == null) {
      const why =
        agreement && agreement.reason
          ? ` <small class="muted">${esc(agreement.reason)}</small>`
          : "";
      return panel(
        "Record agreement",
        `<div class="v2-gate bad">${unknown} — the canonical record and its export were not compared at publish time.${why}</div>`,
        attr,
      );
    }
    const rows = kv([
      ["Canonical (live route)", count(agreement.live_count)],
      ["Static export (pack)", count(agreement.fallback_count)],
      [
        "X-Record-Lag",
        agreement.lag == null ? '<span class="muted">absent</span>' : esc(String(agreement.lag)),
      ],
    ]);
    const deltas = (values) =>
      (values || []).length ? esc(values.join(", ")) : '<span class="muted">none</span>';
    const verdict = agreement.ok
      ? `<div class="v2-gate ok"><strong>agreement</strong> the export does not lead the canonical record${
          agreement.reason ? ` — ${esc(agreement.reason)}` : ""
        }.</div>`
      : `<div class="v2-gate bad"><strong>EXPORT LEADS</strong> ${esc(
          agreement.reason || "the record copies disagree",
        )}<br />fallback-only: ${deltas(agreement.fallback_only)}<br />canonical-only: ${deltas(
          agreement.canonical_only,
        )}</div>`;
    return panel("Record agreement", rows + verdict, attr);
  }

  function render(snapshot, nowMs) {
    if (!snapshot || snapshot.schema !== "conveyor-control/v1")
      return `<div class="v2-gate bad"><strong>UNREADABLE SNAPSHOT</strong> The file does not carry the <span class="mono">conveyor-control/v1</span> schema. The page states no queue rather than inventing one.</div>`;
    const fresh = freshness(snapshot, nowMs);
    const wip = snapshot.wip || {};
    // #2029: proven-stale claims only; an unreadable stale reading is unknown, never zero.
    const staleSummary = wip.stale_claims;
    const staleCount =
      staleSummary && typeof staleSummary === "object" && staleSummary.count != null
        ? String(Number(staleSummary.count))
        : unknown;
    const wipRows = [
      ["Open pull requests", count(wip.open_pull_requests)],
      ["Real failing pull requests", count(wip.failing_pull_requests)],
      ["Cancelled-only pull requests", count(wip.cancelled_only_pull_requests)],
      ["Holds (janitor veto)", count(wip.holds)],
      ["Open units", count(wip.open_units)],
      ["Claim branches", count(wip.claim_branches)],
      ["Stale claims (7 d, no PR)", staleCount],
      ["Merge-queue entries", count(wip.queue_entries)],
      ["Measured", `${esc(snapshot.measured_at || "unknown")} · ${esc(fresh.text)}`],
    ];
    // #1776 P3/P4: the owner re-introduced the WIP cap on 2026-12-07. The cap line names the
    // count, the cap and the breach; an unread lane count is unknown, never "under cap".
    const capLine = (() => {
      if (wip.cap == null || wip.active_lanes == null)
        return '<p class="muted" style="margin-bottom:0">The WIP cap could not be read: no active-lane count was measured.</p>';
      const cap = Number(wip.cap);
      const lanes = Number(wip.active_lanes);
      const over = wip.over_cap == null ? lanes >= cap : Boolean(wip.over_cap);
      const state = over ? `over by ${Math.max(0, lanes - cap)}` : "under cap";
      return `<p class="muted" style="margin-bottom:0">cap ${esc(cap)} · ${esc(
        lanes,
      )} active lanes · ${esc(
        state,
      )}. A new claim at the cap is refused unless an audited override is recorded (owner direction 2026-12-07).</p>`;
    })();
    const wipPanel = panel(
      "Work in progress",
      kv(wipRows) + capLine,
      'id="control-wip" data-control-wip="1"',
    );

    const counts = snapshot.check_counts;
    const countsPanel = panel(
      "Terminal check states",
      (counts
        ? kv(BUCKETS.filter((bucket) => bucket in counts).map((bucket) => [
            bucket === "in-progress" ? "In progress" : bucket[0].toUpperCase() + bucket.slice(1),
            String(counts[bucket]),
          ]))
        : `<div class="v2-gate bad">${unknown} — the check runs could not be read.</div>`) +
        '<p class="muted" style="margin-bottom:0">Each check is collapsed to its latest run by name. A <span class="mono">cancelled</span> conclusion is a superseded run, not a failure; <span class="mono">skipped</span> did not measure the change.</p>',
    );

    const pulls = snapshot.pull_requests;
    const groupBlock = pulls
      ? (() => {
          const rows = pulls;
          const present = GROUPS.filter((group) =>
            rows.some((pr) => (pr.state || "unknown") === group),
          );
          return present.length
            ? present
                .map((group) =>
                  groupSection(
                    group,
                    rows.filter((pr) => (pr.state || "unknown") === group),
                  ),
                )
                .join("")
            : panel("Pull requests", '<div class="v2-gate">No open pull request was measured.</div>');
        })()
      : panel(
          "Pull requests",
          `<div class="v2-gate bad">${unknown} — the open pull requests could not be read.</div>`,
        );

    const units = snapshot.units;
    const unitsPanel = units
      ? panel(
          `Open units<span class="mono muted" style="margin-left:8px">${units.open}</span>`,
          kv(Object.entries(units.by_status || {}).map(([label, n]) => [label, String(n)])) +
            table(
              ["Unit", "Title", "Status"],
              (units.items || []).map(
                (unit) =>
                  `<tr><td><strong>#${esc(unit.number)}</strong></td><td>${long(
                    unit.title,
                  )}</td><td>${mono(unit.status)}</td></tr>`,
              ),
            ),
        )
      : panel("Open units", `<div class="v2-gate bad">${unknown} — the unit list could not be read.</div>`);

    const claims = snapshot.claims;
    const staleByRef = new Map(
      (claims && Array.isArray(claims.stale) ? claims.stale : []).map((row) => [row.ref, row]),
    );
    const claimsPanel = claims
      ? panel(
          `Claim branches<span class="mono muted" style="margin-left:8px">${claims.branch_count}</span>`,
          table(
            ["Branch", "Issue", "Head"],
            (claims.branches || []).map(
              (branch) =>
                `<tr><td>${mono(branch.ref)}${staleBadge(staleByRef.get(branch.ref))}</td><td>#${esc(branch.issue)}</td><td>${mono(
                  String(branch.head_sha || "").slice(0, 9),
                )}</td></tr>`,
            ),
          ),
        )
      : panel("Claim branches", `<div class="v2-gate bad">${unknown} — the branch list could not be read.</div>`);

    const queue = snapshot.merge_queue;
    const latency = snapshot.merge_latency;
    const queuePanel = panel(
      "Merge queue",
      (queue
        ? table(
            ["Pos", "Pull request", "State", "Waiting"],
            (queue.entries || []).map(
              (entry) =>
                `<tr><td>${esc(entry.position)}</td><td><strong>#${esc(
                  entry.number,
                )}</strong> ${long(entry.title)}</td><td>${mono(entry.state)}</td><td>${esc(
                  ageText(entry.wait_seconds),
                )}</td></tr>`,
            ),
          )
        : `<div class="v2-gate bad">${unknown} — the merge queue could not be read.</div>`) +
        `<p class="muted">Merge latency (opened → merged): ${
          latency
            ? `${esc(ageText(latency.median_open_to_merge_seconds))} median over ${esc(
                latency.sample_size,
              )} merged pull requests`
            : unknown
        }.</p>`,
    );

    const errors = Array.isArray(snapshot.errors) ? snapshot.errors : [];
    const errorsPanel = errors.length
      ? panel(
          "Unread fields",
          `<div class="v2-gate bad"><strong>KNOWN UNKNOWN</strong> These sections could not be measured at publish time; each is named so the reading is not mistaken for zero.<ul>${errors
            .map((error) => `<li>${esc(error)}</li>`)
            .join("")}</ul></div>`,
        )
      : "";

    const staleNote =
      fresh.stale === true
        ? `<div class="v2-gate bad" id="control-stale"><strong>STALE READING</strong> Measured ${esc(
            fresh.measured_at,
          )} — ${esc(fresh.text)} ago, older than the ${esc(
            ageText(fresh.threshold),
          )} threshold. The publish that would refresh it has not run since; nothing on this page is current.</div>`
        : "";

    const readingsPanel = `<div class="v2-split">${coveragePanel(
      snapshot.coverage,
    )}${agreementPanel(snapshot.agreement)}</div>`;

    return `${staleNote}<div class="v2-split">${wipPanel}${countsPanel}</div>${readingsPanel}${groupBlock}${unitsPanel}${claimsPanel}${queuePanel}${errorsPanel}`;
  }

  function ribbon(snapshot, nowMs, target) {
    const fresh = freshness(snapshot, nowMs);
    const state = target.querySelector("#control-state");
    const measured = target.querySelector("#control-measured");
    const age = target.querySelector("#control-age");
    if (!snapshot) {
      if (state) state.textContent = "NO SNAPSHOT";
      if (measured) measured.textContent = "the publish has not written a control reading";
      if (age) age.textContent = "unknown age";
      return;
    }
    if (state) state.textContent = fresh.stale === true ? "STALE" : "MEASURED";
    if (measured) measured.textContent = snapshot.measured_at || "unknown time";
    if (age)
      age.textContent = `${fresh.text}${fresh.text === "just now" ? "" : " ago"}${
        snapshot.source_sha ? ` · ${String(snapshot.source_sha).slice(0, 9)}` : ""
      }`;
  }

  function page(api) {
    const nonce = String(Date.now()) + String(Math.random()).slice(2, 8);
    const shell = `<div class="page enterprise control-page">${api.header(
      "Build control",
      "The build's live queue, WIP against its cap, claims, holds, terminal check states, standards category coverage and canonical-vs-export record agreement, measured when the design pack was published. A cancelled run is not a failure; a reading older than its threshold is labelled stale, and an absent reading is unknown.",
      "",
      "PROGRAMME / BUILD CONTROL",
    )}<div class="v2-ribbon" role="note" id="control-ribbon"><strong id="control-state">READING</strong><span id="control-measured">docs/control.json</span><span class="v2-src" id="control-age">loading…</span></div><div id="control-body" data-control-token="${esc(nonce)}"><div class="v2-gate">Reading <span class="mono">docs/control.json</span>…</div></div></div>`;

    const url = "docs/control.json";
    const fail = (why) => {
      const body = document.getElementById("control-body");
      if (!body || body.getAttribute("data-control-token") !== nonce) return;
      body.innerHTML = `<div class="v2-gate bad"><strong>NO CONTROL SNAPSHOT</strong> ${esc(
        why,
      )}. The page states no queue rather than inventing one; it refreshes on the next design-pack publish.</div>`;
      ribbon(null, Date.now(), document);
    };
    const started = typeof fetch === "function" ? fetch(url, { cache: "no-store" }) : null;
    if (!started) {
      fail("this browser cannot read the snapshot");
    } else {
      started
        .then((response) => {
          if (!response.ok) throw new Error(`the snapshot request returned ${response.status}`);
          return response.json();
        })
        .then((snapshot) => {
          const body = document.getElementById("control-body");
          if (!body || body.getAttribute("data-control-token") !== nonce) return;
          body.innerHTML = render(snapshot, Date.now());
          ribbon(snapshot, Date.now(), document);
        })
        .catch((error) => fail(error && error.message ? error.message : "the snapshot could not be read"));
    }
    return shell;
  }

  return { page, classify, latestByName, summarise, freshness, ageText, render };
})();
