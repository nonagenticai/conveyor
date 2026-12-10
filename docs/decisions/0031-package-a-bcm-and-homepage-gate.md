# 0031 — Package A: the BCM seat and the homepage verify gate

Status: Accepted · Date: 2026-12-10 · Recorded by: the package A record-freshness slice (#2096,
#2113) · Relates: `docs/evidence/closure-open-items.json`, ADR 0029 · Test:
`scripts/ci/tests/record_freshness.sh`

## Context

Two closure-review items carried by #2096 stand open in the published record:

1. the tranche-0 review names the BCM unstaffed;
2. The homepage mirror of the design pack programme-manager a separate gated `make verify` + PR in
   the homepage repository.

The owner has ruled on both. This record states the rulings; it invents no person and names no
private repository slug.

## Decision

### 1. The BCM seat is held by the programme office

The Business Change Manager (BCM) role is held by the programme office. Appointment to a named
person is pending. No individual is named here: the seat, not a person, is the recorded holder
until the owner appoints someone. Benefits realization is accepted by the SRO; the BCM's standing
duties sit with the programme office in the meantime.

### 2. The homepage gate is CI-enforced and the design pack is reached by outbound links

The homepage repository's `make verify` target runs build → audit → repos-check → unit and node
checks → dist-drift, and its CI workflow runs `make verify`. That gate is the homepage's own and is
enforced in its CI. The design-pack mirror was retired on 2026-11-18, so the design pack is reached
from the homepage by outbound links, not by a mirrored copy. The homepage is referred to here by its
public role only; no private repository slug is recorded.

## Consequences

- The BCM-unstaffed item is answered by the seat; the named appointment remains an owner decision.
- The homepage-mirror item is answered by the CI-enforced gate and the 2026-11-18 retirement.
- `scripts/ci/record-freshness.py --check-hygiene` verifies both records and refuses a tree that
  omits them, drops a required fact, or names a private repository slug.
