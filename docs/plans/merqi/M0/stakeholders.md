---
document: merqi/M0-stakeholders
version: 1
status: draft
project: M0
category: stakeholder-profiles
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
---

# Stakeholder profiles

| Stakeholder | Concern | Importance | Influence | Support | Engagement |
|---|---|---|---|---|---|
| Owner / SRO | the capability is real, in conveyor, with no runtime dependency on the old apps; paid work is gated | critical | decision | strong | tranche reviews; input-only posture; design and implementation decision |
| BCM | benefits have a measured baseline and a named owner | high | acceptance | neutral | after M1 baselines; benefit profiles |
| Tenant operators | marketing/sales work is auditable, licensed and does not fail silently | high | operational | neutral until proven | design the gates and the runbooks; live probes |
| Marketing staff (role preset) | campaigns, targets and content reachable on the existing destinations | high | adoption | unverified | M2 client-surface map; M4 acceptance |
| Sales staff (role preset) | the pipeline (demo → contract) works end to end | high | adoption | unverified | M3 acceptance |
| Programme Board | the architecture contract fits the blueprint; deviations are records | high | approval | neutral | Phase-G compliance; waivers |
| Delivery teams (future sessions) | the pack is enough to claim work without re-deriving the plan | high | delivery | strong (this pack) | briefs, evidence register, analysis plan |
| Operations | the remaining w2v services can be retired without a blind cutover; the old applications stay untouched | medium | readiness | neutral | M7 retirement evidence; release receipts |

**Owner's stated concern (verbatim in substance):** the existing marketing and sales applications
are distrusted — sessions hallucinated features, broke functionality, added unwanted features and
duplicated growth features in other repositories. The programme's answer is the evidence rule and
the signed drop register, not a parity gate.

**Disbenefits to watch.** An over-eager drop could remove a capability a tenant depends on; a native
card model could miss a CRM fact the sales flow actually uses; a big design could still miss the
mark. M1's usage evidence, the coverage note and D6's fresh-agent validation are the controls.
