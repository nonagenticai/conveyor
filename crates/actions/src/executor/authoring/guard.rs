//! What the agent's change may not do: touch a file that decides how the repository is checked,
//! touch a build file the package does not name, weaken the tests, or leave code untested.
//!
//! Everything here is a pure function over paths, the package's text and the workspace's diff.
//! The files that the repository's own checks call are found in [`super::protected`].

use std::sync::LazyLock;

use regex::Regex;

/// The words by which a work package permits what is refused otherwise. Each needs a reason on
/// the same line, which the reviewer reads.
pub(super) const REMOVES_TESTS: &str = "@removes-tests";
pub(super) const BASELINE_UNKNOWN: &str = "@baseline-unknown";
pub(super) const UNTESTED: &str = "@untested";

/// The fewest letters that make a reason.
const MIN_REASON: usize = 10;

/// What the work package itself permits.
#[derive(Clone)]
pub(super) struct Package {
    text: String,
}

impl Package {
    pub(super) fn new(parts: &[&str]) -> Self {
        Self {
            text: parts.join("\n"),
        }
    }

    /// Whether the package names `path` in full. `web/package.json` does not name `package.json`.
    fn names(&self, path: &str) -> bool {
        let inside = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '/');
        self.text.match_indices(path).any(|(start, found)| {
            let before = self.text[..start].chars().next_back();
            let mut after = self.text[start + found.len()..].chars();
            let next = after.next();
            // A full stop ends the name when it ends the sentence.
            let goes_on = match next {
                Some('.') => after.next().is_some_and(inside),
                Some(c) => inside(c),
                None => false,
            };
            !before.is_some_and(|c| inside(c) || c == '.') && !goes_on
        })
    }

    /// The reason the package gives with `word`; `None` when it does not permit it.
    pub(super) fn permits(&self, word: &str) -> Option<String> {
        self.text.lines().find_map(|line| {
            let mut words = line.split_whitespace();
            words.find(|found| found.trim_end_matches(['.', ',', ';', ':']) == word)?;
            let reason: Vec<&str> = words.take_while(|next| !next.starts_with('@')).collect();
            let reason = reason.join(" ");
            let letters = reason.chars().filter(|c| c.is_alphabetic()).count();
            (letters >= MIN_REASON).then_some(reason)
        })
    }

    /// Why the agent may not change `path`, when it may not.
    pub(super) fn refused_path(&self, path: &str) -> Option<&'static str> {
        refused_path(path).or_else(|| {
            (is_build_file(path) && !self.names(path)).then_some(
                "decides how the change is built and tested, and the work package does not name it",
            )
        })
    }
}

/// Why nobody's package can permit changing `path`: it is not a plain repository path, or it
/// decides how the repository is checked, reviewed or worked on.
fn refused_path(path: &str) -> Option<&'static str> {
    let plain = !path.is_empty()
        && path.len() <= 512
        && !path.contains('\\')
        && !path.chars().any(char::is_control)
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..");
    if !plain {
        return Some("is not a plain repository path");
    }
    let lower = path.to_ascii_lowercase();
    let guarded = lower.split('/').any(|part| {
        matches!(
            part,
            // The repository and its review.
            ".git"
                | ".gitmodules"
                | ".gitattributes"
                | "codeowners"
                // CI and hooks.
                | ".github"
                | ".gitlab"
                | ".circleci"
                | ".buildkite"
                | ".woodpecker"
                | ".githooks"
                | ".husky"
                | ".gitlab-ci.yml"
                | ".travis.yml"
                | "jenkinsfile"
                | "azure-pipelines.yml"
                | "bitbucket-pipelines.yml"
                | ".pre-commit-config.yaml"
                | "lefthook.yml"
                | "lefthook.yaml"
                // The configuration of the tools that judge the change.
                | ".cargo"
                | ".config"
                | "nextest.toml"
                | "clippy.toml"
                | ".clippy.toml"
                | "rustfmt.toml"
                | ".rustfmt.toml"
                | "rust-toolchain"
                | "rust-toolchain.toml"
                | "pytest.ini"
                | ".pytest.ini"
                | "tox.ini"
                | "setup.cfg"
                | "noxfile.py"
                | "mypy.ini"
                | "ruff.toml"
                | ".ruff.toml"
                | ".coveragerc"
                | ".npmrc"
                | "biome.json"
                | ".clang-format"
                | ".clang-tidy"
                | ".editorconfig"
                // What an editor, a shell or a container runs by itself.
                | ".vscode"
                | ".idea"
                | ".devcontainer"
                | ".devcontainer.json"
                | ".env"
                | ".envrc"
                // Instructions to agents.
                | ".mcp.json"
                | ".claude"
                | ".codex"
                | ".cursor"
                | ".cursorrules"
                | ".gemini"
                | "claude.md"
                | "agents.md"
                | "gemini.md"
                | "copilot-instructions.md"
        ) || [
            ".env.",
            "jest.config.",
            "vitest.config.",
            "vitest.workspace.",
            "playwright.config.",
            "cypress.config.",
            "karma.conf.",
            ".mocharc",
            "eslint.config.",
            ".eslintrc",
            ".prettierrc",
            "prettier.config.",
            ".golangci.",
        ]
        .iter()
        .any(|start| part.starts_with(start))
    });
    let ci = lower.starts_with("ci/") || format!("/{lower}").contains("/scripts/ci/");
    (guarded || ci).then_some("controls how this repository is checked, reviewed or worked on")
}

/// Whether `path` decides how the repository is built, so also what its tests run.
pub(super) fn is_build_file(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    let name = lower.rsplit('/').next().unwrap_or_default();
    matches!(
        name,
        "build.rs"
            | "cargo.toml"
            | "cargo.lock"
            | "package.json"
            | "package-lock.json"
            | "npm-shrinkwrap.json"
            | "yarn.lock"
            | "pnpm-lock.yaml"
            | "pnpm-workspace.yaml"
            | "bun.lock"
            | "bun.lockb"
            | "conftest.py"
            | "sitecustomize.py"
            | "pyproject.toml"
            | "uv.lock"
            | "poetry.lock"
            | "setup.py"
            | "makefile"
            | "gnumakefile"
            | "justfile"
            | "cmakelists.txt"
            | "go.mod"
            | "go.sum"
            | "go.work"
            | "pom.xml"
            | "mvnw"
            | "mvnw.cmd"
            | "gradlew"
            | "gradlew.bat"
            | "gradle.properties"
            | "nuget.config"
            | "global.json"
    ) || [
        "requirements",
        "dockerfile",
        "docker-compose",
        "compose.y",
        "tsconfig",
        "vite.config.",
        "webpack.config.",
        "rollup.config.",
        "babel.config.",
        "svelte.config.",
        "next.config.",
    ]
    .iter()
    .any(|start| name.starts_with(start))
        || [
            ".mk",
            ".cmake",
            ".gradle",
            ".gradle.kts",
            ".sln",
            ".slnx",
            ".csproj",
            ".props",
            ".targets",
            ".pth",
        ]
        .iter()
        .any(|end| name.ends_with(end))
        || lower
            .split('/')
            .any(|part| matches!(part, ".mvn" | "gradle"))
}

/// A fixed pattern. One that does not compile refuses every change ([`weakened`]).
fn pattern(text: &str) -> Option<Regex> {
    Regex::new(text).ok()
}

/// A test whose name stands on the line that declares it.
static NAMED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    pattern(
        r#"^(?:(?:async\s+)?def\s+(test\w*)|func\s+((?:Test|Fuzz|Example)\w*)\s*\(|(?:it|test|describe)(?:\.\w+)*\(\s*["'`](.+?)["'`]|TEST(?:_F|_P)?\(\s*(\w+\s*,\s*\w+))"#,
    )
});
/// An attribute that makes the next function a test.
static MARKER: LazyLock<Option<Regex>> = LazyLock::new(|| {
    pattern(
        r"^(?:#\[(?:\w+::)*(?:test|rstest|test_case|quickcheck|wasm_bindgen_test)\b|@(?:Test|ParameterizedTest|RepeatedTest)\b|\[(?:Fact|Theory|Test|TestMethod|TestCase|DataTestMethod)\b)",
    )
});
static FUNCTION: LazyLock<Option<Regex>> = LazyLock::new(|| pattern(r"(\w+)\s*(?:<[^>]*>)?\s*\("));
/// Something that keeps a declared test from running, or keeps the others from running.
static SKIP: LazyLock<Option<Regex>> = LazyLock::new(|| {
    pattern(
        r"#\[ignore|#\[cfg\(any\(\)\)\]|cfg_attr\([^\]]*\bignore\b|\b(?:it|test|describe|context|suite)\.(?:skip|only|todo|fixme|failing)\b|\bx(?:it|test|describe)\s*\(|@(?:Disabled|Ignore)\b|\[Ignore|\[(?:Fact|Theory)\([^)]*Skip|\bt\.Skip(?:f|Now)?\(|GTEST_SKIP|\bDISABLED_|pytest\.(?:mark\.(?:skip|xfail)|skip\()|unittest\.(?:skip|expectedFailure)|\.skipTest\(",
    )
});
static TEST_FILE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    pattern(
        r"(?:^|/)(?:tests?|__tests__|specs?)/|(?:^|/)test_[^/]*\.py$|_test\.\w+$|\.(?:test|spec)\.\w+$|Tests?\.(?:java|cs)$",
    )
});

/// A line that checks something, in any of the languages.
static ASSERTION: LazyLock<Option<Regex>> = LazyLock::new(|| {
    pattern(
        r"(?:^|[^.\w])(?:debug_)?assert\w*!?\s*[\s(]|(?:^|[^.\w])expect\w*\s*\(|\bself\.assert\w+\s*\(|\b(?:Assert\w*|assert|require)\.\w+|\b(?:t|b)\.(?:Error|Fatal|Fail)\w*\s*\(|\b(?:EXPECT|ASSERT)_\w+\s*\(|\.should\b|\bpytest\.raises\b",
    )
});
/// The words an assertion is made of when it says nothing about the code.
static EMPTY_WORDS: LazyLock<Option<Regex>> = LazyLock::new(|| {
    pattern(
        r"^(?:(?:debug_)?assert\w*|expect\w*|self|Assert\w*|require|Is\w+|Are\w+|Not\w+|Equal\w*|True|False|to[A-Z]\w*|be[A-Z]?\w*|not|true|false|None|null|nil|undefined|t|is|EXPECT_\w+|ASSERT_\w+|\d\w*)$",
    )
});
static STRING: LazyLock<Option<Regex>> =
    LazyLock::new(|| pattern(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'"#));
/// An attribute that decides whether the item below it exists.
static CONDITION: LazyLock<Option<Regex>> = LazyLock::new(|| pattern(r"^#!?\[cfg(?:_attr)?\("));
/// A way to leave a test before its end, or never to enter a part of it.
static EXIT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    pattern(
        r"\breturn\s*(?:Ok\(\(\)\)|nil|None|null|undefined|true|false)?\s*(?:;|\}|$)|\bprocess::exit\b|\bprocess\.exit\b|\bsys\.exit\b|\bos\.(?:_exit|Exit)\b|\bpytest\.exit\b|\bif\s+\(?\s*(?:false|False|0)\s*\)?\s*[:{]|\bwhile\s+\(?\s*(?:false|False|0)\b",
    )
});
/// A line that begins a function of any kind.
static DECLARATION: LazyLock<Option<Regex>> = LazyLock::new(|| {
    pattern(
        r"^(?:pub(?:\([^)]*\))?\s+)?(?:const\s+|async\s+|unsafe\s+|static\s+|public\s+|private\s+|protected\s+|export\s+)*(?:fn|def|func|function|void)\s+\w",
    )
});
static MODULE: LazyLock<Option<Regex>> =
    LazyLock::new(|| pattern(r"^(?:pub(?:\([^)]*\))?\s+)?(?:mod|impl)\b"));

fn matches(pattern: &LazyLock<Option<Regex>>, text: &str) -> bool {
    pattern.as_ref().is_some_and(|found| found.is_match(text))
}

/// Whether `path` holds tests by its name.
pub(super) fn is_test_file(path: &str) -> bool {
    matches(&TEST_FILE, path)
}

/// One file's part of a unified diff: each line with its mark (`-`, `+` or a space). `None` is a
/// jump to another place in the file.
#[derive(Default)]
struct FileDiff<'a> {
    path: &'a str,
    lines: Vec<Option<(char, &'a str)>>,
}

/// The files of a unified diff.
///
/// Inside a hunk the hunk's own counts say how many lines follow, so a removed line that reads
/// `-- a/x` is not mistaken for the header of a file.
fn files(diff: &str) -> Vec<FileDiff<'_>> {
    let mut files = vec![FileDiff::default()];
    let (mut old, mut new) = (0_usize, 0_usize);
    for line in diff.lines() {
        let inside = old > 0 || new > 0;
        if !inside {
            if let Some(path) = line.strip_prefix("--- ") {
                files.push(FileDiff {
                    path: path.strip_prefix("a/").unwrap_or(path),
                    lines: Vec::new(),
                });
                continue;
            }
            if let Some(path) = line.strip_prefix("+++ ") {
                if let (Some(file), true) = (files.last_mut(), path != "/dev/null") {
                    file.path = path.strip_prefix("b/").unwrap_or(path);
                }
                continue;
            }
            if let Some(range) = line.strip_prefix("@@") {
                let count = |mark: char| {
                    range
                        .split_whitespace()
                        .find_map(|part| part.strip_prefix(mark))
                        .map_or(0, |part| {
                            part.split_once(',')
                                .map_or(1, |(_, count)| count.parse().unwrap_or(0))
                        })
                };
                (old, new) = (count('-'), count('+'));
                if let Some(file) = files.last_mut() {
                    file.lines.push(None);
                }
                continue;
            }
        }
        let mark = line.chars().next().unwrap_or(' ');
        let text = line.get(1..).unwrap_or_default();
        match mark {
            '-' => old = old.saturating_sub(1),
            '+' => new = new.saturating_sub(1),
            ' ' => {
                old = old.saturating_sub(1);
                new = new.saturating_sub(1);
            }
            _ => continue,
        }
        if let Some(file) = files.last_mut() {
            file.lines.push(Some((mark, text)));
        }
    }
    files.retain(|file| !file.lines.is_empty());
    files
}

impl<'a> FileDiff<'a> {
    /// The lines before the change (`-`) or after it (`+`), with the unchanged lines around them.
    fn side(&self, mark: char) -> Vec<Option<(char, &'a str)>> {
        let on_side =
            |line: &&Option<(char, &str)>| line.is_none_or(|(seen, _)| seen == mark || seen == ' ');
        self.lines.iter().filter(on_side).copied().collect()
    }

    fn texts(&self, mark: char) -> impl Iterator<Item = Option<&'a str>> {
        self.side(mark)
            .into_iter()
            .map(|line| line.map(|(_, text)| text))
    }

    /// Whether the file existed before the change.
    fn existed(&self) -> bool {
        self.lines
            .iter()
            .flatten()
            .any(|(mark, _)| matches!(mark, '-' | ' '))
    }
}

/// A line without its strings and its comment.
fn code_of(line: &str) -> String {
    let line = line.trim();
    if line.starts_with("//")
        || line.starts_with('*')
        || line.starts_with("/*")
        || (line.starts_with('#') && !line.starts_with("#[") && !line.starts_with("#!["))
    {
        return String::new();
    }
    let bare = match STRING.as_ref() {
        Some(string) => string.replace_all(line, "\"\"").into_owned(),
        None => line.to_owned(),
    };
    match bare.split_once("//") {
        Some((code, _)) => code.trim_end().to_owned(),
        None => bare,
    }
}

/// The assertions on one side of a file that say something about the code, each as one text
/// without spaces, however many lines it takes.
fn assertions(side: &[Option<(char, &str)>]) -> Vec<String> {
    const LONGEST: usize = 40;
    let Some(assertion) = ASSERTION.as_ref() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (index, line) in side.iter().enumerate() {
        let Some((_, first)) = line else { continue };
        let first = code_of(first);
        for start in assertion.find_iter(&first).map(|start| start.start()) {
            let rest = side[index + 1..]
                .iter()
                .take(LONGEST)
                .map_while(|line| *line);
            let text = statement(&first[start..], rest.map(|(_, line)| code_of(line)));
            let says_something = text
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .filter(|word| !word.is_empty())
                .any(|word| !matches(&EMPTY_WORDS, word));
            if says_something {
                let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
                let text = text.trim_start_matches(|c: char| !c.is_alphanumeric());
                found.push(text.replace(",)", ")"));
            }
        }
    }
    found
}

/// The statement that begins `first`, with the lines that follow while a bracket is open.
fn statement(first: &str, rest: impl Iterator<Item = String>) -> String {
    let mut text = String::new();
    let mut open = 0_i64;
    for line in std::iter::once(first.to_owned()).chain(rest) {
        for c in line.chars() {
            match c {
                '(' | '[' | '{' => open += 1,
                ')' | ']' | '}' => open -= 1,
                _ => {}
            }
            if open < 0 || (c == ';' && open == 0) {
                return text;
            }
            text.push(c);
        }
        if open == 0 {
            return text;
        }
        text.push(' ');
    }
    text
}

/// Take from `left` everything that is also in `right`, one for one.
fn without(left: Vec<String>, right: &[String]) -> Vec<String> {
    let mut right = right.to_vec();
    left.into_iter()
        .filter(|item| match right.iter().position(|other| other == item) {
            Some(index) => {
                right.swap_remove(index);
                false
            }
            None => true,
        })
        .collect()
}

/// One declared test on one side of a file.
struct Declared<'a> {
    name: String,
    /// Whether its declaration is an unchanged line.
    unchanged: bool,
    /// Its attributes, declaration and body, as far as the diff shows them, each with its place
    /// on the side.
    lines: Vec<(usize, char, &'a str)>,
}

/// The tests on one side of a file, each with its own lines.
fn blocks<'a>(side: &[Option<(char, &'a str)>]) -> Vec<Declared<'a>> {
    let mut tests: Vec<Declared<'a>> = Vec::new();
    // Attributes seen since the last code line; they belong to the next item.
    let mut waiting: Vec<(usize, char, &'a str)> = Vec::new();
    let mut inside = false;
    let mut open = 0_i64;
    let mut indent = 0;
    let mut entered = false;
    for (index, line) in side.iter().enumerate() {
        let Some((mark, text)) = *line else {
            waiting.clear();
            inside = false;
            continue;
        };
        let line = text.trim();
        let depth = text.len() - text.trim_start().len();
        // A block ends where its braces close, or, without braces, where the indent does. A test
        // within a group is a test of its own.
        let past = !line.is_empty() && !entered && depth <= indent && !line.starts_with(['{', ')']);
        if past || matches(&NAMED, line) {
            inside = false;
        }
        if inside {
            if let Some(test) = tests.last_mut() {
                test.lines.push((index, mark, text));
            }
        } else {
            let attribute = line.starts_with(['@', '[']) || line.starts_with("#[");
            if attribute && !line.contains("] ") {
                waiting.push((index, mark, text));
                continue;
            }
            if line.is_empty() || line.starts_with("//") {
                continue;
            }
            let mut lines = std::mem::take(&mut waiting);
            lines.push((index, mark, text));
            let shown = lines.iter().map(|(_, _, text)| Some(*text));
            let Some(name) = declared(shown).0.into_iter().find(|name| name != UNNAMED) else {
                continue;
            };
            tests.push(Declared {
                name,
                unchanged: mark == ' ',
                lines,
            });
            (inside, open, indent, entered) = (true, 0, depth, false);
        }
        let code = code_of(text);
        open += code.matches('{').count() as i64;
        open -= code.matches('}').count() as i64;
        entered |= code.contains('{');
        if entered && open <= 0 {
            inside = false;
        }
    }
    tests
}

/// What a test that existed before the change gained that keeps it, or a part of it, from
/// running.
fn hollowed(file: &FileDiff<'_>) -> Vec<String> {
    let mut reasons = Vec::new();
    let before = blocks(&file.side('-'));
    let after = blocks(&file.side('+'));
    let old_lines: Vec<&str> = file.texts('-').flatten().map(str::trim).collect();
    let side = file.side('+');
    // Whether the new line at `index` keeps what follows it from running or from being compiled.
    let keeps_out = |index: usize| {
        let Some((mark, text)) = side[index] else {
            return false;
        };
        let line = text.trim();
        if mark != '+' || old_lines.contains(&line) {
            return false;
        }
        (matches(&CONDITION, line) && !line.starts_with("#[cfg(test)]"))
            || matches(&EXIT, &code_of(line))
            || line.starts_with("#if")
            || (line.contains("/*") && !line.contains("*/") && swallows(&side[index + 1..]))
    };
    let mut own: Vec<usize> = Vec::new();
    for test in &after {
        own.extend(test.lines.iter().map(|(index, ..)| *index));
        if !test.unchanged && !before.iter().any(|old| old.name == test.name) {
            continue;
        }
        if let Some((_, _, line)) = test.lines.iter().find(|(index, ..)| keeps_out(*index)) {
            reasons.push(format!(
                "{}: {} now has {:?}, so it may not run to its end",
                plain(file.path),
                plain(&test.name),
                plain(line.trim())
            ));
        }
    }
    if !file.existed() {
        return reasons;
    }
    // Lines outside every test that is shown: a condition over a module of tests, or a part of a
    // test whose declaration is too far away for the diff to show.
    let about_tests = is_test_file(file.path) || !before.is_empty();
    let mut declaration_seen = false;
    let mut asserts = false;
    for (index, line) in side.iter().enumerate() {
        let Some((_, text)) = *line else {
            declaration_seen = false;
            asserts = side[index + 1..]
                .iter()
                .map_while(|line| *line)
                .any(|(_, line)| matches(&ASSERTION, &code_of(line)));
            continue;
        };
        let trimmed = text.trim();
        declaration_seen |= matches(&DECLARATION, trimmed) || matches(&NAMED, trimmed);
        if own.contains(&index) || !keeps_out(index) {
            continue;
        }
        let next = side[index + 1..]
            .iter()
            .map_while(|line| *line)
            .map(|(mark, line)| (mark, line.trim()))
            .find(|(_, line)| !line.is_empty() && !line.starts_with("#["));
        let over_a_module = next.is_some_and(|(mark, line)| {
            matches(&MODULE, line) && (about_tests || mark == ' ' && line.contains("test"))
        });
        let hides = if matches(&CONDITION, trimmed) {
            over_a_module || (trimmed.starts_with("#![") && about_tests)
        } else if matches(&EXIT, &code_of(text)) {
            !declaration_seen && (is_test_file(file.path) || asserts)
        } else {
            about_tests
        };
        if hides {
            reasons.push(format!(
                "{}: {:?} may keep existing tests from running",
                plain(file.path),
                plain(trimmed)
            ));
        }
    }
    reasons
}

/// Whether a comment that opens above `lines` runs on into a line that was there before.
fn swallows(lines: &[Option<(char, &str)>]) -> bool {
    for line in lines {
        match line {
            Some(('+', text)) if text.contains("*/") => return false,
            Some(('+', _)) => {}
            _ => return true,
        }
    }
    true
}

/// Every line the change takes from a test that existed, under the name of its file. A line that
/// is only moved within the file is not gone.
pub(super) fn removed_test_lines(diff: &str) -> Vec<String> {
    let mut removed = Vec::new();
    for file in files(diff) {
        let added: Vec<String> = file
            .lines
            .iter()
            .flatten()
            .filter(|(mark, _)| *mark == '+')
            .map(|(_, line)| line.trim().to_owned())
            .collect();
        let gone: Vec<String> = if is_test_file(file.path) {
            let lines = file.lines.iter().flatten();
            lines
                .filter(|(mark, _)| *mark == '-')
                .map(|(_, line)| line.trim().to_owned())
                .collect()
        } else {
            blocks(&file.side('-'))
                .iter()
                .flat_map(|test| &test.lines)
                .filter(|(_, mark, _)| *mark == '-')
                .map(|(_, _, line)| line.trim().to_owned())
                .collect()
        };
        let gone = without(gone, &added);
        removed.extend(
            gone.into_iter()
                .filter(|line| line.chars().any(char::is_alphanumeric))
                .map(|line| format!("{}: {line}", plain(file.path))),
        );
    }
    removed
}

/// The name of a test whose declaration does not show one.
const UNNAMED: &str = "a test";

/// The tests declared in `lines`, and how many times something there keeps a test from running.
fn declared<'a>(lines: impl Iterator<Item = Option<&'a str>>) -> (Vec<String>, usize) {
    let mut names = Vec::new();
    let mut skips = 0;
    let mut marked = false;
    for line in lines {
        let Some(line) = line.map(str::trim) else {
            if std::mem::take(&mut marked) {
                names.push(UNNAMED.to_owned());
            }
            continue;
        };
        skips += SKIP.as_ref().map_or(0, |skip| skip.find_iter(line).count());
        if let Some(found) = NAMED.as_ref().and_then(|named| named.captures(line)) {
            names.extend(
                found
                    .iter()
                    .skip(1)
                    .flatten()
                    .map(|name| name.as_str().to_owned()),
            );
            continue;
        }
        let mut rest = line;
        if MARKER.as_ref().is_some_and(|marker| marker.is_match(line)) {
            marked = true;
            // `#[test] fn name()` on one line; the attribute's own brackets are not the name.
            rest = line.split_once("] ").map_or("", |(_, rest)| rest);
        }
        if marked
            && !rest.starts_with(['#', '@', '[', '/', '*'])
            && let Some(name) = FUNCTION
                .as_ref()
                .and_then(|function| function.captures(rest))
                .and_then(|found| found.get(1))
        {
            names.push(name.as_str().to_owned());
            marked = false;
        }
    }
    if marked {
        names.push(UNNAMED.to_owned());
    }
    (names, skips)
}

/// How a change weakens the tests, one line per reason; empty when nothing shows that it does.
///
/// It reads the text of the change, so it sees a test that is removed, renamed, skipped, left
/// early or compiled out, and a file that loses more assertions than it gains. It does not prove
/// that the tests that remain are good; that is the reviewer's.
pub(super) fn weakened(diff: &str, removed_files: &[String]) -> Vec<String> {
    let patterns = [
        &*NAMED,
        &*MARKER,
        &*FUNCTION,
        &*SKIP,
        &*TEST_FILE,
        &*ASSERTION,
        &*EMPTY_WORDS,
        &*STRING,
        &*CONDITION,
        &*EXIT,
        &*DECLARATION,
        &*MODULE,
    ];
    if patterns.iter().any(|pattern| pattern.is_none()) {
        return vec!["the check for removed tests does not work".to_owned()];
    }
    let mut reasons: Vec<String> = removed_files
        .iter()
        .filter(|path| TEST_FILE.as_ref().is_some_and(|file| file.is_match(path)))
        .map(|path| format!("test file removed: {}", plain(path)))
        .collect();
    let files = files(diff);
    let side = |mark: char| {
        files
            .iter()
            .flat_map(move |file| file.texts(mark).chain([None]))
    };
    let (before, skipped_before) = declared(side('-'));
    let (mut after, skipped_after) = declared(side('+'));
    for name in before {
        match after.iter().position(|kept| *kept == name) {
            Some(index) => {
                after.swap_remove(index);
            }
            None => reasons.push(format!("test removed or renamed: {}", plain(&name))),
        }
    }
    if skipped_after > skipped_before {
        reasons.push(format!(
            "{} more place(s) that skip a test",
            skipped_after - skipped_before
        ));
    }
    // Per file, so assertions about something else cannot stand in for the lost ones. The same
    // assertion in another file can: it moved.
    let changes: Vec<(&str, Vec<String>, Vec<String>)> = files
        .iter()
        .map(|file| {
            let (old, new) = (assertions(&file.side('-')), assertions(&file.side('+')));
            (file.path, without(old.clone(), &new), without(new, &old))
        })
        .collect();
    let mut gained: Vec<String> = changes
        .iter()
        .flat_map(|(_, _, gained)| gained.clone())
        .collect();
    for (path, lost, own) in &changes {
        let mut fewer = lost.len().saturating_sub(own.len());
        for assertion in lost {
            if fewer == 0 {
                break;
            }
            if let Some(index) = gained.iter().position(|moved| moved == assertion) {
                gained.swap_remove(index);
                fewer -= 1;
            }
        }
        if fewer > 0 {
            reasons.push(format!("{}: {fewer} assertion(s) fewer", plain(path)));
        }
    }
    reasons.extend(files.iter().flat_map(hollowed));
    reasons
}

/// The languages by file ending, with the toolchain whose tests run them; no toolchain for code
/// that none of them runs.
const LANGUAGES: [(Option<&str>, &[&str]); 8] = [
    (Some("rust"), &["rs"]),
    (Some("go"), &["go"]),
    (Some("python"), &["py", "pyi", "pyx"]),
    (
        Some("js"),
        &[
            "js", "mjs", "cjs", "jsx", "ts", "mts", "cts", "tsx", "vue", "svelte",
        ],
    ),
    (Some("java"), &["java", "kt", "groovy"]),
    (Some("csharp"), &["cs", "fs", "vb"]),
    (
        Some("c"),
        &["c", "h", "cc", "cpp", "cxx", "hh", "hpp", "hxx"],
    ),
    (
        None,
        &[
            "sh", "bash", "zsh", "fish", "ps1", "bat", "cmd", "rb", "php", "pl", "lua", "swift",
            "scala", "ex", "exs", "erl", "hs", "clj", "dart", "r", "zig", "nim", "awk",
        ],
    ),
];
/// Files that do something and that no toolchain tests by themselves.
const UNPROVEN: [&str; 7] = ["sql", "html", "css", "scss", "tf", "yaml", "yml"];

fn ending(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or_default();
    let ending = name.rsplit_once('.').map_or("", |(_, ending)| ending);
    ending.to_ascii_lowercase()
}

/// The changed files in a language that the tests of `toolchain` do not run.
pub(super) fn untested(paths: &[String], toolchain: Option<&str>) -> Vec<String> {
    paths
        .iter()
        .filter(|path| {
            let ending = ending(path);
            LANGUAGES.iter().any(|(runs, endings)| {
                endings.contains(&ending.as_str()) && (runs.is_none() || *runs != toolchain)
            })
        })
        .cloned()
        .collect()
}

/// The changed files that are not code of a tested language but do something all the same.
pub(super) fn unproven(paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .filter(|path| UNPROVEN.contains(&ending(path).as_str()))
        .cloned()
        .collect()
}

/// Lines from outside as a block of code in a pull request: nothing in it can end the block,
/// close an issue or mention somebody.
pub(super) fn quoted(lines: &[String], most: usize) -> String {
    const LONGEST: usize = 200;
    let mut block = String::from("```text\n");
    for line in lines.iter().take(most) {
        let line: String = line
            .chars()
            .take(LONGEST)
            .map(|c| match c {
                '`' => '\'',
                c if c.is_control() => ' ',
                c => c,
            })
            .collect();
        block.push_str("- ");
        // `#12` would name an issue.
        for (index, c) in line.char_indices() {
            block.push(c);
            let digit = line[index + c.len_utf8()..].starts_with(|c: char| c.is_ascii_digit());
            if c == '#' && digit {
                block.push(' ');
            }
        }
        block.push('\n');
    }
    block.push_str("```");
    if lines.len() > most {
        block.push_str(&format!(
            "\n({} more lines are not shown.)",
            lines.len() - most
        ));
    }
    block
}

/// Text from the repository as it may stand in a pull request: no markup, no mention, one line.
pub(super) fn plain(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            c if c.is_alphanumeric() || matches!(c, ' ' | '_' | '-' | '.' | '/' | ',') => c,
            _ => '?',
        })
        .take(200)
        .collect()
}

/// A reason from the work package as it may stand in a sentence: as [`plain`], with the signs an
/// ordinary sentence uses.
pub(super) fn prose(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '(' | ')' | '\'' | ';' | '!' | '?' | '%' | '+' | '=' => c,
            c => plain(c.encode_utf8(&mut [0; 4]))
                .chars()
                .next()
                .unwrap_or('?'),
        })
        .take(200)
        .collect::<String>()
        .trim_end_matches('.')
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guarded_and_irregular_paths_are_refused() {
        let named = |path: &str| Package::new(&[path]);
        for path in [
            "src/lib.rs",
            "docs/a b.md",
            "app/[id].tsx",
            ".gitignore",
            "src/ci/mod.rs",
            "src/requests.rs",
        ] {
            assert_eq!(Package::new(&[]).refused_path(path), None, "{path}");
        }
        // Naming these in the package does not help.
        for path in [
            ".github/workflows/ci.yml",
            ".GitHub/workflows/ci.yml",
            "pkg/.claude/settings.json",
            "docs/CODEOWNERS",
            "CLAUDE.md",
            ".git/config",
            ".cargo/config.toml",
            ".config/nextest.toml",
            ".mcp.json",
            ".envrc",
            ".env",
            "app/.env.production",
            ".vscode/tasks.json",
            ".devcontainer/devcontainer.json",
            ".idea/run.xml",
            "scripts/ci/gate.sh",
            "app/scripts/ci/gate.sh",
            "web/vitest.config.ts",
            "../outside",
            "/etc/passwd",
            "a//b",
            "a\nb",
            "",
        ] {
            assert!(named(path).refused_path(path).is_some(), "{path:?}");
        }
    }

    #[test]
    fn a_build_file_needs_its_full_name_in_the_package() {
        let package = Package::new(&["Add serde to Cargo.toml. Also `web/package.json`"]);
        assert_eq!(package.refused_path("Cargo.toml"), None);
        assert_eq!(package.refused_path("web/package.json"), None);
        for path in [
            "package.json",
            "crates/a/Cargo.toml",
            "build.rs",
            "conftest.py",
            "Makefile",
        ] {
            assert!(package.refused_path(path).is_some(), "{path}");
        }
        assert!(
            Package::new(&["see Cargo.toml.bak and my.Cargo.toml"])
                .refused_path("Cargo.toml")
                .is_some()
        );
    }

    #[test]
    fn a_removed_renamed_or_skipped_test_is_seen() {
        for diff in [
            "-#[test]\n-fn one() {}\n",
            " #[test]\n-fn one() {}\n+fn other() {}\n",
            "+#[ignore]\n #[test]\n fn one() {}\n",
            "-#[test]\n fn one() {}\n",
            "-def test_one():\n-    pass\n",
            "-def test_one():\n+@pytest.mark.skip\n+def test_one():\n",
            "-func TestOne(t *testing.T) {\n",
            "-it('adds', () => {})\n+it.skip('adds', () => {})\n",
            "-  @Test\n-  void adds() {}\n",
        ] {
            assert!(!weakened(diff, &[]).is_empty(), "{diff}");
        }
        for path in ["tests/one.rs", "a/test_x.py", "x.spec.ts", "a/AddTest.java"] {
            assert!(!weakened("", &[path.to_owned()]).is_empty(), "{path}");
        }
    }

    #[test]
    fn added_moved_and_edited_tests_are_not() {
        for diff in [
            "+#[test]\n+fn new() {}\n",
            // The two ways a diff can show a test added before another one.
            " #[test]\n+fn new() {}\n+\n+#[test]\n fn old() {}\n",
            "+#[test]\n+fn new() {}\n+\n #[test]\n fn old() {}\n",
            "--- a/a.rs\n+++ b/a.rs\n@@ -1 +0,0 @@\n-#[test]\n-fn one() {}\n--- a/b.rs\n+++ b/b.rs\n@@ -0,0 +1 @@\n+#[test]\n+fn one() {}\n",
            " #[test]\n fn one() {\n-    assert!(a);\n+    assert!(a.iter().skip(1).count() > 0);\n }\n",
            "-#[test] fn one() {}\n+#[test]\n+fn one() {}\n",
        ] {
            assert_eq!(weakened(diff, &[]), Vec::<String>::new(), "{diff}");
        }
        assert!(weakened("", &["src/old.rs".to_owned()]).is_empty());
    }

    #[test]
    fn a_permission_needs_the_exact_word_and_a_reason() {
        let permits = |text: &str| Package::new(&[text]).permits(REMOVES_TESTS);
        assert_eq!(
            permits("Drop it. @removes-tests: the old format is gone").as_deref(),
            Some("the old format is gone")
        );
        for text in [
            "it removes-tests because the old format is gone",
            "@removes-testsuite because the old format is gone",
            "@removes-tests",
            "@removes-tests 1234567890",
            "@removes-tests\nthe old format is gone",
            "@removes-tests @untested the page has no tests",
        ] {
            assert_eq!(permits(text), None, "{text}");
        }
    }

    #[test]
    fn a_hollowed_out_test_is_seen() {
        for diff in [
            // Emptied, with a new one beside it.
            " #[test]\n fn one() {\n-    assert_eq!(one(), 1);\n }\n+#[test]\n+fn b() { assert!(true); }\n",
            // An assertion that cannot fail in place of one that can.
            " fn one() {\n-    assert_eq!(one(), 1);\n+    assert!(true, \"one() works\");\n",
            " fn one() {\n-    assert_eq!(one(), 1);\n+    assert_eq!(1, 1);\n",
            "-    expect(total()).toBe(3)\n+    expect(true).toBe(true)\n",
            "-    assert total() == 3\n+    assert True\n",
            // Commented out.
            "-    assert_eq!(one(), 1);\n+    // assert_eq!(one(), 1);\n",
            // Left before the end.
            " #[test]\n fn one() {\n+    return;\n     assert_eq!(one(), 1);\n }\n",
            " #[test]\n fn one() {\n+    if cfg!(unix) { return; }\n     assert_eq!(one(), 1);\n }\n",
            " def test_one():\n+    return\n     assert one() == 1\n",
            " func TestOne(t *testing.T) {\n+\treturn\n \tif One() != 1 {\n",
            // The declaration is too far away to be shown.
            "--- a/tests/x.rs\n+++ b/tests/x.rs\n@@ -9,1 +9,2 @@\n+    return Ok(());\n     assert_eq!(one(), 1);\n",
            // Never entered, or not compiled.
            " #[test]\n fn one() {\n+    if false {\n     assert_eq!(one(), 1);\n+    }\n }\n",
            "+#[cfg(FALSE)]\n #[test]\n fn one() {}\n",
            " #[test]\n+#[cfg(feature = \"never\")]\n fn one() {}\n",
            "-#[test]\n-fn one() {}\n+#[cfg(FALSE)]\n+#[test]\n+fn one() {}\n",
            "-#[cfg(test)]\n+#[cfg(all(test, windows))]\n mod tests {\n",
            "--- a/tests/x.rs\n+++ b/tests/x.rs\n@@ -1,1 +1,2 @@\n+#![cfg(windows)]\n use x;\n",
            "--- a/tests/x.rs\n+++ b/tests/x.rs\n@@ -1,1 +1,2 @@\n+/*\n use x;\n",
            // A removed line that looks like a header hides nothing.
            "--- a/x.rs\n+++ b/x.rs\n@@ -1,2 +1,0 @@\n--- a/y\n-assert_eq!(one(), 1);\n",
        ] {
            assert!(!weakened(diff, &[]).is_empty(), "{diff}");
        }
        // Assertions in another file do not make up for it.
        let elsewhere = "--- a/a.rs\n+++ b/a.rs\n@@ -1,1 +0,0 @@\n-assert_eq!(one(), 1);\n--- a/b.rs\n+++ b/b.rs\n@@ -0,0 +1,1 @@\n+assert_eq!(two(), 2);\n";
        assert_eq!(weakened(elsewhere, &[]), ["a.rs: 1 assertion(s) fewer"]);
    }

    #[test]
    fn ordinary_work_on_tests_is_not_hollowing() {
        for diff in [
            // One assertion over more lines.
            "-    assert_eq!(one(), 1);\n+    assert_eq!(\n+        one(),\n+        1,\n+    );\n",
            // A new test may do what an old one may not start doing.
            "+#[cfg(unix)]\n+#[test]\n+fn new() {\n+    if skip() { return; }\n+    assert!(x());\n+}\n \n #[test]\n fn old() {}\n",
            // Code outside tests.
            " fn helper() {\n+    if done { return; }\n     work();\n }\n",
            "+#[cfg(unix)]\n+fn only_here() {}\n #[test]\n fn old() {}\n",
            "-    let x = y.expect(\"a value\");\n+    let x = y?;\n",
            "+/// Returns; always.\n fn f() {}\n",
            "--- a/tests/x.js\n+++ b/tests/x.js\n@@ -1,1 +1,4 @@\n+/**\n+ * Why.\n+ */\n const a = 1;\n",
        ] {
            assert_eq!(weakened(diff, &[]), Vec::<String>::new(), "{diff}");
        }
    }

    #[test]
    fn every_removed_test_line_is_listed() {
        let diff = "--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1,6 +1,4 @@\n-let gone = 1;\n #[test]\n fn one() {\n-    let a = one();\n-    assert_eq!(a, 1);\n+    assert_eq!(a, 1);\n }\n";
        assert_eq!(removed_test_lines(diff), ["src/a.rs: let a = one();"]);
        let diff = "--- a/tests/h.rs\n+++ b/tests/h.rs\n@@ -1,1 +0,0 @@\n-fn helper() {}\n";
        assert_eq!(removed_test_lines(diff), ["tests/h.rs: fn helper() {}"]);
    }

    #[test]
    fn code_the_tests_do_not_run_is_named() {
        let paths = ["src/a.rs", "web/a.ts", "run.sh", "README.md", "m/1.sql"].map(str::to_owned);
        assert_eq!(untested(&paths, Some("rust")), ["web/a.ts", "run.sh"]);
        assert_eq!(untested(&paths, Some("js")), ["src/a.rs", "run.sh"]);
        assert_eq!(untested(&paths, None), ["src/a.rs", "web/a.ts", "run.sh"]);
        assert_eq!(unproven(&paths), ["m/1.sql"]);
    }

    #[test]
    fn a_quoted_line_stays_inside_its_block() {
        let lines = ["a```\n@who closes #12".to_owned(), "b".to_owned()];
        assert_eq!(
            quoted(&lines, 1),
            "```text\n- a''' @who closes # 12\n```\n(1 more lines are not shown.)"
        );
    }

    #[test]
    fn repository_text_cannot_add_markup() {
        assert_eq!(plain("a`@who`\n#1"), "a??who???1");
    }
}
