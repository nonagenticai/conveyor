# #1389 P1 — the 14 process_flow rows carry their Links

Each edge was recorded with `architecture.artifacts_link` through the deployed operator path
(`scripts/programme-record.py` → ssh → `kubectl exec deploy/conveyor -- conveyor admin action
invoke`), then read back at `architecture.artifacts_links` matching from/to/kind. The raw
request/response evidence is the `.txt` beside this file.

| Evidence file | From (process_flow) | Kind | To (solution_concept) | Link id |
|---|---|---|---|---|
| `s13-process_execution_lifecycle.txt` | `01a23b39-a941-7dfb-b174-6eacbce7257c` | realization | `01a23b36-ca46-726c-9d21-b6a440e9aa44` | `01a23d24-b442-7de6-93d4-4da5b8c8fe61` |
| `s19-eval_authoring_lifecycle.txt` | `01a23a46-52ba-7b44-be41-a9b00c7383b9` | realization | `01a235c4-8734-7894-88dd-f4fa056ed8ee` | `01a23d24-deaa-7947-b945-7cf6cc0c9155` |
| `s20-hillclimb_round.txt` | `01a23b47-cdd1-7ef6-9b40-60602f68668c` | realization | `01a23b45-1cfb-7bdd-b21e-e12e87459800` | `01a23d24-e634-7702-968f-f439f8bcf4a2` |
| `spec-v2-delivery_unit_lifecycle.txt` | `01a237aa-0fdc-775c-8a92-2b0eebfda7f2` | realization | `01a23b4b-aadc-7284-8049-5c5f5c195e2c` | `01a23d24-ecb7-7d35-8727-9dc134174e90` |
| `spec-v2-tranche_review.txt` | `01a237aa-c726-7601-b4dd-f9aeb1faad0e` | realization | `01a23b4b-aadc-7284-8049-5c5f5c195e2c` | `01a23d24-f46a-7ba6-a5ed-1ace566af363` |
| `spec-v2-close_gate.txt` | `01a237ab-c400-70d2-973b-4ac4cde3b687` | realization | `01a23b4b-aadc-7284-8049-5c5f5c195e2c` | `01a23d24-fbaa-70d1-b43f-378eb9a9f1e2` |
| `t10-programme_cadence_lifecycle.txt` | `01a23b67-0353-7251-9bf5-c86e1b0f2dc8` | realization | `01a23b64-0afb-7fe4-b832-dbb70da7bb7b` | `01a23d25-0218-78f0-8ec4-1864b53fbc7f` |
| `t12-organisation_loop.txt` | `01a23b79-adda-7aaf-9a81-192dbd069f4e` | realization | `01a23b77-0229-731e-aa63-b1b1db3e0176` | `01a23d25-0955-7e4c-a034-71257b83e333` |
| `t15-tool_authoring_lifecycle.txt` | `01a23b8e-92d5-7d1e-83fb-5a4f53dd24f8` | realization | `01a23b8b-f98a-7502-90fd-bd31a6288828` | `01a23d25-0fb1-7a43-93fb-19f737f113fd` |
| `t16-procedure_ingestion_lifecycle.txt` | `01a23b95-b320-76f6-b541-b7eb6f4cfad5` | realization | `01a23b93-2567-76b2-9679-6582021a7b4c` | `01a23d25-15fd-788f-be0d-1e1a1df50102` |
| `t17-asset_authoring_lifecycle.txt` | `01a23a48-f5c8-7030-b122-775817c2e10e` | realization | `01a23685-0a51-7461-86c9-08a2c40a6d06` | `01a23d25-1cbf-77ab-8432-27b41ce575dd` |
| `t3-pm_job_lifecycle.txt` | `01a23bad-7208-74a5-9dbf-2f8e85b7527e` | realization | `01a23baa-ca4a-72d9-9c78-788b2d65a653` | `01a23d25-2340-7dc9-ae3a-b3796e00e98e` |
| `t5-kata_improvement_loop.txt` | `01a23bbb-0f02-720a-957e-e38b50bc3dab` | realization | `01a23bb8-dc8d-75d8-b639-42cd70ac346b` | `01a23d25-2a10-78ad-ad4a-e0ce61a64009` |
| `t6-development_project_lifecycle.txt` | `01a23bc1-e5e2-7419-ab08-49bc98c6d5bf` | realization | `01a23bbf-e8e8-7a23-bce1-f7c46d6bfd34` | `01a23d25-3030-73fc-bb85-9f2001437a67` |

14 edges; every read-back returned exactly one matching edge.
