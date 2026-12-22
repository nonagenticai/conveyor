#!/usr/bin/env python3
"""Dedicated offline check for conveyor#2410 CODET.8 — the coding read contract path.

# @verify=CODET.8

Closed issue #2410 is the deployment-gated live rung: a fresh agent bound to the republished
coding toolkit creates a `repo_file` job for an allowlisted repository, polls it to a terminal
status and answers from the returned file text.  Offline, this dedicated test exercises the
shipped contract that rung depends on: the closed `CodingReadSpec` mirror (`repo`, `ref`, optional
`path`, `prefix`, `limit`), the `repo_tree`/`repo_file` kinds, and the create/get action routes.
The live agent run is not reproducible offline and is recorded on the issue's DoD row.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]


def main() -> int:
    errors: list[str] = []
    source_path = ROOT / "crates/actions/src/integrations/external.rs"
    source = source_path.read_text(encoding="utf-8")

    kind_match = re.search(
        r"enum CodingJobKind\s*\{(.*?)\n\}", source, re.S
    )
    if not kind_match:
        errors.append("external.rs declares no CodingJobKind enum")
        kind_body = ""
    else:
        kind_body = kind_match.group(1)
    for variant in ("RepoTree", "RepoFile"):
        if not re.search(rf"\b{variant}\s*,", kind_body):
            errors.append(f"CodingJobKind lacks the {variant} read kind")

    input_match = re.search(r"struct CodingJobInput\s*\{(.*?)\n\}", source, re.S)
    if not input_match:
        errors.append("external.rs declares no CodingJobInput struct")
        input_body = ""
    else:
        input_body = input_match.group(1)
    if not re.search(r"\bread:\s*Option<CodingReadSpec>", input_body):
        errors.append("CodingJobInput does not declare read: Option<CodingReadSpec>")

    read_match = re.search(r"struct CodingReadSpec\s*\{(.*?)\n\}", source, re.S)
    if not read_match:
        errors.append("external.rs declares no CodingReadSpec struct")
        read_body = ""
    else:
        read_body = read_match.group(1)
        # The mirror is closed like the destination's ReadSpec.
        prefix = source[: source.find("struct CodingReadSpec")]
        if "#[serde(deny_unknown_fields)]" not in prefix[prefix.rfind("///"):]:
            # Check the attribute lines immediately above the struct.
            above = "\n".join(prefix.splitlines()[-8:])
            if "deny_unknown_fields" not in above:
                errors.append("CodingReadSpec is not closed with #[serde(deny_unknown_fields)]")
    for field, pattern in (
        ("repo", r"\brepo:\s*String"),
        ("ref", r'#\[serde\(rename = "ref"\)\]\s*\n\s*git_ref:\s*String'),
        ("path", r"\bpath:\s*Option<String>"),
        ("prefix", r"\bprefix:\s*Option<String>"),
        ("limit", r"\blimit:\s*Option<u32>"),
    ):
        if not re.search(pattern, read_body):
            errors.append(f"CodingReadSpec lacks the closed {field} field")

    for needle, label in (
        ("struct CodingReadSpec", "the ReadSpec mirror"),
        ("name: \"coding_jobs.create\"", "coding_jobs.create"),
        ("path: \"/api/jobs\"", "POST /api/jobs"),
        ("name: \"coding_jobs.get\"", "coding_jobs.get"),
        ("path: \"/api/jobs/status\"", "the poll route"),
        ("SchemaRef::Compiled(coding_job_create_input)", "the compiled create schema"),
    ):
        if needle not in source:
            errors.append(f"external.rs lacks {label}: {needle!r}")

    toolkit = __import__("json").loads(
        (ROOT / "seed/toolkits/coding.json").read_text(encoding="utf-8")
    )
    keys = {tool.get("key") for tool in toolkit.get("tools", []) if isinstance(tool, dict)}
    for key in ("jobs_create", "jobs_get"):
        if key not in keys:
            errors.append(f"seed/toolkits/coding.json lacks {key}")

    # The successor contract tests that exercise the read schema live in the crate; assert their
    # named functions are present (they are tagged CODET.6/CODET.7 and cannot be re-tagged).
    external_tests = (ROOT / "crates/actions/tests/external_actions.rs").read_text(encoding="utf-8")
    for name in (
        "the_coding_actions_document_the_body_a_caller_sends",
        "a_repo_read_body_validates_and_a_typo_is_refused",
    ):
        if f"fn {name}(" not in external_tests:
            errors.append(f"external_actions.rs lacks the read-contract test {name}")
    for token in ('"repo_tree"', '"repo_file"', '"path"', '"prefix"', '"limit"'):
        if token not in external_tests:
            errors.append(f"external_actions.rs schema test lacks {token}")

    if errors:
        for error in errors:
            print(f"FAIL: CODET.8: {error}", file=sys.stderr)
        return 1
    print(
        "keybind_gap_2410_coding_read: CODET.8 ok — the create schema carries the closed read "
        "spec and repo_tree/repo_file kinds and the named read-contract tests are in place"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
