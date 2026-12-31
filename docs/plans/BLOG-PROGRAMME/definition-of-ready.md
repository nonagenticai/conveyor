---
document: BLOG-PROGRAMME/definition-of-ready
version: 1
status: draft
project: BLOG-PROGRAMME
category: definition-of-ready
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
artifact_kind: definition-of-ready
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — Definition of ready

| Criterion | Evidence for this delivery |
|---|---|
| **Independent** | No `blocked-by`; the four work packages carry no `needs` prerequisite in the A3 plan; the diff is the manifest, the proof harness, the coverage and closure fixtures, the receipt and the closure package. |
| **Negotiable** | The outcome — the BLOG-PROGRAMME acceptance manifest, scenario proof, receipt and closure package validated at HEAD — is fixed; wording and layout are settled at delivery. |
| **Valuable** | BLOG-PROGRAMME moves from no scenario receipt and no closure package to 7 behavioural scenarios passing at HEAD and 18 grounded declared outputs, with the capability gate and scope coverage declared. |
| **Estimable** | Baseline `main@1512f64e3d`; files named in the delivery contract; the 7 proof scenarios run offline in seconds and the fixtures in about 100 s. |
| **Small** | One issue (#4339), one carrier branch, one PR, four anchor issues (#3879–#3882), 7 scenarios. |
| **Testable** | Every scenario carries a unique `@verify=<id>` and a `Verify:` command that runs the proof, coverage or closure-package harness. |
