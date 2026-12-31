//! The files a repository's own checks run, found by reading that repository.
//!
//! A workflow, a hook or another CI file calls scripts, and those call others. A change to one of
//! them decides whether the change passes, so the agent may not touch it, wherever it stands and
//! whatever the work package says. The names come from the branch as it was before the agent
//! started, so it cannot take a script off the list first.
//!
//! This reads text, it does not run it: a script whose name is put together while a check runs is
//! not found. When the repository is too large to read, every script counts as called.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use conveyor_workflow::trace::hash_value;
use regex::Regex;
use serde_json::{Value, json};

/// The most files read to find what the checks call.
pub(super) const MAX_READ: usize = 120;

fn pattern(text: &str) -> Option<Regex> {
    Regex::new(text).ok()
}

/// A word of a script or a workflow that can name a file.
static WORD: LazyLock<Option<Regex>> = LazyLock::new(|| pattern(r"[\w@.*?+/-]+"));
/// A file that a language's own program is told to run.
static RUN: LazyLock<Option<Regex>> = LazyLock::new(|| {
    pattern(
        r"\b(?:node|python[\d.]*|tsx|ts-node|bun|deno|ruby|php|perl|lua|uv run)\s+(?:run\s+|-[\w-]+\s+)*([\w@./-]+)",
    )
});
/// `python -m package.module`
static MODULE: LazyLock<Option<Regex>> = LazyLock::new(|| pattern(r"\s-m\s+([\w.]+)"));
/// `import x`, `from x import y`
static IMPORT: LazyLock<Option<Regex>> =
    LazyLock::new(|| pattern(r"(?m)^\s*(?:from|import)\s+([\w.]+)"));

/// The endings of files that are only ever run.
const SHELL: [&str; 11] = [
    "sh", "bash", "zsh", "fish", "ksh", "ps1", "bat", "cmd", "awk", "mk", "just",
];
/// The endings of files that a check runs, or that it looks at because they are the product.
const EITHER: [&str; 11] = [
    "py", "rb", "pl", "lua", "php", "js", "mjs", "cjs", "ts", "mts", "groovy",
];
/// The directories of a product rather than of its checks: a check that names a file there looks
/// at it, unless a language's program is told to run it.
const PRODUCT: [&str; 9] = [
    "src", "app", "apps", "lib", "crates", "pkg", "packages", "internal", "cmd",
];
/// The keys of a `package.json` that decide what runs, and how tests and hooks behave.
const DECIDING_KEYS: [&str; 14] = [
    "scripts",
    "bin",
    "husky",
    "lint-staged",
    "simple-git-hooks",
    "pre-commit",
    "gitHooks",
    "jest",
    "vitest",
    "mocha",
    "ava",
    "nyc",
    "c8",
    "eslintConfig",
];

fn name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or_default()
}

fn ending(path: &str) -> Option<&str> {
    name_of(path)
        .rsplit_once('.')
        .filter(|(stem, _)| !stem.is_empty())
        .map(|(_, ending)| ending)
}

fn is_script(path: &str) -> bool {
    is_shell(path) || ending(path).is_some_and(|ending| EITHER.contains(&ending))
}

fn is_shell(path: &str) -> bool {
    ending(path).is_some_and(|ending| SHELL.contains(&ending))
}

fn is_product(path: &str) -> bool {
    path.split('/').any(|part| PRODUCT.contains(&part))
}

/// A test by the name of its own file. A script in a folder of tests is still a script.
fn is_test(path: &str) -> bool {
    let name = name_of(path);
    name.starts_with("test_")
        || ["_test.", ".test.", ".spec."]
            .iter()
            .any(|t| name.contains(t))
}

/// Whether the repository's hosting, its hooks or its CI read `path` by themselves.
fn starts_checks(path: &str) -> bool {
    let mut parts = path.split('/');
    let first = parts.next().unwrap_or_default();
    let folder = matches!(
        first,
        ".github" | ".githooks" | ".husky" | ".circleci" | ".buildkite" | ".gitlab" | ".claude"
    );
    let root = !path.contains('/')
        && matches!(
            first,
            ".gitlab-ci.yml"
                | ".pre-commit-config.yaml"
                | ".travis.yml"
                | "lefthook.yml"
                | ".lefthook.yml"
                | "azure-pipelines.yml"
                | "bitbucket-pipelines.yml"
                | "Jenkinsfile"
                | "action.yml"
                | "action.yaml"
        );
    // Documents and pictures in these folders call nothing.
    (folder && !matches!(ending(path), Some("md" | "png" | "svg" | "jpg" | "txt"))) || root
}

fn is_manifest(path: &str) -> bool {
    name_of(path) == "package.json"
}

/// The search for what the checks call.
pub(super) struct Search {
    files: Vec<String>,
    executable: BTreeSet<String>,
    /// To be read.
    queue: Vec<String>,
    seen: BTreeSet<String>,
    called: BTreeSet<String>,
    everything: bool,
}

/// The outcome, as the run's row keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Protected {
    called: BTreeSet<String>,
    /// Not everything could be read, so every script counts as called.
    everything: bool,
    /// Per `package.json`, a digest of the keys that decide what runs.
    manifests: BTreeMap<String, String>,
}

impl Search {
    /// Start from the repository's files (with whether each is executable); `whole` says that
    /// the list is complete.
    pub(super) fn new(files: Vec<(String, bool)>, whole: bool) -> Self {
        let queue: Vec<String> = files
            .iter()
            .map(|(path, _)| path.clone())
            .filter(|path| starts_checks(path))
            .collect();
        let executable = files
            .iter()
            .filter(|(_, executable)| *executable)
            .map(|(path, _)| path.clone())
            .collect();
        Self {
            files: files.into_iter().map(|(path, _)| path).collect(),
            executable,
            seen: queue.iter().cloned().collect(),
            queue,
            called: BTreeSet::new(),
            everything: !whole,
        }
    }

    /// The next file to read.
    pub(super) fn next(&mut self) -> Option<String> {
        if self.everything {
            return None;
        }
        let next = self.queue.pop()?;
        if self.seen.len() - self.queue.len() > MAX_READ {
            self.everything = true;
            return None;
        }
        Some(next)
    }

    /// `path` cannot be read, so what it calls is not known.
    pub(super) fn unread(&mut self) {
        self.everything = true;
    }

    /// Every `package.json`, whose deciding keys are guarded whoever calls them.
    pub(super) fn manifests(&self) -> Vec<String> {
        let manifests = self.files.iter().filter(|path| is_manifest(path));
        manifests.cloned().collect()
    }

    fn call(&mut self, path: String) {
        if is_test(&path) {
            return;
        }
        if self.seen.insert(path.clone()) {
            self.queue.push(path.clone());
        }
        self.called.insert(path);
    }

    /// Note what the text of `path` calls.
    pub(super) fn read(&mut self, path: &str, text: &str) {
        if is_manifest(path) {
            // Only its scripts call something; a dependency's name is not a file.
            let manifest: Value = serde_json::from_str(text).unwrap_or(Value::Null);
            let scripts = manifest.get("scripts").and_then(Value::as_object);
            for script in scripts
                .into_iter()
                .flatten()
                .filter_map(|(_, s)| s.as_str())
            {
                self.words(path, script);
            }
            return;
        }
        self.words(path, text);
        if is_product(path) {
            return;
        }
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        let near = |name: &str| {
            if folder.is_empty() {
                name.to_owned()
            } else {
                format!("{folder}/{name}")
            }
        };
        if ending(path) == Some("py") {
            let Some(import) = IMPORT.as_ref() else {
                self.everything = true;
                return;
            };
            let names: Vec<String> = import
                .captures_iter(text)
                .filter_map(|found| found.get(1))
                .map(|name| name.as_str().trim_start_matches('.').replace('.', "/"))
                .collect();
            for name in names {
                for file in [format!("{name}.py"), format!("{name}/__init__.py")] {
                    for path in [near(&file), file] {
                        if self.files.contains(&path) {
                            self.call(path);
                        }
                    }
                }
            }
        }
    }

    fn words(&mut self, from: &str, text: &str) {
        let Some(words) = WORD.as_ref() else {
            self.everything = true;
            return;
        };
        let mut found: BTreeSet<String> = words
            .find_iter(text)
            .map(|word| word.as_str().trim_end_matches(['.', '/']))
            .filter(|word| word.chars().any(char::is_alphanumeric))
            .map(str::to_owned)
            .collect();
        let mut run: BTreeSet<String> = RUN
            .iter()
            .flat_map(|run| run.captures_iter(text))
            .filter_map(|found| found.get(1))
            .map(|name| name.as_str().trim_start_matches("./").to_owned())
            .collect();
        if let Some(module) = MODULE.as_ref() {
            for name in module.captures_iter(text).filter_map(|found| found.get(1)) {
                let path = name.as_str().replace('.', "/");
                let files = [format!("{path}.py"), format!("{path}/__main__.py")];
                found.extend(files.clone());
                run.extend(files);
            }
        }
        for word in found {
            match word.as_str() {
                "make" | "gmake" => self.call_named(&["Makefile", "makefile", "GNUmakefile"]),
                "just" => self.call_named(&["justfile", "Justfile", ".justfile"]),
                "task" => self.call_named(&["Taskfile.yml", "Taskfile.yaml"]),
                "rake" => self.call_named(&["Rakefile"]),
                "xtask" => {
                    let tasks = self.files.iter().filter(|path| path.starts_with("xtask/"));
                    let tasks: Vec<String> = tasks.cloned().collect();
                    self.called.extend(tasks);
                }
                "npm" | "npx" | "yarn" | "pnpm" | "bun" | "bunx" => {
                    self.call_named(&["package.json"]);
                }
                word => self.word(from, word, &run),
            }
        }
    }

    /// Call every file with one of these names.
    fn call_named(&mut self, names: &[&str]) {
        let named = self
            .files
            .iter()
            .filter(|path| names.contains(&name_of(path)));
        for path in named.cloned().collect::<Vec<_>>() {
            // A `package.json` is read for its scripts and guarded by its keys, not as a whole.
            if is_manifest(&path) {
                if self.seen.insert(path.clone()) {
                    self.queue.push(path);
                }
            } else {
                self.call(path);
            }
        }
    }

    /// Call the files `word` names: one at that place, else each one whose path ends with it.
    /// The start of a word may be a variable that holds a folder, so it is also tried without.
    fn word(&mut self, from: &str, word: &str, run: &BTreeSet<String>) {
        let mut word = word;
        while let Some(rest) = word.strip_prefix("./").or_else(|| word.strip_prefix("../")) {
            word = rest;
        }
        let is_run = run.contains(word);
        let named = word;
        let mut missing = Vec::new();
        loop {
            let folders = word.contains('/');
            if word.is_empty() || !(folders || is_script(word)) {
                break;
            }
            let found = self.named(word);
            if !found.is_empty() {
                for path in found {
                    let runs = is_shell(&path) || is_run || !is_product(&path);
                    if path != from && runs && self.can_run(&path) {
                        self.call(path);
                    }
                }
                return;
            }
            if folders && is_script(word) && !is_test(word) && !word.contains(['*', '?']) {
                missing.push(word.to_owned());
            }
            match word.split_once('/') {
                Some((_, rest)) => word = rest,
                None => break,
            }
        }
        // Called but not there: writing it would decide what the check does.
        if is_shell(named) || is_run {
            self.called.extend(missing);
        }
    }

    fn named(&mut self, word: &str) -> Vec<String> {
        if word.contains(['*', '?']) {
            let glob = regex::escape(word)
                .replace(r"\*\*/", "(?:.*/)?")
                .replace(r"\*", "[^/]*")
                .replace(r"\?", "[^/]");
            let Some(glob) = pattern(&format!("(?:^|/){glob}$")) else {
                self.everything = true;
                return Vec::new();
            };
            // A linter is given such words too, so only what can do nothing but run counts.
            let files = self.files.iter();
            return files
                .filter(|path| is_shell(path) && glob.is_match(path))
                .cloned()
                .collect();
        }
        if self.files.iter().any(|path| path == word) {
            return vec![word.to_owned()];
        }
        let end = format!("/{word}");
        let files = self.files.iter();
        files.filter(|path| path.ends_with(&end)).cloned().collect()
    }

    /// A script by its ending, by its mode, or because it has no ending at all.
    fn can_run(&self, path: &str) -> bool {
        is_script(path) || self.executable.contains(path) || ending(path).is_none()
    }

    /// The outcome, with the text of every manifest.
    pub(super) fn finish(self, manifests: Vec<(String, String)>) -> Protected {
        Protected {
            called: self.called,
            everything: self.everything,
            manifests: manifests
                .into_iter()
                .map(|(path, text)| (path, deciding(&text)))
                .collect(),
        }
    }
}

/// A digest of the keys of a `package.json` that decide what runs.
fn deciding(text: &str) -> String {
    let manifest: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    let keys: BTreeMap<&str, &Value> = DECIDING_KEYS
        .iter()
        .filter_map(|key| Some((*key, manifest.get(*key)?)))
        .collect();
    let readable = manifest.is_object();
    hash_value(&json!({"keys": keys, "readable": readable}))
}

impl Protected {
    /// Why the agent may not change `path`, or `None`.
    pub(super) fn refused_path(&self, path: &str) -> Option<&'static str> {
        if self.called.contains(path) {
            return Some("a check of this repository runs");
        }
        let script = is_script(path) || ending(path).is_none();
        (self.everything && script && !is_test(path)).then_some(
            "may be run by a check of this repository, which is too large to read as a whole",
        )
    }

    /// Whether `path` is a manifest whose new text must be compared.
    pub(super) fn is_manifest(path: &str) -> bool {
        is_manifest(path)
    }

    /// Whether the new text of the manifest `path` changes what runs. A new manifest has nothing
    /// to compare with; the reviewer is told of it as a build file.
    pub(super) fn changes_scripts(&self, path: &str, text: &str) -> bool {
        self.manifests
            .get(path)
            .is_some_and(|before| *before != deciding(text))
    }

    pub(super) fn record(&self) -> Value {
        json!({
            "called": self.called,
            "everything": self.everything,
            "manifests": self.manifests,
        })
    }

    pub(super) fn recorded(record: &Value) -> Option<Self> {
        Some(Self {
            called: serde_json::from_value(record.get("called")?.clone()).ok()?,
            everything: record.get("everything")?.as_bool()?,
            manifests: serde_json::from_value(record.get("manifests")?.clone()).ok()?,
        })
    }

    /// One line for the reviewer when the search was not complete.
    pub(super) fn note(&self) -> Option<String> {
        self.everything.then(|| {
            "The repository is too large to find every script its checks run, so no script was \
             allowed to change."
                .to_owned()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn search(files: &[(&str, &str)]) -> Protected {
        let listed = files.iter().map(|(path, _)| ((*path).to_owned(), false));
        let text = |path: &str| {
            let file = files.iter().find(|(name, _)| *name == path);
            file.map(|(_, text)| (*text).to_owned()).unwrap_or_default()
        };
        let mut search = Search::new(listed.collect(), true);
        while let Some(path) = search.next() {
            search.read(&path, &text(&path));
        }
        let manifests = search.manifests();
        search.finish(
            manifests
                .into_iter()
                .map(|path| (path.clone(), text(&path)))
                .collect(),
        )
    }

    #[test]
    fn what_a_check_calls_is_found_through_every_step() {
        let found = search(&[
            (
                ".github/workflows/ci.yml",
                "run: |\n  bash ./dev/verify.sh\n  make lint\n  npm test\n  python -m tools.report\n  sh hooks/*.sh\n  ./bin/check --all\n  sh gone/new.sh\nworking-directory: web\nrun: ./near.sh",
            ),
            (
                "dev/verify.sh",
                "source \"$ROOT/dev/env.sh\"\npython3 dev/count.py",
            ),
            ("dev/env.sh", ""),
            ("dev/count.py", "from helpers import x\nimport os\n"),
            ("dev/helpers.py", ""),
            ("Makefile", "lint:\n\tsh quality/lint.sh"),
            ("quality/lint.sh", ""),
            (
                "web/package.json",
                r#"{"scripts": {"test": "node web/run.mjs"}}"#,
            ),
            ("web/run.mjs", ""),
            ("web/near.sh", ""),
            ("tools/report.py", ""),
            ("hooks/a.sh", ""),
            ("bin/check", ""),
            ("dev/other.sh", "bash dev/verify.sh"),
            ("src/main.py", ""),
            ("README.md", ""),
        ]);
        for path in [
            "dev/verify.sh",
            "dev/env.sh",
            "dev/count.py",
            "dev/helpers.py",
            "Makefile",
            "quality/lint.sh",
            "web/run.mjs",
            "web/near.sh",
            "tools/report.py",
            "hooks/a.sh",
            "bin/check",
            "gone/new.sh",
        ] {
            assert!(found.refused_path(path).is_some(), "{path}");
        }
        for path in [
            "dev/other.sh",
            "src/main.py",
            "README.md",
            "web/package.json",
        ] {
            assert_eq!(found.refused_path(path), None, "{path}");
        }
        assert_eq!(Protected::recorded(&found.record()), Some(found));
    }

    #[test]
    fn a_product_is_not_a_check_because_a_check_starts_it() {
        let found = search(&[
            (
                ".github/workflows/ci.yml",
                "run: python src/main.py && pytest tests/test_a.py && ruff check src/other.py 'src/**/*.py'",
            ),
            ("src/other.py", ""),
            ("src/main.py", "import engine"),
            ("src/engine.py", ""),
            ("tests/test_a.py", ""),
        ]);
        assert!(found.refused_path("src/main.py").is_some());
        assert_eq!(found.refused_path("src/engine.py"), None);
        assert_eq!(found.refused_path("src/other.py"), None);
        assert_eq!(found.refused_path("tests/test_a.py"), None);
    }

    #[test]
    fn only_the_deciding_keys_of_a_manifest_are_guarded() {
        let before = r#"{"scripts": {"test": "vitest"}, "dependencies": {"a": "1"}}"#;
        let found = search(&[("package.json", before)]);
        let changes = |text: &str| found.changes_scripts("package.json", text);
        assert!(!changes(
            r#"{"dependencies": {"a": "2"}, "scripts": {"test": "vitest"}}"#
        ));
        assert!(changes(r#"{"scripts": {"test": "true"}}"#));
        assert!(changes(r#"{"dependencies": {"a": "1"}}"#));
        assert!(changes("not json"));
        assert!(!found.changes_scripts("new/package.json", "{}"));
    }

    #[test]
    fn an_incomplete_search_protects_every_script() {
        let found = Search::new(vec![("src/a.rs".to_owned(), false)], false).finish(Vec::new());
        assert!(found.refused_path("any/where.sh").is_some());
        assert_eq!(found.refused_path("src/a.rs"), None);
        assert!(found.note().is_some());

        let many = (0..=MAX_READ).map(|n| (format!(".github/workflows/{n}.yml"), false));
        let mut search = Search::new(many.collect(), true);
        while let Some(path) = search.next() {
            search.read(&path, "");
        }
        assert!(search.finish(Vec::new()).refused_path("a.sh").is_some());
    }
}
