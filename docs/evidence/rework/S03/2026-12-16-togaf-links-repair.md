# S03 TOGAF architecture-artifact-instance Links repair (2026-12-16, issue #2865)

The fresh standards audit found five approved S03 TOGAF architecture-artifact-instance rows partial: their architecture repository link set was empty (`std-togaf-architecture-artifact-instance-<artifact>:S03`, P2, section `Links` derived by `artifact_links` from `architecture.json` `links`). The 2026-11-22 approved re-authoring (artefacts `01a27b05-*`) did not carry the derivation/dependency edges the superseded `01a202*`/`01a2023b` chain held. The governed `architecture.artifacts_link` action was invoked through `scripts/programme-record.py` with read-back `architecture.artifacts_links` to restore the four edges that place all five rows in the architecture repository trace.

| # | From | To | Kind | Result |
|---|---|---|---|---|
| 1 | `01a27b05-2f42-781e-81e6-d8f55cfd2b20` | `01a27b05-60c7-765d-97e2-65a6eef82f31` | derivation | link `01a2805a-7407-7da9-8e4c-c03d98615ee9` created; Driver/Goal/Objective Catalog derives the Requirements Catalog |
| 2 | `01a27b05-60c7-765d-97e2-65a6eef82f31` | `01a23aa4-b608-7628-b864-29898587924a` | derivation | link `01a2805a-8152-745b-96cd-8f4f997658fe` created; Requirements Catalog derives the S03 solution concept |
| 3 | `01a27b05-92c1-778a-b19c-d248079199f4` | `01a27b05-60c7-765d-97e2-65a6eef82f31` | dependency | link `01a2805a-8ea1-7cc7-a150-f79f5bc3a872` created; Stakeholder Map depends on the Requirements Catalog |
| 4 | `01a27b05-c992-7f5d-a25b-efe5ebbecc82` | `01a27b05-ff1d-7c02-8623-18730e14f23a` | derivation | link `01a2805a-9b54-7e11-bb4d-0c06515e5f1b` created; Data Entity/Data Component Catalog derives the Technology Standards Catalog |
