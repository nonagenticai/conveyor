# BPMN 2.0 machine-readable schemas (official, vendored)

These are the Object Management Group's normative BPMN 2.0 XML schemas, vendored
byte-for-byte so CI validation is offline and reproducible (`xmllint --nonet`).

- Source: `https://www.omg.org/spec/BPMN/20100501/<file>` (the links the OMG's
  [BPMN 2.0 page](https://www.omg.org/spec/BPMN/2.0/About-BPMN) publishes under
  "Normative Machine Readable Documents"; the older `20100524` paths now 404).
- Retrieved: 2026-12-05.
- Licence: the BPMN 2.0 specification and its machine-readable files are
  copyright Object Management Group, Inc. See the repository `NOTICE`.

| file | bytes | sha256 |
|---|---|---|
| `BPMN20.xsd` | 1941 | `a07c159cb0594573dd7c97b1370dd116112378f377e43c89a8bf512ac5030705` |
| `Semantic.xsd` | 62507 | `c4318842f7d2bbc262d7954c9452c501db16f0868eac0b8732ec5d7fb384d9a7` |
| `BPMNDI.xsd` | 4010 | `f0dff1cd559d1514d8ebfc8c646f58402bcaced27ec22e2aa6456c2dcc80b038` |
| `DC.xsd` | 1324 | `a2f90e5ad9bb48c6915e4e034b4e27ac838264a1d4f27bfc70dbdfc69351312d` |
| `DI.xsd` | 3470 | `8220b179c175572df74e08a51bffabe957867962035cee7b5fee0b6acb4c4498` |

The five files colocate because the official imports are relative: `BPMN20.xsd`
imports `BPMNDI.xsd` and includes `Semantic.xsd`; `BPMNDI.xsd` and `DI.xsd`
import `DC.xsd`. `scripts/ci/bpmn-validate.py` runs
`xmllint --noout --nonet --schema BPMN20.xsd` over every authored process source,
so a pass proves the source conforms to the official schema with no network
access. The semantic rules in the same script are not part of the OMG schema;
they name what the engine cannot execute (unnamed gateway outcomes, unbounded
loops, unreachable flow nodes).

Do not edit these files. To refresh them, re-download from the OMG URL above,
update the table, and re-run `scripts/ci/tests/bpmn_validate.sh`.
