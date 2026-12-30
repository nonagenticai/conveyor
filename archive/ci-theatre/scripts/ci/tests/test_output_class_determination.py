#!/usr/bin/env python3
"""The output-class determination surface (#2489).

`meta.output_class` is a programme-owned project key; the conformance audit now reads it as the
programme's recorded class determination, ahead of the fact derivation:

  * a declared class name selects that class;
  * `none` is the recorded determination that no class applies, and adds no finding;
  * a name the standard does not declare yields no class and is reported by its recorded name,
    never silently replaced by a fact match.

The check runs the real `Audit.project_class_outputs` over a synthetic Dataset built from the
standard — no snapshot, no live record.
"""

import importlib.util
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
spec = importlib.util.spec_from_file_location(
    "audit_programme_conformance", ROOT / "scripts" / "audit-programme-conformance.py"
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

OUTPUT_STANDARD = json.loads((ROOT / "seed" / "output-standard.json").read_text(encoding="utf-8"))
AUDIT_STANDARD = {"programme": {"project_key": "P0"}}
failures = []


def check(name: str, condition: bool, detail: str = "") -> None:
    if condition:
        print(f"ok: {name}")
    else:
        failures.append(name)
        print(f"FAIL: {name}{(' — ' + detail) if detail else ''}")


def class_findings(*projects: dict) -> list[dict]:
    data = module.Dataset(
        programme={"projects": list(projects)},
        msp={},
        architecture={},
        artefacts={"documents": [], "governed_assets": []},
        manifest={},
        outputs={"outputs": []},
        coverage={},
        issues={},
        seed={},
        definition={},
        output_standard=OUTPUT_STANDARD,
        standard=AUDIT_STANDARD,
        repo_root=ROOT,
    )
    audit = module.Audit(data, AUDIT_STANDARD)
    audit.project_class_outputs()
    return [gap for gap in audit.gaps if gap["rule"] == "project_class_outputs"]


def main() -> int:
    classless = class_findings({"id": "a", "key": "X", "status": "active", "meta": {}})
    check(
        "a project whose facts match no class is named once",
        len(classless) == 1 and classless[0]["subject"] == "X",
        json.dumps(classless),
    )

    determined = class_findings(
        {"id": "b", "key": "Y", "status": "active", "meta": {"output_class": "none"}}
    )
    check("`none` records the determination and adds no finding", determined == [], json.dumps(determined))

    declared = class_findings(
        {"id": "c", "key": "Z", "status": "draft", "meta": {"output_class": "v2-built"}}
    )
    expected = next(
        cls["now"] for cls in OUTPUT_STANDARD["classes"] if cls["name"] == "v2-built"
    )
    check(
        "a declared class name selects that class, ahead of the facts",
        len(declared) == len(expected)
        and {gap["subject"] for gap in declared} == {f"Z:{category}" for category in expected},
        f"{len(declared)} findings for {len(expected)} categories",
    )

    unknown = class_findings(
        {"id": "d", "key": "W", "status": "active", "meta": {"output_class": "bogus-class"}}
    )
    check(
        "an unknown recorded class is reported by its recorded name",
        len(unknown) == 1 and "bogus-class" in unknown[0]["detail"],
        json.dumps(unknown),
    )

    if failures:
        print(f"output_class_determination: {len(failures)} failed", file=sys.stderr)
        return 1
    print("output_class_determination: all checks passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
