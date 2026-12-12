-- 0173_proof_link_grade.sql — how a certificate's statement links to what it is about (#2335).
--
-- Renumbered from 0170 at the 2026-12-12 merge: main took 0170-0172 for #2090/#2092.
--
-- A Lean certificate records that a theorem was proven about a model; it has not recorded how
-- strongly that model is tied to the code the delivery is about. A hand-written model is
-- *assumed* faithful; a model with an argued translation is *traced*; a statement over extracted
-- code is *extracted* and carries `lake build` evidence of the extraction.
--
-- The grade is evidence metadata, not part of the certificate's canonical tuple: adding it must
-- not invalidate a single existing row, so every row reads as the weakest honest grade,
-- `assumed`, and `certificate_sha256` continues to describe the same columns it always did.
--
-- `proof_policy.required_link_grade` is the gate's floor. An `assumed` policy changes nothing
-- (every certificate satisfies it); a stricter policy makes a gate refuse weaker evidence with
-- `422 gate_evidence_proof_link_grade`.
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

ALTER TABLE proof
    ADD COLUMN link_grade text NOT NULL DEFAULT 'assumed'
        CONSTRAINT proof_link_grade_check
        CHECK (link_grade IN ('extracted', 'traced', 'assumed'));

ALTER TABLE proof
    ADD COLUMN link jsonb NOT NULL DEFAULT '{}'::jsonb;

ALTER TABLE proof_policy
    ADD COLUMN required_link_grade text NOT NULL DEFAULT 'assumed'
        CONSTRAINT proof_policy_required_link_grade_check
        CHECK (required_link_grade IN ('extracted', 'traced', 'assumed'));
