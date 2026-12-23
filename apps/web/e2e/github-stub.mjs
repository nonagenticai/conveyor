// A tiny GitHub API double for the local dev-auth Playwright run (#1480).
//
// The acceptance spec closes a development project whose CI evidence names run `e2e-run-1` at
// head `"a".repeat(40)`, and whose merge sha is the same 40-hex head. The close action resolves that run
// and proves the merge sha is an ancestor of main, so the serve process is started with
// GITHUB_READ_TOKEN and CONVEYOR_GITHUB_API_BASE pointing here (see .github/workflows/web.yml).
// That exercises the real HTTP resolution rather than a test-only bypass inside the action.
//
//   GET /repos/:owner/:repo/actions/runs/:run_id  -> 200 for e2e-run-1, else 404
//   GET /repos/:owner/:repo/pulls/:number         -> merged PR whose merge commit is HEAD_SHA
//   GET /repos/:owner/:repo/compare/:range        -> {"status":"ahead"}
//
// #2310 Design A: the close's live source is the service's own public `/health` route
// (`CONVEYOR_DEPLOYED_DIGEST`), not a registry manifest, so this stub serves only GitHub.
import { createServer } from "node:http";

const PORT = Number(process.env.GITHUB_STUB_PORT ?? 8932);
const RUN_ID = "e2e-run-1";
const HEAD_SHA = "a".repeat(40);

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

  const pull = url.pathname.match(/^\/repos\/[^/]+\/[^/]+\/pulls\/(\d+)$/);
  if (req.method === "GET" && pull) {
    const number = Number(pull[1]);
    return send(200, {
      number,
      state: "closed",
      merged: true,
      merge_commit_sha: HEAD_SHA,
      mergeable: true,
      head: { ref: "lane/e2e-acceptance", sha: HEAD_SHA },
      html_url: `https://github.com/nonagenticai/conveyor/pull/${number}`,
    });
  }

  if (
    req.method === "GET" &&
    /^\/repos\/[^/]+\/[^/]+\/compare\/[^/]+$/.test(url.pathname)
  ) {
    return send(200, { status: "ahead" });
  }

  send(404, { message: "Not Found" });
});

server.listen(PORT, "127.0.0.1", () => {
  console.log(`github stub on http://127.0.0.1:${PORT}`);
});
