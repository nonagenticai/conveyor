# T20 U2 — `409 authority_escalation_denied` proved through HTTP (T20P1.3)

- Captured at delivery head `2aaaf2dd37a1053a04ed87af047cb2b6f2887920` against the built app on a fresh Postgres 19
  database (`127.0.0.1:55482`), `serve` on `127.0.0.1:8938` (dev auth).
- Request: HTTP `POST /api/actions/authority.grant/invocations` with bearer `dev:alice`, input
  `{"position_id":"<seat bound to a delivery-family job>","action":"projects.close","decision_class":"write","allowed":true}`.
- Response: **HTTP 409**, `type: "authority_escalation_denied"`,
  `detail: "SPEC_V2 §4.7: the seat's job meta-role \"delivery\" is not granted projects.close; a position grant may withhold, never add"`,
  request id `01a2972a-efb9-70c2-8fb0-d9ce65578a8c`.
- Follow-up read: `authority.list` for that seat returned `[]` — the refused grant wrote no row.
- Full request/response sequence: `docs/evidence/t20/closure/u2-http-refusal.json` and `.json.txt`.
- The setup actions (industries.create, departments.create, job_catalogue.create with
  family `delivery`, positions.create bound to the job) are recorded in the same file.
