---
document: merqi/M2-dependency-decisions
version: 1
status: draft
project: M2
category: architecture-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M2 — dependency decisions and the input-only posture

## 1. The posture

D4 (owner, 2026-12-04): the four source repositories — sales, marketing, growth and the CRM
(Twenty) — are **read-only inputs**. Conveyor takes no runtime dependency on any of them: no call,
no schema, no deployment, no credential. The w2v repositories are read-only inputs for the same
reason. The migration source is their measured behaviour, recorded by M1, and the destination is
the conveyor fabric.

The M1 first unit audited the content/production slice only; the sales, marketing, growth and CRM
surfaces are later M1 units, so no claim about their coverage is made here.

## 2. The runtime dependencies this design does take

| Dependency | Kind | Why it is not a violation |
|---|---|---|
| PostgreSQL (the estate primary) | runtime store | conveyor's own store; the programme's data architecture |
| Redis | job/lease substrate | the existing worker; no second scheduler |
| the model hosts (`tts`, `asr`, `image_gen`, `vlm`, `ocr`, `video_gen`, `inference`) | external HTTP, **tenant BYO** | ADR 0007: the model servers stay outside the repository; the tenant registers its own destination and token |
| the licences service | mint and read | the existing platform service; the M5T mint chain |
| the strata knowledge packs | retrieval | `knowledge.query`; the conveyor owns the binding, strata the retrieval |

None of these is a sales, marketing, growth or Twenty dependency.

## 3. Reopen conditions

A dependency on an input repository reopens only with:

1. a measured M1 case naming the surface, the measured use and the cost of not carrying it; and
2. a recorded owner decision (never a session's recommendation) that names the reopened surface
   and its retirement path.

A reopen that lands without both is a defect the design gate refuses. The same rule applies to the
w2v repositories: a runtime call to one is a reopen, not an implementation detail.

## 4. The decision for this delivery

- No runtime dependency on sales, marketing, growth or Twenty is introduced by the content
  capability.
- The w2v stack is read-only input; its functions convert to conveyor actions, procedures and
  knowledge (D2), and its services are not carried.
- The video provider is the tenant's own external endpoint; no local video service is built
  (owner decision 2026-12-10).
- The six predecessor microservices are processes/procedures in conveyor, not dependencies.
