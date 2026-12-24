---
document_id: "01a27594-bd91-7766-a2cb-54ad02729d3d"
version: 1
title: "Candidate Solutions — PLATFORM (retrospective, 2026-11-26)"
project: "PLATFORM"
unit: ""
category: "candidate-solutions"
published_at: "2026-12-14T17:44:55.049593+00:00"
---

# Candidate Solutions — PLATFORM

## Candidates

Three candidates for the platform's CI and delivery shape: the GitHub-hosted preflight as the
only Rust verdict; the cluster's own ARC runners for the service workflows; and the one-registry,
Flux-only delivery path. Each candidate names the path it serves and the failure it prevents.

## Criteria

The criteria are the owner's directions and the measured lessons: no local Rust compilation, a
bounded CI budget, one failure model per shared path, and a verification a reader can run. A
candidate that cannot name its verification is not a candidate; it is a wish.

## Options rejected

A second CI node was rejected because it doubles the failure surface without addressing the queue,
whose cause was miniature pull requests rather than capacity. Keeping the local compilation was
rejected on the owner's direction and the measured 91 and 61 runs two tickets consumed. Doing
nothing was rejected because the programme's own tranches depend on the platform's paths.
