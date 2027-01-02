#!/usr/bin/env python3
"""Assign the remaining open unit issues to A3 work packages by content (part 2, 2026-12-27).

WHY THIS FILE EXISTS
--------------------
The A3 remediation plan (`docs/plans/architecture/a3-remediation-plan.json`) carries 294 work
packages across 80 projects, 289 of them anchored by an open `work-package` issue.  The part-1
pass (`scripts/ci/issue_wp_assignment.py`) assigned 9 in-flight issues to T0's RQ-01 work package
and reported 17 ambiguous.  This part covers the remaining 117 open `unit` issues that carry no
`wp:<uuid>` label.

The decision table below is a human content review of each issue's title, goal, parts and
references against the A3 work packages — the WP title, its requirement definition
(`docs/conveyor-strategy-architecture-2026-12-19/01-prior/02-strategy-motivation-analysis.md`
§3.6/§3.7), its project and its tranche.

Confidence rule
---------------
- `assigned`: the WP's requirement definition covers the issue's core deliverable, the WP's
  project is the issue's project (resolved from its project-key label, or — where the issue
  carries no project label — the content names one project unambiguously), and no other A3 WP is
  an equally good fit.  Only these are applied.
- `ambiguous`: the match is weak or indirect, several WPs could fit, or the issue's project
  label conflicts with its content (the pre-A3 label names a different project than the A3
  re-baseline assigns the content).  Left untouched and reported with candidates.
- `not_a_wp`: the issue is a programme-level record, a closure carrier / closure follow-up
  evidence unit, a record refresh or a superseded scope record — not an A3 work package.
  Left untouched.

What `--apply` does (idempotent; a second run plans zero changes)
-----------------------------------------------------------------
For each `assigned` issue:
- add the `wp:<uuid>` label;
- add the WP's project-key label when the issue does not carry it;
- link the issue as a native sub-issue of the WP's OPEN anchor issue
  (`POST repos/<owner>/<repo>/issues/<anchor>/sub_issues {sub_issue_id: <database id>}`),
  skipped when the anchor already lists it.
- GitHub allows one native parent only: an issue already nested under a different parent (a
  tranche rollup) is NOT detached here — the action is recorded as `skipped:parent_conflict:<n>`
  and the owner decides the reparent (board G6 still requires a rollup parent).

It never writes issue bodies, never closes an issue, never retitles and never removes a label.

CLI:
    issue_wp_assignment_part2.py [--report PATH] [--apply] [--verify]
Exit codes: 0 report/dry-run/apply/verify clean; 1 apply or verify failure; 2 bad input.
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path
from typing import Any

SCHEMA = "issue-wp-assignment/v1"
REPO = "nonagenticai/conveyor"
DEFAULT_PLAN = "docs/plans/architecture/a3-remediation-plan.json"
DEFAULT_REPORT = "docs/evidence/lineage/issue-wp-assignment-2026-12-27-part2.json"
WP_LABEL_PREFIX = "wp:"

# ---- the 117 remaining open unit issues: content decisions (2026-12-27, part 2) ------------
#
# Each entry: (classification, chosen wp8, candidate wp8 list, content project, reason)
#   classification: "assigned" | "ambiguous" | "not_a_wp"

D = {
    # --- assigned (confident content match) ---
    656: ("assigned", "9beb3beb", [], "S21",
          "the L1 laya gate is the decision ladder's laya stage: the ladder builds the case, the "
          "engine performs the call, and ladder.evaluate records a decision only from that recorded "
          "exchange — RQ-05 decision ladder enforcement (Rule→laya→generation→human)."),
    2042: ("assigned", "02aa2910", [], "S18",
           "raising the capability turn ceiling 20→32 is a configuration change adopted against a "
           "pre-registered 15-case probe and threshold (keep iff resolved ≥7 and withheld ≤10) — "
           "RQ-09 measured configuration change."),
    2166: ("assigned", "3915f934", [], "T10",
           "the four benefit-gate tests (LIFE.1–LIFE.4: realized needs a measured baseline; typed "
           "baseline/post values; typed owner and approved tranche baseline; PMP closure reads "
           "every baseline) are RQ-03 benefit profile six field groups."),
    2484: ("assigned", "b63c5e37", [], "M5T",
           "analyse.vision/analyse.ocr consume the tenant's registered vlm/ocr endpoints and refuse "
           "with a typed unconfigured naming the missing service when no destination exists, no "
           "request leaving the process — RQ-07 fail closed on missing configuration."),
    3023: ("assigned", "9ad92de0", [], "S16",
           "inference-router ledger and cost events carry the four requested model identifiers and "
           "tenant/app/licence attribution — RQ-08 every model call ledgered and budgeted. The "
           "issue carries no project label; S16 (Inference ledger and prompt audit) is the content "
           "project, so the S16 label is added."),
    3326: ("assigned", "4b209b08", [], "T11",
           "the deploy-gate approval policy and the repository development gate set are tenant "
           "policy data (the issue's own feature line: 'the deploy-gate approval policy is tenant "
           "policy data'; D77 self-approval waiver) — RQ-10 tenant policy rows over code. Caveat: "
           "the content also touches T6 dual control on gates (937ce3a3); the issue's project "
           "label is T11, whose RQ-10 WP this is."),
    4146: ("assigned", "9c5ba6b7", [], "T0",
           "lands the five work-package PR lineage branches (#3848–#3852, ADR 0043) in one batch — "
           "the same work-package delivery-item standard WP those five branches were assigned to."),

    # --- not a work package: programme-level records, closure carriers, record refreshes ---
    2094: ("not_a_wp", None, [], None,
           "release receipts and live proofs recorded at the deployed revision — closure evidence "
           "record, not a work package deliverable."),
    2497: ("not_a_wp", None, [], None,
           "RECORD-CLAIMS chunk — project receipts, residual claims, records and screens; a record "
           "refresh, not a work package."),
    2509: ("not_a_wp", None, [], None,
           "re-seed the closure carrier ledger from the served pack — record refresh."),
    2549: ("not_a_wp", None, [], None,
           "restore the 2,180-output claim set in docs/evidence/claims.json — record refresh."),
    2554: ("not_a_wp", None, [], None,
           "re-record the claims ledger screen rows to screens.json — record refresh."),
    2596: ("not_a_wp", None, [], None,
           "the 213 residual action claims close against named owners — claims record."),
    2682: ("not_a_wp", None, [], None,
           "re-seed the claims and closure ledgers for the T17/T19F closure reviews — record refresh."),
    2722: ("not_a_wp", None, [], None,
           "seed the SPEC_V2 D80–D86 spec-dNN register rows — programme register record."),
    2827: ("not_a_wp", None, [], None,
           "re-record the claims ledger to the 2026-12-15 published outputs index — record refresh."),
    2997: ("not_a_wp", None, [], None,
           "closure carrier: keeps residual non-PROVEN claim rows owned by an open unit."),
    3064: ("not_a_wp", None, [], None,
           "closure carrier: T10 governance gates own the five P1 findings v1-p83-1..5."),
    3065: ("not_a_wp", None, [], None,
           "closure carrier: T2 decision ladder owns the two P1 findings v1-t2-3 and v1-t2-6."),
    3066: ("not_a_wp", None, [], None,
           "closure carrier: T4 systemic and kata owns the three P1 findings v1-p6-2, v1-p6-4, v1-p6-5."),
    3067: ("not_a_wp", None, [], None,
           "closure carrier: T9 board and contracts owns the four P1 findings v1-p81-4/5, v1-w2a-3/4."),
    3068: ("not_a_wp", None, [], None,
           "closure carrier: S07 artefact standard owns the two P1 findings."),
    3069: ("not_a_wp", None, [], None,
           "closure carrier: remaining open closure-review items catch-all owner unit."),
    3158: ("not_a_wp", None, [], None,
           "superseded scope record — delivered by #3146 (PU1.5); retained as the superseded record."),
    3350: ("not_a_wp", None, [], None,
           "record refresh: publish a fresh design-pack-data snapshot and rebuild claims, study and "
           "progress records."),
    3364: ("not_a_wp", None, [], None,
           "closure follow-up evidence record for closed #916 (walk job, deployed suite, shell bytes)."),
    3366: ("not_a_wp", None, [], None,
           "closure follow-up evidence record for closed #972 (fresh arm's five cases at 1200 s)."),
    3367: ("not_a_wp", None, [], None,
           "closure follow-up evidence record for closed #1213 (governance-log fixpoint)."),
    3368: ("not_a_wp", None, [], None,
           "closure follow-up evidence record for closed #1215 (design-pack adoption window)."),
    3371: ("not_a_wp", None, [], None,
           "closure follow-up evidence record for closed #2505 (gate-affected.sh exit 0 at head)."),
    3424: ("not_a_wp", None, [], None,
           "closure evidence package A — six closure-evidence gaps delivered on one lane."),
    3425: ("not_a_wp", None, [], None,
           "closure evidence package B — six closure-evidence gaps delivered on one lane."),
    3831: ("not_a_wp", None, [], None,
           "wave-2 behavioural acceptance truth record (scenario-run receipts, claims ledger PROVEN) "
           "— acceptance evidence record."),
    3840: ("not_a_wp", None, [], None,
           "record refresh: land the post-reset U2 ledgers, receipts, snapshot records and seed."),
    4148: ("not_a_wp", None, [], None,
           "programme-level record: re-baseline the frozen seed and programme definition to the A3 "
           "plan (seed/programme.json, seed/programme-definition.json)."),
    4157: ("not_a_wp", None, [], None,
           "programme-level record: record the 27 owner decisions of 2026-12-27 in the A1/A4/A3 "
           "records and apply their structural consequences to the A3 plan, trace matrix and "
           "capability model (Package #4148)."),
    4160: ("not_a_wp", None, [], None,
           "programme-level record: record the 27 owner decision answers (2026-12-27) in the A4 "
           "owner decision request answer table and the acceptance dossier."),

    # --- ambiguous: weak match, several WPs, or project-label/content conflict ---
    911: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
          "CI code-gate sharding (ci-public.yml nextest partition by matrix size) — none of T0's "
          "requirements (RQ-01/05/11) covers CI speed or sharding."),
    915: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
          "CI image-build compile caching — no T0 requirement covers CI build performance."),
    916: ("ambiguous", None, ["03e5cd8e", "e4b782b2", "9a6b68c4", "4db643db"], "GEMBA-WALK",
          "walk client memory retention (apps/walk soak) — no GEMBA-WALK requirement covers client "
          "memory/perf."),
    1163: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
           "acceptance manifest/workflow (acceptance/native.toml, acceptance.yml, study-freshness) "
           "— no T0 requirement WP covers the acceptance harness (part 1 decision carried forward)."),
    1923: ("ambiguous", None, ["03e5cd8e", "e4b782b2", "9a6b68c4", "4db643db"], "GEMBA-WALK",
           "walk executed evidence/coverage chunk (media.run_gherkin evidence, coverage instrument, "
           "walk-live record) — only a thematic match to RQ-01 delivery-item standard."),
    1924: ("ambiguous", None, ["03e5cd8e", "e4b782b2", "9a6b68c4", "4db643db"], "GEMBA-WALK",
           "walk coverage instrument requires executed evidence and publishes the walk-live record "
           "— only a thematic match to RQ-01."),
    1991: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
           "migration 0157 plain-http destination fix — a schema migration bug, no T0 requirement."),
    2069: ("ambiguous", None, ["d82cf846", "b855385d", "02aa2910", "c1554c45"], "S18",
           "GOVERNANCE-S18 chunk — live katas-tenant iteration and closure record — no S18 "
           "requirement (RQ-08/09/10) covers the live iteration/closure record."),
    2120: ("ambiguous", None, ["78fa5512", "97a276a1"], "M5C",
           "web_design/web_design_v2 redesign→document design family — M5C's only requirement is "
           "CON-01 (video/render deferred), which does not cover the design family."),
    2125: ("ambiguous", None, ["9a034f8d", "88e3dd3b", "af5c6e07"], "T15",
           "S2 capture connector (prospect → CRM board, Helpdesk ticket, licence token) — no T15 "
           "requirement (CON-07/RQ-07) covers the capture connector."),
    2169: ("ambiguous", None, ["f3bca681", "e80aabe7", "3082b7a6", "d34d5c59"], "T13",
           "toolkit catalogue, v1 ledger and census divergence measurement — no T13 requirement "
           "(CON-07/CON-08/RQ-07) covers the toolkit catalogue measurement."),
    2202: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
           "walk job installs Chromium on a Playwright-supported runner image — CI workflow fix, "
           "no T0 requirement."),
    2379: ("ambiguous", None, ["f3bca681", "e80aabe7", "3082b7a6", "d34d5c59"], "T13",
           "coding toolkit republish above v2 and fresh-agent repository provisioning — no T13 "
           "requirement covers toolkit publish/binding."),
    2410: ("ambiguous", None, ["f3bca681", "e80aabe7", "3082b7a6", "d34d5c59"], "T13",
           "coding create tool input carries the repo_read contract — no T13 requirement covers the "
           "coding broker schema."),
    2417: ("ambiguous", None, ["0b7a7a41", "f1f54e46", "89cc3318"], "M5A",
           "runs.* lineage, checkpoint editing and restart-plan preview — M5A's requirements "
           "(CON-01, RQ-08) do not cover run operability."),
    2440: ("ambiguous", None, ["9a034f8d", "88e3dd3b", "af5c6e07"], "T15",
           "tenant provisioning and Telegram approval flow — T15's requirements (CON-07, RQ-07) do "
           "not cover provisioning; CON-05 (provisioning outside conveyor) is another project."),
    2442: ("ambiguous", None, ["0b7a7a41", "f1f54e46", "89cc3318"], "M5A",
           "live YouTube proof (private upload, verify, retract) — CON-01 defers video/render; the "
           "issue is a publish-chain live proof, not the deferral."),
    2453: ("ambiguous", None, ["2dbabb19", "933d6b98", "3ba30e03"], "M3",
           "M3 first governed unit (lead card, sales procedure, gates) — spans the M3 capability; "
           "RQ-01 (delivery-item standard) and RQ-05 (decision ladder/gate) are both plausible."),
    2505: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
           "docs hygiene: four slice plans inside prose caps and a stale approval.eval_id CCR note — "
           "no T0 requirement."),
    2546: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
           "CI shard compile partitioned by package (runner disk) — no T0 requirement."),
    2565: ("ambiguous", None, ["9a034f8d", "88e3dd3b", "af5c6e07"], "T15",
           "seed: a programme project may defer its ADM phase to install (BLOG-PROGRAMME) — a seed "
           "parser fix, no T15 requirement."),
    2575: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
           "merge queue: compile once, fan the test phase across shards (body is thin) — no T0 "
           "requirement."),
    2635: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
           "CI: split conveyor-actions across shards and stop the third full suite on push main — "
           "no T0 requirement."),
    2679: ("ambiguous", None, ["f3bca681", "e80aabe7", "3082b7a6", "d34d5c59"], "T13",
           "one work package completes end to end through six role agents (card_done gate chain, "
           "BDD-to-Lean evidence, GitHub gateway toolkit) — T13 carries no RQ-01 WP."),
    2715: ("ambiguous", None, ["f3bca681", "e80aabe7", "3082b7a6", "d34d5c59"], "T13",
           "coding round-3 mirror (workspace history, job files, github, command, language "
           "profiles) — no T13 requirement covers the coding action mirror."),
    2741: ("ambiguous", None, ["0b7a7a41", "f1f54e46", "89cc3318"], "M5A",
           "produce demo-film package manifest, artifact verification and export — CON-01/RQ-08 do "
           "not cover the film package."),
    2742: ("ambiguous", None, ["0b7a7a41", "f1f54e46", "89cc3318"], "M5A",
           "deck theme tokens, .thmx/.potx export and persisted render — no M5A requirement covers "
           "deck rendering."),
    2743: ("ambiguous", None, ["1d49e862", "ea1d18f7"], "M5B",
           "live-app CSS design tokens become a reusable theme profile — M5B's only requirement is "
           "RQ-01 (delivery-item standard), which does not cover token extraction."),
    2744: ("ambiguous", None, ["0b7a7a41", "f1f54e46", "89cc3318"], "M5A",
           "media crop/split/downscale a stored screenshot — no M5A requirement covers media "
           "image operations."),
    2770: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
           "webscraper POST /api/search provider chain from deployed egress — no T0 requirement."),
    2796: ("ambiguous", None, ["5d30feda", "071a819b", "f9a34bf9", "2a825628", "7abb09de", "4e755218", "e2fc05bb"], "C2",
           "C2-DATA chunk — data governance domain (governance rows, lineage, master entities, C2 "
           "registration, Data governance destination) spans several C2 requirements; no single WP "
           "covers it (RQ-10 tenant policy rows is only the closest)."),
    2828: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
           "web: reconcile plan workspace tabs after #2794/#2699 (merge-conflict compile fix) — no "
           "T0 requirement covers the plan screen."),
    2917: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
           "CI: validate a merge-queue group once (ruleset reconcile, superseded-generation sweep) — "
           "no T0 requirement."),
    2943: ("ambiguous", None, ["9a034f8d", "88e3dd3b", "af5c6e07"], "T15",
           "content WP2 — figures, deterministic checks and shared multimedia assets — T15's "
           "requirements (CON-07, RQ-07) do not cover content production."),
    2944: ("ambiguous", None, ["9a034f8d", "88e3dd3b", "af5c6e07"], "T15",
           "content WP4 — delivery adapters and governance (website, delivery lane, newsletter, "
           "video hand-off) — no T15 requirement covers content delivery."),
    2945: ("ambiguous", None, ["9a034f8d", "88e3dd3b", "af5c6e07"], "T15",
           "content WP5 — orchestration, roles, UI and end-to-end proof — no T15 requirement."),
    2958: ("ambiguous", None, ["0b7a7a41", "f1f54e46", "89cc3318"], "M5A",
           "media: raise the walkthrough recording ceiling from 120 s to 600 s — no M5A requirement "
           "covers recording limits."),
    2959: ("ambiguous", None, ["0b7a7a41", "f1f54e46", "89cc3318"], "M5A",
           "media: master media.mux_video narration to -14 LUFS — no M5A requirement covers audio "
           "mastering."),
    2960: ("ambiguous", None, ["0b7a7a41", "f1f54e46", "89cc3318"], "M5A",
           "media: virtual-time page recordings honour bypass_csp and hide_css — no M5A requirement."),
    2983: ("ambiguous", None, ["761bb5ff", "df0cf166", "d29d956a", "2c666bcb", "70a2f4a9", "8acf19b7", "677b4c60", "90515a30", "a290efcb", "d283d640"], "T9",
           "governance & compliance domain, lifecycles, dashboards, web screen and studio "
           "publication — spans several T9 requirements; no single T9 WP covers the compliance "
           "domain (RQ-02 typed ADM artefacts is only the closest)."),
    2987: ("ambiguous", None, ["9a034f8d", "88e3dd3b", "af5c6e07"], "T15",
           "signup intake, Telegram approval decision and approval-driven provisioning (#2441 "
           "P3–P4) — no T15 requirement covers signup/provisioning (dual control RQ-06 is T10/T3)."),
    3031: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
           "coding: mirror the coding analyze duplication v4 request contract — no T0 requirement."),
    3047: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
           "Laya shadow classifier dedupe/sampling/metrics in the inference router — the shadow "
           "classifier is not the decision ladder; no T0 requirement."),
    3050: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], None,
           "coding duplication dispatch, artifacts action and code_duplication_analysis process — "
           "no project label and no A3 requirement covers the coding duplication surface."),
    3161: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572", "2c666bcb"], "ARCH-PRINCIPLES",
           "arch P-U3 derivation/realization refresh, phase-gate refusal and evidence truth — the "
           "content is ARCH-PRINCIPLES (RQ-04/RQ-02) but the issue label is T4 (Kanban coach), "
           "which carries RQ-08/09/10."),
    3162: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "arch C-U7 strategy-architect skill, viewpoints and allowlist tests — architecture "
           "buildout content, label T4 (Kanban coach) conflicts."),
    3164: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572", "2c666bcb"], "ARCH-PRINCIPLES",
           "arch C-U6 bind published model to campaigns, benefits and strategy sets — spans RQ-02 "
           "phase advance and RQ-04 trace links; label T4 conflicts."),
    3165: ("ambiguous", None, ["1fcb32cc", "63a132a2", "8a16e632", "37b2c638"], "T4",
           "arch DU4 contract migration drops business_capability and regenerates the data "
           "catalogue — no T4 requirement (RQ-08/09/10) covers the schema cleanup."),
    3182: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "re-author the PF-1 v5 principles output page as a document successor — principles "
           "content (ARCH-PRINCIPLES), label T17 conflicts."),
    3183: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "seed the PF-1 v5 decision D100 into the live decision register — governed-asset "
           "record (ARCH-PRINCIPLES RQ-04), label T17 conflicts."),
    3186: ("ambiguous", None, ["3915f934", "7834e964"], "T10",
           "measure the unmeasured benefit baselines BL-01…BL-05 — RQ-03 benefit profile six field "
           "groups content, but the issue label is T17 (Tenant asset authoring, reqs CON-01/RQ-08) "
           "which carries no RQ-03; T10 and T11 both have an RQ-03 WP."),
    3299: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — principles/citation "
           "truth (ARCH-PRINCIPLES) content, label T17 conflicts."),
    3300: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3301: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3302: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3303: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3304: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3305: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3306: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3307: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3308: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3309: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3310: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3311: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3312: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3313: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3314: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3315: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3316: ("ambiguous", None, ["71698e8a", "3c1bb130", "1676f572"], "ARCH-PRINCIPLES",
           "compliance review refactor to AP-01…AP-33 principle citations — label T17 conflicts."),
    3327: ("ambiguous", None, ["2d93498a", "defdde1b", "97c1d609", "ff02d44c", "efaf4e29"], "T20",
           "resolve a development role by name and refuse an unstaffed role with a named "
           "missing-role error — no T20 requirement (RQ-02/04/05/06) covers role resolution."),
    3338: ("ambiguous", None, ["2c666bcb", "cfdd6ef2", "0d672fb8", "df598c32", "defdde1b"], "T9",
           "arch: phase_progress must mark model-bound stale mandatory artefacts not-evidenced "
           "like phases_advance — RQ-02 typed ADM artefacts and phase gates content, but the "
           "issue label is T17 (Tenant asset authoring) which carries no RQ-02."),
    3339: ("ambiguous", None, ["d283d640", "e2fc05bb", "8a8c5df2", "52b200e0", "004a6bf0", "7594cc4f"], "T9",
           "arch: migration 0240 makes architecture_review_calendar.waiver_id a tenant-composite "
           "FK — RQ-14 tenant isolation structural content, but the label T17 carries no RQ-14 "
           "and several projects carry an RQ-14 WP."),
    3340: ("ambiguous", None, ["a290efcb", "89a96d91", "a22d5170", "a90275f4", "5a9177b6", "12725b2a", "9f854264", "2c0fe87a", "7803182c", "46545861", "83b7a976"], "T9",
           "arch: campaign.create validates anchor relations — RQ-13 campaign as MSP programme "
           "content, but the label T17 carries no RQ-13 and several projects carry an RQ-13 WP."),
    3766: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "S10",
           "surface: A2UI document caps and surface action freshness/context — content is S10 "
           "Copilot/AG-UI; T0's RQ-11 is only a thematic surface match (part 1 decision carried "
           "forward)."),
    3767: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "S10",
           "copilot AG-UI 1.0 conformance — content S10 Copilot/AG-UI; no S10 WP covers AG-UI "
           "serialization; T0 label conflicts (part 1 decision carried forward)."),
    3769: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T2/S13",
           "process inspection judge via tenant inference-router with Laya fallback — the laya "
           "judge is the decision-ladder stage (T2 RQ-05, S13 RQ-05); several RQ-05 WPs fit and "
           "the T0 label conflicts (part 1 decision carried forward)."),
    3770: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T1",
           "portfolio recommendations truthfulness — T1 Plan spine content; no T1 requirement WP "
           "covers portfolio recommendations (part 1 decision carried forward)."),
    3771: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T17/S09",
           "authoring.promote_source queued audio/video → documents.ingest — media promotion; no "
           "WP covers it and CON-01 is about video/render being deferred (part 1 decision carried "
           "forward)."),
    3772: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T13/T15",
           "tenant_services.slot_sync_list/replay for slot_sync_outbox — no WP covers operator "
           "replay; RQ-07 fail-closed is only a loose fit (part 1 decision carried forward)."),
    3843: ("ambiguous", None, ["14dd8deb", "e2bf70f1", "f1c8094c", "15a7ec2d"], "BLOG-PROGRAMME",
           "B-023 external citation classifier (blog.check / claim_map review pipeline) — no "
           "BLOG-PROGRAMME requirement WP covers the blog review pipeline (part 1 decision "
           "carried forward)."),
    3844: ("ambiguous", None, ["14dd8deb", "e2bf70f1", "f1c8094c", "15a7ec2d"], "BLOG-PROGRAMME",
           "B-023 review fixer prompt / citation beat routing / word-band guard — no "
           "BLOG-PROGRAMME requirement WP covers the blog review pipeline (part 1 decision "
           "carried forward)."),
    4149: ("ambiguous", None, ["1d8b9fcb", "9c5ba6b7", "a0d47bc5", "5f68c2a1"], "T0",
           "ci: fetch-issues.sh truncates the issue registry at 2,000 issues — registry refresh "
           "tooling; no T0 requirement."),
}

MILESTONE_FIXES: dict[int, str] = {}


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def _gh(args: list[str], check: bool = True) -> str:
    env = dict(os.environ)
    env["GH_SHIM"] = "off"
    proc = subprocess.run(["gh", *args], capture_output=True, text=True, env=env)
    if check and proc.returncode != 0:
        raise RuntimeError(f"gh {' '.join(args)} failed: {proc.stderr.strip()}")
    return proc.stdout


def gh_json(args: list[str]) -> Any:
    return json.loads(_gh(args))


def build_index(plan: dict[str, Any]) -> dict[str, Any]:
    projects = {p["key"]: p for p in plan["projects"]}
    wps = {n["id"]: n for n in plan["wbs_nodes"] if n.get("kind") == "work_package"}
    decided = {short for _, chosen, candidates, *_ in D.values() for short in (chosen, *candidates)}
    by8: dict[str, str] = {}
    for wid in wps:
        # The decisions above name a work package by wp8; one that two share decides nothing.
        if wid[:8] in decided and wid[:8] in by8:
            raise SystemExit(f"{wid[:8]} is the start of both {by8[wid[:8]]} and {wid}")
        by8[wid[:8]] = wid
    return {"projects": projects, "wps": wps, "by8": by8}


def wp_view(wp_id: str, index: dict[str, Any]) -> dict[str, Any]:
    node = index["wps"][wp_id]
    return {
        "wp_id": wp_id,
        "wp8": wp_id[:8],
        "project": node["project_key"],
        "title": node["title"],
        "requirements": node.get("requirements", []),
        "outputs": node.get("outputs", []),
    }


def fetch_issue(number: int) -> dict[str, Any]:
    return gh_json([
        "api", f"repos/{REPO}/issues/{number}",
        "--jq", "{id,number,title,state,labels:[.labels[].name],milestone:(.milestone.title // null)}",
    ])


def find_anchor(wp_id: str) -> int | None:
    out = gh_json([
        "issue", "list", "--repo", REPO, "--label", f"{WP_LABEL_PREFIX}{wp_id}",
        "--state", "all", "--limit", "20",
        "--json", "number,state,labels",
    ])
    anchors = [
        i for i in out
        if i.get("state") == "OPEN"
        and any(l.get("name") == "work-package" for l in i.get("labels", []))
    ]
    if len(anchors) == 1:
        return int(anchors[0]["number"])
    return None


def anchor_sub_issues(anchor: int) -> list[int]:
    out = gh_json(["api", f"repos/{REPO}/issues/{anchor}/sub_issues", "--paginate"])
    return [int(i["number"]) for i in out]


def issue_parent(number: int) -> dict[str, Any] | None:
    """The issue's current native parent (REST `.parent` is empty for sub-issues; use GraphQL)."""
    owner, name = REPO.split("/", 1)
    query = (
        "{repository(owner:\"%s\",name:\"%s\"){issue(number:%d){parent{number title}}}}"
        % (owner, name, number)
    )
    out = gh_json(["api", "graphql", "-f", f"query={query}"])
    parent = (out.get("data", {}).get("repository", {}).get("issue") or {}).get("parent")
    if not parent:
        return None
    return {"number": int(parent["number"]), "title": str(parent.get("title") or "")}


def build_report(plan_path: Path, issues_path: Path | None) -> dict[str, Any]:
    plan = json.loads(plan_path.read_text(encoding="utf-8"))
    index = build_index(plan)

    if issues_path and issues_path.exists():
        numbers = [int(n) for n in json.loads(issues_path.read_text(encoding="utf-8"))]
    else:
        numbers = sorted(D)

    issues: list[dict[str, Any]] = []
    for number in numbers:
        if number not in D:
            raise SystemExit(f"no content decision recorded for #{number}")
        cls, chosen8, cand8, content_project, reason = D[number]
        live = fetch_issue(number)
        chosen = index["by8"].get(chosen8) if chosen8 else None
        anchor = find_anchor(chosen) if chosen else None
        issues.append({
            "issue": number,
            "title": live["title"],
            "state": live["state"],
            "labels": live["labels"],
            "milestone": live["milestone"],
            "classification": cls,
            "chosen_wp": wp_view(chosen, index) if chosen else None,
            "anchor_issue": anchor,
            "parent_issue": issue_parent(number) if cls == "assigned" else None,
            "candidates": [wp_view(index["by8"][c], index) for c in cand8],
            "content_project": content_project,
            "reason": reason,
        })

    assigned = [i for i in issues if i["classification"] == "assigned"]
    ambiguous = [i for i in issues if i["classification"] == "ambiguous"]
    not_a_wp = [i for i in issues if i["classification"] == "not_a_wp"]

    report: dict[str, Any] = {
        "schema": SCHEMA,
        "generated_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "repo": REPO,
        "part": 2,
        "inputs": {"plan": {"path": str(plan_path), "sha256": sha256_file(plan_path)}},
        "method": (
            "content review: each remaining open unit issue (title, goal, parts, references) against "
            "the A3 remediation plan's work packages (title, requirement definition, project, tranche). "
            "assigned = the WP requirement covers the issue's core deliverable and the WP project is "
            "the issue's project (or the content names it unambiguously) with no equally good fit; "
            "ambiguous = weak match, several plausible WPs, or project-label/content conflict; "
            "not_a_wp = programme record, closure carrier, closure follow-up evidence, record "
            "refresh or superseded record. Only assigned issues are applied (wp label + project "
            "label if missing + native sub-issue link under the WP anchor)."
        ),
        "summary": {
            "issues_total": len(issues),
            "assigned": len(assigned),
            "ambiguous": len(ambiguous),
            "not_a_wp": len(not_a_wp),
            "assignments": [
                {"issue": i["issue"], "wp_id": i["chosen_wp"]["wp_id"], "wp8": i["chosen_wp"]["wp8"],
                 "project": i["chosen_wp"]["project"], "anchor_issue": i["anchor_issue"]}
                for i in assigned
            ],
            "not_a_wp_issues": [i["issue"] for i in not_a_wp],
            "ambiguous_issues": [i["issue"] for i in ambiguous],
        },
        "issues": issues,
    }
    return report


def apply(report: dict[str, Any]) -> dict[str, Any]:
    results: list[dict[str, Any]] = []
    for item in report["issues"]:
        if item["classification"] != "assigned":
            continue
        number = int(item["issue"])
        wp = item["chosen_wp"]
        wp_id = wp["wp_id"]
        project = wp["project"]
        anchor = item["anchor_issue"]
        live = fetch_issue(number)
        labels = list(live["labels"])
        actions: list[str] = []

        add_labels: list[str] = []
        wp_label = f"{WP_LABEL_PREFIX}{wp_id}"
        if wp_label not in labels:
            add_labels.append(wp_label)
        if project not in labels:
            add_labels.append(project)
        if add_labels:
            _gh(["issue", "edit", str(number), "--repo", REPO,
                 *sum((["--add-label", l] for l in add_labels), [])])
            actions.append("add_labels:" + ",".join(add_labels))

        if anchor is None:
            actions.append("skipped:no_anchor")
        else:
            existing = anchor_sub_issues(anchor)
            if number in existing:
                actions.append(f"subissue_already:{anchor}")
            else:
                parent = issue_parent(number)
                if parent is not None and parent["number"] != anchor:
                    # GitHub allows one native parent only. A unit already nested under a
                    # tranche rollup is not detached here: the reparent decision belongs to the
                    # owner (board G6 requires a rollup parent).
                    actions.append(f"skipped:parent_conflict:{parent['number']}")
                else:
                    _gh(["api", "-X", "POST", f"repos/{REPO}/issues/{anchor}/sub_issues",
                         "-F", f"sub_issue_id={live['id']}"])
                    actions.append(f"link_subissue:{anchor}")

        results.append({"issue": number, "wp": wp_id[:8], "anchor": anchor, "actions": actions})
    return {"assignments": results}


def verify(report: dict[str, Any]) -> dict[str, Any]:
    checks: list[dict[str, Any]] = []
    ok = True
    for item in report["issues"]:
        if item["classification"] != "assigned":
            continue
        number = int(item["issue"])
        wp_id = item["chosen_wp"]["wp_id"]
        anchor = item["anchor_issue"]
        live = fetch_issue(number)
        labels = live["labels"]
        has_wp = f"{WP_LABEL_PREFIX}{wp_id}" in labels
        has_project = item["chosen_wp"]["project"] in labels
        subs = anchor_sub_issues(anchor) if anchor else []
        linked = number in subs
        parent = None if linked else issue_parent(number)
        parent_conflict = parent is not None and parent["number"] != anchor
        good = has_wp and has_project and (linked or parent_conflict)
        ok = ok and good
        checks.append({
            "issue": number, "wp_label": has_wp, "project_label": has_project,
            "subissue_of": anchor, "linked": linked,
            "parent_issue": parent["number"] if parent else None,
            "parent_conflict": parent_conflict, "ok": good,
        })
    return {"ok": ok, "issues": checks}


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--plan", default=DEFAULT_PLAN)
    ap.add_argument("--issues", default="", help="optional JSON list of issue numbers to review")
    ap.add_argument("--report", default=DEFAULT_REPORT)
    ap.add_argument("--apply", action="store_true", help="apply the assigned issues")
    ap.add_argument("--verify", action="store_true", help="re-read GitHub and verify the applied state")
    args = ap.parse_args(argv)

    plan_path = Path(args.plan)
    if not plan_path.exists():
        print(f"plan not found: {plan_path}", file=sys.stderr)
        return 2
    issues_path = Path(args.issues) if args.issues else None

    report = build_report(plan_path, issues_path)
    if args.apply:
        report["applied"] = apply(report)
    if args.verify:
        report["verification"] = verify(report)

    Path(args.report).parent.mkdir(parents=True, exist_ok=True)
    Path(args.report).write_text(json.dumps(report, indent=1) + "\n", encoding="utf-8")

    print(f"issues={report['summary']['issues_total']} assigned={report['summary']['assigned']} "
          f"ambiguous={report['summary']['ambiguous']} not_a_wp={report['summary']['not_a_wp']} "
          f"report={args.report}")
    if args.verify:
        print(f"verify ok={report['verification']['ok']}")
        return 0 if report["verification"]["ok"] else 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
