-- conveyor#1692: BPMN 2.0 is a model language (SPEC_V2 D53/D63). The column does not move and
-- no row is rewritten; only the one CHECK that listed the two older languages widens.
ALTER TABLE model DROP CONSTRAINT model_language_check;
ALTER TABLE model ADD CONSTRAINT model_language_check
    CHECK (language IN ('archimate', 'uml', 'bpmn'));
