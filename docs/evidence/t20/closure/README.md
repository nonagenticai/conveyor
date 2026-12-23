# T20 closure evidence (issue #3142)

| File | Scenario(s) | What it records |
|---|---|---|
| `playwright-run.md`, `.json`, `.log`, `playwright-junit.xml` | T20P1.1 | executed Playwright run `t20-web-3142-20261221T055359Z` at head `2aaaf2dd37a1053a04ed87af047cb2b6f2887920` — 22/22 passed |
| `live-postgres-readback.md`, `.out` | T20P1.2 | live Postgres forward-only read-back of migrations 0119/0121/0122 and the T20 schema |
| `acceptance-suites.json`, `.md` | T20P1.3 | 20 executed T20 acceptance suite commands, exit 0; CI run ids |
| `u2-http-refusal.json`, `.md`, `.json.txt` | T20P1.3 | HTTP 409 `authority_escalation_denied` proof at the head |
| `projects-get*.json`, `documents-list*.json`, `outputs-snapshot-t20.json`, `live-record-readback.md` | T20P2.1 | live project/documents read-back and snapshot provenance |
| `closure-review-act/` | T20P2.2 | compose, gate request, approver decision, publish and read-back of T20-A17 `01a29733-6fdb-7671-be32-ff6023267143` |
| `supporting-document-determination.md`, `.json` | T20P2.2 | output-standard class determination for msp-profile/safe-epic |
| `compliance-review-act/` | T20P3.1 | `architecture.reviews_record` live review `01a29732-2df8-740a-9f70-e2a3e495ee71` (level `consistent`) and read-back |
| `projects-update*.json`, `issue-*.json` | T20P3.2 | live row meta update, rollup #1256 and follow-up #3191/#3192/#3193 states |
