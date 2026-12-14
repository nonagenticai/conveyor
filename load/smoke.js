// conveyor §9 — the served-surface smoke load profile.
//
// SAFE BY CONSTRUCTION: unauthenticated read-only GETs only (/health and /design/), three VUs
// for six seconds. It never sends a mutation, never carries a credential, and takes its target
// from the runner: `bash load/run.sh <base-url> [smoke]`. A profile that needs auth or writes is
// a different gate with its own target and credential, not an edit to this file.
//
// Thresholds are availability bounds with headroom over the measured live p95 (120.5 ms on
// 2026-12-11), not the S05 board page's performance budget (tests/load/board.js). A hung route,
// a 5xx, or a failed check fails the run; k6 exits 99 on a breached threshold and the runner
// propagates it.
import http from 'k6/http';
import { check } from 'k6';

const BASE_URL = (__ENV.BASE_URL || '').replace(/\/+$/, '');
if (!BASE_URL) {
  throw new Error('BASE_URL is required: bash load/run.sh <base-url>');
}

export const options = {
  scenarios: {
    smoke: {
      executor: 'constant-vus',
      vus: 3,
      duration: '6s',
    },
  },
  thresholds: {
    // No response may be a 4xx/5xx, and every assertion must pass.
    http_req_failed: ['rate==0'],
    checks: ['rate==1'],
    'http_req_duration{name:health}': ['p(95)<500'],
    'http_req_duration{name:design}': ['p(95)<800'],
  },
};

export default function () {
  const health = http.get(`${BASE_URL}/health`, { tags: { name: 'health' } });
  check(health, {
    'health is 200': (r) => r.status === 200,
    'health body is the liveness document': (r) => {
      if (r.status !== 200) {
        return false;
      }
      try {
        return r.json().status === 'ok';
      } catch {
        return false;
      }
    },
  });

  const design = http.get(`${BASE_URL}/design/`, { tags: { name: 'design' } });
  check(design, {
    'design index is 200': (r) => r.status === 200,
  });
}
