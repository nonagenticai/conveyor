# S08 ArchiMate round trip — Archi 5.12.1, 2026-12-10

This record is #2100/STD.1's evidence: the conveyor's XMI export of the two live S08 models is
imported by a third-party ArchiMate tool, exported again, and re-imported by the conveyor codec
with nothing out of profile and the same canonical multiset.

## Environment

- Tool: **Archi 5.12.1** (`/Applications/Archi.app`), commandline application
  `com.archimatetool.commandline.app` with the `org.opengroup.archimate.xmlexchange.commandline`
  providers.
- Schema: the ArchiMate 3.1 exchange XSD (`archimate3_Model.xsd`, version 3.1, namespace
  `http://www.opengroup.org/xsd/archimate/3.0/`) shipped inside the Archi plugin.
- The owner installed 5.12.1 and directed its use on 2026-12-10; it is newer than the 5.10 the
  unit text names, and it is the tool that validated the documents.

## Steps

1. Export each live S08 model through the sanctioned operator path:

   ```
   conveyor admin action invoke --tenant nonagentic --name models.export_xmi \
     --input '{"model_id":"<id>"}'
   ```

   Model ids: `a_psa` `01a23ae8-99ca-7d09-9e4a-29b43473394e`; `b_hld`
   `01a23aef-3790-79da-ac94-8e3b5273c31c`. Both exports report `unsupported: []`.

2. Import and re-export in Archi:

   ```
   /Applications/Archi.app/Contents/MacOS/Archi -application \
     com.archimatetool.commandline.app -nosplash -consoleLog \
     --xmlexchange.import <conveyor.xmi> --xmlexchange.export <archi.xmi>
   ```

   Both runs report `[XML Exchange] Validating...`, `XML Imported!`, `XML Exported!` and a
   second `Validating...` with no schema error.

3. Re-import each Archi document in the conveyor codec and compare the canonical element and
   relationship multiset with the conveyor export: the test
   `the_archi_5_12_round_trip_preserves_the_s08_models` in
   `crates/render/tests/xmi_roundtrip.rs`.

## The defect this round trip found

The first import was refused by Archi's schema validator:
`cvc-elt.4.2: Cannot resolve 'ServingRelationship' to a type definition for element 'relationship'`.
The exporter wrote prose relationship names (`ServingRelationship`, `CompositionRelationship`, …);
the XSD's complexType names carry no suffix (`Serving`, `Composition`, …). Fixed in
`crates/render/src/xmi.rs` (`ARCHIMATE_RELATIONSHIP_TYPES`), with the import fixture corrected and
a unit test (`every_archimate_relationship_type_is_a_schema_type`) that refuses any name outside
the schema's set. Commit `b4294bb9` on branch `issue/2113-package-a-truths`.

## Files

| File | sha256 |
|---|---|
| `s08-a-psa.conveyor.xmi` | `b524b55addf6848f9ef9dc8516d53cd86556e17d472ce885170d84bc8dd5435a` |
| `s08-a-psa.archi.xmi` | `26daa7e2f4b3c1ee7148a3f138e9739de64c7d918352b022671e435ab4b9cdf2` |
| `s08-b-hld.conveyor.xmi` | `c5b79c3fcc14b056cc3cf001b88ec44e0527007d3933f3c97ecff57f878e4110` |
| `s08-b-hld.archi.xmi` | `c6da0a4347317b773ceb715a51e81a381ee4bc2a49fa7438dc85e1c5a936896c` |

## Imported multiset (derived from the committed documents)

Element and relationship `xsi:type` counts, recomputed from the four files above. The conveyor
export and Archi 5.12.1's re-export agree in both models.

| Model-half | Elements | Relationships |
|---|---|---|
| `s08-a-psa.conveyor.xmi` | `ApplicationComponent 7; BusinessActor 7; BusinessService 4; Node 1` (19) | `Access 1; Composition 6; Realization 4; Serving 10` (21) |
| `s08-a-psa.archi.xmi` | `ApplicationComponent 7; BusinessActor 7; BusinessService 4; Node 1` (19) | `Access 1; Composition 6; Realization 4; Serving 10` (21) |
| `s08-b-hld.conveyor.xmi` | `Capability 7` (7) | `Composition 6` (6) |
| `s08-b-hld.archi.xmi` | `Capability 7` (7) | `Composition 6` (6) |

`unsupported[]` is `[]` in all four directions (both exports and both re-imports).

## Verification

- Codec round trip: `cargo-guard.py test -p conveyor-render --test xmi_roundtrip` — 17 passed,
  including `the_archi_5_12_round_trip_preserves_the_s08_models`; both directions report
  `unsupported: []`.
- Source-of-record verifier: `CONVEYOR_SSH_KEY=<operator key> CONVEYOR_HOST=<control-plane host>
  python3 scripts/model-artefacts.py --verify --project S08` → exit 0, `verify S08: ok`.
