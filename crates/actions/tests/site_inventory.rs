//! The Wave 0 site and chat-bridge inventory document (#2383) carries the measured evidence its
//! acceptance scenarios claim. These are offline document-contract tests: they prove every table
//! row is complete and every measured fact carries its command, not that the external estate
//! still answers the same way today.

const DOC: &str = include_str!("../../../docs/plans/web-presence/site-parity-inventory.md");

fn between(start: &str, end: &str) -> &'static str {
    let from = DOC
        .find(start)
        .unwrap_or_else(|| panic!("the inventory document has no {start:?}"));
    let rest = &DOC[from + start.len()..];
    let to = rest
        .find(end)
        .unwrap_or_else(|| panic!("the inventory document has no {end:?} after {start:?}"));
    &rest[..to]
}

fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

fn is_separator(line: &str) -> bool {
    line.trim().trim_matches('|').split('|').all(|cell| {
        let cell = cell.trim();
        cell.len() >= 3 && cell.chars().all(|ch| matches!(ch, '-' | ':'))
    })
}

/// Header cells plus every data row of every Markdown table in `section`.
fn tables(section: &str) -> Vec<(Vec<String>, Vec<Vec<String>>)> {
    let mut out = Vec::new();
    let mut header: Option<Vec<String>> = None;
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut in_table = false;
    for line in section.lines() {
        if line.trim_start().starts_with('|') {
            if !in_table {
                in_table = true;
                header = Some(cells(line));
                rows.clear();
            } else if is_separator(line) {
                continue;
            } else {
                rows.push(cells(line));
            }
        } else if in_table {
            in_table = false;
            if let Some(header) = header.take() {
                out.push((header, std::mem::take(&mut rows)));
            }
        }
    }
    if in_table {
        if let Some(header) = header.take() {
            out.push((header, rows));
        }
    }
    out
}

// @verify=inventory-host-source-of-truth
#[test]
fn host_source_of_truth() {
    let hosts = between("## 1.", "## 2.");
    assert!(
        hosts.contains("Command: `git -C gitops-production grep"),
        "the host table records its source command"
    );
    let (header, rows) = tables(hosts).into_iter().next().expect("the host table");
    assert_eq!(
        header,
        vec![
            "host",
            "tunnel",
            "VirtualService",
            "backend (ns/svc:port)",
            "repo"
        ]
    );
    assert!(rows.len() >= 10, "the table names every in-scope host");
    for row in &rows {
        assert_eq!(row.len(), 5, "a complete host row: {row:?}");
        assert!(
            row.iter().all(|cell| !cell.is_empty()),
            "every host cell is filled or names its gap: {row:?}"
        );
    }
    for host in [
        "nonagentic.ai",
        "web-chat.nonagentic.ai",
        "raisemytickets.com",
        "chat.raisemytickets.com",
        "merqi.nl",
        "poppy.nonagentic.ai",
        "chat.nonagentic.ai",
        "cust.nonagentic.ai",
    ] {
        assert!(
            rows.iter().any(|row| row[0].contains(host)),
            "the host table names {host}"
        );
    }
    // The image table and the named gaps the plan's one-Deployment phrasing hides.
    let images = tables(hosts)
        .into_iter()
        .nth(1)
        .expect("the live-image table");
    assert_eq!(images.0, vec!["workload", "image"]);
    assert!(
        images.1.len() >= 8,
        "the live-image table dumps every workload"
    );
    assert!(hosts.contains("Named gaps in this table"));
    assert!(hosts.contains("Build command and image digest per site: §4"));
}

// @verify=inventory-reproduction-commands
#[test]
fn reproduction_commands() {
    for command in [
        "git -C gitops-production grep",
        "kubectl get deploy -A -o json",
        "curl -sS https://nonagentic.ai/llms.txt",
        "git ls-remote --heads origin",
        "git ls-tree -r --name-only origin/main",
        "git show origin/main:",
        "`make build`",
        "`make verify`",
    ] {
        assert!(
            DOC.contains(command),
            "the inventory records the command that produced its facts: {command}"
        );
    }
    // Every probe row of §2 names a non-empty command cell.
    let probes = between("## 2.", "## 3.");
    let mut checked = 0;
    for (header, rows) in tables(probes) {
        assert_eq!(header, vec!["probe", "command", "result"]);
        for row in rows {
            assert_eq!(row.len(), 3, "a complete probe row: {row:?}");
            assert!(
                !row[1].is_empty() && !row[2].is_empty(),
                "each probe row carries its command and observed result: {row:?}"
            );
            checked += 1;
        }
    }
    assert!(checked >= 25, "the probe tables carry {checked} rows");
}

// @verify=inventory-live-capability-probe
#[test]
fn live_capability_probe() {
    let probes = between("## 2.", "## 3.");
    assert!(
        probes.contains("Measured 2026-12-12"),
        "the probe results carry their measurement date"
    );
    for host in ["### 2.1", "### 2.2", "### 2.3", "### 2.4"] {
        assert!(probes.contains(host), "the probe section names {host}");
    }
    // Observed statuses are recorded, not assumed: 200, 404, 302/503 and the AG-UI refusal.
    for observed in ["`200", "**`404`**", "`302`", "**`503`**", "thread_mismatch"] {
        assert!(
            probes.contains(observed),
            "the probes record the observed result {observed}"
        );
    }
    for gap in ["404", "only `/api/*` is served"] {
        assert!(probes.contains(gap), "the probe findings name {gap}");
    }
}

// @verify=inventory-absence-is-proven
#[test]
fn absence_is_proven() {
    // The absent routes carry the probe that proved them absent, and unprobed capabilities are
    // named as gaps rather than assumed away.
    let probes = between("## 2.", "## 3.");
    for (probe, needle) in [
        ("agent hints", "`404`"),
        ("agent files", "`404`"),
        ("poppy connector root", "`404`"),
        ("newsletter", "`503`"),
    ] {
        let line = probes
            .lines()
            .find(|line| line.contains(probe))
            .unwrap_or_else(|| panic!("the probe table has a {probe} row"));
        assert!(
            line.contains(needle),
            "the {probe} row records the observed {needle}: {line}"
        );
    }
    assert!(
        probes.contains("dynamic `/agent/hints` and `/agent/files/*` routes are **absent live**"),
        "the absence finding names the routes and the reason"
    );
    let permissions = between("### 3.1a", "### 3.2");
    assert!(permissions.contains("No capability"));
    assert!(permissions.contains("is fully homed today"));
    assert!(
        permissions.matches("not probed").count() >= 3,
        "unprobed capabilities are named as gaps, not claimed"
    );
    assert!(DOC.contains("git show origin/main:src/"));
}

// @verify=inventory-retirement-permission
#[test]
fn retirement_permission() {
    let permissions = between("### 3.1a", "### 3.2");
    let (header, rows) = tables(permissions)
        .into_iter()
        .next()
        .expect("the retirement-permission table");
    assert_eq!(
        header,
        vec![
            "capability",
            "live today (probe)",
            "planned home",
            "permission now"
        ]
    );
    assert!(rows.len() >= 10, "every capability is dispositioned");
    for row in &rows {
        assert_eq!(row.len(), 4, "a complete permission row: {row:?}");
        let permission = row[3].to_lowercase();
        assert!(
            permission.contains("no") || permission.contains("partial"),
            "no capability may claim a full home without a passing probe: {row:?}"
        );
        assert!(
            !permission.contains("**yes**") && !permission.starts_with("yes"),
            "a capability claims a home only with a passing probe: {row:?}"
        );
    }
    assert!(
        rows.iter().any(|row| row[3].contains("**partial**")),
        "the static agent-discovery half is named partial"
    );
    assert!(
        permissions.contains("chat-bridge can be archived only after Waves 1–3"),
        "the consequence for retirement is stated"
    );
}

// @verify=inventory-branch-disposition
#[test]
fn branch_disposition() {
    let disposition = between("### 3.2", "## 4.");
    assert!(disposition.contains("chat-bridge — 27 live branches, 26 merged"));
    assert!(
        disposition
            .contains("nonagentic_homepage — 32 live branches, 27 merged, 2 open PRs, 3 unmerged")
    );
    let chat_start = disposition
        .find("chat-bridge — 27 live branches")
        .expect("the chat-bridge table lead");
    let home_start = disposition
        .find("nonagentic_homepage — 32 live branches")
        .expect("the homepage table lead");
    let chat = &disposition[chat_start..home_start];
    let home = &disposition[home_start..];

    let (header, chat_rows) = tables(chat).into_iter().next().expect("chat-bridge table");
    assert_eq!(
        header,
        vec!["branch", "last commit", "merged", "PR", "disposition"]
    );
    assert_eq!(
        chat_rows.len(),
        27,
        "every live chat-bridge branch is listed"
    );

    let (header, home_rows) = tables(home).into_iter().next().expect("homepage table");
    assert_eq!(
        header,
        vec!["branch", "last commit", "merged", "PR", "disposition"]
    );
    assert_eq!(home_rows.len(), 32, "every live homepage branch is listed");

    for row in chat_rows.iter().chain(home_rows.iter()) {
        assert_eq!(row.len(), 5, "a complete disposition row: {row:?}");
        let disposition = row[4].to_lowercase().replace('*', "");
        assert!(
            disposition.starts_with("drop")
                || disposition.starts_with("join")
                || disposition.starts_with("inspect"),
            "every row carries one of merge/drop/join/inspect: {row:?}"
        );
    }
    assert!(
        chat_rows
            .iter()
            .chain(home_rows.iter())
            .any(|row| row[4].to_lowercase().replace('*', "").starts_with("join")),
        "open-PR branches are dispositioned join"
    );
    assert!(
        chat_rows.iter().chain(home_rows.iter()).any(|row| row[4]
            .to_lowercase()
            .replace('*', "")
            .starts_with("inspect")),
        "the unmerged no-PR branch is dispositioned inspect"
    );
}

// @verify=inventory-site-recreation-checklist
#[test]
fn site_recreation_checklist() {
    let (header, rows) = tables(DOC)
        .into_iter()
        .find(|(header, _)| {
            header.len() == 4
                && header[1] == "nonagentic.ai"
                && header[2] == "raisemytickets.com"
                && header[3] == "merqi.nl"
        })
        .expect("the recreation checklist table");
    assert_eq!(header.len(), 4);
    let required = [
        "repo HEAD measured",
        "source HTML pages (excl. `dist/`)",
        "`dist/` HTML files",
        "locales",
        "pages per locale",
        "sitemap `<loc>`",
        "hreflang alternates",
        "nginx `location` blocks",
        "`return 301`",
        "`try_files` / `alias`",
        "security headers",
        "build",
        "QA",
        "CI",
        "Python to remove",
    ];
    for key in required {
        let row = rows
            .iter()
            .find(|row| row[0] == key)
            .unwrap_or_else(|| panic!("the recreation table has a {key} row"));
        assert_eq!(row.len(), 4, "a complete recreation row: {row:?}");
        assert!(
            row[1..].iter().all(|cell| !cell.is_empty()),
            "each site cell is measured for {key}: {row:?}"
        );
    }
    assert!(
        rows.iter()
            .any(|row| row[0] == "build" && row[1].contains("make build")),
        "the build command is named for the main site"
    );
    assert!(
        rows.iter()
            .any(|row| row[0] == "QA" && row[1].contains("make verify")),
        "the QA command is named for the main site"
    );
    assert!(DOC.contains("git ls-tree -r --name-only origin/main"));
    assert!(DOC.contains("What the new stack must support"));
}
