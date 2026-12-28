# DRAFT — Business-layer viewpoints (conveyor Phase B)

**Status:** DRAFT model, owner-decided 2026-12-19 (`P-BA-01…P-BA-08`; `../DECISION-REGISTER.md` §2a); mirrors `docs/architecture/conveyor-strategy/models/business_hld.archimate.json` (173 elements, 336 relationships, 5 views; Phase B model, not published, no content_hash). Mermaid node ids drop the hyphen (`BA-01` -> `ba01`); every label starts with its canonical ID. Relationship labels are the model kind; the model direction is `source -> target` (`realization` realizer -> realized; `serving` provider -> consumer; `assignment` holder -> held; `access` user -> object; `triggering` predecessor -> successor; `composition` whole -> part; `flow` sequence).

**Source:** `BUSINESS-ARCHITECTURE.md`; `00-decisions/02` §3, §3b, §4B; `SPEC V2 §0.1`, `§4.7`, `§8.1`, `§8.3`, `§10.3`; `prior §3.10`; `service-catalogue`; `capability-model`.

**Legend.** Business layer: actor, role, process, function, service, object. Strategy reference slice: capabilities C-01..C-24 (C-11 opened with M3 on 2026-12-27, C-23 Research, C-24 HR staffing), value streams VS-01..VS-03, stages ST-01..ST-14 (ST-14 served by C-11, not realized by an active process yet).

### **(a) Business capability map by the 7 canonical domains** (`00-decisions/02` §3, §3a; `capability-model.md` §2; 24 active; C-11 Sales, C-23 Research, C-24 HR staffing active).



```mermaid
flowchart LR
  subgraph deliveryoperationsDeliveryoperations["delivery_operations (Delivery & operations)"]
  c03["C-03 Project delivery"]
  c04["C-04 Work-package completion"]
  c09["C-09 Software delivery and operations"]
  end
  subgraph marketcontentMarketcontent["market_content (Market & content)"]
  c10["C-10 Marketing"]
  c11["C-11 Sales"]
  c12["C-12 Content production"]
  c13["C-13 Content analysis"]
  c14["C-14 Website review and redesign"]
  c15["C-15 Web presence"]
  end
  subgraph measurementdataMeasurementdata["measurement_data (Measurement & data)"]
  c07["C-07 Measurement and improvement"]
  c16["C-16 Knowledge and memory"]
  c22["C-22 Data architecture and ownership"]
  c23["C-23 Research"]
  end
  subgraph organisationgovernanceOrganisationgovernance["organisation_governance (Organisation & governance)"]
  c05["C-05 Decision forums"]
  c06["C-06 Accountability assignment (RACI)"]
  c24["C-24 HR staffing"]
  end
  subgraph platformtoolsPlatformtools["platform_tools (Platform & tools)"]
  c08["C-08 Tool governance"]
  c17["C-17 Agent integration"]
  end
  subgraph programmebenefitsProgrammebenefits["programme_benefits (Programme & benefits)"]
  c01["C-01 Portfolio and programme management"]
  c21["C-21 Benefits realisation management"]
  end
  subgraph strategyarchitectureStrategyarchitecture["strategy_architecture (Strategy & architecture)"]
  c02["C-02 Enterprise architecture design (ADM)"]
  c18["C-18 Strategy and motivation modelling"]
  c19["C-19 Architecture governance and compliance"]
  c20["C-20 Capability-based planning"]
  end
```

### **(b) Business service → capability realization** (`BUSINESS-ARCHITECTURE.md` §6; 24 active BS). Arrows are `service -[realization]-> capability`.



```mermaid
flowchart LR
  subgraph Businessservices["Business services"]
  bs01["BS-01 Portfolio and programme management"]
  bs02["BS-02 Enterprise architecture design (ADM)"]
  bs03["BS-03 Project delivery"]
  bs04["BS-04 Work-package completion"]
  bs05["BS-05 Decision forums"]
  bs06["BS-06 Accountability assignment (RACI)"]
  bs07["BS-07 Measurement and improvement"]
  bs08["BS-08 Tool governance"]
  bs09["BS-09 Software delivery and operations"]
  bs10["BS-10 Marketing"]
  bs11["BS-11 Sales"]
  bs12["BS-12 Content production"]
  bs13["BS-13 Content analysis"]
  bs14["BS-14 Website review and redesign"]
  bs15["BS-15 Web presence"]
  bs16["BS-16 Knowledge and memory"]
  bs17["BS-17 Agent integration"]
  bs18["BS-18 Strategy and motivation modelling"]
  bs19["BS-19 Architecture governance and compliance"]
  bs20["BS-20 Capability-based planning"]
  bs21["BS-21 Benefits realisation management"]
  bs22["BS-22 Data architecture and ownership"]
  bs23["BS-23 Research"]
  bs24["BS-24 HR staffing"]
  end
  subgraph Capabilities["Capabilities"]
  c01["C-01 Portfolio and programme management"]
  c02["C-02 Enterprise architecture design (ADM)"]
  c03["C-03 Project delivery"]
  c04["C-04 Work-package completion"]
  c05["C-05 Decision forums"]
  c06["C-06 Accountability assignment (RACI)"]
  c07["C-07 Measurement and improvement"]
  c08["C-08 Tool governance"]
  c09["C-09 Software delivery and operations"]
  c10["C-10 Marketing"]
  c11["C-11 Sales"]
  c12["C-12 Content production"]
  c13["C-13 Content analysis"]
  c14["C-14 Website review and redesign"]
  c15["C-15 Web presence"]
  c16["C-16 Knowledge and memory"]
  c17["C-17 Agent integration"]
  c18["C-18 Strategy and motivation modelling"]
  c19["C-19 Architecture governance and compliance"]
  c20["C-20 Capability-based planning"]
  c21["C-21 Benefits realisation management"]
  c22["C-22 Data architecture and ownership"]
  c23["C-23 Research"]
  c24["C-24 HR staffing"]
  end
  bs01 -->|realization| c01
  bs02 -->|realization| c02
  bs03 -->|realization| c03
  bs04 -->|realization| c04
  bs05 -->|realization| c05
  bs06 -->|realization| c06
  bs07 -->|realization| c07
  bs08 -->|realization| c08
  bs09 -->|realization| c09
  bs10 -->|realization| c10
  bs11 -->|realization| c11
  bs11 -->|realization| c11
  bs12 -->|realization| c12
  bs13 -->|realization| c13
  bs14 -->|realization| c14
  bs15 -->|realization| c15
  bs16 -->|realization| c16
  bs17 -->|realization| c17
  bs18 -->|realization| c18
  bs19 -->|realization| c19
  bs20 -->|realization| c20
  bs21 -->|realization| c21
  bs22 -->|realization| c22
  bs23 -->|realization| c23
  bs24 -->|realization| c24
  bs23 -->|realization| c23
  bs24 -->|realization| c24
```

### **(c) Business actor → business role assignment** (`BUSINESS-ARCHITECTURE.md` §3; BA-01..BA-11 grounded from SH-01..SH-08, tenants, governance bodies and the owner; external systems are not business actors). Arrows are `actor -[assignment]-> role`.



```mermaid
flowchart LR
  subgraph Businessactors["Business actors"]
  ba01["BA-01 Tenant nonagentic"]
  ba02["BA-02 Tenant AHTAPol"]
  ba03["BA-03 Tenant w2v"]
  ba04["BA-04 Programme owner (the owner)"]
  ba05["BA-05 Sponsoring group"]
  ba06["BA-06 Programme Board"]
  ba07["BA-07 Architecture Board"]
  ba08["BA-08 Programme office / PMO and governance seats"]
  ba09["BA-09 Delivery teams and agent sessions"]
  ba10["BA-10 Operations / on-call"]
  ba11["BA-11 Marketing/sales staff and product-application audiences"]
  end
  subgraph Businessroles["Business roles"]
  br01["BR-01 SRO (sponsoring group)"]
  br02["BR-02 Business change manager (BCM)"]
  br03["BR-03 Programme manager"]
  br04["BR-04 Programme architect"]
  br05["BR-05 PMO lead"]
  br06["BR-06 Quality manager"]
  br07["BR-07 Project manager"]
  br08["BR-08 Kanban coach"]
  br09["BR-09 Kata owner"]
  br10["BR-10 Operations / on-call engineer"]
  br11["BR-11 Implementer / bound job"]
  br12["BR-12 Accountable seat (RACI A)"]
  br13["BR-13 Position holder / tenant seat holder"]
  br14["BR-14 Independent approver (dual control)"]
  br15["BR-15 Meeting chair"]
  br16["BR-16 Architecture Board chair"]
  br17["BR-17 Architecture Board member"]
  br18["BR-18 Benefit owner"]
  br19["BR-19 Data owner / steward"]
  br20["BR-20 Toolkit owner (per service)"]
  br21["BR-21 Knowledge owner"]
  br22["BR-22 Channel owner / A1 agent-integration seat"]
  br23["BR-23 Release manager / release gate"]
  br24["BR-24 Development job"]
  br25["BR-25 Strategy architect (PROPOSED, C-U7 skill)"]
  br26["BR-26 M4 marketing accountable seat"]
  br27["BR-27 Content production seats (M5A/M5T/M5V/ASSET)"]
  br28["BR-28 Content analysis seat (M5B)"]
  br29["BR-29 Website review seat (M5C)"]
  br30["BR-30 Web presence seat (W1)"]
  br31["BR-31 Sponsoring Group seat"]
  br32["BR-32 Programme Board seat"]
  br33["BR-33 PM job (meta-job)"]
  br34["BR-34 Asset owner (waiver accepting owner)"]
  br35["BR-35 Incident commander"]
  br36["BR-36 Solution architect"]
  br37["BR-37 Business analyst"]
  br38["BR-38 Owner (decision record signatory)"]
  br39["BR-39 T8 knowledge job seat"]
  br40["BR-40 C2 data-architecture owner seat"]
  br41["BR-41 M3 sales accountable seat"]
  br42["BR-42 Research lead"]
  br43["BR-43 HR desk owner"]
  end
  ba01 -->|assignment| br13
  ba02 -->|assignment| br13
  ba03 -->|assignment| br13
  ba04 -->|assignment| br38
  ba05 -->|assignment| br01
  ba05 -->|assignment| br02
  ba05 -->|assignment| br31
  ba06 -->|assignment| br32
  ba07 -->|assignment| br16
  ba07 -->|assignment| br17
  ba07 -->|assignment| br34
  ba08 -->|assignment| br02
  ba08 -->|assignment| br03
  ba08 -->|assignment| br04
  ba08 -->|assignment| br05
  ba08 -->|assignment| br06
  ba08 -->|assignment| br19
  ba08 -->|assignment| br25
  ba09 -->|assignment| br11
  ba09 -->|assignment| br14
  ba09 -->|assignment| br24
  ba09 -->|assignment| br36
  ba09 -->|assignment| br37
  ba10 -->|assignment| br10
  ba10 -->|assignment| br23
  ba10 -->|assignment| br35
  ba11 -->|assignment| br26
  ba11 -->|assignment| br27
  ba11 -->|assignment| br28
  ba11 -->|assignment| br29
  ba11 -->|assignment| br30
```

### **(d) Functional decomposition**: business functions realize capabilities (BF -> C) and business processes realize services (BP -> BS). (`BUSINESS-ARCHITECTURE.md` §7, §8).



```mermaid
flowchart LR
  subgraph Businessfunctions["Business functions"]
  bf01["BF-01 Strategy and architecture design"]
  bf02["BF-02 Architecture governance and compliance"]
  bf03["BF-03 Programme, portfolio and capability planning"]
  bf04["BF-04 Benefits realisation management"]
  bf05["BF-05 Project delivery management"]
  bf06["BF-06 Work-package delivery"]
  bf07["BF-07 Decision and accountability management"]
  bf08["BF-08 Measurement and improvement"]
  bf09["BF-09 Tool governance"]
  bf10["BF-10 Software delivery and operations"]
  bf11["BF-11 Marketing and market content"]
  bf12["BF-12 Knowledge and memory"]
  bf13["BF-13 Agent integration"]
  bf14["BF-14 Data architecture and ownership"]
  end
  subgraph Capabilities["Capabilities"]
  c01["C-01 Portfolio and programme management"]
  c02["C-02 Enterprise architecture design (ADM)"]
  c03["C-03 Project delivery"]
  c04["C-04 Work-package completion"]
  c05["C-05 Decision forums"]
  c06["C-06 Accountability assignment (RACI)"]
  c07["C-07 Measurement and improvement"]
  c08["C-08 Tool governance"]
  c09["C-09 Software delivery and operations"]
  c10["C-10 Marketing"]
  c11["C-11 Sales"]
  c12["C-12 Content production"]
  c13["C-13 Content analysis"]
  c14["C-14 Website review and redesign"]
  c15["C-15 Web presence"]
  c16["C-16 Knowledge and memory"]
  c17["C-17 Agent integration"]
  c18["C-18 Strategy and motivation modelling"]
  c19["C-19 Architecture governance and compliance"]
  c20["C-20 Capability-based planning"]
  c21["C-21 Benefits realisation management"]
  c22["C-22 Data architecture and ownership"]
  c23["C-23 Research"]
  c24["C-24 HR staffing"]
  end
  subgraph Businessprocesses["Business processes"]
  bp01["BP-01 Strategy, portfolio and tranche definition"]
  bp02["BP-02 Architecture development (ADM) cycle"]
  bp03["BP-03 Architecture governance, compliance and waiver"]
  bp04["BP-04 Capability-based planning and portfolio review"]
  bp05["BP-05 Project chartering, baseline and closure"]
  bp06["BP-06 Delivery-item completion"]
  bp07["BP-07 Software delivery, release and rollback"]
  bp08["BP-08 Decision forum sitting"]
  bp09["BP-09 Position, authority and RACI assignment"]
  bp10["BP-10 Tranche review and continuation decision"]
  bp11["BP-11 Benefits baseline, transition and realisation"]
  bp12["BP-12 Measurement, coach and kata improvement loop"]
  bp13["BP-13 Tool governance and broker invocation"]
  bp14["BP-14 Knowledge query, lesson and memory promotion"]
  bp15["BP-15 Strategy and brand set authoring and approval"]
  bp16["BP-16 Campaign, content, publication and lead qualification"]
  bp17["BP-17 Incident, runbook and postmortem response"]
  bp18["BP-18 Agent task execution through MCP"]
  bp19["BP-19 Data architecture and ownership governance"]
  end
  subgraph Businessservices["Business services"]
  bs01["BS-01 Portfolio and programme management"]
  bs02["BS-02 Enterprise architecture design (ADM)"]
  bs03["BS-03 Project delivery"]
  bs04["BS-04 Work-package completion"]
  bs05["BS-05 Decision forums"]
  bs06["BS-06 Accountability assignment (RACI)"]
  bs07["BS-07 Measurement and improvement"]
  bs08["BS-08 Tool governance"]
  bs09["BS-09 Software delivery and operations"]
  bs10["BS-10 Marketing"]
  bs11["BS-11 Sales"]
  bs12["BS-12 Content production"]
  bs13["BS-13 Content analysis"]
  bs14["BS-14 Website review and redesign"]
  bs15["BS-15 Web presence"]
  bs16["BS-16 Knowledge and memory"]
  bs17["BS-17 Agent integration"]
  bs18["BS-18 Strategy and motivation modelling"]
  bs19["BS-19 Architecture governance and compliance"]
  bs20["BS-20 Capability-based planning"]
  bs21["BS-21 Benefits realisation management"]
  bs22["BS-22 Data architecture and ownership"]
  bs23["BS-23 Research"]
  bs24["BS-24 HR staffing"]
  end
  bf01 -->|realization| c02
  bf01 -->|realization| c18
  bf02 -->|realization| c19
  bf03 -->|realization| c01
  bf03 -->|realization| c20
  bf04 -->|realization| c21
  bf05 -->|realization| c03
  bf06 -->|realization| c04
  bf07 -->|realization| c05
  bf07 -->|realization| c06
  bf08 -->|realization| c07
  bf09 -->|realization| c08
  bf10 -->|realization| c09
  bf11 -->|realization| c10
  bf11 -->|realization| c11
  bf11 -->|realization| c12
  bf11 -->|realization| c13
  bf11 -->|realization| c14
  bf11 -->|realization| c15
  bf12 -->|realization| c16
  bf13 -->|realization| c17
  bf14 -->|realization| c22
  bf12 -->|realization| c23
  bf07 -->|realization| c24
  bp01 -->|realization| bs01
  bp01 -->|realization| bs20
  bp01 -->|realization| bs21
  bp02 -->|realization| bs02
  bp02 -->|realization| bs18
  bp03 -->|realization| bs19
  bp04 -->|realization| bs20
  bp04 -->|realization| bs01
  bp05 -->|realization| bs03
  bp06 -->|realization| bs04
  bp07 -->|realization| bs09
  bp08 -->|realization| bs05
  bp09 -->|realization| bs06
  bp10 -->|realization| bs01
  bp10 -->|realization| bs21
  bp11 -->|realization| bs21
  bp12 -->|realization| bs07
  bp13 -->|realization| bs08
  bp14 -->|realization| bs16
  bp15 -->|realization| bs10
  bp15 -->|realization| bs18
  bp16 -->|realization| bs10
  bp16 -->|realization| bs11
  bp16 -->|realization| bs12
  bp16 -->|realization| bs13
  bp16 -->|realization| bs14
  bp16 -->|realization| bs15
  bp17 -->|realization| bs09
  bp18 -->|realization| bs17
  bp19 -->|realization| bs22
  bp14 -->|realization| bs23
  bp09 -->|realization| bs24
  bs01 -->|realization| c01
  bs02 -->|realization| c02
  bs03 -->|realization| c03
  bs04 -->|realization| c04
  bs05 -->|realization| c05
  bs06 -->|realization| c06
  bs07 -->|realization| c07
  bs08 -->|realization| c08
  bs09 -->|realization| c09
  bs10 -->|realization| c10
  bs12 -->|realization| c12
  bs13 -->|realization| c13
  bs14 -->|realization| c14
  bs15 -->|realization| c15
  bs16 -->|realization| c16
  bs17 -->|realization| c17
  bs18 -->|realization| c18
  bs19 -->|realization| c19
  bs20 -->|realization| c20
  bs21 -->|realization| c21
  bs22 -->|realization| c22
```

### **(e) Value streams/stages → business processes**: VS composes ST; ST flows; BP realizes ST (`BUSINESS-ARCHITECTURE.md` §5, §8). ST-14 Sales is served by C-11 (active since 2026-12-27); no active process maps to ST-14 yet.



```mermaid
flowchart LR
  subgraph Valuestreamsandstages["Value streams and stages"]
  vs01["VS-01 Concept-to-realized-benefit"]
  vs02["VS-02 Telemetry-to-configuration improvement (CMMI-5 loop)"]
  vs03["VS-03 Brief-to-published campaign/site"]
  st01["ST-01 Strategy"]
  st02["ST-02 Tactical architecture"]
  st03["ST-03 Project execution"]
  st04["ST-04 Work-package completion"]
  st05["ST-05 Detect/escalate"]
  st06["ST-06 Diagnose"]
  st07["ST-07 Change"]
  st08["ST-08 Measure & adopt"]
  st09["ST-09 Strategy + brand set"]
  st10["ST-10 Prospecting/reconnaissance"]
  st11["ST-11 Content plan & production"]
  st12["ST-12 Placement & demand"]
  st13["ST-13 Lead qualification & handover"]
  st14["ST-14 Sales (deferred)"]
  end
  subgraph Businessprocesses["Business processes"]
  bp01["BP-01 Strategy, portfolio and tranche definition"]
  bp02["BP-02 Architecture development (ADM) cycle"]
  bp03["BP-03 Architecture governance, compliance and waiver"]
  bp04["BP-04 Capability-based planning and portfolio review"]
  bp05["BP-05 Project chartering, baseline and closure"]
  bp06["BP-06 Delivery-item completion"]
  bp07["BP-07 Software delivery, release and rollback"]
  bp08["BP-08 Decision forum sitting"]
  bp09["BP-09 Position, authority and RACI assignment"]
  bp10["BP-10 Tranche review and continuation decision"]
  bp11["BP-11 Benefits baseline, transition and realisation"]
  bp12["BP-12 Measurement, coach and kata improvement loop"]
  bp13["BP-13 Tool governance and broker invocation"]
  bp14["BP-14 Knowledge query, lesson and memory promotion"]
  bp15["BP-15 Strategy and brand set authoring and approval"]
  bp16["BP-16 Campaign, content, publication and lead qualification"]
  bp17["BP-17 Incident, runbook and postmortem response"]
  bp18["BP-18 Agent task execution through MCP"]
  bp19["BP-19 Data architecture and ownership governance"]
  end
  vs01 -->|composition| st01
  vs01 -->|composition| st02
  vs01 -->|composition| st03
  vs01 -->|composition| st04
  vs02 -->|composition| st05
  vs02 -->|composition| st06
  vs02 -->|composition| st07
  vs02 -->|composition| st08
  vs03 -->|composition| st09
  vs03 -->|composition| st10
  vs03 -->|composition| st11
  vs03 -->|composition| st12
  vs03 -->|composition| st13
  vs03 -->|composition| st14
  st01 -->|flow| st02
  st02 -->|flow| st03
  st03 -->|flow| st04
  st05 -->|flow| st06
  st06 -->|flow| st07
  st07 -->|flow| st08
  st09 -->|flow| st10
  st10 -->|flow| st11
  st11 -->|flow| st12
  st12 -->|flow| st13
  st13 -->|flow| st14
  bp01 -->|realization| st01
  bp02 -->|realization| st02
  bp03 -->|realization| st02
  bp04 -->|realization| st01
  bp04 -->|realization| st02
  bp05 -->|realization| st03
  bp06 -->|realization| st04
  bp07 -->|realization| st04
  bp07 -->|realization| st07
  bp08 -->|realization| st03
  bp09 -->|realization| st03
  bp10 -->|realization| st01
  bp11 -->|realization| st01
  bp11 -->|realization| st04
  bp12 -->|realization| st05
  bp12 -->|realization| st06
  bp12 -->|realization| st07
  bp12 -->|realization| st08
  bp13 -->|realization| st04
  bp14 -->|realization| st04
  bp14 -->|realization| st06
  bp15 -->|realization| st09
  bp16 -->|realization| st09
  bp16 -->|realization| st10
  bp16 -->|realization| st11
  bp16 -->|realization| st12
  bp16 -->|realization| st13
  bp17 -->|realization| st07
  bp18 -->|realization| st04
  bp19 -->|realization| st02
  bp19 -->|realization| st08
```

### **(f) Business processes → business objects (access)** (`BUSINESS-ARCHITECTURE.md` §8, §9). Arrows are `process -[access]-> object`. Business objects are held in the existing record tables (no second store).



```mermaid
flowchart LR
  subgraph Businessprocesses["Business processes"]
  bp01["BP-01 Strategy, portfolio and tranche definition"]
  bp02["BP-02 Architecture development (ADM) cycle"]
  bp03["BP-03 Architecture governance, compliance and waiver"]
  bp04["BP-04 Capability-based planning and portfolio review"]
  bp05["BP-05 Project chartering, baseline and closure"]
  bp06["BP-06 Delivery-item completion"]
  bp07["BP-07 Software delivery, release and rollback"]
  bp08["BP-08 Decision forum sitting"]
  bp09["BP-09 Position, authority and RACI assignment"]
  bp10["BP-10 Tranche review and continuation decision"]
  bp11["BP-11 Benefits baseline, transition and realisation"]
  bp12["BP-12 Measurement, coach and kata improvement loop"]
  bp13["BP-13 Tool governance and broker invocation"]
  bp14["BP-14 Knowledge query, lesson and memory promotion"]
  bp15["BP-15 Strategy and brand set authoring and approval"]
  bp16["BP-16 Campaign, content, publication and lead qualification"]
  bp17["BP-17 Incident, runbook and postmortem response"]
  bp18["BP-18 Agent task execution through MCP"]
  bp19["BP-19 Data architecture and ownership governance"]
  end
  subgraph Businessobjects["Business objects"]
  bo01["BO-01 Portfolio, programme and tranche"]
  bo02["BO-02 WBS, baseline, register and dependency"]
  bo03["BO-03 Benefit profile, link and transition"]
  bo04["BO-04 Work-package specification and card"]
  bo05["BO-05 Run, step and approval"]
  bo06["BO-06 Evidence and proof"]
  bo07["BO-07 Architecture artifact"]
  bo08["BO-08 Architecture contract, compliance review and waiver"]
  bo09["BO-09 Model, element, relationship and view"]
  bo10["BO-10 Governance body, meeting and decision"]
  bo11["BO-11 Position, authority, delegation and RACI"]
  bo12["BO-12 Capability, domain and value-stream catalogue"]
  bo13["BO-13 Strategy set, claim and brand identity"]
  bo14["BO-14 Campaign, lead and sales transition"]
  bo15["BO-15 Tool, toolkit, binding and tool call"]
  bo16["BO-16 Procedure, knowledge pack and lesson"]
  bo17["BO-17 Document and content asset"]
  bo18["BO-18 Data entity catalogue and ownership record"]
  bo19["BO-19 Governed programme definition document"]
  bo20["BO-20 Incident and runbook record"]
  bo21["BO-21 Metric, eval and benchmark record"]
  end
  bp01 -->|access| bo01
  bp01 -->|access| bo03
  bp01 -->|access| bo19
  bp01 -->|access| bo12
  bp02 -->|access| bo07
  bp02 -->|access| bo08
  bp02 -->|access| bo09
  bp02 -->|access| bo12
  bp02 -->|access| bo18
  bp03 -->|access| bo07
  bp03 -->|access| bo08
  bp03 -->|access| bo10
  bp04 -->|access| bo12
  bp04 -->|access| bo01
  bp04 -->|access| bo03
  bp05 -->|access| bo02
  bp05 -->|access| bo01
  bp06 -->|access| bo04
  bp06 -->|access| bo05
  bp06 -->|access| bo06
  bp07 -->|access| bo04
  bp07 -->|access| bo05
  bp07 -->|access| bo06
  bp08 -->|access| bo10
  bp08 -->|access| bo11
  bp09 -->|access| bo11
  bp10 -->|access| bo01
  bp10 -->|access| bo03
  bp10 -->|access| bo02
  bp11 -->|access| bo03
  bp11 -->|access| bo19
  bp11 -->|access| bo21
  bp12 -->|access| bo21
  bp12 -->|access| bo06
  bp13 -->|access| bo15
  bp13 -->|access| bo06
  bp14 -->|access| bo16
  bp14 -->|access| bo17
  bp15 -->|access| bo13
  bp16 -->|access| bo13
  bp16 -->|access| bo14
  bp16 -->|access| bo17
  bp17 -->|access| bo20
  bp17 -->|access| bo06
  bp18 -->|access| bo05
  bp18 -->|access| bo06
  bp19 -->|access| bo18
```

### **(g) Role → business process assignment (accountability at the process surface)** (`BUSINESS-ARCHITECTURE.md` §3, §8). Arrows are `role -[assignment]-> process`. Unknown RACI C/I cells remain GAP in the document.



```mermaid
flowchart LR
  subgraph Businessroles["Business roles"]
  br01["BR-01 SRO (sponsoring group)"]
  br02["BR-02 Business change manager (BCM)"]
  br03["BR-03 Programme manager"]
  br04["BR-04 Programme architect"]
  br05["BR-05 PMO lead"]
  br06["BR-06 Quality manager"]
  br07["BR-07 Project manager"]
  br08["BR-08 Kanban coach"]
  br09["BR-09 Kata owner"]
  br10["BR-10 Operations / on-call engineer"]
  br11["BR-11 Implementer / bound job"]
  br12["BR-12 Accountable seat (RACI A)"]
  br13["BR-13 Position holder / tenant seat holder"]
  br14["BR-14 Independent approver (dual control)"]
  br15["BR-15 Meeting chair"]
  br16["BR-16 Architecture Board chair"]
  br17["BR-17 Architecture Board member"]
  br18["BR-18 Benefit owner"]
  br19["BR-19 Data owner / steward"]
  br20["BR-20 Toolkit owner (per service)"]
  br21["BR-21 Knowledge owner"]
  br22["BR-22 Channel owner / A1 agent-integration seat"]
  br23["BR-23 Release manager / release gate"]
  br24["BR-24 Development job"]
  br25["BR-25 Strategy architect (PROPOSED, C-U7 skill)"]
  br26["BR-26 M4 marketing accountable seat"]
  br27["BR-27 Content production seats (M5A/M5T/M5V/ASSET)"]
  br28["BR-28 Content analysis seat (M5B)"]
  br29["BR-29 Website review seat (M5C)"]
  br30["BR-30 Web presence seat (W1)"]
  br31["BR-31 Sponsoring Group seat"]
  br32["BR-32 Programme Board seat"]
  br33["BR-33 PM job (meta-job)"]
  br34["BR-34 Asset owner (waiver accepting owner)"]
  br35["BR-35 Incident commander"]
  br36["BR-36 Solution architect"]
  br37["BR-37 Business analyst"]
  br38["BR-38 Owner (decision record signatory)"]
  end
  subgraph Businessprocesses["Business processes"]
  bp01["BP-01 Strategy, portfolio and tranche definition"]
  bp02["BP-02 Architecture development (ADM) cycle"]
  bp03["BP-03 Architecture governance, compliance and waiver"]
  bp04["BP-04 Capability-based planning and portfolio review"]
  bp05["BP-05 Project chartering, baseline and closure"]
  bp06["BP-06 Delivery-item completion"]
  bp07["BP-07 Software delivery, release and rollback"]
  bp08["BP-08 Decision forum sitting"]
  bp09["BP-09 Position, authority and RACI assignment"]
  bp10["BP-10 Tranche review and continuation decision"]
  bp11["BP-11 Benefits baseline, transition and realisation"]
  bp12["BP-12 Measurement, coach and kata improvement loop"]
  bp13["BP-13 Tool governance and broker invocation"]
  bp14["BP-14 Knowledge query, lesson and memory promotion"]
  bp15["BP-15 Strategy and brand set authoring and approval"]
  bp16["BP-16 Campaign, content, publication and lead qualification"]
  bp17["BP-17 Incident, runbook and postmortem response"]
  bp18["BP-18 Agent task execution through MCP"]
  bp19["BP-19 Data architecture and ownership governance"]
  end
  br01 -->|assignment| bp01
  br01 -->|assignment| bp10
  br02 -->|assignment| bp11
  br02 -->|assignment| bp10
  br02 -->|assignment| bp01
  br03 -->|assignment| bp01
  br03 -->|assignment| bp04
  br03 -->|assignment| bp10
  br04 -->|assignment| bp02
  br04 -->|assignment| bp03
  br04 -->|assignment| bp04
  br04 -->|assignment| bp15
  br04 -->|assignment| bp19
  br05 -->|assignment| bp02
  br06 -->|assignment| bp12
  br07 -->|assignment| bp05
  br08 -->|assignment| bp12
  br09 -->|assignment| bp12
  br10 -->|assignment| bp17
  br10 -->|assignment| bp07
  br11 -->|assignment| bp06
  br12 -->|assignment| bp09
  br12 -->|assignment| bp08
  br13 -->|assignment| bp09
  br14 -->|assignment| bp03
  br14 -->|assignment| bp06
  br15 -->|assignment| bp08
  br16 -->|assignment| bp03
  br16 -->|assignment| bp08
  br17 -->|assignment| bp03
  br17 -->|assignment| bp08
  br18 -->|assignment| bp11
  br19 -->|assignment| bp19
  br20 -->|assignment| bp13
  br21 -->|assignment| bp14
  br22 -->|assignment| bp18
  br23 -->|assignment| bp07
  br24 -->|assignment| bp07
  br25 -->|assignment| bp02
  br25 -->|assignment| bp15
  br26 -->|assignment| bp15
  br26 -->|assignment| bp16
  br27 -->|assignment| bp16
  br28 -->|assignment| bp16
  br29 -->|assignment| bp16
  br30 -->|assignment| bp16
  br31 -->|assignment| bp01
  br31 -->|assignment| bp10
  br32 -->|assignment| bp01
  br32 -->|assignment| bp10
  br33 -->|assignment| bp05
  br34 -->|assignment| bp03
  br35 -->|assignment| bp17
  br36 -->|assignment| bp02
  br37 -->|assignment| bp01
  br37 -->|assignment| bp02
  br38 -->|assignment| bp01
  br38 -->|assignment| bp10
  br39 -->|assignment| bp14
  br40 -->|assignment| bp19
  br41 -->|assignment| bp16
  br42 -->|assignment| bp14
  br43 -->|assignment| bp09
```

### **(h) Business services → consumer actors (serving)** (`BUSINESS-ARCHITECTURE.md` §6). Arrows are `service -[serving]-> actor` (provider -> consumer). BS-17 serves the external agent platform (R-E01), an external system not modelled as a business actor, so no serving edge is drawn for it.



```mermaid
flowchart LR
  subgraph Businessservices["Business services"]
  bs01["BS-01 Portfolio and programme management"]
  bs02["BS-02 Enterprise architecture design (ADM)"]
  bs03["BS-03 Project delivery"]
  bs04["BS-04 Work-package completion"]
  bs05["BS-05 Decision forums"]
  bs06["BS-06 Accountability assignment (RACI)"]
  bs07["BS-07 Measurement and improvement"]
  bs08["BS-08 Tool governance"]
  bs09["BS-09 Software delivery and operations"]
  bs10["BS-10 Marketing"]
  bs11["BS-11 Sales"]
  bs12["BS-12 Content production"]
  bs13["BS-13 Content analysis"]
  bs14["BS-14 Website review and redesign"]
  bs15["BS-15 Web presence"]
  bs16["BS-16 Knowledge and memory"]
  bs17["BS-17 Agent integration"]
  bs18["BS-18 Strategy and motivation modelling"]
  bs19["BS-19 Architecture governance and compliance"]
  bs20["BS-20 Capability-based planning"]
  bs21["BS-21 Benefits realisation management"]
  bs22["BS-22 Data architecture and ownership"]
  bs23["BS-23 Research"]
  bs24["BS-24 HR staffing"]
  end
  subgraph Consumers["Consumers"]
  ba01["BA-01 Tenant nonagentic"]
  ba02["BA-02 Tenant AHTAPol"]
  ba03["BA-03 Tenant w2v"]
  ba04["BA-04 Programme owner (the owner)"]
  ba05["BA-05 Sponsoring group"]
  ba06["BA-06 Programme Board"]
  ba07["BA-07 Architecture Board"]
  ba08["BA-08 Programme office / PMO and governance seats"]
  ba09["BA-09 Delivery teams and agent sessions"]
  ba10["BA-10 Operations / on-call"]
  ba11["BA-11 Marketing/sales staff and product-application audiences"]
  end
  bs01 -->|serving| ba04
  bs01 -->|serving| ba05
  bs01 -->|serving| ba08
  bs02 -->|serving| ba07
  bs02 -->|serving| ba08
  bs03 -->|serving| ba08
  bs03 -->|serving| ba09
  bs04 -->|serving| ba09
  bs05 -->|serving| ba06
  bs05 -->|serving| ba07
  bs05 -->|serving| ba08
  bs06 -->|serving| ba08
  bs07 -->|serving| ba08
  bs07 -->|serving| ba09
  bs08 -->|serving| ba08
  bs08 -->|serving| ba09
  bs09 -->|serving| ba09
  bs09 -->|serving| ba10
  bs10 -->|serving| ba11
  bs11 -->|serving| ba11
  bs12 -->|serving| ba11
  bs13 -->|serving| ba11
  bs14 -->|serving| ba11
  bs15 -->|serving| ba11
  bs16 -->|serving| ba08
  bs16 -->|serving| ba09
  bs18 -->|serving| ba07
  bs18 -->|serving| ba08
  bs19 -->|serving| ba07
  bs19 -->|serving| ba08
  bs20 -->|serving| ba04
  bs20 -->|serving| ba05
  bs20 -->|serving| ba08
  bs21 -->|serving| ba04
  bs21 -->|serving| ba05
  bs21 -->|serving| ba08
  bs22 -->|serving| ba07
  bs22 -->|serving| ba08
  bs23 -->|serving| ba08
  bs24 -->|serving| ba08
```

---

**Related files.** Profile-legal model and bindings: `docs/architecture/conveyor-strategy/` (manifest, `models/business_hld.archimate.json`, `artefacts/business_capability_map.json`; four unbound draft views listed in the project README). Check: `python3 scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY`. Motivation/Strategy model and existing 6 viewpoints: `05-model/conveyor-target.archimate.json`, `05-model/VIEWPOINTS.md`.
