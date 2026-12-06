# #1389 P2 — the declared project dependencies carry their kind

The audit (`dependency_untyped:programme`) reads every project's `meta.depends_on`; a string edge is
untyped, a `{"to": <KEY>, "kind": <blocks|needs|supersedes|informs>}` edge is typed. The declared
list is each project's prerequisite relation, so the kind is **needs**.

The plan records were searched for a stated other relation toward any `depends_on` target
(`supersedes` / `blocks` / `informs` on the target key across `docs/plans/**`): none was found, so no
edge is typed as anything else. The typing is not inferred from an external source.

Each project was written with `projects.programme_meta` at If-Match of its live version (the action
merges only the supplied programme-owned key; `projects.update` refuses `depends_on`), then read back
at `projects.get`; the raw output is in `p2/<key>.txt`. The same 175 edges are typed in
`seed/programme.json` — the bootstrap of record — and the 52 live projects match it edge-for-edge
(T20's 7 are seed-only, not live yet).

| Project | id | edges | version |
|---|---|---|---|
| DESIGN-PUBLISH | `01a1d039-0d39-7414-b43c-450de170ffe1` | 0 | 12 |
| GEMBA-WALK | `01a21af4-f064-79b3-b302-7d9d81f9d072` | 0 | 6 |
| P0 | `01a1dcb8-d24b-76de-b901-56fd56e001bc` | 0 | 17 |
| PLATFORM | `01a1d039-0d39-79ce-84b6-1173b94bc67f` | 0 | 18 |
| S00 | `01a1d039-0d26-7573-9b0c-e0f60af92003` | 0 | 14 |
| S01 | `01a1d039-0d27-724c-9bae-af96b2d926b1` | 0 | 13 |
| S02 | `01a1d039-0d27-7b45-abb5-bf851a4c3d4a` | 1 | 15→16 |
| S03 | `01a1d039-0d28-743b-86c7-0d0698ed69c1` | 1 | 12→13 |
| S04 | `01a1d039-0d28-7eb6-a62a-f420e742595c` | 2 | 13→14 |
| S05 | `01a1d039-0d29-796d-967b-1e819a4dd40a` | 2 | 8→9 |
| S06 | `01a1d039-0d2a-7007-bcd8-29bb24f36b54` | 3 | 9→10 |
| S06a | `01a1d039-0d2a-779c-8d89-3bc79003b513` | 3 | 8→9 |
| S06b | `01a1d039-0d2a-7ea9-b809-929452f221fd` | 3 | 10→11 |
| S06c | `01a1d039-0d2b-7542-9574-e961ffd1b597` | 4 | 10→11 |
| S06d | `01a1d039-0d2b-7b80-93fe-c1daf60c5c1f` | 6 | 10→11 |
| S07 | `01a1d039-0d2c-7322-b2f9-4dd041153894` | 2 | 10→11 |
| S08 | `01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2` | 3 | 10→11 |
| S09 | `01a1d039-0d2d-71f1-a403-c9abe52c1888` | 2 | 13→14 |
| S10 | `01a1d039-0d2d-787e-853e-fef542ec8815` | 4 | 10→11 |
| S11 | `01a1d039-0d2d-7ec6-aef0-4096ea66e7a4` | 4 | 12→13 |
| S12 | `01a1d039-0d2e-7585-8cb4-ab197d2e6dab` | 12 | 13→14 |
| S13 | `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e` | 4 | 13→15 (two writes) |
| S14 | `01a1d039-0d2f-75f2-a1fb-aa95893aa206` | 4 | 10→11 |
| S15 | `01a1d039-0d2f-7ca0-9d3d-534ca7d673fb` | 4 | 8→9 |
| S16 | `01a1d039-0d30-72a1-9bba-29fadf6170cf` | 5 | 12→13 |
| S17 | `01a1d039-0d30-794f-bd53-c72986b18e60` | 4 | 10→11 |
| S18 | `01a1d039-0d30-7f95-9d93-30eaabfec6da` | 3 | 10→11 |
| S19 | `01a1d039-0d31-77b6-80e2-1c7205d63f99` | 8 | 8→9 |
| S20 | `01a1d039-0d31-7d0f-ab1f-16240952e223` | 1 | 12→13 |
| S21 | `01a1d039-0d32-71f6-bad4-81493c102060` | 7 | 13→14 |
| SPEC-V2 | `01a1d039-0d39-7f3b-bd04-211f7dfe1e50` | 0 | 15 |
| T0 | `01a1d039-0d32-7734-98da-fb7f1e2386c7` | 0 | 14 |
| T1 | `01a1d039-0d32-7c81-8365-371217d16ef7` | 2 | 17→18 |
| T10 | `01a1d039-0d36-70c1-a5e8-f50956c5e3f9` | 3 | 15→16 |
| T11 | `01a1d039-0d36-782b-8b18-ff07a64dedbe` | 1 | 16→17 |
| T12 | `01a1d039-0d36-7de8-891c-4d3dcf110cf5` | 18 | 14→15 |
| T13 | `01a1d039-0d37-730f-8f8a-2f50e5a0933d` | 2 | 14→15 |
| T14 | `01a1d039-0d37-7896-adfb-fa7bd2279dfd` | 2 | 17→18 |
| T15 | `01a1d039-0d37-7f20-9959-979c31daeb5e` | 3 | 12→13 |
| T16 | `01a1d039-0d38-76fb-9394-b75934d16fcd` | 3 | 12→13 |
| T17 | `01a1d039-0d38-7db1-b685-d76bd4cebf47` | 3 | 13→14 |
| T18 | `01a20c80-b734-748a-b299-879ea19be681` | 5 | 3→4 |
| T19 | `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1` | 4 | 5→6 |
| T19F | `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` | 5 | 3→4 |
| T2 | `01a1d039-0d33-7282-b7b0-6dde32c38ab1` | 2 | 12→13 |
| T3 | `01a1d039-0d33-7915-8833-75f4dc31cc07` | 2 | 12→13 |
| T4 | `01a1d039-0d33-7e7e-890e-b437b0c78db9` | 2 | 14→15 |
| T5 | `01a1d039-0d34-73db-975e-5d178d729cef` | 7 | 12→13 |
| T6 | `01a1d039-0d34-7973-8989-0b83246fc888` | 3 | 12→13 |
| T7 | `01a1d039-0d34-7f89-a0be-f3de3c9f540e` | 4 | 12→13 |
| T8 | `01a1d039-0d35-76bb-a22e-be49e3e95d16` | 2 | 13→14 |
| T9 | `01a1d039-0d35-7bd1-945d-cea12c5dfd6d` | 3 | 16→17 |

**168 live edges typed** across 52 projects (the 8 zero-edge projects carry `depends_on: []`);
the seed carries 175 typed edges.
