# Statement Of Intent — Usage inventory → parity/parity.yaml

## Intended use

The record the section derives from, or an explicit absence.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:41:40.572455+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S00 measures from durable and sampled evidence which fr, RM, Planka and n8n operations are actually used, then publishes one signed `parity/parity.yaml` that every slice consumes as `parity_ids` and S14 gates on. Zero-usage surface is dropped, not ported, so the inventory is the single feature list for the rebuild.",
        "Measures of effectiveness": "`docs/plans/slices/S00-usage-inventory.md` \u00a77 gate G1\u2013G7 plus `check-jsonschema`: ids are unique and match `^P-[0-9]{4}$`; every `used` row carries an acceptance of `test:`, `e2e:` or `probe:`; every surface appears exactly once and the count reconciles; B-only `used` rows have two Loki samples; every `dropped` row starts `evidence` with `decision:` or `replacement:`. The two Loki samples, `matched.tsv`, per-area counts, evidence classes A\u2013E and the signed `SUMMARY.md` hash are the evidence set.",
        "Ownership": "S00 is the owning programme project and a fresh session is its executor. The reviewer (programme owner) signs `parity/SUMMARY.md`, which records `signed_off: <reviewer> <date> <sha256 parity.yaml>` and attests that every `used` id will be built and every `dropped` id will not."
      },
      "created_at": "2026-12-04T05:41:35.94852+00:00",
      "enacting_actions": [],
      "id": "01a23f92-82ce-70e8-a0fb-97473969e789",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S00",
      "updated_at": "2026-12-04T05:41:40.572455+00:00",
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
      "approved_at": "2026-12-04T05:41:40.572455+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S00 measures from durable and sampled evidence which fr, RM, Planka and n8n operations are actually used, then publishes one signed `parity/parity.yaml` that every slice consumes as `parity_ids` and S14 gates on. Zero-usage surface is dropped, not ported, so the inventory is the single feature list for the rebuild.",
        "Measures of effectiveness": "`docs/plans/slices/S00-usage-inventory.md` \u00a77 gate G1\u2013G7 plus `check-jsonschema`: ids are unique and match `^P-[0-9]{4}$`; every `used` row carries an acceptance of `test:`, `e2e:` or `probe:`; every surface appears exactly once and the count reconciles; B-only `used` rows have two Loki samples; every `dropped` row starts `evidence` with `decision:` or `replacement:`. The two Loki samples, `matched.tsv`, per-area counts, evidence classes A\u2013E and the signed `SUMMARY.md` hash are the evidence set.",
        "Ownership": "S00 is the owning programme project and a fresh session is its executor. The reviewer (programme owner) signs `parity/SUMMARY.md`, which records `signed_off: <reviewer> <date> <sha256 parity.yaml>` and attests that every `used` id will be built and every `dropped` id will not."
      },
      "created_at": "2026-12-04T05:41:35.94852+00:00",
      "enacting_actions": [],
      "id": "01a23f92-82ce-70e8-a0fb-97473969e789",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S00",
      "updated_at": "2026-12-04T05:41:40.572455+00:00",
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
      "approved_at": "2026-12-04T05:41:40.572455+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S00 measures from durable and sampled evidence which fr, RM, Planka and n8n operations are actually used, then publishes one signed `parity/parity.yaml` that every slice consumes as `parity_ids` and S14 gates on. Zero-usage surface is dropped, not ported, so the inventory is the single feature list for the rebuild.",
        "Measures of effectiveness": "`docs/plans/slices/S00-usage-inventory.md` \u00a77 gate G1\u2013G7 plus `check-jsonschema`: ids are unique and match `^P-[0-9]{4}$`; every `used` row carries an acceptance of `test:`, `e2e:` or `probe:`; every surface appears exactly once and the count reconciles; B-only `used` rows have two Loki samples; every `dropped` row starts `evidence` with `decision:` or `replacement:`. The two Loki samples, `matched.tsv`, per-area counts, evidence classes A\u2013E and the signed `SUMMARY.md` hash are the evidence set.",
        "Ownership": "S00 is the owning programme project and a fresh session is its executor. The reviewer (programme owner) signs `parity/SUMMARY.md`, which records `signed_off: <reviewer> <date> <sha256 parity.yaml>` and attests that every `used` id will be built and every `dropped` id will not."
      },
      "created_at": "2026-12-04T05:41:35.94852+00:00",
      "enacting_actions": [],
      "id": "01a23f92-82ce-70e8-a0fb-97473969e789",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S00",
      "updated_at": "2026-12-04T05:41:40.572455+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
