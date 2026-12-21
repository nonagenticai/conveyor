// Test-only external-provider double for the Laya System-1 endpoint.
//
// A work-package `card_done` gate evaluates its laya rung when it opens. The dev e2e stack
// has no Laya service, so this stub answers every /v1/systemone POST with an accepted score:
// the gate, the three-call ladder path and the stored decision are all real.
//
//   node apps/web/e2e/laya-stub.mjs &
//   tenant_service_endpoint: decision_model -> http://127.0.0.1:8941 (format systemone_jev)
import { createServer } from "node:http";

const PORT = Number(process.env.LAYA_STUB_PORT ?? 8941);

const server = createServer((req, res) => {
  if (req.method === "POST" && req.url === "/v1/systemone") {
    req.resume();
    req.on("end", () => {
      res.writeHead(200, { "content-type": "application/json" });
      res.end(JSON.stringify({ answers: { decision: { score: 0.95 } } }));
    });
    return;
  }
  res.writeHead(404, { "content-type": "text/plain" });
  res.end("not found");
});

server.listen(PORT, "127.0.0.1", () => {
  console.log(`laya stub on http://127.0.0.1:${PORT}`);
});
