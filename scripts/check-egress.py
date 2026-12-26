#!/usr/bin/env python3
"""The egress allowlist as an executable instrument (S09 property f).

SPEC_V2's S09 gate claims "zero `reqwest::` outside the executor". The claim was
proved by walking one directory and allowlisting transports beside it, so direct
HTTP in `crates/auth`, `crates/api` or `apps/server` was never seen. This script
states the property at its true scope — the WHOLE cargo workspace — and enforces an
exact allowlist: every tracked Rust source file that mentions `reqwest::` must be
named here with the role that justifies it.

Modes:
  --check       scan the workspace; an unlisted offender or a stale entry exits 1
  --self-test   build a fixture with one allowed file and one planted offender and
                assert the scan refuses the offender (no workspace needed)

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARKER = "reqwest::"

#: Exact allowlist: the only tracked source files that may reference `reqwest::`, each with
#: the role that makes it a declared transport rather than an ad-hoc call. A file not named
#: here fails the scan; an entry whose file no longer references the marker is stale and also
#: fails, so the list can never grow silently or rot.
ALLOW: dict[str, str] = {
    # The engine: the one action path that calls an external engine, with timeout, breaker,
    # idempotency and audit (docs/plans/slices/S09-documents-integrations.md, property f).
    "crates/actions/src/invoke.rs": "engine",
    "crates/actions/src/integrations/video.rs": "declared transport: the video submit/poll/result transport",
    # M5V W3 (#1749): `studio.media_generate`'s image and narration legs and the URL-ingest fetch.
    # The selector and the bin link are local legs beside the remote one, which no passthrough
    # action can express; the video leg is `integrations/video.rs` itself.
    "crates/actions/src/studio/providers.rs": "declared transport: studio media generation and URL ingest",
    # The async media-job transport (POST/GET/DELETE {base}/v1/jobs) shared by the engine and
    # the studio/caption transports; submit, bounded poll, stored-answer decode, cancel.
    "crates/actions/src/integrations/jobs.rs": "declared transport: async media jobs",
    # The captions composition (#1819): the ASR call is one leg beside the shot-window mapping,
    # the blank-text refusal and the stored export, which no `HandlerRef::External` passthrough
    # can express; the transport owns its own timeout and error mapping.
    "crates/actions/src/captions.rs": "declared transport: captions composition",
    "crates/actions/src/tool_authoring.rs": "declared transport: tool authoring probes",
    "crates/actions/src/toolkits/probe.rs": "declared transport: toolkit probe",
    # conveyor#2030: the tenant service-endpoint probe — one bounded GET, no redirects, and the
    # estate's connect-time address policy (loopback/link-local/metadata refused), reporting a
    # typed result and writing nothing.
    "crates/actions/src/service_endpoint/probe.rs": "declared transport: tenant service-endpoint probe",
    # conveyor#3769 P5/P7: exact-host gating for the model attribution headers; builds the
    # redirect-none client used by external invocations and never issues an ad-hoc request.
    "crates/actions/src/service_endpoint/attribution.rs": "declared transport: model attribution host gate (redirect-none client builder)",
    # conveyor#2711 F9: `analyse.environment` — one bounded GET-only transport for target
    # health/login-chain checks, the Keycloak/Mailpit reads and the private-network gate; it
    # writes nothing on refusal and owns its own 15 s timeout.
    "crates/actions/src/analysis/environment.rs": "declared transport: environment probe (health, login chain, Mailpit)",
    "crates/actions/src/board/webhooks.rs": "declared transport: board webhook delivery",
    # conveyor#2443: the usage-ledger drain sends un-drained `usage_event` rows to the declared
    # `billing.rollup` destination (`/api/usage/rollup`, `CONVEYOR_EXTERNAL_BILLING_SHIM_URL`).
    # The send and the `drained_at` mark share one transaction, so the transport cannot be routed
    # through the engine; it owns its one POST and error mapping.
    "crates/actions/src/usage.rs": "declared transport: billing shim usage rollup",
    "crates/actions/src/email.rs": "declared transport: governed email.send Microsoft Graph sender",
    "crates/actions/src/channel/connectors/webhook.rs": "declared transport: channel webhook",
    "crates/actions/src/control/channels.rs": "declared transport: channel control",
    "crates/actions/src/control/run_gate.rs": "declared transport: the per-step run gate's tenant gate endpoint",
    # W1 (conveyor#2652): the one publish seam into the shared website harness — one bounded
    # content-bundle POST from the reviewed page spec, with its own timeout and error mapping.
    "crates/actions/src/site/page_spec.rs": "declared transport: W1 publish seam into the shared website harness",
    # The integrations are the product's declared external clients; each carries its own
    # timeout and is exercised through the engine's audit path.
    "crates/actions/src/integrations/audio.rs": "declared transport: integration",
    "crates/actions/src/integrations/external.rs": "declared transport: integration",
    "crates/actions/src/artifact_store.rs": "declared transport: verified coding job artifact fetch for documents.store_artifact",
    "crates/actions/src/integrations/github.rs": "declared transport: integration",
    # conveyor#2971: GitHub App credential — App JWT signing and installation-token mint/cache
    # with a bounded client and no redirects; the token is the GitHub integration's credential.
    "crates/actions/src/integrations/github_app.rs": "declared transport: GitHub App installation-token mint",
    "crates/actions/src/integrations/imagegen.rs": "declared transport: integration",
    "crates/actions/src/integrations/inference.rs": "declared transport: integration",
    "crates/actions/src/integrations/ingest.rs": "declared transport: integration",
    "crates/actions/src/integrations/registry.rs": "declared transport: integration (closure live-check probe)",
    "crates/actions/src/integrations/research_evidence.rs": (
        "declared transport: integration (research reads reach only the tenant's sealed "
        "credentials and the shared read-only clients)"
    ),
    "crates/actions/src/integrations/strata.rs": "declared transport: integration",
    "crates/actions/src/integrations/youtube.rs": "declared transport: integration",
    # B07's blog verification reads the merge commit through the tenant's sealed credential and
    # the read-only GitHub client, so it is a declared transport.
    "crates/actions/src/blog/verify.rs": (
        "declared transport: blog verification reads the tenant's sealed credential and the "
        "read-only GitHub client"
    ),
    # U6's `site.verify` fetches the public live URL once per call under its own 20 s timeout,
    # caps the body at 4 MiB and sends no credential, so it is a declared read transport.
    "crates/actions/src/site/verify.rs": (
        "declared transport: site verification fetches the live URL with a bounded body"
    ),
    # Identity-provider and licence calls: Keycloak discovery/JWKS, machine tokens, licence
    # introspection. These are authentication, not product egress through the engine.
    "crates/auth/src/jwks.rs": "declared transport: identity provider",
    "crates/auth/src/licence.rs": "declared transport: licence service",
    "crates/auth/src/machine.rs": "declared transport: identity provider",
    "crates/auth/src/oauth.rs": "declared transport: identity provider",
    "crates/auth/src/service.rs": "declared transport: identity provider",
    "crates/auth/src/url.rs": "declared transport: identity provider",
    # conveyor#2969: the inference router's BYO provider plane — the Anthropic Messages adapter
    # and the tenant provider validation store's URL parse; the router is the declared egress
    # for model traffic.
    "apps/inference-router/src/provider/anthropic.rs": "declared transport: BYO Anthropic Messages provider adapter",
    # conveyor#3089: the shared guarded HTTP client for BYO providers — no redirects, ambient
    # proxies ignored, public-only connect-time DNS resolver, and literal/private/link-local/
    # metadata targets refused before construction.
    "apps/inference-router/src/provider/mod.rs": (
        "declared transport: guarded BYO provider HTTP client (public-only DNS, no redirects)"
    ),
    "apps/inference-router/src/tenant_provider.rs": "declared transport: BYO provider registration and URL validation",
    # Not the executor: a bounded, cached, fixed-repo read (10 s timeout, quota-capped sweep).
    "crates/api/src/issues.rs": "declared transport: API GitHub read cache (issue registry and queue)",
    # Not the executor: a bounded read of the public record-live ref (10 s timeout, two GETs).
    "crates/api/src/record.rs": "declared transport: API GitHub read cache (published record)",
    # #2987: the signup intake Telegram notification — one bounded fire-and-forget POST to
    # api.telegram.org/bot<token>/sendMessage with a short timeout; token is redacted.
    "crates/api/src/routes/signup.rs": "declared transport: signup Telegram notification",
    # Operations probes (read-only CI and health queries).
    "crates/ops/src/ci.rs": "declared transport: ops probe",
    "crates/ops/src/lib.rs": "declared transport: ops probe",
    # #1444: the dependency health probe — http GET / tcp connect, 2 s timeout, destinations
    # from dependency_registry rows (never caller-supplied).
    "crates/actions/src/ops/stack.rs": "declared transport: ops dependency health probe",
    # The runner's cluster control-plane client.
    "crates/runner/src/cluster.rs": "declared transport: runner cluster",
    # Each app under apps/ is its own deployable service with its own clients; they are not
    # the conveyor server's egress and each is gated by its own service's checks.
    "apps/billing-shim/src/upstream.rs": "service client: billing-shim",
    "apps/inference-router/src/auth.rs": "service client: inference-router",
    "apps/inference-router/src/billing.rs": "service client: inference-router",
    # The shadow classifier's one outbound call (a detached, timeout-bounded, fail-open
    # observation of the tool-free population; conveyor#1534).
    "apps/inference-router/src/laya.rs": "service client: inference-router shadow classifier",
    "apps/inference-router/src/laya_worker.rs": "declared transport: async Laya quality judge client to pgx vLLM",
    "apps/inference-router/src/provider/openai.rs": "service client: inference-router",
    "apps/licenses/src/billing/metering.rs": "service client: licenses",
    "apps/media/src/common/runner.rs": "service client: media",
    # conveyor#2711 U7/F7: the media browser's HTTP-poll step (`poll_http`) is the media
    # executor's own bounded client; the executor has no engine action path.
    "apps/media/src/browser/poll.rs": "service client: media",
    # #2438 browser produce/record webhook delivery: one bounded 10 s POST to the request's
    # webhook_url with a sha256 signature header; the media service's own client, not the
    # conveyor server's egress.
    "apps/media/src/browser/mod.rs": "service client: media",
    "apps/research/src/fetch.rs": "service client: research",
    # The discovery service's vendor clients: nine published scholarly APIs, every call
    # through one shared client with a per-source token-bucket rate limit and circuit
    # breaker (apps/research/src/discovery/resilience.rs). No caller-supplied URL reaches
    # them: each base address is deployment configuration, defaulted to a constant.
    "apps/research/src/discovery/adapters/mod.rs": "service client: research discovery",
    "apps/research/src/discovery/adapters/core.rs": "service client: research discovery",
    "apps/research/src/discovery/adapters/crossref.rs": "service client: research discovery",
    "apps/research/src/discovery/adapters/google_books.rs": "service client: research discovery",
    "apps/research/src/discovery/adapters/openalex.rs": "service client: research discovery",
    "apps/research/src/discovery/adapters/pubmed.rs": "service client: research discovery",
    "apps/research/src/discovery/adapters/semantic_scholar.rs": "service client: research discovery",
    "apps/research/src/discovery/router.rs": "service client: research discovery",
    "apps/research/src/media/adapters/mod.rs": "service client: research media",
    # The credential-free image adapter (#2273): its one outbound call is
    # `GET {base}/v1/images/` to Openverse, a base that is deployment configuration defaulted
    # to `https://api.openverse.org` — never a caller-supplied URL. Each call returns the
    # normalised attribution shape, no different from the sibling video adapter's role.
    "apps/research/src/media/adapters/openverse.rs": "service client: research media",
    # Commons is the second credential-free image adapter on the same seam; it owns its
    # request, User-Agent and error mapping exactly as Openverse does.
    "apps/research/src/media/adapters/commons.rs": "service client: research media",
    "apps/research/src/media/adapters/youtube.rs": "service client: research media",
    "apps/research/src/media/mod.rs": "service client: research",
    "apps/scientific/src/clients/embeddings.rs": "service client: scientific",
    "apps/scientific/src/clients/inference.rs": "service client: scientific",
    "apps/scientific/src/clients/lean4.rs": "service client: scientific",
    "apps/scientific/src/router/health.rs": "service client: scientific",
    "apps/scientific/src/state.rs": "service client: scientific",
    "apps/server/src/benchmark_producer.rs": "service client: server benchmark",
}


def tracked_sources(root: Path) -> list[str]:
    """Every tracked Rust source file under crates/*/src or apps/*/src."""
    completed = subprocess.run(
        ["git", "-C", str(root), "ls-files", "crates", "apps"],
        capture_output=True, text=True, check=True,
    )
    paths = []
    for line in completed.stdout.splitlines():
        parts = line.split("/")
        if len(parts) < 4 or parts[2] != "src" or not line.endswith(".rs"):
            continue
        if parts[0] not in {"crates", "apps"}:
            continue
        paths.append(line)
    return sorted(paths)


def scan(root: Path) -> tuple[list[str], list[str]]:
    """Return (offenders, stale_entries) for one tree."""
    offenders: list[str] = []
    seen: set[str] = set()
    for path in tracked_sources(root):
        text = (root / path).read_text(encoding="utf-8", errors="replace")
        if MARKER in text:
            seen.add(path)
            if path not in ALLOW:
                offenders.append(path)
    stale = sorted(set(ALLOW) - seen)
    return offenders, stale


def check(root: Path) -> int:
    offenders, stale = scan(root)
    if offenders:
        print("check-egress: refusals — no ad-hoc HTTP outside the allowlist:", file=sys.stderr)
        for path in offenders:
            print(f"  + {path}: references reqwest:: but is not a declared transport", file=sys.stderr)
    if stale:
        print("check-egress: refusals — stale allowlist entries (file no longer uses reqwest::):",
              file=sys.stderr)
        for path in stale:
            print(f"  - {path}", file=sys.stderr)
    if offenders or stale:
        return 1
    print(f"check-egress: OK — {len(ALLOW)} declared transports, "
          f"{len(tracked_sources(root))} source files scanned")
    return 0


def self_test() -> int:
    """A planted offender outside the engine must fail; the allowed file must pass."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "crates" / "actions" / "src").mkdir(parents=True)
        (root / "crates" / "api" / "src").mkdir(parents=True)
        allowed = "crates/actions/src/invoke.rs"
        (root / allowed).write_text("fn e() { let _ = reqwest::Client::new(); }\n", encoding="utf-8")
        planted = "crates/api/src/route.rs"
        (root / planted).write_text("fn r() { let _ = reqwest::Client::new(); }\n", encoding="utf-8")
        subprocess.run(["git", "-C", str(root), "init", "-q"], check=True)
        subprocess.run(["git", "-C", str(root), "add", allowed, planted], check=True)
        broken_allow = {allowed: "engine", "crates/actions/src/gone.rs": "stale entry"}
        saved = dict(ALLOW)
        try:
            ALLOW.clear()
            ALLOW.update(broken_allow)
            offenders, stale = scan(root)
            assert planted in offenders, offenders
            assert allowed not in offenders, offenders
            assert stale == ["crates/actions/src/gone.rs"], stale
            print("check-egress: self-test OK — a planted offender outside the engine is refused")
        finally:
            ALLOW.clear()
            ALLOW.update(saved)
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    return check(ROOT)


if __name__ == "__main__":
    raise SystemExit(main())
