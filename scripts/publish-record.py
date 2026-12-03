#!/usr/bin/env python3
"""The served standards record's one publisher (#1022).

Runs the record generator against the checked-out snapshot and stamps the publication time into
the served copy. The committed record is never touched: `docs/design/data/standards.{json,js}` stay
the signed-out fallback, and the served copy is what follows `main`.

The stamp is the honest answer to "how old is what I am reading": the content comes from the
snapshot this checkout carries (its tree sha is the record's `git_sha`), and the record itself was
generated now. A served record older than the publication interval is the failure the freshness
check names.

Usage:
    scripts/publish-record.py --out DIR [--root ROOT] [--snapshot DIR] [--outputs-dir DIR]
    scripts/publish-record.py --self-test

The record derives from `--snapshot` (default `ROOT/docs/design/data`) and `--outputs-dir`
(default `ROOT/docs/design/docs`). The defaults are the committed pack the CI publisher reads;
the record worker passes the fresh snapshot it generated from the live store (#1212).

Exit: 0 the record was written; 2 the generator failed or the record is unusable.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import pathlib
import subprocess
import sys
import tempfile


def self_test() -> int:
    """A failed generation writes nothing, so the previous served record stands (#1022 P2.2)."""
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        (root / "scripts").mkdir()
        (root / "scripts" / "generate-standards.py").write_text(
            "import sys\nprint('boom', file=sys.stderr)\nsys.exit(1)\n", encoding="utf-8"
        )
        out = root / "out"
        proc = subprocess.run(
            [sys.executable, __file__, "--root", str(root), "--out", str(out)],
            capture_output=True,
            text=True,
        )
        if proc.returncode != 2:
            print(f"self-test: a failed generator exited {proc.returncode}, not 2", file=sys.stderr)
            return 1
        if (out / "standards.json").exists() or (out / "standards.js").exists():
            print("self-test: a failed generator wrote a record", file=sys.stderr)
            return 1
    print("publish-record: self-test ok")
    return 0


def js_assignment(name: str, payload: object) -> str:
    """Byte-identical to `scripts/generate-standards.py`'s wrapper."""
    return (
        "window."
        + name
        + " = "
        + json.dumps(payload, indent=2, sort_keys=True, ensure_ascii=False)
        + ";\n"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=pathlib.Path, default=pathlib.Path(__file__).resolve().parents[1])
    parser.add_argument("--snapshot", type=pathlib.Path, default=None)
    parser.add_argument("--outputs-dir", type=pathlib.Path, default=None)
    parser.add_argument("--out", type=pathlib.Path, default=None)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.out is None:
        parser.error("--out is required unless --self-test is named")
    root = args.root.resolve()
    # The worker's fresh snapshot: the record derives from the store, not from the checkout's
    # committed pack. CI names neither, so the committed pack stays the default.
    snapshot = (args.snapshot or root / "docs" / "design" / "data").resolve()
    outputs_dir = (args.outputs_dir or root / "docs" / "design" / "docs").resolve()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    command = [
        sys.executable,
        str(root / "scripts" / "generate-standards.py"),
        "--snapshot",
        str(snapshot),
        "--outputs-dir",
        str(outputs_dir),
        "--gaps",
        str(root / "docs" / "evidence" / "conformance-gap-register.json"),
        "--data-out",
        str(out),
    ]
    generated = subprocess.run(command, cwd=root, capture_output=True, text=True)
    if generated.returncode != 0:
        print(generated.stdout, file=sys.stderr)
        print(generated.stderr, file=sys.stderr)
        print(f"publish-record: the generator exited {generated.returncode}", file=sys.stderr)
        return 2
    path = out / "standards.json"
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        print(f"publish-record: the generated record is unusable: {error}", file=sys.stderr)
        return 2
    if not isinstance(document.get("artefacts"), list) or not document["artefacts"]:
        print("publish-record: the generated record carries no artefacts", file=sys.stderr)
        return 2
    # The publication stamp: this copy was generated now, even when the snapshot it derives from
    # is older. The snapshot's own time stays in `snapshot.js`; the snapshot's generating commit
    # moves to `snapshot_git_sha`, and `git_sha` names the commit that produced THIS served
    # record — a commit main carries, so the freshness check's ancestry test is meaningful.
    # (The committed record's `git_sha` was a pre-squash branch commit; that sha is never on main.)
    previous_sha = document.get("git_sha")
    source_sha = os.environ.get("GITHUB_SHA") or subprocess.run(
        ["git", "-C", str(root), "rev-parse", "HEAD"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()
    if previous_sha:
        document["snapshot_git_sha"] = previous_sha
    document["git_sha"] = source_sha
    document["generated_at"] = dt.datetime.now(dt.timezone.utc).isoformat()
    # The record hashes itself; restamping above invalidates the generator's hash. Recomputed the
    # same way `generate-standards.py` does: sha256 over the canonical JSON without the field.
    document.pop("payload_sha256", None)
    canonical = json.dumps(document, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    document["payload_sha256"] = hashlib.sha256(canonical.encode("utf-8")).hexdigest()
    path.write_text(
        json.dumps(document, indent=2, sort_keys=True, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    (out / "standards.js").write_text(
        js_assignment("CONVEYOR_STANDARDS", document), encoding="utf-8"
    )
    summary = document.get("summary", {})
    print(
        f"publish-record: {summary.get('artefacts')} artefacts, "
        f"required absent {summary.get('required_absent')}, "
        f"generated_at {document['generated_at']}, git_sha {str(document.get('git_sha'))[:12]}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
