-- Raise the composed-output body cap to 1 MiB.
--
-- 0039 capped `document.body` at 256 KiB, matching MAX_OUTPUT_BYTES. Measured 2026-11-29 on the
-- fully populated production record: the standard's statement-of-architecture-work composition is
-- 603,681 bytes, and the close gate reads the published document per mandatory category, so every
-- closed member's factory was structurally unable to close. Uploads stay on the 10 MiB object path;
-- this is the text-output cap only.
ALTER TABLE document
    DROP CONSTRAINT document_body_size,
    ADD CONSTRAINT document_body_size
        CHECK (body IS NULL OR octet_length(body) <= 1048576);
