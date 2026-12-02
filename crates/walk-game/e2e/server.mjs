import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

// The host page and the wasm-bindgen output live in the repository's `web/` directory:
// `web/index.html` is the page and `web/pkg/` is bevy.yml's artifact (gitignored, downloaded
// from the branch run before this suite). The suite serves them, it does not build them.
const root = fileURLToPath(new URL("../../../web", import.meta.url));
const port = Number(process.env.PORT ?? 8977);

const types = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".wasm": "application/wasm",
  ".css": "text/css; charset=utf-8",
};

createServer(async (request, response) => {
  const pathname = decodeURIComponent(new URL(request.url ?? "/", "http://localhost").pathname);
  const target = normalize(join(root, pathname === "/" ? "/index.html" : pathname));
  if (!target.startsWith(root)) {
    response.writeHead(403).end("forbidden");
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
}).listen(port, "127.0.0.1", () => {
  console.log(`walk-game host on http://127.0.0.1:${port}`);
});
