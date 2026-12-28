#!/usr/bin/env python3
"""Unit tests for scripts/ci/classify_paths.py — path decoding, fail-safe and determinism.

# @verify=CLASSPATHS.1 quoted, spaced, deleted and renamed paths classify correctly
# @verify=CLASSPATHS.2 unreadable, empty or malformed input fails safe to true
# @verify=CLASSPATHS.3 deterministic verdicts, kind isolation and mutation controls
# @verify=ci-flow.service-image-gate.1 input paths select the gate and unrelated paths do not
# @verify=ci-flow.service-image-gate.2 an empty or unreadable diff fails closed and the mutation control fails an inverted predicate
# @verify=CI-LATENCY.3 data-only changes skip surfaces while design checks remain selected; docs/surface sources select both; empty/unreadable fails closed

The fixtures are the real git output shapes: C-style quoted paths from `git diff --name-only`
(`"docs/design/caf\303\251.md"`), name-status rows with TABS (`M\tpath`, `D\tpath`,
`R100\told\tnew`, `C075\told\tnew`), space-separated/arrow forms, and the malformed/raw inputs
that must never skip a heavy job.
"""

import contextlib
import importlib.util
import io
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
MODULE = HERE.parent / "classify_paths.py"
spec = importlib.util.spec_from_file_location("classify_paths", MODULE)
cp = importlib.util.module_from_spec(spec)
sys.modules["classify_paths"] = cp
spec.loader.exec_module(cp)


def run_cli(args, stdin=b"", timeout=20):
    """Run the classifier as CI does, returning (exit code, stdout text)."""
    if isinstance(stdin, str):
        stdin = stdin.encode("utf-8")
    proc = subprocess.run(
        [sys.executable, "-I", str(MODULE), *args],
        input=stdin,
        capture_output=True,
        timeout=timeout,
        check=False,
    )
    return proc.returncode, proc.stdout.decode("utf-8", "replace").strip()


class PathFormatTests(unittest.TestCase):
    """@verify=CLASSPATHS.1 — every changed-path form git emits is decoded before matching."""

    def test_git_quoted_non_ascii_design_and_lean_paths(self):
        quoted_design = '"docs/design/caf\\303\\251.md"\n'
        self.assertEqual(cp.parse_changed_paths(quoted_design), ["docs/design/café.md"])
        self.assertTrue(cp.needed("design", cp.parse_changed_paths(quoted_design)))
        code, out = run_cli(["design"], quoted_design)
        self.assertEqual((code, out), (0, "true"))

        quoted_lean = '"docs/spec/lean/Mod\\303\\250le.lean"\n'
        self.assertEqual(cp.parse_changed_paths(quoted_lean), ["docs/spec/lean/Modèle.lean"])
        self.assertTrue(cp.needed("lean", cp.parse_changed_paths(quoted_lean)))
        code, out = run_cli(["lean"], quoted_lean)
        self.assertEqual((code, out), (0, "true"))

    def test_git_quoted_quote_backslash_and_control_escapes(self):
        text = (
            '"docs/design/quoted\\"name.md"\n'
            '"docs/design/back\\\\slash.md"\n'
            '"docs/design/tab\\tname.md"\n'
        )
        paths = cp.parse_changed_paths(text)
        self.assertEqual(
            paths,
            ['docs/design/quoted"name.md', "docs/design/back\\slash.md", "docs/design/tab\tname.md"],
        )
        self.assertTrue(cp.needed("design", paths))

    def test_name_status_rows_include_modified_deleted_and_both_rename_side(self):
        text = (
            "M\tdocs/design/modified.md\n"
            "D\tdocs/design/deleted.md\n"
            "A\tdocs/plans/added.md\n"
            "R100\tdocs/design/old.md\tsrc/new.md\n"
            "C075\tsrc/copy.md\tdocs/spec/lean/copied.lean\n"
        )
        paths = cp.parse_changed_paths(text)
        self.assertEqual(
            paths,
            [
                "docs/design/modified.md",
                "docs/design/deleted.md",
                "docs/plans/added.md",
                "docs/design/old.md",
                "src/new.md",
                "src/copy.md",
                "docs/spec/lean/copied.lean",
            ],
        )
        self.assertTrue(cp.needed("design", paths))
        self.assertTrue(cp.needed("lean", paths))
        code, out = run_cli(["design"], text)
        self.assertEqual((code, out), (0, "true"))

    def test_rename_out_of_design_still_triggers_design_and_lean(self):
        design_to_src = "R100\tdocs/design/old.md\tsrc/new.md\n"
        lean_to_src = "R100\tdocs/spec/lean/Old.lean\tsrc/Old.lean\n"
        self.assertTrue(cp.needed("design", cp.parse_changed_paths(design_to_src)))
        self.assertTrue(cp.needed("lean", cp.parse_changed_paths(lean_to_src)))
        self.assertFalse(cp.needed("design", cp.parse_changed_paths("R100\tsrc/a.md\tsrc/b.md\n")))

    def test_quoted_name_status_tokens_are_decoded(self):
        text = 'R100\t"docs/design/caf\\303\\251.md"\t"docs/design/caf\\303\\2512.md"\n'
        paths = cp.parse_changed_paths(text)
        self.assertEqual(paths, ["docs/design/café.md", "docs/design/café2.md"])
        self.assertTrue(cp.needed("design", paths))

    def test_space_separated_name_status_and_arrow_renames(self):
        self.assertEqual(
            cp.parse_changed_paths("R100 docs/design/old.md src/new.md\n"),
            ["docs/design/old.md", "src/new.md"],
        )
        self.assertEqual(
            cp.parse_changed_paths("docs/design/old.md -> docs/design/new.md\n"),
            ["docs/design/old.md", "docs/design/new.md"],
        )
        self.assertEqual(
            cp.parse_changed_paths('R100 "docs/design/a b.md" "src/a b.md"\n'),
            ["docs/design/a b.md", "src/a b.md"],
        )

    def test_paths_with_spaces_are_preserved_not_stripped(self):
        paths = cp.parse_changed_paths("docs/design/with space.md\ndocs/design/trailing space \n")
        self.assertEqual(paths, ["docs/design/with space.md", "docs/design/trailing space "])
        self.assertTrue(cp.needed("design", paths))

    def test_quoted_unrelated_path_returns_false_and_mixed_returns_true(self):
        unrelated = '"src/caf\\303\\251.rs"\n'
        self.assertFalse(cp.needed("design", cp.parse_changed_paths(unrelated)))
        self.assertFalse(cp.needed("lean", cp.parse_changed_paths(unrelated)))
        code, out = run_cli(["design"], unrelated)
        self.assertEqual((code, out), (0, "false"))

        mixed = unrelated + '"docs/design/one.md"\n'
        code, out = run_cli(["design"], mixed)
        self.assertEqual((code, out), (0, "true"))


class FailSafeTests(unittest.TestCase):
    """@verify=CLASSPATHS.2 — unreadable/empty/malformed input never skips the heavy jobs."""

    def test_empty_and_whitespace_only_input_fail_safe_true(self):
        for kind in ("design", "surfaces", "lean", "service-image"):
            for payload in ("", "\n\n", "   \n\t\n"):
                code, out = run_cli([kind], payload)
                self.assertEqual((code, out), (0, "true"), (kind, payload))

    def test_missing_and_directory_diff_paths_fail_safe_true(self):
        with tempfile.TemporaryDirectory() as tmp:
            missing = Path(tmp) / "does-not-exist.txt"
            for kind in ("design", "surfaces", "lean", "service-image"):
                code, out = run_cli([kind, "--diff", str(missing)])
                self.assertEqual((code, out), (0, "true"), (kind, "missing"))
                code, out = run_cli([kind, "--diff", tmp])
                self.assertEqual((code, out), (0, "true"), (kind, "directory"))

    def test_invalid_utf8_file_and_stdin_fail_safe_true(self):
        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "bad-utf8.txt"
            bad.write_bytes(b"\xff\xfe\n")
            for kind in ("design", "lean", "service-image"):
                code, out = run_cli([kind, "--diff", str(bad)])
                self.assertEqual((code, out), (0, "true"), (kind, "file"))
                code, out = run_cli([kind], b"\xff\xfe\n")
                self.assertEqual((code, out), (0, "true"), (kind, "stdin"))

    def test_raw_diff_output_fails_safe_true(self):
        raw_diff = (
            "diff --git a/src/x.rs b/src/x.rs\n"
            "index 1111111..2222222 100644\n"
            "--- a/src/x.rs\n"
            "+++ b/src/x.rs\n"
            "@@ -1 +1 @@\n"
        )
        for kind in ("design", "lean", "service-image"):
            code, out = run_cli([kind], raw_diff)
            self.assertEqual((code, out), (0, "true"), kind)

    def test_malformed_lines_raise_unreadable_and_cli_prints_true(self):
        malformed = [
            '"docs/design/unterminated.md\n',
            '"docs/design/closed.md" trailing\n',
            '"docs/design/bad-escape\\q.md"\n',
            '"docs/design/short-octal\\30.md"\n',
            "docs/design/\x00nul.md\n",
            "R100\tonly-old.md\n",
            "R100\tdocs/design/a.md\tsrc/a.md\textra\n",
            "docs/design/raw\x07bell.md\n",
            "index abc..def 100644\n",
            ":100644 100644 abc def M\tdocs/design/x.md\n",
        ]
        for payload in malformed:
            with self.subTest(payload=payload):
                with self.assertRaises(cp.UnreadableDiff):
                    cp.parse_changed_paths(payload)
                code, out = run_cli(["design"], payload)
                self.assertEqual((code, out), (0, "true"))
                code, out = run_cli(["lean"], payload)
                self.assertEqual((code, out), (0, "true"))

    def test_valid_unrelated_input_still_returns_false(self):
        for kind in ("design", "lean", "service-image"):
            code, out = run_cli([kind], "src/main.rs\ndocs/plans/readme.md\n")
            self.assertEqual((code, out), (0, "false"), kind)

    def test_cli_usage_exit_codes_and_self_test(self):
        code, out = run_cli(["--self-test"])
        self.assertEqual(code, 0)
        self.assertIn("self-test ok", out)
        self.assertEqual(run_cli([])[0], 2)
        self.assertEqual(run_cli(["unknown"], "src/main.rs\n")[0], 2)
        self.assertEqual(run_cli(["design", "--diff"])[0], 2)
        code, out = run_cli(["design"], "src/main.rs\n")
        self.assertEqual((code, out), (0, "false"))


class DeterminismTests(unittest.TestCase):
    """@verify=CLASSPATHS.3 — deterministic verdicts, kind isolation and mutation controls."""

    def test_order_and_duplicate_independence(self):
        paths = ["docs/design/one.md", "src/main.rs", "seed/programme.json"]
        for kind, want in (("design", "true"), ("lean", "false"), ("service-image", "false")):
            outputs = {
                run_cli([kind], "\n".join(order) + "\n")[1]
                for order in (
                    paths,
                    list(reversed(paths)),
                    paths + paths,
                )
            }
            self.assertEqual(outputs, {want}, kind)

    def test_kind_isolation(self):
        self.assertTrue(cp.needed("design", cp.parse_changed_paths("docs/design/x.md\n")))
        self.assertFalse(cp.needed("lean", cp.parse_changed_paths("docs/design/x.md\n")))
        self.assertTrue(cp.needed("lean", cp.parse_changed_paths("docs/spec/lean/X.lean\n")))
        self.assertFalse(cp.needed("design", cp.parse_changed_paths("docs/spec/lean/X.lean\n")))
        self.assertTrue(cp.needed("design", cp.parse_changed_paths("scripts/ci/design-pack-data.sh\n")))
        self.assertFalse(cp.needed("lean", cp.parse_changed_paths("scripts/ci/design-pack-data.sh\n")))
        self.assertTrue(
            cp.needed("lean", cp.parse_changed_paths("scripts/ci/tests/lean_model_workflow.sh\n"))
        )
        self.assertFalse(
            cp.needed("design", cp.parse_changed_paths("scripts/ci/tests/lean_model_workflow.sh\n"))
        )

    def test_self_test_and_mutation_controls(self):
        code, out = run_cli(["--self-test"])
        self.assertEqual(code, 0, out)
        # The self-test embeds the mutation controls; this additionally proves the unquote
        # mutation changes classification of a real quoted path (non-vacuity of the fixture).
        quoted = '"docs/design/caf\\303\\251.md"\n'
        original_unquote = cp._unquote_git_path
        cp._unquote_git_path = lambda token: token
        try:
            naive = cp.parse_changed_paths(quoted)
            self.assertNotEqual(naive, ["docs/design/café.md"])
            self.assertFalse(cp.needed("design", naive))
        finally:
            cp._unquote_git_path = original_unquote
        # An inverted predicate must disagree with every fixture case.
        cases = cp._cases()
        original_needed = cp.needed
        cp.needed = lambda kind, paths: not original_needed(kind, paths)
        try:
            flipped = [case for case in cases if cp.needed(case[0], case[1]) != case[2]]
        finally:
            cp.needed = original_needed
        self.assertTrue(flipped)

    def test_self_test_fails_when_parser_is_disabled(self):
        # Execute the module's own self_test under a broken parser and prove it returns 1.
        original = cp.parse_changed_paths
        cp.parse_changed_paths = lambda text: []
        try:
            with contextlib.redirect_stderr(io.StringIO()):
                rc = cp.self_test()
        finally:
            cp.parse_changed_paths = original
        self.assertEqual(rc, 1)


class ServiceImageGateTests(unittest.TestCase):
    """Dockerfile.service inputs select the gate; unrelated workspace paths and docs do not."""

    SELECTED = (
        "docker/Dockerfile.service",
        ".dockerignore",
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        ".cargo/config.toml",
        "crates/platform/Cargo.toml",
        "crates/platform/src/lib.rs",
        ".github/workflows/ci-public.yml",
        "scripts/ci/classify_paths.py",
    )
    UNSELECTED = (
        "apps/server/src/lib.rs",
        "crates/domain/src/lib.rs",
        "docs/plans/03-DELIVERY.md",
    )

    def test_input_paths_select_gate_and_unrelated_paths_do_not(self):
        for path in self.SELECTED:
            with self.subTest(path=path):
                self.assertTrue(cp.needed("service-image", [path]))
                code, out = run_cli(["service-image"], path + "\n")
                self.assertEqual((code, out), (0, "true"), path)
        for path in self.UNSELECTED:
            with self.subTest(path=path):
                self.assertFalse(cp.needed("service-image", [path]))
                code, out = run_cli(["service-image"], path + "\n")
                self.assertEqual((code, out), (0, "false"), path)
        mixed = "apps/server/src/lib.rs\nCargo.lock\n"
        code, out = run_cli(["service-image"], mixed)
        self.assertEqual((code, out), (0, "true"))

    def test_kind_isolation_for_service_image(self):
        self.assertFalse(cp.needed("design", ["docker/Dockerfile.service"]))
        self.assertFalse(cp.needed("lean", ["Cargo.lock"]))
        self.assertTrue(cp.needed("service-image", ["Cargo.lock"]))
        self.assertTrue(cp.needed("design", ["docs/design/data/standards.json"]))
        self.assertFalse(cp.needed("service-image", ["docs/design/data/standards.json"]))


class ServiceImageFailSafeTests(unittest.TestCase):
    """Empty/unreadable input fails closed; the self-test mutation control refuses an inverted predicate."""

    def test_empty_and_unreadable_diff_fail_safe_true(self):
        code, out = run_cli(["service-image"], "")
        self.assertEqual((code, out), (0, "true"))
        with tempfile.TemporaryDirectory() as tmp:
            empty = Path(tmp) / "empty.txt"
            empty.write_text("", encoding="utf-8")
            code, out = run_cli(["service-image", "--diff", str(empty)])
            self.assertEqual((code, out), (0, "true"))
            missing = Path(tmp) / "missing.txt"
            code, out = run_cli(["service-image", "--diff", str(missing)])
            self.assertEqual((code, out), (0, "true"))
            code, out = run_cli(["service-image", "--diff", tmp])
            self.assertEqual((code, out), (0, "true"))

    def test_self_test_cases_and_inverted_predicate_mutation_control(self):
        code, out = run_cli(["--self-test"])
        self.assertEqual(code, 0, out)
        self.assertIn("self-test ok", out)
        svc_cases = [case for case in cp._cases() if case[0] == "service-image"]
        self.assertTrue(any(case[2] for case in svc_cases))
        self.assertTrue(any(not case[2] for case in svc_cases))
        original = cp.needed
        cp.needed = (
            lambda kind, paths: not original(kind, paths) if kind == "service-image" else original(kind, paths)
        )
        try:
            flipped = [case for case in svc_cases if cp.needed(case[0], case[1]) != case[2]]
        finally:
            cp.needed = original
        self.assertEqual(len(flipped), len(svc_cases))
        # Self-test refuses a run whose service-image predicate is inverted.
        cp.needed = (
            lambda kind, paths: not original(kind, paths) if kind == "service-image" else original(kind, paths)
        )
        try:
            with contextlib.redirect_stderr(io.StringIO()):
                rc = cp.self_test()
        finally:
            cp.needed = original
        self.assertEqual(rc, 1)


class SurfacesGateTests(unittest.TestCase):
    """@verify=CI-LATENCY.3 — surfaces are path-gated independently of the data checks."""

    SURFACES_TRUE = (
        "docs/design/docs/index.html",
        "docs/design/scripts/check-v2.cjs",
        "docs/design/v2.js",
        "docs/design/assets/conveyor.svg",
        ".github/workflows/ci-public.yml",
        "scripts/ci/classify_paths.py",
        "scripts/ci/design-pack.sh",
    )
    SURFACES_FALSE = (
        "docs/design/data/standards.json",
        "docs/design/data/actions.json",
        "docs/decisions/0001-adr.md",
        "seed/programme.json",
        "docs/evidence/claims.json",
        "src/main.rs",
    )

    def test_data_only_changes_skip_surfaces_while_design_remains_selected(self):
        for path in self.SURFACES_FALSE:
            with self.subTest(path=path):
                self.assertFalse(cp.needed("surfaces", [path]), path)
                code, out = run_cli(["surfaces"], path + "\n")
                self.assertEqual((code, out), (0, "false"), path)
        for data_path in (
            "docs/design/data/standards.json",
            "docs/design/data/claims.json",
            "docs/decisions/0001-adr.md",
            "seed/programme.json",
            "docs/evidence/claims.json",
        ):
            with self.subTest(data_path=data_path):
                self.assertTrue(cp.needed("design", [data_path]), data_path)
                code, out = run_cli(["design"], data_path + "\n")
                self.assertEqual((code, out), (0, "true"), data_path)

    def test_docs_and_surface_sources_select_surfaces_and_design(self):
        for path in self.SURFACES_TRUE:
            with self.subTest(path=path):
                self.assertTrue(cp.needed("surfaces", [path]), path)
                code, out = run_cli(["surfaces"], path + "\n")
                self.assertEqual((code, out), (0, "true"), path)
                self.assertTrue(cp.needed("design", [path]), path)

    def test_empty_and_unreadable_input_fails_closed_for_surfaces(self):
        for payload in ("", "\n\n", "   \n"):
            code, out = run_cli(["surfaces"], payload)
            self.assertEqual((code, out), (0, "true"), payload)
        with tempfile.TemporaryDirectory() as tmp:
            missing = Path(tmp) / "missing.txt"
            code, out = run_cli(["surfaces", "--diff", str(missing)])
            self.assertEqual((code, out), (0, "true"))
            empty = Path(tmp) / "empty.txt"
            empty.write_text("", encoding="utf-8")
            code, out = run_cli(["surfaces", "--diff", str(empty)])
            self.assertEqual((code, out), (0, "true"))

    def test_mutation_control_inverted_surfaces_predicate_is_refused(self):
        original = cp.needed
        cp.needed = (
            lambda kind, paths: not original(kind, paths) if kind == "surfaces" else original(kind, paths)
        )
        try:
            surfaces = [case for case in cp._cases() if case[0] == "surfaces"]
            self.assertTrue(surfaces)
            flipped = [case for case in surfaces if cp.needed(case[0], case[1]) != case[2]]
        finally:
            cp.needed = original
        self.assertEqual(len(flipped), len(surfaces))
        self.assertTrue(any(c[2] for c in surfaces))
        self.assertTrue(any(not c[2] for c in surfaces))


if __name__ == "__main__":
    unittest.main()
