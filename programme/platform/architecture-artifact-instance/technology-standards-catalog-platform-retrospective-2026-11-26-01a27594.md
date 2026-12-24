---
document_id: "01a27594-941a-702c-9131-28f801abdc66"
version: 1
title: "Technology Standards Catalog — PLATFORM (retrospective, 2026-11-26)"
project: "PLATFORM"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:44:37.568580+00:00"
---

## Metadata

The standards are the platform's enforceable choices: Postgres 18 with psycopg v3, k3s with Flux as the only deployment path, the GitHub-hosted preflight as the only Rust verdict and Leptos on wasm for the web shell. Each names the gate that enforces it, so a standard without a gate is visible.

## Entries

The database standard is the programme's own: one service, one database, one user. The delivery standard is the cluster tree Flux watches; a hand change is drift. The CI standard is the owner's 2026-11-20 direction; a local compiling cargo is denied. The web standard is the toolchain the shell actually builds with, not the host's default.

## Links

The catalog's gates are the evidence a reader can run: the migration checks, the Flux reconciliation, the preflight run and the wasm check. A standard whose gate is not wired is a finding against the platform, which is the same rule the programme applies to every project.

## Document

The standards are deliberately few and versioned. A new standard enters with a gate and an owner; an old one leaves by decision. The catalog does not list tools the platform does not enforce, because an unenforced standard is a claim the record cannot keep.
