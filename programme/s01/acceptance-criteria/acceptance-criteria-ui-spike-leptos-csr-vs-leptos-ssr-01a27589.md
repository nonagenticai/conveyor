---
document_id: "01a27589-ac45-70fc-a81c-e81261012035"
version: 1
title: "Acceptance criteria — UI spike — Leptos CSR vs Leptos SSR"
project: "S01"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:33:09.800348+00:00"
---

# Acceptance criteria — UI spike — Leptos CSR vs Leptos SSR

## Scenarios

- The decision is CSR, and it cites the measured numbers: interaction TTI CSR 5426 ms vs SSR 5736 ms, with auth passing on both stacks and no forcing condition.
- Both hard screens were built twice — board and chat, CSR and SSR — from one shared component tree against one fixture.
- The fixture is deterministic and DB-free: 500 cards in 10 lists, `card.moved` SSE every 2 s with monotonic `id:`, a 50-message history, 80 tokens then `tool_call` then `done`, and `/health` returning `ok`.
- The decision-bearing metrics carry n=5 per stack — TTI, bundle, 500-card first render, drag frames — and auth carries 3/3 per stack.
- The hydration double-fetch question is answered with a count: exactly 1 board fetch per page load, 5/5 runs, including with the client fallback disabled.
- The drag threshold outcome is recorded without softening: at least 95 % of frames at or under 16.7 ms was not met by CSR (80.0 %) or SSR (76.5 %), with 0 long tasks over 50 ms on both.
- The unmeasured rows are declared: metric 5 SSR and metric 6 on both stacks were skipped inside the coordinator time-box; metric 5 CSR is a single run, p50 1.0 ms and p95 1.8 ms over 30 events.
- The ADR carries 16 measured rows (8 metrics × 2 stacks), `## Decision`, `## Consequences` and revisit triggers.
- The spike is deleted with no trace, and `apps/web` was left unpopulated for S12.
- No spike port (8791, 8801, 8802) is left listening.

## Verify commands

- `grep -cE '^\| *[1-8] ' docs/decisions/0001-ui-stack.md` → 16.
- `grep -q '^## Decision' docs/decisions/0001-ui-stack.md` and `grep -qE '^## (Measured|Consequences)' docs/decisions/0001-ui-stack.md` → both true.
- `find . -path '*spikes*' | wc -l` → 0.
- `lsof -nP -iTCP:8791 -iTCP:8801 -iTCP:8802 -sTCP:LISTEN` → empty.
- With the fixture up: `curl -s http://[redacted-ip]:8791/api/boards/demo` → 500 cards; `curl -sN 'http://[redacted-ip]:8791/api/events?board=demo'` → `id:` 2 s apart; `curl -s http://[redacted-ip]:8791/health` → `ok`. These were recorded before deletion.
- `npx -y lighthouse@12 http://[redacted-ip]:8801/ --only-categories=performance --throttling-method=simulate --throttling.cpuSlowdownMultiplier=4 --throttling.requestLatencyMs=150 --throttling.downloadThroughputKbps=1638.4 --throttling.uploadThroughputKbps=675 --output=json --output-path=/tmp/s1-csr-lh-1.json --chrome-flags='--headless=new'` — run 1 of 5; runs 2–5 write `/tmp/s1-csr-lh-2.json` to `-5.json`, and the same command targets `:8802` for SSR.
- `cargo test -p conveyor-store seed_programme` — the register row.

## Results

Met on a gate that carried a decision. CSR was chosen: SSR lost on interaction TTI (5736 vs 5426 ms, non-overlapping ranges, about 5.7 % slower) and did not force cookie-based auth (both stacks passed 3/3), and the rule makes a loss on both a CSR decision. SSR's first-paint win was real — 1444 ms vs 4726 ms for 500 cards — but did not survive to interactivity, and the known hydration double-fetch trap did not reproduce (1 fetch per page load, 5/5). Bundle: CSR 290723 bytes gzip-9 (809797 raw) vs SSR 301017 (844826). Cold build: CSR 44.41 s (35.58–54.71) vs SSR 56.54 s and 79.95 s (n=2). Drag: both missed the 95 % frame target (80.0 % / 76.5 %), with 0 long tasks over 50 ms. Unmeasured and declared in the ADR: metric 5 SSR, metric 6 on both stacks; metric 5 CSR is n=1.

## Status

met — the ADR is Accepted (2026-11-08), the gate's 16 rows and required sections are present, the spike is deleted and S01 reads closed and built. The two unmeasured rows and the missed drag threshold are recorded in the ADR, not waived; neither changes the stack decision.

## Links

- Plan §7 (gate), §8 (traps), §9 (decisions closed here); ADR `docs/decisions/0001-ui-stack.md`.
