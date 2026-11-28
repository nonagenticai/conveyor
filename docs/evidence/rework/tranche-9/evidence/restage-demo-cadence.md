# Evidence — tranche-9 readiness re-staged: demo cadence

Re-creates the `demo` cadence row at `period='tranche-9'` on the rebuilt replay record; the earlier
row (`01a222b4-51df-…`) was lost with the rebuild. `rework-batch.py::demo_cadence` requires it
before it will plan any member of the tranche.
