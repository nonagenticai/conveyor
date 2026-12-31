#!/usr/bin/env bash
# conveyor#4430 — the game and console auth-session contract at HEAD.
#
# Offline acceptance harness for the twelve @verify scenarios of issue #4430:
#
#   WALK.SESSION.1  the game renews an expired access token transparently (single-flight)
#   WALK.SESSION.2  a dead session stops polling and says so
#   WALK.SESSION.3  a page reload resumes the session (sessionStorage refresh, memory access)
#   WALK.SIGN.OUT.1 the game's sign-out ends the local and identity-provider session
#   WEB.SIGN.OUT.1  the console's sign-out ends the local and identity-provider session
#   DEV.LOGOUT.1    POST /__dev/logout exists only in dev/test and clears the cookie
#   WEB.SSE.1       the console SSE reconnects after a 401 refresh with Last-Event-ID
#   WALK.TENANT.4   a multi-workspace player switches workspace from the signed-in game
#   WALK.TENANT.5   the chosen workspace survives a reload
#   WALK.TENANT.6   a stale or forged workspace is dropped and re-picked
#   WEB.SUPER.1     a workspace-less platform admin reaches the console without tenant calls
#   WALK.SUPER.1    the game shows a no-workspace state with Sign out and no tenant calls
#
# No server, database or network. The browser scenarios live in the Playwright specs this
# harness also checks for presence; the bridge behaviour is run through Node directly.
#
# Usage: bash scripts/ci/tests/walk_auth_session.sh [id...]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

if [ "$#" -gt 0 ]; then
  for id in "$@"; do
    case "$id" in
      WALK.SESSION.1|WALK.SESSION.2|WALK.SESSION.3|WALK.SIGN.OUT.1|WEB.SIGN.OUT.1|DEV.LOGOUT.1|WEB.SSE.1|WALK.TENANT.4|WALK.TENANT.5|WALK.TENANT.6|WEB.SUPER.1|WALK.SUPER.1) ;;
      *) echo "usage: $0 [WALK.SESSION.1|WALK.SESSION.2|WALK.SESSION.3|WALK.SIGN.OUT.1|WEB.SIGN.OUT.1|DEV.LOGOUT.1|WEB.SSE.1|WALK.TENANT.4|WALK.TENANT.5|WALK.TENANT.6|WEB.SUPER.1|WALK.SUPER.1]" >&2; exit 2 ;;
    esac
  done
fi

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
FILTERS=("$@")

require() {
  # require <file> <literal> ... ; prints missing markers on failure
  python3 -I - "$@" <<'PY'
import pathlib, sys
path = pathlib.Path(sys.argv[1])
if not path.is_file():
    print(f"{path}: missing")
    sys.exit(1)
text = path.read_text(errors="replace")
missing = [needle for needle in sys.argv[2:] if needle not in text]
if missing:
    print(f"{path}: missing {missing}")
    sys.exit(1)
PY
}

check_files() {
  local id="$1"; shift
  local file="$1"; shift
  if require "$file" "$@"; then return 0; fi
  bad "$id: requirement missing"
  return 1
}

session_1() {
  local id=WALK.SESSION.1
  check_files "$id" crates/walk-game/src/platform/runtime.rs \
    "struct RefreshFlight" "fn recover_session" "fn request_authenticated" \
    "401" "end_session(Some(EXPIRED_NOTICE))" || return
  check_files "$id" crates/walk-game/src/platform/session_flow.rs \
    "pub fn refresh_outcome" "RefreshOutcome::Renewed" "RefreshOutcome::Refused" "RefreshOutcome::Unavailable" \
    "pub enum StreamAuth" "fn on_chunk" "a_reopened_stream_renews_again_at_the_next_expiry_but_not_immediately" || return
  check_files "$id" crates/walk-game/src/platform/runtime.rs \
    "sse_auth: session_flow::StreamAuth" "rt.sse_auth.on_chunk()" "auth.on_unauthorized()" || return
  check_files "$id" crates/walk-game/src/platform/pkce.rs \
    "pub fn refresh_body" "grant_type=refresh_token" "refresh_token" || return
  for fn in invoke_with get_json load_manifest download_artefact; do
    if ! python3 -I - "$fn" <<'PY'
import pathlib, sys
fn = sys.argv[1]
text = pathlib.Path("crates/walk-game/src/platform/runtime.rs").read_text(errors="replace")
marker = f"fn {fn}"
idx = text.find(marker)
if idx < 0:
    print(f"fn {fn} missing")
    sys.exit(1)
# the next 4000 chars after the function start must reach the authenticated recovery path
window = text[idx:idx + 4000]
if "request_authenticated" not in window and "recover_session" not in window and "refresh_access_token" not in window and "refresh_me_flow" not in window and "recover_stream" not in window:
    print(f"fn {fn} does not route through recovery")
    sys.exit(1)
PY
    then bad "$id: $fn not wired to recovery"; return; fi
  done
  check_files "$id" crates/walk-game/e2e/auth_session.spec.ts \
    "verify=WALK.SESSION.1" "single-flight" "tokenCalls" "toHaveLength(2)" || return
  if require web/platform.js "status: response.status" "response.ok || !response.body" "events answered"; then :; else bad "$id: web/platform.js does not report SSE status"; return; fi
  ok "$id"
}

session_2() {
  local id=WALK.SESSION.2
  check_files "$id" crates/walk-game/src/platform/session_flow.rs \
    'EXPIRED_NOTICE' "Your session expired" "RefreshOutcome::Refused" || return
  check_files "$id" crates/walk-game/src/platform/runtime.rs \
    "end_session(Some(EXPIRED_NOTICE))" "session_remove(REFRESH_KEY)" "session_remove(TENANT_KEY)" \
    "close_stream" || return
  check_files "$id" crates/walk-game/e2e/auth_session.spec.ts \
    "verify=WALK.SESSION.2" "invalid_grant" "requestsLater).toBe(requestsAtEnd)" "toBe(\"signed-out\")" || return
  check_files "$id" crates/walk-game/src/platform/panel.rs "notice" || return
  ok "$id"
}

session_3() {
  local id=WALK.SESSION.3
  check_files "$id" crates/walk-game/src/platform/session_flow.rs \
    'pub const REFRESH_KEY: &str = "conveyor.walk.oidc.refresh"' "pub fn should_resume" || return
  check_files "$id" crates/walk-game/src/platform/runtime.rs \
    "let stored_refresh = session_get(REFRESH_KEY);" "should_resume(" "build_headers" || return
  if grep -n "fn store_refresh_token" -A 6 crates/walk-game/src/platform/runtime.rs | grep -q "access"; then
    bad "$id: refresh storage touches the access token"; return
  fi
  if grep -n "session_set(.*access\|localStorage\|storage_set" crates/walk-game/src/platform/runtime.rs | grep -qi "access"; then
    bad "$id: access token stored in web storage"; return
  fi
  check_files "$id" crates/walk-game/e2e/auth_session.spec.ts \
    "verify=WALK.SESSION.3" "refresh-1" "refresh-2" "tokenInMemory" "not.toContain(\"access-\")" || return
  ok "$id"
}

sign_out_walk() {
  local id=WALK.SIGN.OUT.1
  check_files "$id" crates/walk-game/src/platform/panel.rs \
    'pub const SIGN_OUT: &str = "platform.signout"' "runtime::sign_out()" || return
  check_files "$id" crates/walk-game/src/platform/runtime.rs \
    "pub fn sign_out()" "clear_refresh_token" "logout_url(" || return
  check_files "$id" crates/walk-game/src/platform/pkce.rs \
    "LOGOUT_PATH" "/protocol/openid-connect/logout" "post_logout_redirect_uri" \
    "pub fn logout_url" || return
  check_files "$id" crates/walk-game/e2e/auth_session.spec.ts \
    "verify=WALK.SIGN.OUT.1" "protocol/openid-connect/logout" "post_logout_redirect_uri" "client_id" || return
  ok "$id"
}

sign_out_web() {
  local id=WEB.SIGN.OUT.1
  check_files "$id" apps/web/src/auth.rs \
    "pub async fn sign_out" "REFRESH_KEY" "/__dev/logout" "protocol/openid-connect/logout" \
    "post_logout_redirect_uri" || return
  check_files "$id" apps/web/src/app.rs \
    'data-testid="sign-out"' "auth::sign_out" "clear_local_session" || return
  check_files "$id" apps/web/e2e/sign-out.spec.ts \
    "verify=WEB.SIGN.OUT.1" "sign-out" "conveyor.oidc.refresh" "post_logout_redirect_uri" || return
  ok "$id"
}

dev_logout() {
  local id=DEV.LOGOUT.1
  check_files "$id" crates/api/src/dev.rs \
    "state.config.auth.dev_auth" "conveyor_auth::is_development_env(&state.config.app_env)" \
    "conveyor_dev=; Path=/; Max-Age=0" "StatusCode::SEE_OTHER" "dev_logout" || return
  check_files "$id" crates/api/src/lib.rs \
    "pub mod dev;" '.route("/__dev/logout", post(dev::dev_logout))' || return
  check_files "$id" crates/api/tests/all.rs "walk_auth_session" || return
  check_files "$id" crates/api/tests/walk_auth_session.rs \
    "fn dev_logout_clears_the_cookie_only_in_a_development_env" "Max-Age=0" "303" "production" "staging" || return
  check_files "$id" apps/web/dev-server.mjs \
    'req.url === "/__dev/logout"' "conveyor_dev=; Path=/; Max-Age=0" || return
  ok "$id"
}

web_sse() {
  local id=WEB.SSE.1
  check_files "$id" apps/web/src/sse.rs \
    "last-event-id" "ApiError::Unauthenticated" "api::recovery_generation()" \
    "api::wait_for_recovery(since)" "client.token = Some(token)" || return
  check_files "$id" apps/web/src/api.rs \
    "pub fn recovery_generation" "pub fn recovery_started" "pub fn recovery_renewed" \
    "pub fn recovery_ended" "fn wait_for_recovery" "pub fn report_unauthorized" || return
  check_files "$id" apps/web/e2e/sign-out.spec.ts \
    "verify=WEB.SSE.1" "last-event-id" "access-2" "token" || return
  # the bridge reports the HTTP status and preserves the caller's last-event-id header
  if ! out=$(node --input-type=module -e '
    import { sse, sseClose } from "./web/platform.js";
    const seen = [];
    const calls = [];
    globalThis.fetch = async (path, init) => {
      calls.push({ path, headers: init.headers });
      if (calls.length === 1) return new Response(null, { status: 401 });
      const body = new ReadableStream({
        start(c) { c.enqueue(new TextEncoder().encode("id: 7\\ndata: {}\\n\\n")); c.close(); },
      });
      return new Response(body, { status: 200, headers: { "content-type": "text/event-stream" } });
    };
    const wait = () => new Promise((resolve) => setTimeout(resolve, 60));
    sse(JSON.stringify({ path: "/api/events", headers: { authorization: "Bearer a1", "last-event-id": "7" } }), (m) => seen.push(JSON.parse(m)));
    await wait();
    sse(JSON.stringify({ path: "/api/events", headers: { authorization: "Bearer a2", "last-event-id": "7" } }), (m) => seen.push(JSON.parse(m)));
    await wait();
    if (calls[0].headers.accept !== "text/event-stream") throw new Error("accept header missing");
    if (calls[0].headers["last-event-id"] !== "7") throw new Error("last-event-id dropped");
    if (seen[0].status !== 401 || !/events answered 401/.test(seen[0].error)) throw new Error("401 status not reported: " + JSON.stringify(seen[0]));
    const chunk = seen.find((m) => typeof m.chunk === "string");
    if (!chunk || !chunk.chunk.includes("id: 7")) throw new Error("chunk not delivered");
    if (!seen.some((m) => m.error === "the stream ended" && m.status === 0)) throw new Error("stream end not reported");
    console.log("sse ok");
  ' 2>&1); then
    bad "$id: platform.js SSE bridge: $out"; return
  fi
  ok "$id"
}

tenant_4() {
  local id=WALK.TENANT.4
  check_files "$id" crates/walk-game/src/platform/panel.rs \
    '"platform.tenant.{}"' "memberships.len() > 1" "(current)" || return
  check_files "$id" crates/walk-game/src/platform/runtime.rs \
    "pub fn choose_tenant" "close_stream" "load_manifest" "refresh_decisions" "rt.read_generation += 1" || return
  check_files "$id" crates/walk-game/e2e/auth_session.spec.ts \
    "verify=WALK.TENANT.4" "platform.tenant.demo" "platform.tenant.nonagentic" "decisions.list" || return
  ok "$id"
}

tenant_5() {
  local id=WALK.TENANT.5
  check_files "$id" crates/walk-game/src/platform/session_flow.rs \
    'pub const TENANT_KEY: &str = "conveyor.walk.tenant";' || return
  check_files "$id" crates/walk-game/src/platform/runtime.rs \
    "let stored_tenant = session_get(TENANT_KEY);" "session_set(TENANT_KEY" "build_headers" || return
  check_files "$id" crates/walk-game/e2e/auth_session.spec.ts \
    "verify=WALK.TENANT.5" "page.reload()" "bootMe.tenant" "refresh-2" || return
  ok "$id"
}

tenant_6() {
  local id=WALK.TENANT.6
  check_files "$id" crates/walk-game/src/platform/session_flow.rs \
    "pub fn stale_tenant" "pub fn tenant_required" "TenantRequired" || return
  check_files "$id" apps/web/src/api.rs \
    'problem.kind.as_deref() == Some("active_tenant_invalid")' "ApiError::Invalid" || return
  check_files "$id" apps/web/src/app.rs \
    "ApiError::Forbidden(_) | ApiError::Invalid { .. }" || return
  check_files "$id" crates/walk-game/src/platform/runtime.rs \
    "stale_tenant(" "session_remove(TENANT_KEY)" "tenant_required(" || return
  check_files "$id" crates/walk-game/e2e/auth_session.spec.ts \
    "verify=WALK.TENANT.6" "FORGED" "active_tenant_not_permitted" "tenant-required" "platform.tenant.nonagentic" || return
  ok "$id"
}

super_web() {
  local id=WEB.SUPER.1
  check_files "$id" crates/api/src/state.rs \
    "Err(AuthError::NotProvisioned { count: 0 })" "PrincipalKind::Human" || return
  check_files "$id" crates/api/tests/walk_auth_session.rs \
    "fn zero_membership_platform_admin_me_is_200_and_tenant_routes_stay_401" "is_super_admin" || return
  check_files "$id" apps/web/src/app.rs \
    "memberships.is_empty()" "is_super_admin" 'data-testid="no-workspace"' \
    "No workspace membership" "disabled=true" || return
  check_files "$id" apps/web/src/api.rs "pub struct Manifest" "pub async fn manifest(&self) -> Result<Manifest, ApiError>" || return
  check_files "$id" apps/web/e2e/sign-out.spec.ts \
    "verify=WEB.SUPER.1" "is_super_admin" "/api/actions" || return
  ok "$id"
}

super_walk() {
  local id=WALK.SUPER.1
  check_files "$id" crates/walk-game/src/platform/runtime.rs \
    "NoWorkspace," '"no-workspace"' "Status::NoWorkspace" || return
  check_files "$id" crates/walk-game/src/platform/panel.rs \
    'Status::NoWorkspace =>' "No workspace membership" "SIGN_OUT" || return
  check_files "$id" crates/walk-game/src/platform/session_flow.rs \
    "TenantState::NoWorkspace" || return
  check_files "$id" crates/walk-game/src/platform/bridge.rs "no-workspace" || return
  check_files "$id" crates/walk-game/src/destinations/screen.rs \
    "runtime::Status::NoWorkspace" "dest.gate.no-workspace" "runtime::sign_out()" || return
  check_files "$id" crates/walk-game/e2e/auth_session.spec.ts \
    "verify=WALK.SUPER.1" "no-workspace" "platform.signout" "tenantScoped()).toBe(0)" || return
  ok "$id"
}

run_one() {
  case "$1" in
    WALK.SESSION.1) session_1 ;;
    WALK.SESSION.2) session_2 ;;
    WALK.SESSION.3) session_3 ;;
    WALK.SIGN.OUT.1) sign_out_walk ;;
    WEB.SIGN.OUT.1) sign_out_web ;;
    DEV.LOGOUT.1) dev_logout ;;
    WEB.SSE.1) web_sse ;;
    WALK.TENANT.4) tenant_4 ;;
    WALK.TENANT.5) tenant_5 ;;
    WALK.TENANT.6) tenant_6 ;;
    WEB.SUPER.1) super_web ;;
    WALK.SUPER.1) super_walk ;;
  esac
}

if [ "${#FILTERS[@]}" -eq 0 ]; then
  FILTERS=(WALK.SESSION.1 WALK.SESSION.2 WALK.SESSION.3 WALK.SIGN.OUT.1 WEB.SIGN.OUT.1 DEV.LOGOUT.1 WEB.SSE.1 WALK.TENANT.4 WALK.TENANT.5 WALK.TENANT.6 WEB.SUPER.1 WALK.SUPER.1)
fi

for id in "${FILTERS[@]}"; do
  run_one "$id"
done

if [ "$fail" -ne 0 ]; then
  echo "walk_auth_session: failures above"
  exit 1
fi
echo "walk_auth_session: all cases passed"
