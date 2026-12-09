# T20 artefact link — driver_goal_objective derivation requirements_catalog

Action `architecture.artifacts_link` from 01a25031-4050-7675-8617-fde9cf974863 to 01a25031-a276-7687-b3a0-c0ca52f1de96, kind `derivation` (docs/plans/T20/architecture-design.md §Links).


```
== write: architecture.artifacts_link ==
{
  "from_artifact_id": "01a25031-4050-7675-8617-fde9cf974863",
  "id": "01a2503b-8273-760d-9746-2b815fd37590",
  "kind": "derivation",
  "to_artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
  "version": 1
}
== read-back: architecture.artifacts_links ==
{
  "items": [
    {
      "from_artifact_id": "01a25031-4050-7675-8617-fde9cf974863",
      "id": "01a2503b-8273-760d-9746-2b815fd37590",
      "kind": "derivation",
      "to_artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "version": 1
    }
  ]
}
```

```
== write: architecture.artifacts_link ==
{
  "from_artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
  "id": "01a2503b-8e63-7485-9053-4c0d9bbbd79d",
  "kind": "derivation",
  "to_artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
  "version": 1
}
== read-back: architecture.artifacts_links ==
{
  "items": [
    {
      "from_artifact_id": "01a25031-4050-7675-8617-fde9cf974863",
      "id": "01a2503b-8273-760d-9746-2b815fd37590",
      "kind": "derivation",
      "to_artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "version": 1
    },
    {
      "from_artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "id": "01a2503b-8e63-7485-9053-4c0d9bbbd79d",
      "kind": "derivation",
      "to_artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "version": 1
    }
  ]
}
```

```
== write: architecture.artifacts_link ==
{
  "from_artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
  "id": "01a2503b-9a15-732b-9f9e-bdea9cd9daca",
  "kind": "realization",
  "to_artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
  "version": 1
}
== read-back: architecture.artifacts_links ==
{
  "items": [
    {
      "from_artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "id": "01a2503b-8e63-7485-9053-4c0d9bbbd79d",
      "kind": "derivation",
      "to_artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "version": 1
    },
    {
      "from_artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "id": "01a2503b-9a15-732b-9f9e-bdea9cd9daca",
      "kind": "realization",
      "to_artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "version": 1
    }
  ]
}
```

```
== write: architecture.artifacts_link ==
{
  "from_artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
  "id": "01a2503b-a78b-7b58-b1a7-d6cbf1c40dbe",
  "kind": "realization",
  "to_artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
  "version": 1
}
== read-back: architecture.artifacts_links ==
{
  "items": [
    {
      "from_artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "id": "01a2503b-8e63-7485-9053-4c0d9bbbd79d",
      "kind": "derivation",
      "to_artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "version": 1
    },
    {
      "from_artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "id": "01a2503b-9a15-732b-9f9e-bdea9cd9daca",
      "kind": "realization",
      "to_artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "version": 1
    },
    {
      "from_artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "id": "01a2503b-a78b-7b58-b1a7-d6cbf1c40dbe",
      "kind": "realization",
      "to_artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "version": 1
    }
  ]
}
```

```
== write: architecture.artifacts_link ==
{
  "from_artifact_id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
  "id": "01a2503b-b4ac-7441-8f08-9b924570a260",
  "kind": "dependency",
  "to_artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
  "version": 1
}
== read-back: architecture.artifacts_links ==
{
  "items": [
    {
      "from_artifact_id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
      "id": "01a2503b-b4ac-7441-8f08-9b924570a260",
      "kind": "dependency",
      "to_artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "version": 1
    }
  ]
}
```

```
== write: architecture.artifacts_link ==
{
  "from_artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
  "id": "01a2503b-c043-7248-90a7-ed143c6523f8",
  "kind": "realization",
  "to_artifact_id": "01a25034-f203-76fa-bdaf-31380cda2858",
  "version": 1
}
== read-back: architecture.artifacts_links ==
{
  "items": [
    {
      "from_artifact_id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
      "id": "01a2503b-b4ac-7441-8f08-9b924570a260",
      "kind": "dependency",
      "to_artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "version": 1
    },
    {
      "from_artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "id": "01a2503b-a78b-7b58-b1a7-d6cbf1c40dbe",
      "kind": "realization",
      "to_artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "version": 1
    },
    {
      "from_artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "id": "01a2503b-c043-7248-90a7-ed143c6523f8",
      "kind": "realization",
      "to_artifact_id": "01a25034-f203-76fa-bdaf-31380cda2858",
      "version": 1
    }
  ]
}
```

```
== write: architecture.artifacts_link ==
{
  "from_artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
  "id": "01a2503b-cc3a-7b5c-b166-182f14a2072d",
  "kind": "realization",
  "to_artifact_id": "01a25034-f203-76fa-bdaf-31380cda2858",
  "version": 1
}
== read-back: architecture.artifacts_links ==
{
  "items": [
    {
      "from_artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "id": "01a2503b-9a15-732b-9f9e-bdea9cd9daca",
      "kind": "realization",
      "to_artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "version": 1
    },
    {
      "from_artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "id": "01a2503b-cc3a-7b5c-b166-182f14a2072d",
      "kind": "realization",
      "to_artifact_id": "01a25034-f203-76fa-bdaf-31380cda2858",
      "version": 1
    }
  ]
}
```
