# Statement Of Intent — Native benchmark harness

## Intended use

The record the section derives from, or an explicit absence.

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

## Ownership

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
