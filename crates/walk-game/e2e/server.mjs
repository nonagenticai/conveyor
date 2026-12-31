import { createServer, request as httpRequest } from "node:http";
import { readFile, stat } from "node:fs/promises";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";
import { gzip } from "node:zlib";
import { promisify } from "node:util";

// The host page and the wasm-bindgen output live in the repository's `web/` directory:
// `web/index.html` is the page and `web/pkg/` is the branch's build (gitignored, never
// committed). The suite serves them; it does not build them.
//
// The wasm, glue and three demo models are pre-compressed at startup, exactly as a real host (Cloudflare or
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
  ".glb": "model/gltf-binary",
  ".css": "text/css; charset=utf-8",
};

const compress = promisify(gzip);
const packedAssets = new Set([
  "/pkg/walk_game_bg.wasm", "/pkg/walk_game.js", "/boot.js", "/platform.js", "/audio.js", "/game.css",
  "/assets/models/demo-maya.glb", "/assets/models/demo-sam.glb", "/assets/models/demo-monitor.glb",
]);
const compressed = new Map();

// A running preview may outlive several builds. Share compression across
// simultaneous requests but never keep a deleted or replaced file alive.
async function packed(pathname) {
  const path = join(root, pathname);
  const { ino, size, ctimeNs } = await stat(path, { bigint: true });
  const version = [ino, size, ctimeNs].join(":");
  const cached = compressed.get(pathname);
  if (cached?.version === version) return cached.body;
  const body = readFile(path).then(raw => compress(raw, { level: 9 }));
  compressed.set(pathname, { version, body });
  try {
    return await body;
  } catch (error) {
    if (compressed.get(pathname)?.body === body) compressed.delete(pathname);
    throw error;
  }
}

// Do not advertise readiness while the first measurement could get raw Wasm.
await Promise.all([...packedAssets].map(packed));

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
  let pathname;
  try {
    pathname = decodeURIComponent(new URL(request.url ?? "/", "http://localhost").pathname);
  } catch {
    response.writeHead(400).end("invalid path");
    return;
  }
  if (shouldProxy(pathname)) {
    proxy(request, response);
    return;
  }
  const isPage = !extname(pathname) || pathname === "/index.html";
  const target = normalize(join(root, isPage ? "/index.html" : pathname));
  if (!target.startsWith(root)) {
    response.writeHead(403).end("forbidden");
    return;
  }
  const gzipOK = String(request.headers["accept-encoding"] ?? "")
    .split(",")
    .some((entry) => {
      const [coding, ...params] = entry.split(";");
      if (coding.trim().toLowerCase() !== "gzip") return false;
      let q = 1;
      for (const param of params) {
        const [key, ...value] = param.split("=");
        if (key.trim().toLowerCase() === "q" && value.length > 0) {
          q = Number(value.join("=").trim());
        }
      }
      return q > 0;
    });
  const encode = gzipOK && packedAssets.has(pathname);
  try {
    const body = encode ? await packed(pathname) : await readFile(target);
    const low = request.headers["x-walk-profile"] === "low";
    const payload = isPage && low ? withProfile(body.toString("utf8")) : body;
    response.writeHead(200, {
      "content-type": types[extname(target)] ?? "application/octet-stream",
      "cache-control": "no-store",
      "content-length": Buffer.byteLength(payload),
      "vary": "Accept-Encoding",
      ...(encode ? { "content-encoding": "gzip" } : {}),
    });
    response.end(payload);
  } catch {
    response.writeHead(404).end("not found");
  }
}).listen(port, "127.0.0.1", () => {
  console.log(`walk-game host on http://127.0.0.1:${port} -> ${api} (Host: ${proxyHost}; ${packedAssets.size} precompressed assets)`);
});
