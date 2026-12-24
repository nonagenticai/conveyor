---
document_id: "01a2757b-eb29-72d8-9bbd-85282344c8da"
version: 1
title: "T15 — Tool authoring and BYO"
project: "T15"
unit: "T15"
category: "project-brief"
published_at: "2026-12-14T17:02:12.440928+00:00"
---

# Project Brief — T15 Tool authoring and BYO (retrospective, 2026-11-28)

## Outcome

A tool generated from an OpenAPI spec or a BYO MCP server is published, called by a job, and bounded by its effect ceiling and the tenant approval policy. The record marks the outcome delivered and measured built; this retrospective restates it for the authored set the close gate reads.

## Boundary

In scope are toolkit import (draft toolkit and tool rows), remote-MCP discovery as a client, tenant-binding resolution in the broker and the promotion request, all as toolkit rows rather than new actions. Out of scope are executing tenant code, a caller-supplied URL at call time, the agent platform's MCP server as a dependency, any archived kag component, a second control plane and a second OpenAPI reader.

## Reuse sources

The authoring front door reuses crates/actions/src/ingest.rs for OpenAPI parsing and the breaking-change diff, crates/actions/src/mcp.rs and rmcp for the streamable-HTTP client, migrations/0050_approval_policies.sql for the publication gate, migrations/0013_documents.sql for the alias-only credential store, and governed_asset for the draft lifecycle. No second reader, registry or policy table is created.

## Inception units

The project's inception analysis is published as `01a1ee5f-51f8-7613-8d20-35d470d53ecc` and its architecture design as `01a1ee5f-5b42-70c5-9c35-86f977d14e85`, both at 2026-11-21. The brief itself is `01a1e008-4866-73b3-aff3-4b81913d1e23`; the inception gate is met and this pack does not re-open it.

## Dependencies

T15's declared dependencies are T13 (the tool aggregates and broker), T6 (the approval policy and service registration) and P0 (the programme definition). The record marks all three closed, so no open construction edge remains; the delivery unit #86 is closed by PR #666 at merge `a2ef9194eb2c`.

## Acceptance

The project gate reads: a tool generated from a spec is published and called by a job; publication approval defaults to a human and is tenant-configurable; a BYO MCP server is bound, narrowed and audited; a tenant cannot exceed its effect ceiling. The merged scenarios in `crates/actions/tests/tool_authoring.rs` and `byo_tools.rs` are the evidence, and the closure review records the decision.

## Capabilities

The project carries the development and design capabilities: the authoring surfaces a tenant or a job author uses to import, review and publish a toolkit, and the design surfaces the architect uses to shape the binding, ceiling and promotion rules. No other capability may grant a tool binding, and no capability bypasses the publication gate or the effect ceiling.

## Plan

The plan is `docs/SPEC_V2.md` §11.5–§11.6 and §12 row T15, delivered as issue #86 in tranche 12. There is no separate S## slice file. The delivery route is the GitHub-hosted preflight and the PR's CI, not the retired rbuild command; the retrospective record set is this pack's work.
