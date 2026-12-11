#!/usr/bin/env bash
# exemption_discipline.sh — the exemption check and its post-publish trigger are wired (#1928 P3).
#
#   bash scripts/ci/tests/exemption_discipline.sh
#
# The live exemption check (an owning issue is OPEN) is GitHub-backed; its fixtures run here with
# no network. The trigger itself is a workflow declaration, asserted statically at the head — the
# live event is the first post-merge design-pack publish (the issue's deployment prerequisite).
#
#   @verify=STD5B.P3.3 a closed owning issue fails the exemption check
#   @verify=STD5B.P3.4 the checks fire on a successful design-pack publish, not only a schedule
#   @verify=EXEMPTDATE.1 the self-test's live fixtures stay live on any calendar date (#2214)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

bash scripts/ci/check-exemptions.sh --self-test

python3 - <<'PY'
from pathlib import Path

text = Path(".github/workflows/record-agreement.yml").read_text(encoding="utf-8")


def need(fragment: str, label: str) -> None:
    if fragment not in text:
        raise SystemExit(f"record-agreement.yml: missing {label}: {fragment!r}")


need("workflow_run:", "the post-publish trigger")
need('workflows: ["design-pack-publish"]', "the publish workflow name")
need("types: [completed]", "the completed event type")
need("workflow_run.conclusion == 'success'", "the success conjunction")
need("bash scripts/ci/check-exemptions.sh", "the exemption check step")
need("issues: read", "the issue-state read permission")
print("exemption_discipline: the post-publish trigger and the exemption check are wired")
PY
