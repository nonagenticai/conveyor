// Test-only external-provider double for the Laya System-1 endpoint.
//
// The dev e2e stack has no Laya service. Seeded tenants carry the default §7.3 decision
// policies (score and choice questions) and the worked examples use the `card_done` gate's
// score rung. This stub answers every /v1/systemone POST as a local double: score questions
// get an accepted score, and choice questions get one of the authored option keys.
//
//   node apps/web/e2e/laya-stub.mjs &
//   tenant_service_endpoint: decision_model -> http://127.0.0.1:8941 (format systemone_jev)
import { createServer } from "node:http";

const PORT = Number(process.env.LAYA_STUB_PORT ?? 8941);

// The deterministic choice per §7.3 question key. Each value is an authored option key in
// seed/decision-policies.json; a question not named here falls back to its first option.
const CHOICE_BY_QUESTION = {
  "Which triage class fits this interruption?": "external",
  "Which remedy fits this interruption?": "note",
  "What severity is this incident?": "sev2",
  "Which registered candidate class should this kata pursue?": "procedure",
  "What kind of request is this?": "new_feature",
  "Which project type fits this intent?": "delivery",
  "Does the draft pass the gate pre-check?": "pass",
};

// An idea with these words gets an unsure answer, below every seeded threshold (conveyor#4714).
const UNSURE_WORDS = "or something like that, I am not sure";

/** Pick an authored option key for one choice question from the wire document. */
function chooseKey(request) {
  const decision = request?.questions?.decision ?? {};
  const criteria = decision?.criteria;
  if (!criteria || typeof criteria !== "object") return null;
  const keys = Object.keys(criteria);
  if (keys.length === 0) return null;
  const state = typeof request?.state === "string" ? request.state : "";
  const question = /^Decision question: (.*)$/m.exec(state)?.[1]?.trim();
  // A job.route question names active bindings in its facts; choose a capability that is both
  // an active route and an authored option when one exists.
  if (question === "Which job or capability should route this work?") {
    const factsText = /Facts:\n([\s\S]*)$/.exec(state)?.[1];
    try {
      const facts = factsText ? JSON.parse(factsText) : null;
      const bindings = Array.isArray(facts?.bindings) ? facts.bindings : [];
      const match = bindings.find((row) => typeof row?.capability === "string" && keys.includes(row.capability));
      if (match) return match.capability;
    } catch {
      // Fall through to the deterministic default.
    }
  }
  const preferred = CHOICE_BY_QUESTION[question];
  if (preferred && keys.includes(preferred)) return preferred;
  return keys[0];
}

const server = createServer((req, res) => {
  if (req.method !== "POST" || req.url !== "/v1/systemone") {
    res.writeHead(404, { "content-type": "text/plain" });
    res.end("not found");
    return;
  }
  let body = "";
  req.setEncoding("utf8");
  req.on("data", (chunk) => {
    body += chunk;
  });
  req.on("end", () => {
    let request = null;
    try {
      request = JSON.parse(body);
    } catch {
      request = null;
    }
    const question = request?.questions?.decision;
    let answer;
    if (question?.type === "choice") {
      const choice = chooseKey(request);
      if (!choice) {
        res.writeHead(400, { "content-type": "application/json" });
        res.end(JSON.stringify({ error: "the choice question carries no criteria" }));
        return;
      }
      const confidence = body.includes(UNSURE_WORDS) ? 0.2 : 0.95;
      answer = { choice, confidence, probabilities: { [choice]: confidence } };
    } else {
      answer = { score: 0.95 };
    }
    res.writeHead(200, { "content-type": "application/json" });
    res.end(JSON.stringify({ answers: { decision: answer } }));
  });
});

server.listen(PORT, "127.0.0.1", () => {
  console.log(`laya stub on http://127.0.0.1:${PORT}`);
});
