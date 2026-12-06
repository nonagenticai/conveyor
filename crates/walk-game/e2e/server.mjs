import { createServer, request as httpRequest } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

// The host page and the wasm-bindgen output live in the repository's `web/` directory:
// `web/index.html` is the page and `web/pkg/` is the branch's build (gitignored, never
// committed). The suite serves them; it does not build them.
//
// The wasm and the glue are pre-compressed at startup, exactly as a real host (Cloudflare or
// nginx) serves them: the F-UI0 load metrics are only meaningful against the gzip transfer the
// user actually downloads, not the raw 49 MB. Compression happens before the first request, so
// it never sits inside a measured load.
//
// The API prefixes are proxied to the real conveyor server (`WALK_API`, default 8951) with the
// game host forced, exactly as `apps/walk/dev-server.mjs` does for the JS client: `/config.json`
// answers the game's own client id and the dev cookie is the server's, not a fixture's. A
// mechanism added for the bridge spec (P5) never fakes a response the server would give.
const root = fileURLToPath(new URL("../../../web", import.meta.url));
const port = Number(process.env.PORT ?? 8977);
const api = process.env.WALK_API ?? "http://127.0.0.1:8951";
const proxyHost = process.env.WALK_PROXY_HOST ?? "game.nonagentic.ai";
const proxyPrefixes = ["/api", "/config.json", "/__dev", "/health", "/metrics"];

const types = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".wasm": "application/wasm",
  ".css": "text/css; charset=utf-8",
};

const compressed = new Map();

async function precompress(pathname) {
  try {
    const raw = await readFile(join(root, pathname));
    compressed.set(pathname, gzipSync(raw, { level: 9 }));
    return true;
  } catch {
    return false;
  }
}

function shouldProxy(pathname) {
  return proxyPrefixes.some(
    (prefix) => pathname === prefix || pathname.startsWith(`${prefix}/`),
  );
}

// The test-only render profile (#1581). The interaction Playwright project sends
// `x-walk-profile: low` on every request; the page request is answered with the global the
// bridge passes to `run()`. The value is a fixed constant, never request text, and the header
// is dropped below before anything is proxied upstream. Production never sends it.
const PROFILE_TAG = '<script>window.__walkGameProfile="low";</script>';
const BOOT_TAG = '<script type="module" src="./boot.js"></script>';

function withProfile(html) {
  return html.includes(BOOT_TAG) ? html.replace(BOOT_TAG, `${PROFILE_TAG}${BOOT_TAG}`) : html;
}

const upstream = new URL(api);

function proxy(request, response) {
  // Only the PATH crosses to the upstream: a URL built from `request.url` would let an
  // absolute-form request replace the host (`//evil.example/x`), and this local server would
  // become an open proxy. The host is the constant parsed once at startup.
  const incoming = new URL(request.url ?? "/", "http://127.0.0.1");
  const headers = { ...request.headers, host: proxyHost };
  delete headers["accept-encoding"];
  // The suite's profile header is for the page, never for the conveyor server.
  delete headers["x-walk-profile"];
  const forwarded = httpRequest(
    {
      protocol: upstream.protocol,
      hostname: upstream.hostname,
      port: upstream.port,
      path: incoming.pathname + incoming.search,
      method: request.method,
      headers,
    },
    (answer) => {
      response.writeHead(answer.statusCode ?? 502, answer.headers);
      answer.pipe(response);
    },
  );
  forwarded.on("error", (error) => {
    response.writeHead(502, { "content-type": "text/plain; charset=utf-8" });
    response.end(`proxy error: ${error.message}`);
  });
  request.pipe(forwarded);
}

createServer(async (request, response) => {
  const pathname = decodeURIComponent(new URL(request.url ?? "/", "http://localhost").pathname);
  if (shouldProxy(pathname)) {
    proxy(request, response);
    return;
  }
  const target = normalize(join(root, pathname === "/" ? "/index.html" : pathname));
  if (!target.startsWith(root)) {
    response.writeHead(403).end("forbidden");
    return;
  }
  const acceptsGzip = (request.headers["accept-encoding"] ?? "").includes("gzip");
  const gz = compressed.get(pathname);
  if (acceptsGzip && gz !== undefined) {
    response.writeHead(200, {
      "content-type": types[extname(target)] ?? "application/octet-stream",
      "content-encoding": "gzip",
      "cache-control": "no-store",
    });
    response.end(gz);
    return;
  }
  try {
    const body = await readFile(target);
    const isPage = pathname === "/" || pathname === "/index.html";
    const low = request.headers["x-walk-profile"] === "low";
    const payload = isPage && low ? withProfile(body.toString("utf8")) : body;
    response.writeHead(200, {
      "content-type": types[extname(target)] ?? "application/octet-stream",
      "cache-control": "no-store",
    });
    response.end(payload);
  } catch {
    response.writeHead(404).end("not found");
  }
}).listen(port, "127.0.0.1", async () => {
  const wasm = await precompress("/pkg/walk_game_bg.wasm");
  const glue = await precompress("/pkg/walk_game.js");
  console.log(
    `walk-game host on http://127.0.0.1:${port} -> ${api} (Host: ${proxyHost}; precompressed wasm=${wasm} js=${glue})`,
  );
});
