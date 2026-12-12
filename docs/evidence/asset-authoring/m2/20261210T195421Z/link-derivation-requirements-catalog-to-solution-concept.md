# Re-point the requirements → solution-concept derivation at the model-backed head

Action `architecture.artifacts_link`: `requirements_catalog` (`01a26171-d450-7f9e-8a48-b726640d38c4`)
-`derivation`-> `solution_concept` head (`01a26186-9685-7403-97a9-3204ba512eae`).

Why: `architecture.artifacts_supersede` copies an artefact's body (entries) but not its link edges.
The handmade row `01a26171-e22d-7834-bed3-0771084f82e0` carried the derivation edge
`01a26172-56f6-7899-81c3-7ee3c196a79a` from the requirements catalog; the model-backed head replaces
the row, so the same edge is re-pointed at the head. No new architecture decision is made — the edge
is the one the record already carried.

This is recorded so a later apply is not surprised by the edge: the harness's `ensure_all_links`
creates only binding-declared links, and the M2 unit has a single diagram binding.
