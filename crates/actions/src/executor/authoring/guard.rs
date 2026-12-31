//! What the agent's change may not do: touch a file that decides how the repository is checked,
//! touch a build file the package does not name, or weaken the tests.
//!
//! Everything here is a pure function over paths, the package's text and the workspace's diff.

use std::sync::LazyLock;

use regex::Regex;

/// The word in a work package that permits removing or skipping tests.
pub(super) const REMOVES_TESTS: &str = "@removes-tests";

/// What the work package itself permits.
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

    pub(super) fn may_remove_tests(&self) -> bool {
        self.text
            .split_whitespace()
            .any(|word| word.trim_end_matches(['.', ',', ';']) == REMOVES_TESTS)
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
                // Instructions to agents.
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

/// One side of a unified diff: the lines before the change (`-`) or after it (`+`), with the
/// unchanged lines around them. `None` marks a jump to another place.
fn side(diff: &str, mark: char) -> impl Iterator<Item = Option<&str>> {
    diff.lines().filter_map(move |line| {
        if line.starts_with("@@") || line.starts_with("--- ") || line.starts_with("+++ ") {
            return Some(None);
        }
        line.strip_prefix(mark)
            .or_else(|| line.strip_prefix(' '))
            .map(Some)
    })
}

/// The tests declared in `lines`, and how many times something there keeps a test from running.
fn declared<'a>(lines: impl Iterator<Item = Option<&'a str>>) -> (Vec<String>, usize) {
    const UNNAMED: &str = "a test";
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
/// It reads the text of the change, so it sees a removed, renamed or skipped test. It does not
/// see a test that keeps its name and proves less; that is the reviewer's.
pub(super) fn weakened(diff: &str, removed_files: &[String]) -> Vec<String> {
    let patterns = [&*NAMED, &*MARKER, &*FUNCTION, &*SKIP, &*TEST_FILE];
    if patterns.iter().any(|pattern| pattern.is_none()) {
        return vec!["the check for removed tests does not work".to_owned()];
    }
    let mut reasons: Vec<String> = removed_files
        .iter()
        .filter(|path| TEST_FILE.as_ref().is_some_and(|file| file.is_match(path)))
        .map(|path| format!("test file removed: {}", plain(path)))
        .collect();
    let (before, skipped_before) = declared(side(diff, '-'));
    let (mut after, skipped_after) = declared(side(diff, '+'));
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
    reasons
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
    fn only_the_exact_word_permits_removing_tests() {
        assert!(Package::new(&["Drop it. @removes-tests"]).may_remove_tests());
        assert!(!Package::new(&["it removes-tests", "@removes-testsuite"]).may_remove_tests());
    }

    #[test]
    fn repository_text_cannot_add_markup() {
        assert_eq!(plain("a`@who`\n#1"), "a??who???1");
    }
}
