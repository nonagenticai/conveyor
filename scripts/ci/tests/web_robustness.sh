#!/usr/bin/env bash
# Web console error/contract/robustness checks (issue #4346).
#
# @verify=WEBUI.S1 — a response whose JSON does not match the model is an ApiError::Schema,
#   not ApiError::Network; the client and every screen parse helper map serde failures to it.
# @verify=WEBUI.S2 — ErrorPanel renders a contract-mismatch state distinct from a network
#   failure and keeps the Try again control.
# @verify=WEBUI.S3 — problem() keeps the 4xx detail verbatim (request_id on Server/Schema) and error_text has one definition.
# @verify=WEBUI.I1 — a 422 Invalid renders every field error with its code via the shared
#   error_text / ErrorPanel helpers; no duplicated local error_text remains.
# @verify=WEBUI.E1 — Today names a failed documents.list / review.inbox read explicitly.
# @verify=WEBUI.E2 — the audited sibling screens do not default a failed read to an empty list.
# @verify=WEBUI.A1 — a 401 after boot invokes the global re-auth handler (refresh or sign-in).
# @verify=WEBUI.A2 — a page reload resumes the session from the stored refresh token.
# @verify=WEBUI.A3 — member writes refetch the roster instead of reloading the page.
# @verify=WEBUI.P1 — route changes update document.title.
# @verify=WEBUI.P2 — window keydown listeners are removed on unmount (no Closure::forget).
# @verify=WEBUI.P3 — a top-level ErrorBoundary renders a recoverable problem panel.
# @verify=WEBUI.P4 — studio pollers stop when their component unmounts.
# @verify=WEBUI.W1 — the host-side wire-model drift check passes and fails on a rename/type change.
#
# Run: bash scripts/ci/tests/web_robustness.sh [WEBUI.S1 ...]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 - "$@" <<'PY'
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path.cwd()
WEB = ROOT / "apps/web/src"


def read(rel: str) -> str:
    return (ROOT / rel).read_text(encoding="utf-8")


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    sys.exit(1)


def require(condition: bool, message: str) -> None:
    if not condition:
        fail(message)


def check_s1() -> None:
    api = read("apps/web/src/api.rs")
    require(
        re.search(r"Schema\s*\{\s*what:\s*String,\s*detail:\s*String,\s*request_id:", api, re.S)
        is not None,
        "api.rs has no ApiError::Schema { what, detail, request_id }",
    )
    require("pub fn schema(" in api, "ApiError::schema constructor is missing")
    require('ApiError::schema("response"' in api, "parse_json does not map to ApiError::Schema")
    require('ApiError::schema("manifest"' in api, "manifest does not map to ApiError::Schema")
    require(
        'ApiError::schema("actions.describe"' in api,
        "describe does not map to ApiError::Schema",
    )
    require(
        'Self::Schema {' in api and "unexpected response from" in api,
        "Display has no Schema arm",
    )
    helpers = 0
    for path in sorted(WEB.rglob("*.rs")):
        text = path.read_text(encoding="utf-8")
        if re.search(
            r"serde_json::from_value\(value\)\.map_err\(\|error\| ApiError::Network",
            text,
        ):
            fail(f"{path.relative_to(ROOT)} still maps serde errors to ApiError::Network")
        if "ApiError::schema(what, error.to_string())" in text:
            helpers += 1
    require(helpers >= 15, f"expected >=15 parse helpers mapped to Schema, found {helpers}")


def check_s2() -> None:
    components = read("apps/web/src/components.rs")
    require("error.is_schema()" in components, "ErrorPanel does not branch on schema")
    require(
        "The server's answer did not match the contract" in components,
        "ErrorPanel has no contract-mismatch heading",
    )
    require('data-state=state' in components, "ErrorPanel does not expose data-state")
    require('ApiError::Schema { .. } => "schema"' in components, "ErrorPanel does not tag schema state")
    require('"Try again"' in components, "ErrorPanel lost the Try again control")
    api = read("apps/web/src/api.rs")
    require("pub fn is_schema(&self)" in api, "ApiError::is_schema is missing")


def check_s3() -> None:
    api = read("apps/web/src/api.rs")
    problem = api[api.index("pub fn problem(status: u16, text: &str)") : api.index("thread_local!")]
    # The 4xx detail is the server's sentence verbatim: the sheet and its e2e assert it
    # exactly, so no client suffix is appended. `Server` keeps request_id in its own field and
    # `Schema` carries one too.
    require("with_request_id" not in problem, "problem() mutates a 4xx detail sentence")
    require(
        "ApiError::NotFound(detail)" in problem and "ApiError::Forbidden(detail)" in problem,
        "problem() no longer preserves the 4xx detail verbatim",
    )
    require(
        "request_id: problem.request_id" in problem,
        "problem() Server arm drops request_id",
    )
    require(
        "Schema {\n        what: String,\n        detail: String,\n        request_id:" in api,
        "ApiError::Schema does not carry request_id",
    )
    defs = []
    for path in sorted(WEB.rglob("*.rs")):
        text = path.read_text(encoding="utf-8")
        if re.search(r"^\s*(?:pub\s+)?fn error_text\(", text, re.M):
            defs.append(str(path.relative_to(ROOT)))
    require(defs == ["apps/web/src/components.rs"], f"error_text defined in {defs}")


def check_i1() -> None:
    components = read("apps/web/src/components.rs")
    api = read("apps/web/src/api.rs")
    require("pub fn field_errors(" in components, "components.rs has no field_errors helper")
    require('data-testid="field-errors"' in components, "ErrorPanel does not list field errors")
    require("data-field=error.field" in components, "ErrorPanel field list omits data-field")
    require("data-code=error.code" in components, "ErrorPanel field list omits data-code")
    require('" [{}]", error.code' in components, "ErrorPanel omits the field error code")
    require('write!(f, " [{}]", error.code)' in api, "Display for Invalid omits the field code")
    for rel in (
        "apps/web/src/evidence.rs",
        "apps/web/src/screens/tools.rs",
        "apps/web/src/screens/operations.rs",
        "apps/web/src/screens/procedures.rs",
        "apps/web/src/screens/authoring.rs",
        "apps/web/src/screens/storyboard_review.rs",
        "apps/web/src/screens/improve.rs",
        "apps/web/src/screens/studio/music.rs",
        "apps/web/src/screens/studio/decks.rs",
    ):
        require(
            "use crate::components::error_text;" in read(rel),
            f"{rel} does not import the shared error_text",
        )


def check_e1() -> None:
    today = read("apps/web/src/screens/today.rs")
    require(
        "requests: Result<Vec<Value>, ApiError>" in today,
        "TodayData.requests is not an explicit Result",
    )
    require(
        "reviews: Result<Vec<Value>, ApiError>" in today,
        "TodayData.reviews is not an explicit Result",
    )
    require('data-testid="today-requests-error"' in today, "Today has no requests error state")
    require('data-testid="today-reviews-error"' in today, "Today has no reviews error state")
    require("error_text(&error)" in today, "Today error state does not render the failure text")
    require(today.count("retry.run(())") >= 2, "Today section errors have no retry control")
    # No read result may be discarded into an empty list after an await.
    require(
        re.search(r"\.await\s*\.unwrap_or_default\(\)", today) is None,
        "Today still defaults a read failure to an empty list",
    )


def check_e2() -> None:
    for rel in (
        "apps/web/src/screens/outputs.rs",
        "apps/web/src/screens/projects.rs",
        "apps/web/src/screens/issues.rs",
        "apps/web/src/screens/repositories.rs",
    ):
        text = read(rel)
        require(
            re.search(r"\.await\s*\.unwrap_or_default\(\)", text) is None,
            f"{rel} discards a read failure with unwrap_or_default after await",
        )
        require(
            re.search(r"\.await\s*\.ok\(\)", text) is None,
            f"{rel} discards a read failure with .ok() after await",
        )
        require(
            re.search(r"read_all_(?:rows|items)\([^;]*?\)\s*\.await\s*\.unwrap_or_default\(\)", text, re.S)
            is None,
            f"{rel} defaults a read_all_* failure to an empty list",
        )


def check_a1() -> None:
    api = read("apps/web/src/api.rs")
    app = read("apps/web/src/app.rs")
    auth = read("apps/web/src/auth.rs")
    require("pub fn on_unauthorized(" in api, "api.rs has no global 401 handler hook")
    require("notify_unauthorized();" in api, "problem() does not notify on 401")
    require(
        api.count("notify_unauthorized();") >= 3,
        "401 paths bypassing problem() do not notify the handler",
    )
    require("fn install_unauthorized_handler(" in app, "app.rs has no 401 handler installer")
    require("install_unauthorized_handler(ctx);" in app, "Shell does not install the 401 handler")
    require("refresh_access_token(&config).await" in app, "401 handler does not refresh the token")
    require("auth::begin_login(&config)" in app, "401 handler does not fall back to sign-in")
    require("pub fn begin_recovery()" in auth, "auth.rs has no single-flight recovery guard")


def check_a2() -> None:
    auth = read("apps/web/src/auth.rs")
    app = read("apps/web/src/app.rs")
    require('const REFRESH_KEY: &str = "conveyor.oidc.refresh"' in auth, "no refresh token key")
    require("fn store_refresh_token(" in auth, "complete_login does not store the refresh token")
    require("store_refresh_token(refresh)" in auth, "complete_login never stores refresh_token")
    require("pub async fn refresh_access_token(" in auth, "no refresh-token exchange")
    require("pub async fn resume_session(" in auth, "no silent resume on reload")
    require(
        "grant_type=refresh_token" in auth,
        "refresh_access_token does not use the refresh_token grant",
    )
    require(
        "token = auth::resume_session(config).await;" in app,
        "run_boot does not resume the session from the stored refresh token",
    )


def check_a3() -> None:
    members = read("apps/web/src/screens/members.rs")
    require("location().reload()" not in members, "members.rs still reloads the page")
    require("refresh: Callback<()>" in members, "MembersBody has no refresh callback")
    require(members.count("refresh.run(())") >= 3, "member writes do not all refetch the roster")
    require("refresh=retry" in members, "Members does not pass the roster refetch")


def check_p1() -> None:
    app = read("apps/web/src/app.rs")
    require("fn RouteTitle(" in app, "app.rs has no RouteTitle component")
    require("<RouteTitle/>" in app, "Shell does not mount RouteTitle")
    require("document.set_title(" in app, "RouteTitle does not set document.title")
    require('format!("{label} · Conveyor")' in app, "RouteTitle does not use the destination label")
    require("destination_label(&pathname.get())" in app, "RouteTitle does not follow the route")


def check_p2() -> None:
    components = read("apps/web/src/components.rs")
    require("pub fn window_keydown(" in components, "components.rs has no keydown installer")
    require("pub fn remove_window_keydown(" in components, "components.rs has no keydown remover")
    require("on_cleanup(move || remove_window_keydown(key))" in components, "keydown is never cleaned up")
    require(
        "remove_event_listener_with_callback(" in components,
        "keydown cleanup does not remove the listener",
    )
    for rel in ("apps/web/src/palette.rs", "apps/web/src/status.rs"):
        text = read(rel)
        require("window_keydown(" in text, f"{rel} does not use the cleanup-aware installer")
        require(".forget()" not in text, f"{rel} still forgets a Closure")
    for path in sorted(WEB.rglob("*.rs")):
        require(
            ".forget()" not in path.read_text(encoding="utf-8"),
            f"{path.relative_to(ROOT)} still leaks a Closure with forget()",
        )


def check_p3() -> None:
    app = read("apps/web/src/app.rs")
    require("<ErrorBoundary fallback=crash_fallback>" in app, "App has no top-level ErrorBoundary")
    require("fn crash_fallback(" in app, "no crash fallback component")
    require('data-state="panic"' in app, "crash fallback has no panic state")
    require("reload()" in app, "crash fallback offers no reload")


def check_p4() -> None:
    for rel in (
        "apps/web/src/screens/studio/video.rs",
        "apps/web/src/screens/studio/record.rs",
        "apps/web/src/screens/studio/editor/preview.rs",
    ):
        text = read(rel)
        require("on_cleanup(move ||" in text, f"{rel} has no cleanup guard")
        require(
            "generation.get_value().wrapping_add(1)" in text,
            f"{rel} does not bump its generation on cleanup",
        )
        require(
            "generation.get_value() != generation_now" in text,
            f"{rel} does not check its generation after await",
        )
    render = read("apps/web/src/screens/studio/editor/render_panel.rs")
    require("on_cleanup(move || state.stop());" in render, "render_panel has no cleanup")
    require("self.caption_gen" in render, "render_panel stop does not bump the caption generation")


def check_w1() -> None:
    script = "scripts/check-web-wire-models.py"
    require((ROOT / script).is_file(), "wire-model check script is missing")
    for rel, needle in (
        ("scripts/ci/gate.sh", "check-web-wire-models.py"),
        ("scripts/ci/gate-affected.sh", "check-web-wire-models.py"),
        ("apps/web/tests/all.rs", "mod wire_models;"),
        ("apps/web/tests/wire_models.rs", "scripts/check-web-wire-models.py"),
    ):
        require(needle in read(rel), f"{rel} does not run the wire-model check")
    for args in (["--self-test"], ["--repo", "."]):
        result = subprocess.run(
            [sys.executable, script, *args], cwd=ROOT, capture_output=True, text=True
        )
        require(
            result.returncode == 0,
            f"{script} {' '.join(args)} exited {result.returncode}: {result.stdout}{result.stderr}",
        )


CHECKS = {
    "WEBUI.S1": check_s1,
    "WEBUI.S2": check_s2,
    "WEBUI.S3": check_s3,
    "WEBUI.I1": check_i1,
    "WEBUI.E1": check_e1,
    "WEBUI.E2": check_e2,
    "WEBUI.A1": check_a1,
    "WEBUI.A2": check_a2,
    "WEBUI.A3": check_a3,
    "WEBUI.P1": check_p1,
    "WEBUI.P2": check_p2,
    "WEBUI.P3": check_p3,
    "WEBUI.P4": check_p4,
    "WEBUI.W1": check_w1,
}

selected = sys.argv[1:] or list(CHECKS)
for name in selected:
    if name not in CHECKS:
        fail(f"unknown scenario {name}")
    CHECKS[name]()
    print(f"ok: {name}")
print(f"web_robustness: {len(selected)} scenario(s) passed")
PY
