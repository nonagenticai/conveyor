#!/usr/bin/env python3
"""The live conformance view carries the tracked record inputs (issue #2411).

@verify=RRI.1 — a snapshot without `actions.json`/`issues.json` is read through a view that
carries the repository's tracked inputs, and every snapshot file is still present unchanged.
@verify=RRI.2 — a file the snapshot already carries is never overridden; when nothing is missing
the snapshot directory itself is returned, so a pack build is unchanged.

Run: `python3 -I scripts/ci/tests/test_rework_register_inputs.py`
"""

from __future__ import annotations

import importlib.util
import json
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
MODULE = ROOT / "scripts" / "rework_register.py"


def load_module():
    spec = importlib.util.spec_from_file_location("rework_register", MODULE)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def write(path: Path, value: object) -> None:
    path.write_text(json.dumps(value), encoding="utf-8")


def read(path: Path) -> object:
    return json.loads(path.read_text(encoding="utf-8"))


def main() -> int:
    module = load_module()
    assert module.TRACKED_INPUTS == ("actions.json", "issues.json"), module.TRACKED_INPUTS

    with tempfile.TemporaryDirectory() as tmp_name:
        tmp = Path(tmp_name)
        snapshot = tmp / "data"
        tracked = tmp / "tracked"
        snapshot.mkdir()
        tracked.mkdir()
        write(snapshot / "programme.json", {"projects": []})
        write(snapshot / "manifest.json", {"schema": "design-snapshot/v1"})
        write(tracked / "actions.json", {"actions": ["a.b"]})
        write(tracked / "issues.json", {"issues": [{"number": 1}]})
        (tmp / "work1").mkdir()
        (tmp / "work2").mkdir()
        (tmp / "work3").mkdir()

        # RRI.1: the missing tracked inputs are supplied; the snapshot is untouched.
        view = module.tracked_input_view(snapshot, tmp / "work1", tracked)
        assert view != snapshot, "a view is needed when tracked inputs are missing"
        snapshot_names = {entry.name for entry in snapshot.iterdir()}
        assert snapshot_names <= {entry.name for entry in view.iterdir()}
        assert read(view / "actions.json") == {"actions": ["a.b"]}
        assert read(view / "issues.json") == {"issues": [{"number": 1}]}
        assert (view / "programme.json").read_text() == (snapshot / "programme.json").read_text()
        assert not (snapshot / "actions.json").exists(), "the snapshot must not be mutated"
        assert not (snapshot / "issues.json").exists(), "the snapshot must not be mutated"

        # RRI.2: the snapshot's own actions.json wins; the missing issues.json is still supplied.
        write(snapshot / "actions.json", {"actions": ["own.action"]})
        view = module.tracked_input_view(snapshot, tmp / "work2", tracked)
        assert read(view / "actions.json") == {"actions": ["own.action"]}
        assert read(view / "issues.json") == {"issues": [{"number": 1}]}
        assert read(snapshot / "actions.json") == {"actions": ["own.action"]}

        # RRI.2: a complete snapshot is used as-is (the pack build path is unchanged).
        write(snapshot / "issues.json", {"issues": []})
        assert module.tracked_input_view(snapshot, tmp / "work3", tracked) == snapshot

    print("test_rework_register_inputs: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
