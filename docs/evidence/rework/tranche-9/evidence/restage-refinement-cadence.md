# Evidence — tranche-9 readiness re-staged: refinement cadence

Re-creates the `refinement` cadence row at `period='tranche-9'` on the rebuilt replay record. The
earlier row (`01a222b4-513e-…`) was lost with the rebuild. Its `meta.refinement.wsjf_inputs` is
written immediately after the create, because `rework-batch.py::wsjf_for` reads it and every
`rework-content-check.py --wsjf` must match it.
