#!/usr/bin/env bash
# conveyor#1624 — the P4 repair driver plans only the record's lawful artefact actions.
#
# The self-test covers an approved untyped artefact (supersede -> update the new draft ->
# approve), a re-point onto the project's live same-kind contract, a retire against an approved
# typed same-title replacement, the two report paths (an unmapped title and a G/H evidenced cell
# with no compliance review), and a failing transport, which must name the stopped write with
# its fields, exit non-zero, and not raise the old KeyError.
#
# @verify=arch-repair-lawful.1 an approved untyped artefact is repaired by a new approved version
# @verify=arch-repair-lawful.2 an approved artefact on a superseded contract is re-pointed
# @verify=arch-repair-lawful.3 a refused action stops the run and names the step
# @verify=arch-repair-lawful.4 the live apply is merge-gated; the offline halves are this self-test
#
# Run: bash scripts/ci/tests/architecture_repair_driver.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
python3 -I scripts/repair/architecture_record_invariants.py --self-test
