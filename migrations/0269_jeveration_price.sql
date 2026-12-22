-- 0269_jeveration_price.sql — the Jeveration image surface has a commercial unit rate.
--
-- 0047 priced the token-less media surfaces through `unit` and `unit_usd`; the Jeveration
-- text-to-image action already records one `image` unit per render on the `jeveration` ledger
-- row, but had no `commercial_price` row, so reports counted every render as unpriced.
--
-- Owner decision 2026-12-22: price Jeveration at $0.04 per image, mirroring the `image_gen`
-- gpt-image-1 unit rate in 0047. Cost stays derived at read time (D52) from the ledger plus this
-- catalogue row; no ledger history is rewritten and an unmeasured render stays unpriced.
--
-- The catalogue stays a PLATFORM fact: no `tenant_id`, no RLS.
INSERT INTO commercial_price
    (model, equivalent, input_usd_per_1m, output_usd_per_1m, unit, unit_usd, source)
VALUES
    ('jeveration', 'gpt-image-1', 0, 0, 'image', 0.040000,
     'Owner decision 2026-12-22: 0.04 USD per image, mirroring gpt-image-1 (1024x1024 medium)');
