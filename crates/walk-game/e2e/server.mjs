import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

// The host page and the wasm-bindgen output live in the repository's `web/` directory:
// `web/index.html` is the page and `web/pkg/` is bevy.yml's artifact (gitignored, downloaded
// from the branch run before this suite). The suite serves them, it does not build them.
//
// The wasm and the glue are pre-compressed at startup, exactly as a real host (Cloudflare or
// nginx) serves them: the F-UI0 load metrics are only meaningful against the gzip transfer the
// user actually downloads, not the raw 49 MB. Compression happens before the first request, so
// it never sits inside a measured load.
const root = fileURLToPath(new URL("../../../web", import.meta.url));
const port = Number(process.env.PORT ?? 8977);

const types = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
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

createServer(async (request, response) => {
  const pathname = decodeURIComponent(new URL(request.url ?? "/", "http://localhost").pathname);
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
    response.writeHead(200, {
      "content-type": types[extname(target)] ?? "application/octet-stream",
      "cache-control": "no-store",
    });
    response.end(body);
  } catch {
    response.writeHead(404).end("not found");
  }
}).listen(port, "127.0.0.1", async () => {
  const wasm = await precompress("/pkg/walk_game_bg.wasm");
  const glue = await precompress("/pkg/walk_game.js");
  console.log(`walk-game host on http://127.0.0.1:${port} (precompressed wasm=${wasm} js=${glue})`);
});
