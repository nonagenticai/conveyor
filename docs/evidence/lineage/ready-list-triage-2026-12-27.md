# Ready-list triage — 2026-12-27

Source: live org project #2 (`gh project item-list 2 --owner nonagenticai --format json --limit 500`,
2026-12-27): **297 items — 56 State=Ready, 238 Blocked, 3 no state**. Cross-checked against
`docs/plans/architecture/a3-remediation-plan.json` (`wbs_nodes`, `wbs_dependencies`,
`dependencies.edges`, `owner_decisions`), the 289 `work-package` anchor issues, every merged and
open PR, and the remote/local branches. Baseline `origin/main@c0dc56e384`.

## What the 56 Ready items are

- **All 56 are tranche 0** (T0 — Foundations and work-package completion).
- **No `needs` prerequisite is unmet**: 0 of 56 carry a WBS `needs` edge (`wbs_dependencies`) and
  0 belong to a project with a project-level `needs` edge (`dependencies.edges`); tranche 0 has
  no prerequisite tranche (`depends_on_tranches: []`).
- **All 56 anchor issues carry the full anchor body contract**: the 7 sections (Work-package
  anchor, Programme, Work package, Deliverables and outputs, Requirements and benefit trace,
  Needs prerequisites, Acceptance references (A3)) and a non-empty scenario list; the four
  delivery artefacts belong on the work-package PR body per ADR 0043.
- **None is already delivered by a merged PR**: no PR (open or merged) names any of the 56
  `wp:<uuid>` / `wp8` (the only hit is PR #4172, open, whose doc example quotes `b9e20b7d`).
- **None was claimed before this session**: no remote branch `issue/<anchor>-*` or `wp/*-<wp8>-*`,
  no local branch and no local worktree matched any of the 56 anchors.
- **The sequencing gate is not in force**: the A3 plan records all 14 tranches `planned` (no
  `authorised`/`in_review` tranche) and 0 accepted scope baselines (`project_baselines: []`), so
  `sequencing_state.in_force` is false and `sequencing_gaps` returns no gap; the A4 owner
  acceptance (`docs/plans/architecture/a4-owner-decision-request-2026-12-26.md`) is unsigned.
  The record-side gates (`scope_coverage`, `*-baseline`, `*-contract`, `*-review`) stay blocked
  until A4 is recorded — this is the boundary of what a session can execute now.

## Ordering rule

tranche number → project order in `tranches[0].projects` → phase `position` → WP `position` →
WBS id (the deterministic order `scripts/ci/branch_model.py` states: "the topological order is
deterministic (position, then id)"; no `needs` edges exist inside tranche 0 to reorder it).

## Ordered Ready list — top 20 with why

| # | Anchor | wp8 | Project | Project status | Pending owner decision | Work package |
|---:|---:|---|---|---|---|---|
| 1 | 3861 | b9e20b7d | ARCH-BIZ | active | OD-27 | architecture contract and scope baseline |
| 2 | 3862 | e2e77d57 | ARCH-BIZ | active | OD-27 | Typed ADM artefacts and phase gates (D63) (RQ-02) |
| 3 | 3863 | 1836d29b | ARCH-DATA | active | OD-27 | architecture contract and scope baseline |
| 4 | 3864 | 02dad2e7 | ARCH-DATA | active | OD-27 | Tenant provisioning outside conveyor (CON-05) |
| 5 | 3865 | e82596a8 | ARCH-DATA | active | OD-27 | One service = one database = one database user (CON-07) |
| 6 | 3866 | 195a158a | ARCH-DATA | active | OD-27 | Tenant policy rows over code (RQ-10) |
| 7 | 3867 | 004a6bf0 | ARCH-DATA | active | OD-27 | Tenant isolation structural (RQ-14) |
| 8 | 3868 | d0cac381 | ARCH-MODEL | active | OD-27 | architecture contract and scope baseline |
| 9 | 3869 | 37224e68 | ARCH-MODEL | active | OD-27 | Requirements Catalog types and trace links (RQ-04) |
| 10 | 3870 | 14c49271 | ARCH-MODEL | active | OD-27 | Strategy claim evidence and person approval (M8) (RQ-12) |
| 11 | 3871 | 7198601b | ARCH-PRELIM | active | OD-27 | architecture contract and scope baseline |
| 12 | 3872 | cfdd6ef2 | ARCH-PRELIM | active | OD-27 | Typed ADM artefacts and phase gates (D63) (RQ-02) |
| 13 | 3873 | 71698e8a | ARCH-PRINCIPLES | active | OD-27 | architecture contract and scope baseline |
| 14 | 3874 | 3c1bb130 | ARCH-PRINCIPLES | active | OD-27 | Requirements Catalog types and trace links (RQ-04) |
| 15 | 3875 | 1676f572 | ARCH-PRINCIPLES | active | OD-27 | Dual control on gates (RQ-06) |
| 16 | 3879 | 14dd8deb | BLOG-PROGRAMME | draft | — | architecture contract and scope baseline |
| 17 | 3880 | e2bf70f1 | BLOG-PROGRAMME | draft | — | Video/render deferred (CON-01) |
| 18 | 3881 | f1c8094c | BLOG-PROGRAMME | draft | — | Every model call ledgered and budgeted (RQ-08) |
| 19 | 3882 | 15a7ec2d | BLOG-PROGRAMME | draft | — | Campaign is a regular MSP programme with SAFe projects (RQ-13) |
| 20 | 3855 | eeefd4a4 | CODING-DRILL | active | — | architecture contract and scope baseline |

(21–22 CODING-DRILL 3894/3895; 23–25 CONTENT 3896/3897/3898; 32–34 M0 3905/3906/3907;
55–56 WEBSITE-PROSPECTS 4142/4143. The full 56 are the ordered set of the same rule.)

## Triage — not actually ready (why)

**Blocked by a pending owner decision (19 WPs)** — the A3 `owner_decisions` record names the
project's own decision as `pending-owner`:

- `OD-27` (ARCH-* placement): 15 WPs — ARCH-BIZ 2, ARCH-DATA 5, ARCH-MODEL 3, ARCH-PRELIM 2,
  ARCH-PRINCIPLES 3 (anchors 3861–3875).
- `OD-01` (GEMBA-WALK scope): 4 WPs — anchors 3901–3904.

**Project status is not `active` in the A3 source of record (26 WPs)** — a draft/closed project
cannot deliver; its status and scope baseline are re-baselined by A4 (unsigned):

- `draft`: BLOG-PROGRAMME — 4 WPs (3879–3882).
- `closed`: DESIGN-PUBLISH 2 (3899–3900), P0 3 (3938–3940), PLATFORM 3 (3941–3943), S00 3
  (3944–3946), S01 4 (3947–3950), SPEC-V2 3 (4041–4043), T0 4 (4044–4047) — 22 WPs.
  (The live snapshot has reopened some of these — DESIGN-PUBLISH, P0, PLATFORM, SPEC-V2, T0 are
  `active` there — but the A3 plan is the board's source of record and records `closed`; the
  A4 recording plan does not change project status.)

**Active and unblocked (11 WPs)** — the executable set:

| Order | Anchor | wp8 | Project | WP |
|---:|---:|---|---|---|
| 20 | 3855 | eeefd4a4 | CODING-DRILL | architecture contract and scope baseline |
| 21 | 3894 | ff7412c4 | CODING-DRILL | One service = one database = one database user (CON-07) |
| 22 | 3895 | 8706a81c | CODING-DRILL | No local Rust compilation (CON-08) |
| 23 | 3896 | 95abe964 | CONTENT | architecture contract and scope baseline |
| 24 | 3897 | ca41a0f6 | CONTENT | Video/render deferred (CON-01) |
| 25 | 3898 | 0fffd312 | CONTENT | Every model call ledgered and budgeted (RQ-08) |
| 32 | 3905 | d52d9537 | M0 | architecture contract and scope baseline |
| 33 | 3906 | d1e69459 | M0 | SAFe Large Solution excluded (CON-06) |
| 34 | 3907 | 5a9177b6 | M0 | Campaign is a regular MSP programme with SAFe projects (RQ-13) |
| 55 | 4142 | 5725a0d6 | WEBSITE-PROSPECTS | architecture contract and scope baseline |
| 56 | 4143 | 83b7a976 | WEBSITE-PROSPECTS | Campaign is a regular MSP programme with SAFe projects (RQ-13) |

### Executable state measured at `c0dc56e384` (2026-12-27)

| Project | Repo-side acceptance | Executable slice found |
|---|---|---|
| CODING-DRILL | `scripts/check-coding-drill-gate.py --self-test` exit 0; `test_audit_coding_drill.py` 3/3 OK; `verify-project.py --project CODING-DRILL` only `scope-coverage-missing` (needs the accepted scope baseline — A4) | **none left** — acceptance green, the remaining gate is record-side (A4). Skipped as not executable in one session. |
| CONTENT | `verify-project.py --project CONTENT` red 24/30; `check-content-plan.py --continuity` fails (`tranche-15 exit does not name CONTENT`); `test_content_plan.py` 1/9 fails; CONTENT.4–13 are file-existence checks (paperwork) though the offline harnesses exist; CONTENT.1–3 need CI evidence pins | **yes** — CONTENT.12 continuity gap (3896) and CONTENT.10 behavioural binding (3897) |
| M0 | `scripts/check-m0-definition-set-gate.py --self-test` exit 1: `merqi_m0_registration.sh changed since it was pinned (297959ba4dd5 != 7e1083cd8534)` — PR #3449 changed the script and did not update the pin; `test_audit_m0.py` M0.1 red (M0.2/M0.3 read the locally installed design pack, which is the 2026-12-13 snapshot) | **yes** — refresh the M0 test pin (3905) |
| WEBSITE-PROSPECTS | gate self-test red locally: `the WEBSITE-PROSPECTS epic output id is not the published prospect-pipeline epic` — the local design pack is 2026-12-13 (`docs/design/data/manifest.json`), the gate pins epic `01a2759c`; the CI pin installs the snapshot at the PR base | **none proven** — the failure is a stale local-pack artefact, not a repo defect; no slice claimed |

## WPs started this session (3)

| Anchor | wp8 | Branch | Claim | First slice |
|---:|---|---|---|---|
| 3905 | d52d9537 | `issue/3905-m0-wp0-contract-baseline` | `f0f99bf054` | `docs/evidence/rework/M0/test-pins.json` refreshed to the current `merqi_m0_registration.sh` sha256 → M0.1 gate self-test exit 0 |
| 3896 | 95abe964 | `issue/3896-content-wp0-contract-baseline` | `1fd104a209` | `seed/programme-definition.json` tranche-15 exit text names CONTENT → `check-content-plan.py --continuity` exit 0, `test_content_plan.py` 9/9 |
| 3897 | ca41a0f6 | `issue/3897-content-wp1-video-render-deferred` | `501bbd2f21` | `acceptance/programme/CONTENT.toml` CONTENT.10 bound to `bash scripts/ci/tests/content_wp4.sh contentwp4.10` (behavioural, not paperwork) → `verify-project.py` CONTENT.10 PASS |

Transitional `issue/<anchor>-<slug>` branches: `wp/**` is not accepted yet (PRs #4166, #4191,
#4199 open). Each lane is handed off with `<!-- handoff -->` rather than a PR: the WP is larger
than this session's slice, and the classic `pr-contract` reads the anchor body (no `@verify`
tags — the four artefacts live on the PR body per ADR 0043) and would refuse a PR that closes
an anchor until the work-package PR contract lands.

## Next session should pick

1. **CONTENT WP1/WP2 (3897 / 3898)** — continue the acceptance-manifest repair: bind CONTENT.4–13
   to the existing offline behavioural harnesses (`content_wp2.sh`, `content_wp3.sh`,
   `content_wp4.sh`, `content_wp5.sh`), then record CI evidence pins for CONTENT.1–3 from the
   PR's CI run (`verify-project.py --ci-evidence-pin CONTENT --check-id CONTENT.N --filter ...`).
2. **M0 WP1/WP2 (3906 / 3907)** — after 3905's pin fix: verify the M0 receipt at the pinned
   snapshot and the M0.2/M0.3 audit with the pinned design pack (not the stale local one).
3. **WEBSITE-PROSPECTS (4142 / 4143)** — re-run the gate with the pinned design pack; claim only
   if a real gap remains.
4. CODING-DRILL (3855 / 3894 / 3895) — blocked on A4 recording the accepted scope baseline
   (`scope_coverage`); not a session-side slice.
