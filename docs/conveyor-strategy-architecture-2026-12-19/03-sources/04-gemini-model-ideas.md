# Source — Gemini-drafted ArchiMate model ideas for conveyor

> **CRITIQUED STIMULUS — not the model.** Uses kinds/relationships outside the repo profile (`constraint`, `restricts`, reversed realizations). The legal analysis is `01-prior/02` §2; the target model is `05-model/`.

Captured verbatim from the owner's message (2026-12-19). This is **proposal material only** — model
elements, relationships and mappings should be verified against the ArchiMate 3.2 metamodel and the
actual conveyor SPEC_V2 / code before being treated as fact.

## 1. Motivation layer (Mermaid flowchart)

```mermaid
flowchart TB
    %% Styling for ArchiMate Motivation Layer (Purple/Lavender)
    classDef stakeholder fill:#E6D8F5,stroke:#6A3D9A,stroke-width:2px,color:#111;
    classDef driver fill:#E6D8F5,stroke:#6A3D9A,stroke-dasharray: 5 5,stroke-width:1.5px,color:#111;
    classDef assessment fill:#F2EBF9,stroke:#6A3D9A,stroke-width:1.5px,color:#111;
    classDef goal fill:#D5B8F0,stroke:#542788,stroke-width:2px,color:#111;
    classDef outcome fill:#C59CE8,stroke:#542788,stroke-width:2px,color:#111;
    classDef principle fill:#DFC6F5,stroke:#542788,stroke-width:1.5px,color:#111;
    classDef requirement fill:#EBD9FA,stroke:#542788,stroke-width:1.5px,color:#111;

    subgraph Stakeholders
        S1["«Stakeholder»<br/>Platform Owner & Tenants<br/>(nonagentic, merqi.nl, raisemytickets, w2v, AHTAPol)"]:::stakeholder
        S2["«Stakeholder»<br/>Governance & Operational Seats<br/>(SRO, BCM, Architecture Board, On-Call)"]:::stakeholder
    end

    subgraph Drivers_Assessments["Drivers & Assessments"]
        D1["«Driver»<br/>End-to-End Autonomous<br/>Product & Org Execution"]:::driver
        D2["«Driver»<br/>Auditability, Quality &<br/>CMMI-5 Continuous Improvement"]:::driver
        A1["«Assessment»<br/>Field Gap: AI frameworks model<br/>chat, not governed orgs/gates<br/>& n8n matrix sprawl (348 flows)"]:::assessment
    end

    subgraph Goals_Outcomes["Goals & Outcomes"]
        G1["«Goal»<br/>Operate as a Self-Contained,<br/>Multi-Tenant AI Organisation"]:::goal
        G2["«Goal»<br/>Self-Develop & Self-Operate<br/>Under Own Governance Gates"]:::goal
        G3["«Goal»<br/>Automate Pull-Based Marketing,<br/>Sales & Multi-Media Content"]:::goal

        O1["«Outcome»<br/>Measurable Benefit Realization<br/>Against Frozen Baselines (MSP)"]:::outcome
        O2["«Outcome»<br/>Single Auditable Decision Ledger<br/>(Zero Shadow Stores)"]:::outcome
    end

    subgraph Principles_Requirements["Architectural Principles & Constraints"]
        P1["«Principle»<br/>P1/D33: One Record Per Fact;<br/>Conveyor Owns Whole Model"]:::principle
        P2["«Principle»<br/>P2/D30: Decision Ladder<br/>(Rule -> Laya -> Gen -> Human)"]:::principle
        P3["«Principle»<br/>P3/P4: Card + Action + Evidence;<br/>Executor Never Approves Own Work"]:::principle
        P4["«Principle»<br/>P5/D85: Measurement Before<br/>Adoption (Frozen Instruments)"]:::principle
        P5["«Principle»<br/>P11/D50: Tenant Configuration<br/>Over Hard-Coded Policy"]:::principle

        R1["«Requirement»<br/>BDD Story, Gherkin @verify,<br/>INVEST DoR & Evidence DoD (D69)"]:::requirement
        C1["«Constraint»<br/>Non-Goals: No Video Render (D84),<br/>No Agent Runtime Absorption (D81),<br/>No Shared Web Harness Ownership (D82)"]:::requirement
    end

    %% Relationships
    S1 -->|associated| D1
    S2 -->|associated| D2
    D1 -->|associated| A1
    D2 -->|associated| A1

    D1 -->|influences| G1
    D1 -->|influences| G3
    D2 -->|influences| G2

    G1 -->|realizes| O2
    G2 -->|realizes| O1
    G3 -->|realizes| O1

    P1 -->|influences| G1
    P2 -->|influences| G2
    P3 -->|influences| G2
    P4 -->|influences| G2
    P5 -->|influences| G1

    R1 -->|realizes| P3
    C1 -->|restricts| G1
    C1 -->|restricts| G3
```

## 2. Strategy layer (Mermaid flowchart LR)

```mermaid
flowchart LR
    %% Styling for ArchiMate Strategy Layer (Warm Beige/Amber)
    classDef resource fill:#F5E6C4,stroke:#B8860B,stroke-width:2px,color:#111;
    classDef capability fill:#F9E0A2,stroke:#B8860B,stroke-width:2px,color:#111;
    classDef valuestream fill:#F2D08A,stroke:#996515,stroke-width:2px,color:#111;
    classDef coa fill:#FCEBB6,stroke:#B8860B,stroke-dasharray: 4 4,stroke-width:1.5px,color:#111;
    classDef outcome fill:#C59CE8,stroke:#542788,stroke-width:2px,color:#111;

    subgraph Resources["Resources (Assets Owned/Controlled)"]
        RES1["«Resource»<br/>Organisational & Work Catalogue<br/>(Positions, Releases, RACI, Cards)"]:::resource
        RES2["«Resource»<br/>Procedural & Domain Knowledge<br/>(PDDL Procedures, Strata Packs, MinIO)"]:::resource
        RES3["«Resource»<br/>Inference & Decision Substrate<br/>(Laya System-1, Inference-Router, Evals)"]:::resource
        RES4["«Resource»<br/>Governed Tool Broker & Fleet<br/>(Coding, Media/w2v, K8s, BYO OpenAPI/MCP)"]:::resource
        RES5["«Resource»<br/>3 Interaction Surfaces<br/>(Leptos Web, Bevy Walk, /mcp)"]:::resource
    end

    subgraph Capabilities["Core Capabilities (§0.2 & §6)"]
        CAP1["«Capability»<br/>Organisational & Forum Governance<br/>(Line/Change Chains, RACI, Meetings)"]:::capability
        CAP2["«Capability»<br/>Programme, Architecture & PM<br/>(MSP Benefits, TOGAF ADM, SAFe PI)"]:::capability
        CAP3["«Capability»<br/>Self-Sustaining Software Delivery<br/>& Operations (Dev Projects, K8s Runbooks)"]:::capability
        CAP4["«Capability»<br/>Pull-Based Marketing, Sales<br/>& Multi-Media Authoring (Text/Still/Audio/Web)"]:::capability
        CAP5["«Capability»<br/>Flow Protection & CMMI-5 Loop<br/>(Kanban Coach, 6-Gets Kata, Telemetry)"]:::capability
    end

    subgraph CoursesOfAction["Courses of Action (Strategic Initiatives)"]
        COA1["«Course of Action»<br/>Implement T0-T3 + T13 Spine First<br/>(Org + Tool Broker Foundation)"]:::coa
        COA2["«Course of Action»<br/>Rewrite Legacy KAG & w2v Fleet<br/>in Rust Monorepo (D54/D58)"]:::coa
        COA3["«Course of Action»<br/>Enforce Closed Triage/Remedy Sets<br/>& Single-Card Recursion Guards (D31)"]:::coa
    end

    subgraph ValueStreams["Primary Value Streams (§0.1 & §9.4)"]
        VS1["«Value Stream»<br/>1. Concept-to-Realized-Benefit<br/>(Strategy -> ADM -> WBS -> Card -> Benefit)"]:::valuestream
        VS2["«Value Stream»<br/>2. Telemetry-to-Configuration Improvement<br/>(Alert -> Coach -> Kata -> Dev -> Eval -> Adopt)"]:::valuestream
        VS3["«Value Stream»<br/>3. Brief-to-Published-Campaign/Site<br/>(Intake -> Draft -> QC -> Gated Publish)"]:::valuestream
    end

    OUT["«Outcome»<br/>Realized Tenant & Self-Build Outcomes"]:::outcome

    %% Resource -> Capability (Assignment/Realization)
    RES1 -->|assigned to| CAP1
    RES1 -->|assigned to| CAP2
    RES2 -->|assigned to| CAP2
    RES2 -->|assigned to| CAP4
    RES3 -->|assigned to| CAP5
    RES4 -->|assigned to| CAP3
    RES4 -->|assigned to| CAP4
    RES5 -->|assigned to| CAP1

    %% Course of Action -> Capability / Value Stream
    COA1 -->|realizes| CAP1
    COA1 -->|realizes| CAP3
    COA2 -->|realizes| CAP4
    COA3 -->|realizes| CAP5

    %% Capability -> Value Stream (Serves)
    CAP1 -->|serves| VS1
    CAP2 -->|serves| VS1
    CAP3 -->|serves| VS1
    CAP5 -->|serves| VS2
    CAP3 -->|serves| VS2
    CAP4 -->|serves| VS3
    CAP1 -->|serves| VS3

    %% Value Stream -> Outcome
    VS1 -->|realizes| OUT
    VS2 -->|realizes| OUT
    VS3 -->|realizes| OUT
```

## 3. ArchiMate element & mapping reference table (as supplied)

| ArchiMate Layer | ArchiMate Element | SPEC V2 Mapping | Key Spec Reference |
|---|---|---|---|
| Motivation | Stakeholder | Tenant Owner, SRO, BCM, Architecture Board, On-Call Engineer, External Customer | §0.4, §4.7, §8.1, §8.3 |
| Motivation | Driver | Self-contained multi-agent execution; CMMI-5 measurement-driven improvement; zero shadow state | §0, §1.2, §2 |
| Motivation | Assessment | Existing agent frameworks lack org/gates; legacy n8n had 348 workflows & 35 uncovered error exits | §1.3, §1.4 |
| Motivation | Goal / Outcome | End-to-end outcome delivery; measurable post-transition benefit realization; single decision ledger | §0.1, §8.3, §13 |
| Motivation | Principle | P1 One record per fact; P2 Rule→Laya→Gen→Human; P4 Dual control; P5 Measure before adopt; P11 Config over code | §3, §15.1 (D28–D87) |
| Motivation | Requirement / Constraint | D69 BDD/Gherkin/INVEST/DoD standard; D81 Agent platform is MCP consumer only; D84 Video render deferred | §0.6, §5.8, §15.1 |
| Strategy | Resource | Position/Job Catalogue, PDDL Procedures, Laya System-1, Inference-Router, Tool Broker, MinIO, Strata RAG, 3 UI Surfaces | §0.3, §4, §7, §10.1, §11 |
| Strategy | Capability | Organisational Governance, Programme/ADM Management, Software Delivery & Ops, Content/Marketing Authoring, Coach/Kata Improvement | §0.2, §6, §8 |
| Strategy | Value Stream | 1) Strategy-to-Work-Package Outcome Chain; 2) Coach-to-Kata CMMI-5 Loop; 3) Tenant Asset & Campaign Publishing | §0.1, §5.7, §9.4 |
| Strategy | Course of Action | T0–T3 + T13 Spine-First Rollout; Rust Monorepo Rewrite (apps/media, legacy KAG); Earned Auto-Merge Policy | §9.1, §11.2, §12 |

### Notes supplied alongside the table (verbatim gist)

- **Business Capability vs. AI Capability (§8.2):** map `business_capability` to the ArchiMate Capability
  element; map conveyor's internal AI `capability` + `procedure` + `job_release` to Resource (or down in
  the Application/Business layer as Application Component / Business Process), matching SPEC V2 §8.2's
  strict distinction.
- **Value Stream Stages (§0.1):** Value Stream 1 can be decomposed into four nested ArchiMate Value
  Stream stages matching §0.1: Strategy (MSP) → Tactical Architecture (TOGAF ADM) → Operational Project
  (PMP/SAFe) → Work-Package Execution (Card/Run/Evidence).
