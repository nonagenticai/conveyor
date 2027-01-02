---
document: CONTENT/definition-of-ready
version: 1
status: draft
project: CONTENT
category: definition-of-ready
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
artifact_kind: definition-of-ready
phase: a
plateau: psa
---

# CONTENT — Content production — Definition of ready

| Criterion | Evidence for this delivery |
|---|---|
| **Independent** | No `blocked-by`; the three work packages carry no `needs` prerequisite in the A3 plan; the diff is the manifest, the proof harness, the coverage and closure fixtures, the receipt and the closure package. |
| **Negotiable** | The outcome — the CONTENT acceptance manifest, scenario proof, receipt and closure package validated at HEAD — is fixed; wording and layout are settled at delivery. |
| **Valuable** | CONTENT moves from paperwork checks and no scenario receipt to 13 behavioural scenarios passing at HEAD, no paperwork findings, and 18 grounded declared outputs. |
| **Estimable** | Baseline `main@1512f64e3d`; files named in the delivery contract; the 13 proof scenarios run offline in about a minute and the fixtures in about 100 s. |
| **Small** | One issue (#4339), one carrier branch, one PR, three anchor issues (#3896–#3898), 13 scenarios. |
| **Testable** | Every scenario carries a unique `@verify=<id>` and a `Verify:` command that runs the proof, coverage or closure-package harness. |
