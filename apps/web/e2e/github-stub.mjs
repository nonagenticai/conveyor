// A tiny GitHub API double for the local dev-auth Playwright run (#1480).
//
// The acceptance spec closes a development project whose CI evidence names run `e2e-run-1` at
// head `abcdef1`, and whose merge sha is `"a".repeat(40)`. The close action now resolves that run
// and proves the merge sha is an ancestor of main, so the serve process is started with
// GITHUB_READ_TOKEN and CONVEYOR_GITHUB_API_BASE pointing here (see .github/workflows/web.yml).
// That exercises the real HTTP resolution rather than a test-only bypass inside the action.
//
//   GET /repos/:owner/:repo/actions/runs/:run_id  -> 200 for e2e-run-1, else 404
//   GET /repos/:owner/:repo/compare/:range        -> {"status":"ahead"}
//
// #1805: #1764 makes the same close resolve the deployed digest against the registry manifest
// and re-observe the live check. Both sources are named on the project row
// (`meta.receipt_sources`), so this one process doubles as the registry too:
//
//   HEAD /v2/:repo/manifests/:reference -> 200 with Docker-Content-Digest: sha256:serving
//   GET  /live                          -> 200 with Docker-Content-Digest: sha256:serving
import { createServer } from "node:http";

const PORT = Number(process.env.GITHUB_STUB_PORT ?? 8932);
const RUN_ID = "e2e-run-1";
const HEAD_SHA = "abcdef1";
const DEPLOYED_DIGEST = "sha256:serving";

const server = createServer((req, res) => {
  const url = new URL(req.url ?? "/", `http://127.0.0.1:${PORT}`);
  const send = (status, body) => {
    res.writeHead(status, { "content-type": "application/json" });
    res.end(JSON.stringify(body));
  };

  const run = url.pathname.match(/^\/repos\/[^/]+\/[^/]+\/actions\/runs\/([^/]+)$/);
  if (req.method === "GET" && run) {
    if (run[1] === RUN_ID) {
      return send(200, { status: "completed", conclusion: "success", head_sha: HEAD_SHA });
    }
    return send(404, { message: "Not Found" });
  }

  if (
    req.method === "GET" &&
    /^\/repos\/[^/]+\/[^/]+\/compare\/[^/]+$/.test(url.pathname)
  ) {
    return send(200, { status: "ahead" });
  }

  // The registry v2 manifest HEAD the closure receipt resolves (#1764). The digest travels in
  // the header the transport reads, never in a JSON body it would have to parse.
  if (req.method === "HEAD" && /^\/v2\/.+\/manifests\/[^/]+$/.test(url.pathname)) {
    res.writeHead(200, { "docker-content-digest": DEPLOYED_DIGEST });
    return res.end();
  }

  // The live check the close re-observes. A 200 whose digest equals the recorded deploy digest
  // is the only shape that passes; the header is what `probe_live_check` reads.
  if (req.method === "GET" && url.pathname === "/live") {
    res.writeHead(200, { "docker-content-digest": DEPLOYED_DIGEST });
    return res.end();
  }

  send(404, { message: "Not Found" });
});

server.listen(PORT, "127.0.0.1", () => {
  console.log(`github stub on http://127.0.0.1:${PORT}`);
});
