---
document_id: "01a275b4-291f-74f8-8323-fab0b13c5772"
version: 1
title: "Statement Of Intent — Native benchmark harness"
project: "S17"
unit: "artefact:S17:statement-of-intent:e113fb0439b4aab9"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:18.301164+00:00"
---

# Statement Of Intent — Native benchmark harness

## Intended use

The statement of intent records the intended use of the work as follows: S17 absorbs `conveyor-bench`: the conveyor seeds the SWE-bench subset, produces a patch per instance for an arm, runs the graded test in a sandbox, parses the log with the ported swebench parser, resolves it, stores the verdict and compares runs. The old repo becomes a frozen oracle and the build and image contain no Python. The statement is recorded in `architecture.json#/contracts` as contract `01a23f94-cbc7-7b0a-91c5-0e8c31ec4926` (titled "Statement of Intent — S17", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d30-794f-bd53-c72986b18e60`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:44:10.365653+00:00`.

## Ownership

The statement records ownership as follows: S17 is the owning programme project (issues #21) and was built; `benchmark.run.poll` is the only writer of progress, no benchmark action is in `AGENT_TOOLS`, and the baseline is the model control rather than an arm of the product. The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:44:05.700568+00:00` and updated at `2026-12-04T05:44:10.365653+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-e193-72c0-89bb-8cc0dca72fd1`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:44:10.365653+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S17 absorbs `conveyor-bench`: the conveyor seeds the SWE-bench subset, produces a patch per instance for an arm, runs the graded test in a sandbox, parses the log with the ported swebench parser, resolves it, stores the verdict and compares runs. The old repo becomes a frozen oracle and the build and image contain no Python.",
        "Measures of effectiveness": "`docs/plans/slices/S17-benchmark-harness.md` \u00a77: `benchmark_parity` reproduces 555/555 graded rows against the banked verdicts, gold controls are 50/50 and empty 0/50; the 50 golden eval scripts match; the exact two-sided McNemar vectors (9/p=0.180 counts-only, 8/p=0.289) pass; all four tables are RLS-forced and two tenants cannot see each other's run; the sandbox is fail-closed on config. The live cluster proof is a named gap: `apps/server/tests/sandbox_live.rs` does not exist and no `#[ignore]` sandbox test is claimed. The gate also runs `benchmark_rls`, `benchmark_jobs`, the workspace suite and the standalone seed tool.",
        "Ownership": "S17 is the owning programme project (issues #21) and was built; `benchmark.run.poll` is the only writer of progress, no benchmark action is in `AGENT_TOOLS`, and the baseline is the model control rather than an arm of the product."
      },
      "created_at": "2026-12-04T05:44:05.700568+00:00",
      "enacting_actions": [],
      "id": "01a23f94-cbc7-7b0a-91c5-0e8c31ec4926",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S17",
      "updated_at": "2026-12-04T05:44:10.365653+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/plans/slices/S17-benchmark-harness.md` §7: `benchmark_parity` reproduces 555/555 graded rows against the banked verdicts, gold controls are 50/50 and empty 0/50; the 50 golden eval scripts match; the exact two-sided McNemar vectors (9/p=0.180 counts-only, 8/p=0.289) pass; all four tables are RLS-forced and two tenants cannot see each other's run; the sandbox is fail-closed on config. The live cluster proof is a named gap: `apps/server/tests/sandbox_live.rs` does not exist and no `#[ignore]` sandbox test is claimed. The gate also runs `benchmark_rls`, `benchmark_jobs`, the workspace suite and the standalone seed tool. The statement is the Phase `a` contract `01a23f94-cbc7-7b0a-91c5-0e8c31ec4926` for project `01a1d039-0d30-794f-bd53-c72986b18e60`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:44:10.365653+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
