//! Gap-unit key binding tests (#3415) — CI shards, merge queue, budgets and design-pack build
//! state.
//!
//! Every unbound closed-unit scenario key of the eleven reopened closed issues (#1907, #1947,
//! #1978, #1993, #2044, #2193, #2546, #2570, #2635, #2805, #3281) is literally tagged on a
//! dedicated test below. No existing successor test was edited or legacy-tagged (strict owner
//! ruling 2026-12-22), and no Python test module was added. Each test reads the actual
//! workflow/script at the repository root and/or executes the named check script or public
//! script path offline; where a scenario's scenario was superseded by the compile-once archive
//! and eight-shard design (#1893/#3374) the test asserts the successor's current public
//! behaviour/path.
//!
//! Live-only residuals are stated in the affected tests: the live GitHub actions outcomes
//! (B3.1's `workflow_dispatch` run events, suite-stays-green's 0-failure CI run, packlint.1's
//! compiling clippy verdict and PANDOC.1's release-asset download and `:latest` publish) cannot
//! be proven offline and remain CI verdicts.
//!
//! `cargo test -p conveyor-actions --test integration keybind_gap_ci`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

fn read_repo(relative: &str) -> String {
    let path = repo_root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

fn run(program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(repo_root())
        .output()
        .unwrap_or_else(|error| panic!("run {program} {args:?}: {error}"))
}

fn combined(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn run_ok(program: &str, args: &[&str], label: &str) -> String {
    let output = run(program, args);
    assert!(
        output.status.success(),
        "{label}: {program} {args:?} exited {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn run_refused(program: &str, args: &[&str], label: &str) -> String {
    let output = run(program, args);
    assert!(
        !output.status.success(),
        "{label}: {program} {args:?} was expected to refuse but exited 0\nstdout:\n{}",
        String::from_utf8_lossy(&output.stdout),
    );
    combined(&output)
}

static TEMP_SEQ: AtomicUsize = AtomicUsize::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "conveyor-keybind-ci-{label}-{}-{seq}",
            std::process::id()
        ));
        if path.exists() {
            let _ = fs::remove_dir_all(&path);
        }
        fs::create_dir_all(&path)
            .unwrap_or_else(|error| panic!("create {}: {error}", path.display()));
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn write_exec(path: &Path, contents: &str) {
    fs::write(path, contents).unwrap_or_else(|error| panic!("write {}: {error}", path.display()));
    let mut permissions = fs::metadata(path).expect("stat script").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).expect("chmod script");
}

fn write_file(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .unwrap_or_else(|error| panic!("mkdir {}: {error}", parent.display()));
    }
    fs::write(path, contents).unwrap_or_else(|error| panic!("write {}: {error}", path.display()));
}

/// A child PATH with the stub directory first and the caller's PATH retained, so the test stubs
/// shadow host tools while python3/node/awk stay resolvable on every host.
fn path_with_first(dir: &Path) -> String {
    match std::env::var("PATH") {
        Ok(existing) if !existing.is_empty() => format!("{}:{existing}", dir.display()),
        _ => format!("{}:/usr/bin:/bin", dir.display()),
    }
}

// ── workflow parsing helpers ────────────────────────────────────────────────────────────────

fn leading_spaces(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn job_block<'a>(workflow: &'a str, job: &str) -> Vec<&'a str> {
    let lines: Vec<&'a str> = workflow.lines().collect();
    let marker = format!("  {job}:");
    let start = lines
        .iter()
        .position(|line| line.trim_end() == marker)
        .unwrap_or_else(|| panic!("workflow has no `{job}:` job"));
    let mut end = lines.len();
    for (index, line) in lines.iter().enumerate().skip(start + 1) {
        if line.len() >= 3 && line.starts_with("  ") && line.as_bytes()[2] != b' ' {
            end = index;
            break;
        }
    }
    lines[start..end].to_vec()
}

fn job_text(workflow: &str, job: &str) -> String {
    job_block(workflow, job).join("\n")
}

struct Step<'a> {
    name: String,
    lines: Vec<&'a str>,
}

impl Step<'_> {
    fn text(&self) -> String {
        self.lines.join("\n")
    }
}

fn job_steps<'a>(block: &[&'a str]) -> Vec<Step<'a>> {
    let mut starts: Vec<(usize, String)> = Vec::new();
    for (index, line) in block.iter().enumerate() {
        let trimmed = line.trim_start();
        if leading_spaces(line) == 6 && trimmed.starts_with("- name:") {
            let name = trimmed.trim_start_matches("- name:").trim().to_owned();
            starts.push((index, name));
        }
    }
    let mut steps = Vec::with_capacity(starts.len());
    for (position, (start, name)) in starts.iter().enumerate() {
        let end = starts
            .get(position + 1)
            .map(|(next, _)| *next)
            .unwrap_or(block.len());
        steps.push(Step {
            name: name.clone(),
            lines: block[*start..end].to_vec(),
        });
    }
    steps
}

fn step_index(steps: &[Step], needle: &str) -> usize {
    steps
        .iter()
        .position(|step| step.name.contains(needle))
        .unwrap_or_else(|| {
            let names: Vec<&str> = steps.iter().map(|step| step.name.as_str()).collect();
            panic!("no step whose name contains {needle:?}; steps: {names:?}")
        })
}

fn yaml_block(lines: &[&str], key: &str) -> String {
    let index = lines
        .iter()
        .position(|line| line.trim_start().starts_with(key))
        .unwrap_or_else(|| panic!("no YAML key {key:?}"));
    let base = leading_spaces(lines[index]);
    let mut collected = Vec::new();
    for line in &lines[index + 1..] {
        if !line.trim().is_empty() && leading_spaces(line) <= base {
            break;
        }
        collected.push(*line);
    }
    collected.join("\n")
}

// ── #1907 shard-disk.1 ───────────────────────────────────────────────────────────────────────

/// @verify=shard-disk.1
#[test]
fn shard_disk_account_probes_before_suite_and_again_on_failure() {
    let workflow = read_repo(".github/workflows/ci-public.yml");
    let block = job_block(&workflow, "checks-shard");
    let account = yaml_block(&block, "DISK_ACCOUNT:");
    for needle in [
        "echo \"=== disk account: ${PHASE}\"",
        "df -h / /tmp || true",
        "docker system df || true",
        "du -sh /var/lib/postgresql/data /var/lib/postgresql/data/pg_wal || true",
        "select count(*)",
        "pg_database_size(datname)",
        "du -x -h -d 1 \"$GITHUB_WORKSPACE\"",
        "head -10",
        "free_kb=$(df -Pk / | awk 'NR==2 {print $4}')",
        "::warning title=Low runner disk",
        "8388608",
        "threshold 8 GB",
        "exit 0",
    ] {
        assert!(
            account.contains(needle),
            "checks-shard DISK_ACCOUNT lacks {needle:?}:\n{account}"
        );
    }
    assert!(
        !account.contains("::error"),
        "the disk account must warn, never fail:\n{account}"
    );

    let steps = job_steps(&block);
    let postgres = step_index(&steps, "start Postgres 19 and Redis");
    let before = step_index(&steps, "disk account (before the suite)");
    let suite = step_index(&steps, "nextest run");
    let failure = step_index(&steps, "disk account (on failure)");
    assert!(
        postgres < before && before < suite && suite < failure,
        "step order must be Postgres ({postgres}) < before-account ({before}) < suite ({suite}) < failure-account ({failure})"
    );
    let before_text = steps[before].text();
    assert!(before_text.contains("bash -c \"$DISK_ACCOUNT\" || true"));
    assert!(before_text.contains("PHASE: \"before the suite\""));
    assert!(before_text.contains("exit 0"));
    let failure_text = steps[failure].text();
    assert!(
        failure_text.contains("if: failure()"),
        "the failure account is guarded by if: failure():\n{failure_text}"
    );
    assert!(failure_text.contains("bash -c \"$DISK_ACCOUNT\" || true"));
    assert!(failure_text.contains("PHASE: \"on failure\""));
    assert!(failure_text.contains("exit 0"));
    assert!(
        !steps[suite].text().contains("continue-on-error"),
        "the suite step must still fail the job"
    );

    // Execute the workflow's own DISK_ACCOUNT script offline: a failing `docker` (every probe is
    // best-effort) plus a `df` reporting 1000 KB free (< 8 GB) warns and exits 0; a high-free
    // `df` prints no warning and still exits 0.
    let temp = TempDir::new("disk-account");
    let bin = temp.path().join("bin");
    fs::create_dir_all(&bin).expect("mkdir bin");
    write_exec(&bin.join("docker"), "#!/usr/bin/env bash\nexit 1\n");
    let df_script = |available: u64| {
        format!(
            "#!/usr/bin/env bash\nif [ \"${{1:-}}\" = \"-Pk\" ]; then\n  printf 'Filesystem 1024-blocks Used Available Capacity Mounted on\\n/dev/sda1 100000 10 {available} 1%% /\\n'\nelse\n  printf 'Filesystem Size Used Avail Use%% Mounted on\\n/dev/sda1 100G 90G 10G 90%% /\\n'\nfi\n"
        )
    };
    let df_path = bin.join("df");
    write_exec(&df_path, &df_script(1000));
    let workspace = temp.path().join("workspace");
    fs::create_dir_all(&workspace).expect("mkdir workspace");
    let path = path_with_first(&bin);
    let run_account = |path: &str, workspace: &Path| {
        Command::new("/bin/bash")
            .args(["-c", account.as_str()])
            .current_dir(repo_root())
            .env("PHASE", "before the suite")
            .env("GITHUB_WORKSPACE", workspace.as_os_str())
            .env("PATH", path)
            .output()
            .expect("run the disk account script")
    };
    let low = run_account(&path, &workspace);
    assert!(
        low.status.success(),
        "disk account exited {:?}: {}",
        low.status.code(),
        String::from_utf8_lossy(&low.stderr)
    );
    let low_out = String::from_utf8_lossy(&low.stdout);
    assert!(
        low_out.contains("=== disk account: before the suite"),
        "account missing its phase banner:\n{low_out}"
    );
    assert!(
        low_out.contains(
            "::warning title=Low runner disk::0 GB free on / (threshold 8 GB) before the suite"
        ),
        "low-disk warning missing (a failing docker probe must not stop it):\n{low_out}"
    );
    assert!(
        !low_out.contains("::error"),
        "the account emitted ::error:\n{low_out}"
    );

    write_exec(&df_path, &df_script(999_999_999));
    let high = run_account(&path, &workspace);
    assert!(
        high.status.success(),
        "disk account exited {:?} with ample disk: {}",
        high.status.code(),
        String::from_utf8_lossy(&high.stderr)
    );
    let high_out = String::from_utf8_lossy(&high.stdout);
    assert!(
        !high_out.contains("::warning"),
        "high-disk account warned:\n{high_out}"
    );
}

// ── #1947 gate-reclaim.1 ─────────────────────────────────────────────────────────────────────

/// @verify=gate-reclaim.1
#[test]
fn merge_group_gate_reclaims_runner_disk_before_postgres_and_suite() {
    let workflow = read_repo(".github/workflows/ci-public.yml");
    for job in ["checks-build", "checks-shard", "checks-doc"] {
        let block = job_block(&workflow, job);
        let steps = job_steps(&block);
        let reclaim = step_index(&steps, "reclaim the runner disk");
        let reclaim_text = steps[reclaim].text();
        for needle in [
            "sudo rm -rf",
            "/usr/share/dotnet",
            "/opt/ghc",
            "/usr/local/lib/android",
            "/opt/hostedtoolcache",
            "/usr/local/lib/node_modules",
            // #3332: the reclaim step removes the independent paths and prunes images in
            // parallel and reports a failed cleanup as a best-effort warning, never failing
            // the job. The contract is still "reclaim before Postgres/suite".
            "docker image prune -af",
            "::warning::reclaim: one or more cleanups failed (best effort)",
            "wait \"$pid\"",
        ] {
            assert!(
                reclaim_text.contains(needle),
                "{job}'s reclaim step lacks {needle:?}:\n{reclaim_text}"
            );
        }
        if job != "checks-doc" {
            assert!(
                reclaim_text.matches("df -h /").count() >= 2,
                "{job}'s reclaim step must print df -h / before and after:\n{reclaim_text}"
            );
        }
        let after_name = if job == "checks-build" {
            "nextest archive"
        } else {
            "start Postgres 19 and Redis"
        };
        let served = step_index(&steps, after_name);
        assert!(
            reclaim < served,
            "{job}: reclaim ({reclaim}) must run before {after_name} ({served})"
        );
        if job == "checks-shard" {
            let suite = step_index(&steps, "nextest run");
            assert!(
                reclaim < served && served < suite,
                "checks-shard order must be reclaim < Postgres < suite ({reclaim}, {served}, {suite})"
            );
        }
    }

    // The merge queue's own gate is the thin checks-merge aggregate over those reclaimed jobs.
    let merge = job_text(&workflow, "checks-merge");
    assert!(merge.contains("runs-on: ubuntu-latest"));
    assert!(merge.contains("github.event_name == 'merge_group'"));
    assert!(merge.contains(
        "needs: [classify, policy, checks-build, checks-shard, checks-doc, checks-early, shard-plan]"
    ));
    let active: String = merge
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    for forbidden in ["nextest", "gate-affected.sh", "cargo "] {
        assert!(
            !active.contains(forbidden),
            "checks-merge must be a thin aggregate; it mentions {forbidden:?}"
        );
    }
    for needle in [
        "BUILD_RESULT",
        "SHARD_RESULT",
        "DOC_RESULT",
        "checks-build finished",
        "checks-shard finished",
        "checks-doc finished",
        "not 'success'",
    ] {
        assert!(
            merge.contains(needle),
            "checks-merge lacks {needle:?}:\n{merge}"
        );
    }
}

// ── #1978 B3.1 ───────────────────────────────────────────────────────────────────────────────

/// @verify=B3.1
#[test]
fn forced_catchup_workflow_dispatches_both_daily_workflows() {
    let workflow = read_repo(".github/workflows/assurance-catchup.yml");
    for needle in [
        "cron: \"45 * * * *\"",
        "workflow_dispatch:",
        "force:",
        "type: boolean",
        "default: false",
        "actions: write",
        "contents: read",
        "python3 -I scripts/ci/assurance-catchup.py",
        "FORCE: ${{ inputs.force || 'false' }}",
        "if [ \"$FORCE\" = \"true\" ]; then args+=(--force); fi",
    ] {
        assert!(
            workflow.contains(needle),
            "assurance-catchup.yml lacks {needle:?}"
        );
    }
    assert!(
        repo_root()
            .join(".github/workflows/acceptance.yml")
            .is_file(),
        "the forced catch-up's first daily target acceptance.yml is missing"
    );
    assert!(
        repo_root()
            .join(".github/workflows/pmo-review.yml")
            .is_file(),
        "the forced catch-up's second daily target pmo-review.yml is missing"
    );

    // Offline forced dispatch: a stub `gh` records each dispatch call. With --force both daily
    // workflows are dispatched once, acceptance with its cheap schedule argument.
    // Residual: the live GitHub side (a `gh workflow run assurance-catchup.yml -f force=true`
    // on main producing event=workflow_dispatch runs for both dailies) is a CI/live proof.
    let temp = TempDir::new("assurance");
    let bin = temp.path().join("bin");
    fs::create_dir_all(&bin).expect("mkdir bin");
    let log = temp.path().join("gh.log");
    write_exec(
        &bin.join("gh"),
        "#!/usr/bin/env bash\nset -euo pipefail\nprintf '%s\\n' \"$*\" >> \"$GH_LOG\"\ncase \"${1:-} ${2:-}\" in\n  \"run list\") echo '[]' ;;\n  \"workflow run\") : ;;\n  *) echo \"gh stub unexpected: $*\" >&2; exit 9 ;;\nesac\n",
    );
    let path = path_with_first(&bin);
    let output = Command::new("python3")
        .args([
            "-I",
            "scripts/ci/assurance-catchup.py",
            "--now",
            "2026-12-09T12:00:00Z",
            "--force",
        ])
        .current_dir(repo_root())
        .env("PATH", path.as_str())
        .env("GH_LOG", log.as_os_str())
        .output()
        .expect("run assurance-catchup.py --force");
    assert!(
        output.status.success(),
        "assurance-catchup.py --force exited {:?}:\n{}",
        output.status.code(),
        combined(&output)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("acceptance.yml: forced by the operator -> dispatch"),
        "acceptance decision not named:\n{stdout}"
    );
    assert!(
        stdout.contains("pmo-review.yml: forced by the operator -> dispatch"),
        "pmo-review decision not named:\n{stdout}"
    );
    let calls = fs::read_to_string(&log).unwrap_or_default();
    let lines: Vec<&str> = calls.lines().collect();
    assert_eq!(
        lines,
        vec![
            "workflow run acceptance.yml -f skip_commands=true",
            "workflow run pmo-review.yml",
        ],
        "forced catch-up must dispatch both daily workflows once: {calls}"
    );
}

// ── #1993 suite-stays-green ──────────────────────────────────────────────────────────────────

/// @verify=suite-stays-green
#[test]
fn web_suite_uploads_playwright_evidence_and_drag_spec_waits_on_persisted_move() {
    let workflow = read_repo(".github/workflows/web.yml");
    let block = job_block(&workflow, "web-gate");
    let steps = job_steps(&block);
    let suite = step_index(&steps, "the whole Playwright suite");
    let suite_text = steps[suite].text();
    assert!(
        suite_text.contains("npx playwright test --reporter=list,junit"),
        "the full suite step lacks its reporter invocation:\n{suite_text}"
    );
    let invocation = suite_text
        .lines()
        .find(|line| line.contains("npx playwright test"))
        .expect("the suite invocation line");
    assert_eq!(
        invocation.trim(),
        "npx playwright test --reporter=list,junit",
        "the suite must run the whole Playwright suite, not a filtered subset"
    );
    assert!(suite_text.contains("PLAYWRIGHT_JUNIT_OUTPUT_NAME=test-results/junit.xml"));
    assert!(suite_text.contains("PLAYWRIGHT_CHANNEL=chromium"));
    assert!(
        !suite_text.contains("continue-on-error"),
        "a failing suite must fail the job"
    );

    let logs = step_index(&steps, "server, worker and stub logs on failure");
    assert!(logs > suite, "the failure logs step follows the suite");
    let logs_text = steps[logs].text();
    assert!(logs_text.contains("if: ${{ failure()"));
    assert!(logs_text.contains("tail -n 200 /tmp/conveyor-serve.log || true"));

    let evidence = step_index(&steps, "the Playwright evidence on failure");
    assert!(evidence > suite, "the evidence upload follows the suite");
    let evidence_text = steps[evidence].text();
    assert!(evidence_text.contains("if: ${{ failure()"));
    assert!(
        evidence_text
            .contains("uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9")
    );
    assert!(evidence_text.contains("name: web-test-results"));
    assert!(evidence_text.contains("path: apps/web/test-results/"));
    assert!(evidence_text.contains("if-no-files-found: ignore"));
    assert!(
        !evidence_text.contains("continue-on-error"),
        "the evidence upload must not mask the suite's failure"
    );

    // The drag spec waits on the persisted cards.move response and the board API read (30 s),
    // never on a fixed 10 s UI assertion after dragTo.
    let spec = read_repo("apps/web/e2e/board.spec.ts");
    let marker = "drag-waits-persisted a pointer drag";
    let start = spec
        .find(marker)
        .unwrap_or_else(|| panic!("board.spec.ts lacks {marker}"));
    let rest = &spec[start..];
    let end = rest.find("\n});").unwrap_or(rest.len());
    let drag = &rest[..end];
    for needle in [
        "/api/actions/cards.move/invocations",
        "page.waitForResponse(moveRequest",
        "card.dragTo(page.locator(\".lane\", { hasText: \"Active\" }))",
        "the pointer drag reached the wire (cards.move)",
        "expect(moved!.ok()",
        "/api/boards/${fixture.boardId}/cards?limit=200",
        "{ timeout: 30_000 }",
        ".toBe(fixture.active.id)",
    ] {
        assert!(
            drag.contains(needle),
            "the drag spec lacks {needle:?}:\n{drag}"
        );
    }
    assert!(
        !drag.contains("toBeVisible({ timeout: 10_000 })"),
        "the drag spec still has the fixed 10 s UI assertion:\n{drag}"
    );
    // Residual: the CI verdict itself (the full suite reports 0 failures) is a live GitHub
    // Actions outcome; offline this test pins the full-suite command, the failure evidence
    // upload and the drag fix that keep the suite green and diagnosable.
}

// ── #2044 packlint.1 ─────────────────────────────────────────────────────────────────────────

fn cargo_dependency_keys(manifest: &str) -> Vec<String> {
    let mut section = String::new();
    let mut keys = Vec::new();
    for line in manifest.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            section = trimmed.to_owned();
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if section != "[dependencies]" && section != "[dev-dependencies]" {
            continue;
        }
        if let Some((key, _)) = trimmed.split_once('=') {
            let key = key.trim();
            if !key.is_empty() {
                keys.push(key.to_owned());
            }
        }
    }
    keys
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries =
        fs::read_dir(dir).unwrap_or_else(|error| panic!("read_dir {}: {error}", dir.display()));
    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

fn contains_identifier(text: &str, ident: &str) -> bool {
    for (index, _) in text.match_indices(ident) {
        let before = text[..index].chars().next_back();
        let after = text[index + ident.len()..].chars().next();
        let boundary = |ch: Option<char>| ch.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        if boundary(before) && boundary(after) {
            return true;
        }
    }
    false
}

/// @verify=packlint.1
#[test]
fn conveyor_pack_has_no_unused_dependency_and_gate_check_one_lints_it_clean() {
    // The measured lint was an unused `conveyor-actions` dependency in crates/pack. The manifest
    // no longer declares it and no pack source references it.
    let manifest = read_repo("crates/pack/Cargo.toml");
    let deps = cargo_dependency_keys(&manifest);
    assert!(
        !deps.iter().any(|dep| dep == "conveyor-actions"),
        "crates/pack/Cargo.toml declares conveyor-actions again: {deps:?}"
    );
    assert!(
        deps.iter().any(|dep| dep == "conveyor-domain"),
        "crates/pack/Cargo.toml should still declare its real dependencies: {deps:?}"
    );

    let mut files = Vec::new();
    collect_rs_files(&repo_root().join("crates/pack/src"), &mut files);
    collect_rs_files(&repo_root().join("crates/pack/tests"), &mut files);
    assert!(!files.is_empty(), "crates/pack has Rust sources");
    let mut sources = String::new();
    for file in &files {
        sources.push_str(
            &fs::read_to_string(file)
                .unwrap_or_else(|error| panic!("read {}: {error}", file.display())),
        );
        sources.push('\n');
    }
    assert!(
        !contains_identifier(&sources, "conveyor_actions"),
        "crates/pack references conveyor_actions but no longer declares it"
    );
    // Every declared dependency is referenced in the crate's code/tests, so no unused-crate
    // dependency warning can come back from the gate's clippy invocation (--all-targets).
    for dep in &deps {
        let ident = dep.replace('-', "_");
        assert!(
            contains_identifier(&sources, &ident),
            "crates/pack declares unused dependency {dep} (cargo clippy would warn: unused crate dependency)"
        );
    }

    // The affected-set gate's check 1 runs clippy on the affected packages with the exact flags
    // that surfaced the warning.
    let gate = read_repo("scripts/ci/gate-affected.sh");
    assert!(
        gate.contains("args=(); for p in $PKGS; do args+=(-p \"$p\"); done"),
        "gate check 1 must pass every affected package with -p"
    );
    assert!(
        gate.contains(
            "run_check \"check 1: clippy -p $PKGS\" run_guarded clippy \"${args[@]}\" --all-targets --locked -- -D warnings"
        ),
        "gate check 1 must run clippy --all-targets --locked -- -D warnings"
    );
    assert!(
        gate.contains("PKGS=\"$(bash scripts/ci/affected.sh --base \"$BASE\" --head \"$HEAD\")\"")
    );

    // A crate change whose closure includes conveyor-pack drags it into check 1.
    let affected = run_ok(
        "bash",
        &[
            "scripts/ci/affected.sh",
            "--files",
            "crates/domain/src/lib.rs",
        ],
        "affected closure for crates/domain",
    );
    assert!(
        affected
            .split_whitespace()
            .any(|name| name == "conveyor-pack"),
        "the affected closure must include conveyor-pack: {affected}"
    );
    // Residual: the clippy exit-0 verdict needs a compiling run and is deferred to preflight /
    // CI (owner direction 2026-11-20: no local compiling build); offline the test proves the
    // unused dependency is gone and every remaining declared dependency is used.
}

// ── #2193 PANDOC.1 ───────────────────────────────────────────────────────────────────────────

/// @verify=PANDOC.1
#[test]
fn image_job_installs_pinned_pandoc_release_instead_of_distro_apt() {
    let workflow = read_repo(".github/workflows/ci-public.yml");
    for line in workflow.lines() {
        assert!(
            !(line.contains("apt-get") && line.contains("pandoc")),
            "the workflow still installs pandoc from apt: {line}"
        );
    }

    // The image job renders the design pack with the pinned pandoc before the build context.
    let image = job_block(&workflow, "image");
    let image_steps = job_steps(&image);
    let pack = step_index(&image_steps, "the design pack from its build output");
    let pack_text = image_steps[pack].text();
    assert!(pack_text.contains("tool_bin=$(bash scripts/ci/install-tool.sh pandoc)"));
    assert!(pack_text.contains("export PATH=\"${tool_bin}:${PATH}\""));
    let install_at = pack_text
        .find("install-tool.sh pandoc")
        .expect("the image step invokes install-tool.sh pandoc");
    let build_at = pack_text
        .find("bash scripts/ci/build-design-pack.sh")
        .expect("the image step builds the design pack");
    assert!(
        install_at < build_at,
        "pandoc must be installed before build-design-pack.sh: {pack_text}"
    );

    // #3332: the pack is built once by design-pack-build, which installs the pinned pandoc
    // before build_pack; the parallel design-data and design-surfaces jobs consume the
    // prebuilt artifact and install no pandoc of their own.
    assert_eq!(
        workflow
            .matches("pandoc (the pages are rendered from source)")
            .count(),
        1,
        "only design-pack-build installs pandoc; the consumers use its artifact"
    );
    let build = job_block(&workflow, "design-pack-build");
    let build_steps = job_steps(&build);
    let build_pandoc = step_index(&build_steps, "pandoc (the pages are rendered from source)");
    let build_pack = step_index(&build_steps, "build the design pack once");
    assert!(
        build_steps[build_pandoc]
            .text()
            .contains("run: bash scripts/ci/install-tool.sh pandoc")
    );
    assert!(
        build_pandoc < build_pack,
        "design-pack-build installs pinned pandoc before building the pack"
    );

    for (job, checks_name) in [
        ("design-data", "the pack's data and claims"),
        ("design-surfaces", "the pack's surfaces"),
    ] {
        let block = job_block(&workflow, job);
        let steps = job_steps(&block);
        let prebuilt = step_index(&steps, "download the prebuilt design pack");
        let checks = step_index(&steps, checks_name);
        assert!(
            prebuilt < checks,
            "{job} must unpack the prebuilt pack before its checks"
        );
        assert!(
            job_text(&workflow, job).contains("DESIGN_PACK_PREBUILT: \"1\""),
            "{job} must run with DESIGN_PACK_PREBUILT=1 so build_pack does not rebuild it"
        );
    }

    // The installer pins PANDOC_VERSION, fetches the upstream release asset, and verifies its
    // hard-coded sha256 before extracting; it never uses apt, sudo or pip.
    let installer = read_repo("scripts/ci/install-tool.sh");
    assert!(installer.contains("PANDOC_VERSION=3.14"));
    assert!(
        installer
            .contains("https://github.com/jgm/pandoc/releases/download/${PANDOC_VERSION}/${asset}")
    );
    assert!(installer.contains("if [ \"$got\" != \"$sha\" ]; then"));
    assert!(installer.contains("die \"sha256 mismatch for ${asset}"));
    let active: String = installer
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    for forbidden in ["apt-get", "sudo ", "pip "] {
        assert!(
            !active.contains(forbidden),
            "install-tool.sh must not use {forbidden:?}:\n{active}"
        );
    }
    let digests: BTreeSet<String> = installer
        .split_whitespace()
        .map(|token| token.trim_matches(|ch: char| !ch.is_ascii_hexdigit()))
        .filter(|token| token.len() == 64 && token.chars().all(|ch| ch.is_ascii_hexdigit()))
        .map(|token| token.to_owned())
        .collect();
    assert!(
        digests.len() >= 4,
        "install-tool.sh must carry a sha256 per release asset; found {digests:?}"
    );

    // Offline: the installer's pinned-version contract on PATH.
    let temp = TempDir::new("pandoc");
    let bin = temp.path().join("bin");
    fs::create_dir_all(&bin).expect("mkdir bin");
    let stub = bin.join("pandoc");
    write_exec(
        &stub,
        "#!/usr/bin/env bash\nif [ \"${1:-}\" = \"--version\" ]; then echo \"pandoc 3.14\"; fi\n",
    );
    let path = path_with_first(&bin);
    let run_installer = |args: &[&str]| {
        Command::new("/bin/bash")
            .arg("scripts/ci/install-tool.sh")
            .args(args)
            .current_dir(repo_root())
            .env("PATH", path.as_str())
            .env_remove("GITHUB_PATH")
            .output()
            .expect("run install-tool.sh")
    };
    let good = run_installer(&["pandoc"]);
    assert!(
        good.status.success(),
        "pinned pandoc on PATH was refused: {}",
        combined(&good)
    );
    let stdout = String::from_utf8_lossy(&good.stdout);
    assert_eq!(
        stdout.trim(),
        bin.to_string_lossy().as_ref(),
        "the installer prints the pinned bin dir"
    );
    assert!(
        combined(&good).contains("pandoc 3.14 already on PATH"),
        "idempotent path not named: {}",
        combined(&good)
    );

    write_exec(
        &stub,
        "#!/usr/bin/env bash\nif [ \"${1:-}\" = \"--version\" ]; then echo \"pandoc 3.7.0.2\"; fi\n",
    );
    let wrong = run_installer(&["pandoc"]);
    assert!(
        !wrong.status.success(),
        "an unpinned pandoc on PATH must be refused"
    );
    assert!(
        combined(&wrong).contains("the gate pins 3.14"),
        "wrong-version refusal does not name the pin: {}",
        combined(&wrong)
    );

    let unknown = run_installer(&["not-a-tool"]);
    assert!(!unknown.status.success());
    assert!(combined(&unknown).contains("unknown tool: not-a-tool"));

    let usage = run_installer(&[]);
    assert!(!usage.status.success());
    assert!(combined(&usage).contains("usage: install-tool.sh"));

    // Residual: the actual release-asset download/extraction and the `:latest` image publish
    // are network/CI outcomes; offline this test proves the pin, hash verification contract and
    // the workflow installs it in every design-pack job instead of apt.
}

// ── shared workspace / shard helpers (#2546, #2635, #2805, #3281) ────────────────────────────

fn workspace_targets() -> BTreeMap<String, (BTreeSet<String>, bool)> {
    let metadata = run_ok(
        "cargo",
        &["metadata", "--no-deps", "--format-version", "1"],
        "cargo metadata --no-deps",
    );
    let value: Value = serde_json::from_str(&metadata).expect("parse cargo metadata");
    let members: BTreeSet<String> = value["workspace_members"]
        .as_array()
        .expect("workspace_members")
        .iter()
        .map(|id| id.as_str().expect("workspace member id").to_owned())
        .collect();
    let mut targets = BTreeMap::new();
    for package in value["packages"]
        .as_array()
        .expect("cargo metadata packages")
    {
        let id = package["id"].as_str().expect("package id");
        if !members.contains(id) {
            continue;
        }
        let name = package["name"].as_str().expect("package name").to_owned();
        let mut tests = BTreeSet::new();
        let mut has_lib = false;
        for target in package["targets"].as_array().expect("package targets") {
            let kinds: Vec<&str> = target["kind"]
                .as_array()
                .expect("target kinds")
                .iter()
                .map(|kind| kind.as_str().expect("target kind"))
                .collect();
            if kinds.contains(&"test") {
                tests.insert(
                    target["name"]
                        .as_str()
                        .expect("test target name")
                        .to_owned(),
                );
            }
            if kinds.iter().any(|kind| {
                matches!(
                    *kind,
                    "lib" | "proc-macro" | "rlib" | "dylib" | "cdylib" | "staticlib"
                )
            }) {
                has_lib = true;
            }
        }
        targets.insert(name, (tests, has_lib));
    }
    assert!(
        targets.contains_key("conveyor-actions"),
        "the conveyor workspace metadata must include conveyor-actions"
    );
    targets
}

fn shard_packages_json(args: &[&str]) -> Value {
    let mut full = vec!["scripts/ci/shard_packages.py"];
    full.extend_from_slice(args);
    let output = run("python3", &full);
    assert!(
        output.status.success(),
        "shard_packages.py {args:?} exited {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("parse shard_packages.py {args:?} JSON: {error}"))
}

fn shard_packages_refused(args: &[&str], label: &str) -> String {
    let mut full = vec!["scripts/ci/shard_packages.py"];
    full.extend_from_slice(args);
    run_refused("python3", &full, label)
}

/// Assert the full four-shard assignment is disjoint, covers every workspace package's test
/// targets and lib exactly once, is non-empty, and return the shard weights.
fn assert_full_assignment(
    json: &Value,
    targets: &BTreeMap<String, (BTreeSet<String>, bool)>,
) -> Vec<i64> {
    assert_eq!(json["mode"].as_str(), Some("full"), "full workspace mode");
    assert_eq!(json["of"].as_i64(), Some(4));
    assert_eq!(json["shards"], json!([1, 2, 3, 4]));
    let groups = json["groups"].as_array().expect("groups");
    assert_eq!(groups.len(), 4, "four shard groups");
    let split: BTreeSet<String> = json["split_packages"]
        .as_array()
        .expect("split_packages")
        .iter()
        .map(|value| value.as_str().expect("split package").to_owned())
        .collect();
    let mut whole_seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut slice_tests: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut slice_libs: BTreeMap<String, usize> = BTreeMap::new();
    let mut weights = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        assert_eq!(group["shard"].as_i64(), Some(index as i64 + 1));
        let weight = group["weight"].as_i64().expect("group weight");
        assert!(weight > 0, "shard {} has zero weight", index + 1);
        weights.push(weight);
        let packages = group["packages"].as_array().expect("group packages");
        let slices = group["slices"].as_array().expect("group slices");
        assert!(
            !packages.is_empty() || !slices.is_empty(),
            "shard {} selects no target",
            index + 1
        );
        for package in packages {
            let name = package.as_str().expect("package name");
            assert!(!split.contains(name), "{name} is split but listed whole");
            assert!(targets.contains_key(name), "unknown package {name}");
            *whole_seen.entry(name.to_owned()).or_default() += 1;
        }
        for slice in slices {
            let name = slice["package"].as_str().expect("slice package");
            assert!(split.contains(name), "{name} has a slice but is not split");
            for test in slice["tests"].as_array().expect("slice tests") {
                let test = test.as_str().expect("slice test").to_owned();
                assert!(
                    slice_tests
                        .entry(name.to_owned())
                        .or_default()
                        .insert(test.clone()),
                    "{name}: test {test} assigned twice"
                );
            }
            if slice["lib"].as_bool().unwrap_or(false) {
                *slice_libs.entry(name.to_owned()).or_default() += 1;
            }
        }
    }
    for (name, (test_names, has_lib)) in targets {
        if split.contains(name) {
            let assigned = slice_tests.get(name).cloned().unwrap_or_default();
            assert_eq!(
                &assigned, test_names,
                "{name}: split slices must cover exactly its test targets"
            );
            let lib_count = slice_libs.get(name).copied().unwrap_or(0);
            let expected_lib = if *has_lib { 1 } else { 0 };
            assert_eq!(lib_count, expected_lib, "{name}: split slice lib coverage");
        } else {
            let count = whole_seen.get(name).copied().unwrap_or(0);
            assert_eq!(count, 1, "{name}: whole package assigned {count} times");
        }
    }
    assert_eq!(
        whole_seen.len() + split.len(),
        targets.len(),
        "every workspace package is assigned exactly once"
    );
    weights
}

fn assert_balanced(weights: &[i64], label: &str) {
    let max = *weights.iter().max().expect("weights");
    let min = *weights.iter().min().expect("weights");
    assert!(min > 0, "{label}: zero weight");
    assert!(
        (max as f64) <= 1.5 * (min as f64),
        "{label}: weights {weights:?} exceed the 1.5x bound ({max} vs {min})"
    );
}

// ── #2546 CI-SHARD-SPLIT.1/.2/.3 ─────────────────────────────────────────────────────────────

fn shard_plan_fixture(temp: &TempDir) -> (PathBuf, Vec<(String, String)>) {
    let tests = [
        ("b1", "case_01", 50),
        ("b1", "case_02", 44),
        ("b1", "case_03", 40),
        ("b1", "case_04", 32),
        ("b1", "case_05", 24),
        ("b1", "case_06", 20),
        ("b1", "case_07", 16),
        ("b1", "case_08", 12),
        ("b1", "case_09", 8),
        ("b2", "case_10", 6),
        ("b2", "case_11", 4),
        ("b2", "case_12", 2),
    ];
    let mut exact: BTreeMap<&str, BTreeMap<&str, i64>> = BTreeMap::new();
    let mut pairs = Vec::new();
    for (binary, test, seconds) in tests {
        exact.entry(binary).or_default().insert(test, seconds);
        pairs.push((binary.to_owned(), test.to_owned()));
    }
    let fixture = json!({
        "schema": "conveyor.shard-runtimes/1",
        "default_seconds": 1,
        "binaries": {"b1": {"tests": 9, "seconds": 300}},
        "tests": exact,
    });
    let path = temp.path().join("weights.json");
    write_file(
        &path,
        &serde_json::to_string_pretty(&fixture).expect("serialise fixture"),
    );
    (path, pairs)
}

/// @verify=CI-SHARD-SPLIT.1
#[test]
fn shard_splitter_emits_disjoint_non_empty_groups_per_shard() {
    // The package splitter's four groups are disjoint, non-empty and cover every workspace
    // package's targets exactly once.
    let targets = workspace_targets();
    let json = shard_packages_json(&["--json", "--of", "4"]);
    let weights = assert_full_assignment(&json, &targets);
    assert_eq!(weights.len(), 4);

    // The successor compile-once splitter (shard_plan.py, eight shards) emits one disjoint,
    // non-empty plan row per shard covering every test in the list exactly once.
    let temp = TempDir::new("shard-plan-1");
    let (weights_path, pairs) = shard_plan_fixture(&temp);
    let plan_path = temp.path().join("plan.json");
    let weights_arg = weights_path.to_string_lossy().into_owned();
    let plan_arg = plan_path.to_string_lossy().into_owned();
    run_ok(
        "python3",
        &[
            "scripts/ci/shard_plan.py",
            "--weights",
            weights_arg.as_str(),
            "--of",
            "8",
            "--out",
            plan_arg.as_str(),
        ],
        "shard_plan fixture plan",
    );
    let plan: Value = serde_json::from_str(&fs::read_to_string(&plan_path).expect("read plan"))
        .expect("parse plan");
    assert_eq!(plan["schema"].as_str(), Some("conveyor.shard-plan/1"));
    assert_eq!(plan["of"].as_i64(), Some(8));
    let shards = plan["shards"].as_array().expect("plan shards");
    assert_eq!(shards.len(), 8);
    let expected: BTreeSet<(String, String)> = pairs.iter().cloned().collect();
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    for (index, row) in shards.iter().enumerate() {
        assert_eq!(row["shard"].as_i64(), Some(index as i64 + 1));
        let row_tests = row["tests"].as_array().expect("shard tests");
        assert!(!row_tests.is_empty(), "shard {} is empty", index + 1);
        assert_eq!(row["test_count"].as_i64(), Some(row_tests.len() as i64));
        for item in row_tests {
            let pair = (
                item["binary_id"].as_str().expect("binary_id").to_owned(),
                item["test"].as_str().expect("test").to_owned(),
            );
            assert!(
                seen.insert(pair.clone()),
                "test {pair:?} appears in more than one shard"
            );
        }
    }
    assert_eq!(
        seen, expected,
        "plan must cover every listed test exactly once"
    );
    assert_eq!(
        plan["summary"]["total_tests"].as_i64(),
        Some(pairs.len() as i64)
    );
}

/// @verify=CI-SHARD-SPLIT.2
#[test]
fn shard_job_builds_and_runs_exactly_its_planned_group() {
    let workflow = read_repo(".github/workflows/ci-public.yml");
    // checks-build compiles the workspace once into an archive and the balanced shard plan.
    let build = job_block(&workflow, "checks-build");
    let build_text = build.join("\n");
    assert!(build_text.contains("nextest archive --locked --profile ci"));
    assert!(build_text.contains("--archive-file nextest-archive.tar.zst"));
    assert!(build_text.contains("scripts/ci/shard_plan.py"));
    assert!(build_text.contains("--weights scripts/ci/shard_runtimes.json"));
    assert!(build_text.contains("--of 8 --out shard-plan.json"));
    assert!(build_text.contains("name: nextest-archive"));
    assert!(build_text.contains("name: shard-plan"));
    assert!(build_text.contains("retention-days: 1"));

    // checks-shard builds nothing; each of the eight legs downloads the archive and plan and
    // runs exactly its shard's filter expression from the plan.
    let shard = job_block(&workflow, "checks-shard");
    let shard_text = shard.join("\n");
    let steps = job_steps(&shard);
    let suite = step_index(&steps, "nextest run");
    let suite_text = steps[suite].text();
    assert!(shard_text.contains("matrix: ${{ fromJSON(needs.classify.outputs.shard_matrix) }}"));
    assert!(shard_text.contains("name: nextest-archive"));
    assert!(shard_text.contains("name: shard-plan"));
    assert!(
        suite_text.contains(
            "python3 scripts/ci/shard_plan.py --plan \"$RUNNER_TEMP/shard-plan.json\" \\"
        )
    );
    assert!(
        suite_text
            .contains("--shard \"$SHARD\" --filterset-out \"$RUNNER_TEMP/shard-filter.expr\"")
    );
    assert!(suite_text.contains("filter_expr=\"$(cat \"$RUNNER_TEMP/shard-filter.expr\")\""));
    assert!(suite_text.contains("-E \"$filter_expr\""));
    assert!(suite_text.contains("--archive-file \"$RUNNER_TEMP/nextest-archive.tar.zst\""));
    assert!(suite_text.contains("--no-tests=fail"));
    let active_shard: String = shard
        .iter()
        .filter(|line| !line.trim_start().starts_with('#'))
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !active_shard.contains("--partition"),
        "checks-shard must not fall back to a count partition"
    );
    assert!(
        !active_shard.contains("shard_packages.py"),
        "checks-shard must not use the retired package splitter"
    );
    assert!(
        !active_shard.contains("--packages"),
        "checks-shard must not select packages"
    );
    let compile_free: String = shard_text
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !compile_free.contains("nextest archive --locked --profile ci"),
        "checks-shard must not compile or archive the workspace"
    );
    assert!(workflow.contains("echo 'shard_matrix={\"shard\":[1,2,3,4,5,6,7,8]}'"));
    assert!(workflow.contains("echo \"shard_of=8\""));

    // Executing the planner/filterset: each shard's -E expression names exactly its plan row's
    // tests and none of another shard's.
    let temp = TempDir::new("shard-plan-2");
    let (weights_path, _) = shard_plan_fixture(&temp);
    let plan_path = temp.path().join("plan.json");
    let weights_arg = weights_path.to_string_lossy().into_owned();
    let plan_arg = plan_path.to_string_lossy().into_owned();
    run_ok(
        "python3",
        &[
            "scripts/ci/shard_plan.py",
            "--weights",
            weights_arg.as_str(),
            "--of",
            "8",
            "--out",
            plan_arg.as_str(),
        ],
        "shard_plan fixture plan",
    );
    let plan: Value = serde_json::from_str(&fs::read_to_string(&plan_path).expect("read plan"))
        .expect("parse plan");
    let rows = plan["shards"].as_array().expect("shards");
    let mut expressions: BTreeSet<String> = BTreeSet::new();
    for row in rows {
        let shard = row["shard"].as_i64().expect("shard");
        let out_path = temp.path().join(format!("shard-{shard}.expr"));
        let out_arg = out_path.to_string_lossy().into_owned();
        let shard_arg = shard.to_string();
        run_ok(
            "python3",
            &[
                "scripts/ci/shard_plan.py",
                "--plan",
                plan_arg.as_str(),
                "--shard",
                shard_arg.as_str(),
                "--filterset-out",
                out_arg.as_str(),
            ],
            "shard_plan filterset",
        );
        let expression = fs::read_to_string(&out_path)
            .expect("read filterset")
            .trim()
            .to_owned();
        assert!(
            !expression.is_empty(),
            "shard {shard} has an empty filterset"
        );
        for item in row["tests"].as_array().expect("row tests") {
            let test = item["test"].as_str().expect("test name");
            assert!(
                expression.contains(&format!("test(={test})")),
                "shard {shard} filterset lacks its own test {test}: {expression}"
            );
        }
        for other in rows {
            if other["shard"] == row["shard"] {
                continue;
            }
            for item in other["tests"].as_array().expect("other tests") {
                let test = item["test"].as_str().expect("test name");
                assert!(
                    !expression.contains(&format!("test(={test})")),
                    "shard {shard} filterset includes another shard's test {test}: {expression}"
                );
            }
        }
        expressions.insert(expression);
    }
    assert_eq!(expressions.len(), 8, "every shard filterset is distinct");
}

/// @verify=CI-SHARD-SPLIT.3
#[test]
fn compile_once_shard_split_is_pinned_offline_with_mutation_controls() {
    let output = run_ok(
        "bash",
        &["scripts/ci/tests/shard_package_split.sh"],
        "shard_package_split.sh",
    );
    for needle in [
        "ok: the workflow compiles once into an archive and eight shards consume it with the balanced shard plan",
        "ok: no job invokes scripts/ci/shard_packages.py, compiles in a shard, keeps a shard doctest, or falls back to count:N/8",
        "ok: every mutation control refuses the removed assertion",
    ] {
        assert!(
            output.contains(needle),
            "shard_package_split.sh output lacks {needle:?}:\n{output}"
        );
    }
    // The offline fixture is wired into checks-early so CI runs it on every code change.
    let workflow = read_repo(".github/workflows/ci-public.yml");
    let early = job_text(&workflow, "checks-early");
    assert!(
        early.contains("bash scripts/ci/tests/shard_package_split.sh"),
        "checks-early does not run the shard split fixture"
    );
}

// ── #2570 BUILDSTATE.4 ───────────────────────────────────────────────────────────────────────

const COVERAGE_SCRIPT: &str = r#"
global.window = {};
require(process.cwd() + "/docs/design/delivery.js");
const D = global.window.CONVEYOR_DELIVERY;
const rowsFor = (n) => Array.from({ length: n }, (_, i) => `docs/output-${i}.html`);
const manifestFor = (rows) => ({
  generated_at: "2026-12-20T00:00:00Z",
  files: rows.slice(0, 2131).map((path) => ({ path })),
});
const rows = rowsFor(2248);
const first = D.manifestCoverage(rows, manifestFor(rows));
if (
  first.state !== "measured" ||
  first.indexed !== 2248 ||
  first.listed !== 2131 ||
  first.unlisted !== 117
) {
  throw new Error("manifestCoverage did not read the served index: " + JSON.stringify(first));
}
if (first.sample.length !== 20 || first.sample[0] !== "docs/output-2131.html") {
  throw new Error("unlisted sample is wrong: " + JSON.stringify(first.sample));
}
const grownRows = rowsFor(2310);
const second = D.manifestCoverage(grownRows, manifestFor(grownRows));
if (second.indexed !== 2310 || second.listed !== 2131 || second.unlisted !== 179) {
  throw new Error("manifestCoverage pinned a total: " + JSON.stringify(second));
}
const assessment = {
  schema: "design-pack-assessment/v1",
  generated_at: "2026-12-20T00:00:00Z",
  clocks: {
    snapshot: { generated_at: "2026-12-20T00:00:00Z" },
    control: { measured_at: "2026-12-20T00:00:00Z" },
  },
  tiers: {},
  plan: {},
  flags: [],
  record: {
    families: [],
    totals: [],
    dead_links: { count: 0, sample: [] },
    duplicates: {},
  },
};
const html = D.stateOfBuild(assessment, first);
if (!html.includes("lists 2,131 of 2,248 indexed output row(s)")) {
  throw new Error("the band did not read N from the index: " + html);
}
if (/name no page|dead link/i.test(html)) {
  throw new Error("the band carries the dead-link claim: " + html);
}
const grown = D.stateOfBuild(assessment, second);
if (!grown.includes("lists 2,131 of 2,310 indexed output row(s)")) {
  throw new Error("the band did not follow a grown index: " + grown);
}
console.log("ok: coverage reads the index");
"#;

const NO_PINNED_TOTAL_SCRIPT: &str = r#"
global.window = {};
require(process.cwd() + "/docs/design/delivery.js");
const D = global.window.CONVEYOR_DELIVERY;
const assessment = {
  schema: "design-pack-assessment/v1",
  generated_at: "2026-12-20T00:00:00Z",
  clocks: {
    snapshot: { generated_at: "2026-12-20T00:00:00Z" },
    control: { measured_at: "2026-12-20T00:00:00Z" },
  },
  tiers: {},
  plan: {},
  flags: [],
  record: {
    families: [],
    totals: [],
    dead_links: { count: 0, sample: [] },
    duplicates: {},
  },
};
const bandFor = (indexed) =>
  D.stateOfBuild(assessment, {
    state: "measured",
    indexed,
    listed: 2131,
    unlisted: indexed - 2131,
    generated_at: "2026-12-11T21:03:38Z",
  });
const small = bandFor(2180);
const big = bandFor(2600);
if (!small.includes("lists 2,131 of 2,180 indexed output row(s)")) {
  throw new Error("the band does not assert the exact listed/total fraction: " + small);
}
if (!big.includes("lists 2,131 of 2,600 indexed output row(s)")) {
  throw new Error("the band pins a snapshot total instead of reading the supplied coverage: " + big);
}
console.log("ok: the band follows the supplied coverage");
"#;

/// @verify=BUILDSTATE.4-coverage-reads-index
#[test]
fn buildstate_coverage_reads_the_index_row_total() {
    let temp = TempDir::new("buildstate-index");
    let script = temp.path().join("coverage.cjs");
    fs::write(&script, COVERAGE_SCRIPT).expect("write coverage script");
    let script_arg = script.to_string_lossy().into_owned();
    let output = run_ok("node", &[script_arg.as_str()], "node coverage check");
    assert!(
        output.contains("ok: coverage reads the index"),
        "node coverage script output: {output}"
    );
    // The renderer reads coverage.listed and coverage.indexed rather than a pinned total.
    let source = read_repo("docs/design/delivery.js");
    assert!(source.contains("function manifestCoverage(indexPaths, manifest)"));
    assert!(source.contains("function stateOfBuild(assessment, coverage)"));
    assert!(source.contains("${num(coverage.listed)} of ${num("));
    assert!(source.contains("coverage.indexed,"));
}

/// @verify=BUILDSTATE.4-no-pinned-total
#[test]
fn buildstate_check_pins_no_snapshot_total_but_asserts_the_exact_fraction() {
    // The served-pack check named by the issue asserts no literal snapshot total.
    let check_v2 = read_repo("docs/design/scripts/check-v2.cjs");
    assert!(
        !check_v2.contains("2,180"),
        "check-v2.cjs still pins the 2,180 snapshot total"
    );
    assert!(
        !check_v2.contains("2,131"),
        "check-v2.cjs still pins the old 2,131 listed fraction"
    );

    // The active executed check is check-delivery.cjs: it asserts the exact listed/total
    // fraction against the coverage object supplied to stateOfBuild and passes offline.
    let check_delivery = read_repo("docs/design/scripts/check-delivery.cjs");
    assert!(check_delivery.contains("D.stateOfBuild(buildAssessment, {"));
    assert!(check_delivery.contains("indexed: 2180,"));
    assert!(check_delivery.contains("listed: 2131,"));
    assert!(check_delivery.contains("/lists 2,131 of 2,180/.test(buildBand)"));
    let output = run_ok(
        "node",
        &["docs/design/scripts/check-delivery.cjs"],
        "check-delivery.cjs",
    );
    assert!(
        output.contains("BUILDSTATE.4"),
        "check-delivery.cjs no longer asserts BUILDSTATE.4:\n{output}"
    );
    assert!(output.contains("check-delivery: OK"));

    // Growing the supplied index changes the rendered fraction in the pure renderer: no literal
    // snapshot total is pinned in delivery.js.
    let temp = TempDir::new("buildstate-total");
    let script = temp.path().join("total.cjs");
    fs::write(&script, NO_PINNED_TOTAL_SCRIPT).expect("write no-pinned-total script");
    let script_arg = script.to_string_lossy().into_owned();
    let dynamic = run_ok("node", &[script_arg.as_str()], "node total check");
    assert!(
        dynamic.contains("ok: the band follows the supplied coverage"),
        "node total script output: {dynamic}"
    );
}

// ── #2635 CI-COST.1 ──────────────────────────────────────────────────────────────────────────

/// @verify=CI-COST.1
#[test]
fn shard_assignment_splits_conveyor_actions_across_shards_and_covers_workspace() {
    let targets = workspace_targets();

    // Selecting conveyor-actions alone distributes its test targets across all four shards
    // (one disjoint slice per shard, its lib target on exactly one shard).
    let actions = shard_packages_json(&[
        "--json",
        "--of",
        "4",
        "--packages",
        "[\"conveyor-actions\"]",
    ]);
    assert_eq!(actions["mode"].as_str(), Some("affected"));
    assert_eq!(actions["of"].as_i64(), Some(4));
    assert_eq!(actions["shards"], json!([1, 2, 3, 4]));
    assert_eq!(actions["selected_packages"], json!(["conveyor-actions"]));
    assert_eq!(actions["split_packages"], json!(["conveyor-actions"]));
    let groups = actions["groups"].as_array().expect("groups");
    assert_eq!(groups.len(), 4);
    let mut assigned_tests: BTreeSet<String> = BTreeSet::new();
    let mut lib_shards: Vec<i64> = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        assert_eq!(group["shard"].as_i64(), Some(index as i64 + 1));
        assert!(
            group["weight"].as_i64().unwrap_or(0) > 0,
            "shard {} empty",
            index + 1
        );
        let slices = group["slices"].as_array().expect("slices");
        assert_eq!(slices.len(), 1, "one conveyor-actions slice per shard");
        assert_eq!(slices[0]["package"].as_str(), Some("conveyor-actions"));
        for test in slices[0]["tests"].as_array().expect("slice tests") {
            let test = test.as_str().expect("test").to_owned();
            assert!(
                assigned_tests.insert(test),
                "conveyor-actions test assigned twice"
            );
        }
        if slices[0]["lib"].as_bool().unwrap_or(false) {
            lib_shards.push(index as i64 + 1);
        }
    }
    assert_eq!(
        assigned_tests, targets["conveyor-actions"].0,
        "conveyor-actions' test targets must all be assigned"
    );
    assert_eq!(
        lib_shards.len(),
        if targets["conveyor-actions"].1 { 1 } else { 0 }
    );
    // Each of the four shards carries a non-empty slice of conveyor-actions.
    for (index, group) in groups.iter().enumerate() {
        let slice = &group["slices"].as_array().expect("slices")[0];
        let has_tests = !slice["tests"].as_array().expect("tests").is_empty();
        let has_lib = slice["lib"].as_bool().unwrap_or(false);
        assert!(
            has_tests || has_lib,
            "shard {} got no conveyor-actions target",
            index + 1
        );
    }

    // The full workspace assignment puts every workspace test target in exactly one shard and
    // keeps the four shard weights within 1.5x.
    let full = shard_packages_json(&["--json", "--of", "4"]);
    let weights = assert_full_assignment(&full, &targets);
    assert_balanced(&weights, "full workspace shard weights");

    // #2635's other half: push to main skips checks-shard (the merge queue already proved the
    // shards on the merged tree); the shard matrix is the eight-leg classify plan.
    let workflow = read_repo(".github/workflows/ci-public.yml");
    let shard = job_text(&workflow, "checks-shard");
    assert!(
        shard.contains("github.event_name != 'push'"),
        "checks-shard must skip a push to main"
    );
    assert!(shard.contains("matrix: ${{ fromJSON(needs.classify.outputs.shard_matrix) }}"));
    assert!(workflow.contains("echo 'shard_matrix={\"shard\":[1,2,3,4,5,6,7,8]}'"));
}

// ── #2805 ci-flow.affected-shards.3/.4 ───────────────────────────────────────────────────────

/// @verify=ci-flow.affected-shards.3
#[test]
fn affected_selection_runs_fewer_legs_and_covers_exactly_its_targets() {
    // A change owned by a small package selects that package only (reverse-dependency closure).
    let affected = run_ok(
        "python3",
        &[
            "scripts/ci/affected.py",
            "--fail-closed",
            "--files",
            "crates/walk-world/src/lib.rs",
            "--json",
        ],
        "affected fail-closed selection",
    );
    let selection: Value = serde_json::from_str(&affected).expect("parse affected JSON");
    assert_eq!(selection["mode"].as_str(), Some("affected"));
    assert_eq!(selection["packages"], json!(["walk-world"]));
    assert_eq!(selection["reasons"], json!([]));
    let payload = serde_json::to_string(&selection).expect("serialise selection");

    // The plan runs fewer than four legs and names exactly the selection.
    let plan_out = run_ok(
        "python3",
        &[
            "scripts/ci/shard_packages.py",
            "--plan",
            "--packages",
            payload.as_str(),
        ],
        "shard plan for affected selection",
    );
    let plan: Value = serde_json::from_str(&plan_out).expect("parse plan JSON");
    assert_eq!(plan["mode"].as_str(), Some("affected"));
    assert_eq!(plan["of"].as_i64(), Some(1));
    assert_eq!(plan["shards"], json!([1]));
    assert_eq!(plan["packages"], json!(["walk-world"]));

    // The one-leg assignment covers exactly the selected package's targets.
    let assignment = shard_packages_json(&["--json", "--packages", payload.as_str(), "--of", "1"]);
    assert_eq!(assignment["mode"].as_str(), Some("affected"));
    assert_eq!(assignment["of"].as_i64(), Some(1));
    assert_eq!(assignment["shards"], json!([1]));
    assert_eq!(assignment["selected_packages"], json!(["walk-world"]));
    let groups = assignment["groups"].as_array().expect("groups");
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["packages"], json!(["walk-world"]));
    assert!(groups[0]["slices"].as_array().expect("slices").is_empty());
    assert!(groups[0]["weight"].as_i64().unwrap_or(0) > 0);
    let argv = run_ok(
        "python3",
        &[
            "scripts/ci/shard_packages.py",
            "--packages",
            payload.as_str(),
            "--of",
            "1",
            "--shard",
            "1",
        ],
        "one-leg shard arguments",
    );
    assert_eq!(argv.trim(), "-p walk-world");

    // A multi-package affected selection still collapses to one leg covering both packages once.
    let pair_payload = "[\"conveyor-bus\",\"conveyor-domain\"]";
    let pair_plan = run_ok(
        "python3",
        &[
            "scripts/ci/shard_packages.py",
            "--plan",
            "--packages",
            pair_payload,
        ],
        "two-package affected plan",
    );
    let pair_plan: Value = serde_json::from_str(&pair_plan).expect("parse pair plan");
    assert_eq!(pair_plan["mode"].as_str(), Some("affected"));
    assert_eq!(pair_plan["of"].as_i64(), Some(1));
    assert_eq!(
        pair_plan["packages"],
        json!(["conveyor-bus", "conveyor-domain"])
    );
    let pair = shard_packages_json(&["--json", "--packages", pair_payload, "--of", "1"]);
    let pair_groups = pair["groups"].as_array().expect("groups");
    assert_eq!(pair_groups.len(), 1);
    assert_eq!(
        pair_groups[0]["packages"],
        json!(["conveyor-bus", "conveyor-domain"])
    );
    assert!(
        pair_groups[0]["slices"]
            .as_array()
            .expect("slices")
            .is_empty()
    );
}

/// @verify=ci-flow.affected-shards.4
#[test]
fn full_selection_keeps_the_four_shard_contract_and_refuses_gaps() {
    let targets = workspace_targets();
    let all_names: Vec<String> = targets.keys().cloned().collect();

    // A full selection (no --packages) emits the full four-shard plan over every member.
    let plan_out = run_ok(
        "python3",
        &["scripts/ci/shard_packages.py", "--plan"],
        "full shard plan",
    );
    let plan: Value = serde_json::from_str(&plan_out).expect("parse full plan");
    assert_eq!(plan["mode"].as_str(), Some("full"));
    assert_eq!(plan["of"].as_i64(), Some(4));
    assert_eq!(plan["shards"], json!([1, 2, 3, 4]));
    let planned: Vec<String> = plan["packages"]
        .as_array()
        .expect("plan packages")
        .iter()
        .map(|value| value.as_str().expect("package").to_owned())
        .collect();
    assert_eq!(planned, all_names, "full plan names every workspace member");

    // Naming every member explicitly still keeps the full four-shard contract.
    let all_payload = serde_json::to_string(&all_names).expect("serialise package list");
    let explicit_out = run_ok(
        "python3",
        &[
            "scripts/ci/shard_packages.py",
            "--plan",
            "--packages",
            all_payload.as_str(),
        ],
        "explicit full shard plan",
    );
    let explicit: Value = serde_json::from_str(&explicit_out).expect("parse explicit plan");
    assert_eq!(explicit["mode"].as_str(), Some("full"));
    assert_eq!(explicit["shards"], json!([1, 2, 3, 4]));

    // The full JSON assignment is non-empty, disjoint, complete and within 1.5x.
    let full = shard_packages_json(&["--json", "--of", "4"]);
    let weights = assert_full_assignment(&full, &targets);
    assert_balanced(&weights, "full four-shard weights");

    // Mutation controls refuse gaps and invalid selections.
    let gap = shard_packages_refused(
        &["--json", "--of", "4", "--packages", "[\"walk-world\"]"],
        "four shards on one package leaves empty shards",
    );
    assert!(
        gap.contains("leaves empty shard"),
        "gap refusal message: {gap}"
    );
    let non_member = shard_packages_refused(
        &["--json", "--of", "4", "--packages", "[\"no-such-package\"]"],
        "non-member selection refused",
    );
    assert!(
        non_member.contains("non-member"),
        "non-member refusal: {non_member}"
    );
    let empty = shard_packages_refused(
        &["--json", "--of", "4", "--packages", "[]"],
        "empty selection refused",
    );
    assert!(
        empty.contains("empty selection"),
        "empty selection refusal: {empty}"
    );
    let too_many = shard_packages_refused(&["--json", "--of", "5"], "--of outside 1..4");
    assert!(
        too_many.contains("between 1 and 4"),
        "--of refusal: {too_many}"
    );
    let bad_shard = shard_packages_refused(
        &[
            "--packages",
            "[\"walk-world\"]",
            "--of",
            "1",
            "--shard",
            "2",
        ],
        "shard outside the leg count refused",
    );
    assert!(
        bad_shard.contains("--shard must be between 1 and --of"),
        "shard refusal: {bad_shard}"
    );

    // A heavy affected selection that cannot be spread within the cap fails safe to the full plan.
    let heavy_out = run_ok(
        "python3",
        &[
            "scripts/ci/shard_packages.py",
            "--plan",
            "--packages",
            "[\"conveyor-actions\",\"conveyor-api\",\"conveyor-server\"]",
        ],
        "heavy selection fails safe to full",
    );
    let heavy: Value = serde_json::from_str(&heavy_out).expect("parse heavy plan");
    assert_eq!(heavy["mode"].as_str(), Some("full"));
    assert_eq!(heavy["of"].as_i64(), Some(4));
    assert_eq!(heavy["shards"], json!([1, 2, 3, 4]));
    let heavy_packages: Vec<String> = heavy["packages"]
        .as_array()
        .expect("heavy packages")
        .iter()
        .map(|value| value.as_str().expect("package").to_owned())
        .collect();
    assert_eq!(
        heavy_packages, all_names,
        "fail-safe plan names the full workspace"
    );

    // The current workflow's full plan is the eight-shard compile-once contract, with the plan
    // marker naming it so checks-merge can refuse a missing/unknown marker. The successor
    // offline fixture's mutation controls refuse removed assertions.
    let workflow = read_repo(".github/workflows/ci-public.yml");
    let classify = job_text(&workflow, "classify");
    assert!(classify.contains("echo \"shard_plan=full\""));
    assert!(classify.contains("echo \"shard_of=8\""));
    assert!(classify.contains("echo 'shard_matrix={\"shard\":[1,2,3,4,5,6,7,8]}'"));
    let shard_plan_job = job_text(&workflow, "shard-plan");
    assert!(shard_plan_job.contains("full shard plan has shard_of=${SHARD_OF}, not 8"));
    assert!(shard_plan_job.contains("unknown shard plan"));
    let fixture = run_ok(
        "bash",
        &["scripts/ci/tests/shard_package_split.sh"],
        "shard_package_split.sh fixture",
    );
    assert!(fixture.contains("ok: every mutation control refuses the removed assertion"));
}

// ── #3281 CI-LATENCY.4 ───────────────────────────────────────────────────────────────────────

fn runtime_weights() -> Value {
    let script = r#"
import json, sys
from pathlib import Path
sys.path.insert(0, "scripts/ci")
import shard_packages as s
pkgs = s.workspace_packages(Path("."))
print(json.dumps({
    p.name: {
        "weight": p.weight,
        "tests": list(p.tests),
        "has_lib": p.has_lib,
        "test_weights": dict(p.test_weights),
        "lib_weight": p.lib_weight,
    }
    for p in pkgs
}))
"#;
    let output = run_ok("python3", &["-c", script], "shard_packages weight table");
    serde_json::from_str(&output).expect("parse weight table")
}

/// @verify=CI-LATENCY.4
#[test]
fn shard_assignment_balances_measured_runtime_and_preserves_coverage_and_affected_mode() {
    let targets = workspace_targets();
    let script = read_repo("scripts/ci/shard_packages.py");
    assert!(
        script.contains("50806429469"),
        "the runtime weights must cite measured run 50806429469"
    );

    let weights = runtime_weights();
    // The measured nextest runtimes (run 50806429469) are seconds, not target counts.
    assert_eq!(weights["conveyor-server"]["weight"].as_i64(), Some(621));
    assert_eq!(weights["conveyor-store"]["weight"].as_i64(), Some(1207));
    assert_eq!(weights["conveyor-api"]["weight"].as_i64(), Some(1913));
    assert_eq!(
        weights["conveyor-inference-router"]["weight"].as_i64(),
        Some(339)
    );
    // 77 measured seconds + 7 test targets added after run 50806429469 (each unmeasured
    // target carries the floor weight of 1 s in shard_packages.py).
    assert_eq!(weights["conveyor-actions"]["weight"].as_i64(), Some(84));
    assert_eq!(
        weights["conveyor-actions"]["test_weights"]["detached_handler"].as_i64(),
        Some(6)
    );
    assert_eq!(
        weights["conveyor-actions"]["test_weights"]["inspection_action"].as_i64(),
        Some(11)
    );
    assert_eq!(weights["conveyor-actions"]["lib_weight"].as_i64(), Some(58));

    let full = shard_packages_json(&["--json", "--of", "4"]);
    let shard_weights = assert_full_assignment(&full, &targets);
    assert_balanced(&shard_weights, "runtime-weighted four-shard assignment");

    // Reconstruct each shard's weight from the measured package / split-target weights and
    // assert the assignment's weights are exactly those runtime sums (not target counts).
    let expected_total: i64 = weights
        .as_object()
        .expect("weights object")
        .values()
        .map(|info| info["weight"].as_i64().expect("package weight"))
        .sum();
    let actual_total: i64 = shard_weights.iter().sum();
    assert_eq!(
        actual_total, expected_total,
        "the assignment must spend every package's measured runtime weight once"
    );
    let target_count: usize = targets
        .values()
        .map(|(tests, has_lib)| tests.len() + if *has_lib { 1 } else { 0 })
        .sum();
    assert!(
        actual_total as f64 > (target_count as f64) * 5.0,
        "runtime weights ({actual_total}s) must be far larger than the target count ({target_count})"
    );
    for group in full["groups"].as_array().expect("groups") {
        let weight = group["weight"].as_i64().expect("group weight");
        let mut expected = 0_i64;
        for package in group["packages"].as_array().expect("packages") {
            let name = package.as_str().expect("package name");
            let info = weights
                .get(name)
                .unwrap_or_else(|| panic!("no runtime weight for package {name}"));
            expected += info["weight"].as_i64().expect("package weight");
        }
        for slice in group["slices"].as_array().expect("slices") {
            let name = slice["package"].as_str().expect("slice package");
            let info = weights
                .get(name)
                .unwrap_or_else(|| panic!("no runtime weight for slice package {name}"));
            let exact = info["test_weights"]
                .as_object()
                .expect("test_weights object");
            let test_names: Vec<String> = info["tests"]
                .as_array()
                .expect("target tests")
                .iter()
                .map(|test| test.as_str().expect("test").to_owned())
                .collect();
            let has_lib = info["has_lib"].as_bool().unwrap_or(false);
            let count = (test_names.len() + if has_lib { 1 } else { 0 }).max(1) as i64;
            let package_weight = info["weight"].as_i64().expect("package weight");
            let share = package_weight / count;
            let extra = package_weight % count;
            for test in slice["tests"].as_array().expect("slice tests") {
                let test = test.as_str().expect("slice test");
                let value = if exact.is_empty() {
                    let index = test_names
                        .iter()
                        .position(|name| name == test)
                        .unwrap_or_else(|| panic!("{name}: test {test} not in metadata"));
                    share + if (index as i64) < extra { 1 } else { 0 }
                } else {
                    exact
                        .get(test)
                        .and_then(|value| value.as_i64())
                        .unwrap_or(1)
                };
                expected += value;
            }
            if slice["lib"].as_bool().unwrap_or(false) {
                let value = if exact.is_empty() {
                    share
                        + if (test_names.len() as i64) < extra {
                            1
                        } else {
                            0
                        }
                } else {
                    info["lib_weight"].as_i64().unwrap_or(1)
                };
                expected += value;
            }
        }
        assert_eq!(
            weight, expected,
            "shard {} weight must equal its measured runtime sum",
            group["shard"]
        );
    }

    // Affected-selection behaviour is preserved alongside runtime weighting.
    let plan_out = run_ok(
        "python3",
        &[
            "scripts/ci/shard_packages.py",
            "--plan",
            "--packages",
            "[\"walk-world\"]",
        ],
        "affected plan after runtime weighting",
    );
    let plan: Value = serde_json::from_str(&plan_out).expect("parse affected plan");
    assert_eq!(plan["mode"].as_str(), Some("affected"));
    assert_eq!(plan["of"].as_i64(), Some(1));
    assert_eq!(plan["packages"], json!(["walk-world"]));
    let affected = shard_packages_json(&["--json", "--packages", "[\"walk-world\"]", "--of", "1"]);
    let groups = affected["groups"].as_array().expect("groups");
    assert_eq!(groups.len(), 1);
    assert_eq!(
        groups[0]["weight"].as_i64(),
        weights["walk-world"]["weight"].as_i64()
    );
}
