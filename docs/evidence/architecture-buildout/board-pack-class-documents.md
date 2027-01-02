# Board pack: the 65 documents that the ARCH projects still owe

**For:** the Architecture Board. **Status:** prepared on 2027-01-02, nothing is submitted or published.

## The numbers

| | Documents |
|---|---|
| Required for the five projects, and existing only as a draft in the repository | 65 (13 kinds for each project) |
| Complete: they have every section that conveyor demands | **0** |
| True today | **5** |
| Can be published as they are | **0** |

- 245 of the 280 required sections are missing. Much of the content exists under another heading, for example "Gap risks" where "Risks" is required; some of it does not exist, such as the options considered or the cost.
- The five true documents are the baselines of BIZ, DATA and PRELIM, the user stories of BIZ and the acceptance criteria of PRINCIPLES.
- 25 of the 65 describe rows that conveyor already holds: statement of work, delivery contract, compliance review, baseline, change control. Conveyor's own template takes their text from those rows.

## The decision asked

**Do not publish this set. Order a new one, in this order:**

1. **Now:** make the 25 record documents again from the live rows. For BIZ, DATA, MODEL and PRINCIPLES, first decide on the Statement of Architecture Work: its live row is still a draft, although the project is closed.
2. **After the missing work of the 28 packages is delivered and proven:** write the other 40 again. Until then, their claims about results cannot be true.
3. Each document gets a reviewer who did not write it. The Board sees them per project, not all 65 at once.

The Board can also decide that an architecture project owes fewer documents. That changes the class `architecture` in `seed/output-standard.json` and needs the owner.

Publishing the drafts unchanged is not possible: conveyor refuses a document with missing sections (`409 output_incomplete`). Adding only the headings would pass that check and publish false statements.

## How each document was judged

- **Complete:** the product's rule in `crates/domain/src/output_standard.rs` (`missing_sections`), run offline on the drafts with the templates in `seed/output-standard.json`. The comparison ignores case; numbered headings such as "2. Scope" do not count, as in the product. The rule looks at headings only, not at the text below them.
- **True today:** compared with the live record and the repository on 2027-01-02, and with `arch-package-scenarios.json`. "No" means that at least one statement about the present is false.
- The number of open audit packages in the drafts (for example 13 and 10 for BIZ) is from 29 December 2026. It was not measured again.

Five errors return in many documents. The table uses these codes:

| Code | The error | Documents |
|---|---|---|
| K1 | Describes the first closing of 29 December: version 6 and its closure gate. The project was reopened that same day and closed again: BIZ, PRELIM and PRINCIPLES once (version 11), DATA and MODEL twice (version 13). | 50 |
| K2 | Gives the results of `arch_projects_acceptance_proof.sh` as proof, or calls them behavioural. That script reads source files, or checks that a test exists. It runs no product behaviour, and a script's own verdict no longer counts as proof. | 37 |
| K3 | Calls the decision of `conveyor-approver` that of a human approver. That account is on the list of accounts that agents operate. | 7 |
| K4 | Dates the contract approval or the compliance review 29 December. It was 28 December. | 10 |
| K5 | Gives checksums of the manifest or the script that no longer match the files. | 4 |

## The 65 documents

The documents are in `docs/plans/ARCH-<project>/`. The project baseline is a section of `project-wbs-baseline-registers.md`, not a document of its own; its missing sections are judged on that whole file. "Who can correct it" is the owner in the document's own header; where the Board is added, the text rests on a Board act.

### ARCH-BIZ

| Document | Complete | True today | What is missing or false | Who can correct it |
|---|---|---|---|---|
| inception-analysis | no | no | Missing sections (4 of 4): Current state, Reuse sources, Build vs reuse, Risks. K1, K2. 18 nodes (now 19). 21 active capabilities, C-11 deferred (now 24 active). Five artefacts (now 9 approved). | business-analyst |
| architecture-analysis | no | no | Missing sections (4 of 4): Current state, Options considered, Risks, Dependency map. K1, K2. 21 active capabilities, C-11 deferred (now 24). Five approved artefacts (now 9). | programme-architect |
| architecture-design | no | no | Missing sections (3 of 5): Aggregates, tables and actions, Decisions, Architecture artefacts. 21 active capabilities and RACI rows (now 24). Presents the strategy artefacts, the KPI set and the RACI as designed content; they are empty, without targets, or not assigned (#3116, #3121, #3111; being delivered now). Five approved artefacts (now 9). | programme-architect |
| statement-of-architecture-work | no | no | Missing sections (2 of 5): Acceptance criteria, Contract. K1, K2. Its own live row is still a draft. Says the capability catalogue is served from the database; no row C-01 to C-24 is live. | programme-architect + Architecture Board |
| delivery-contract | no | no | Missing sections (3 of 3): Commitments, Compliance method, Approval. K1, K2, K3, K4. 18 nodes (now 19). | programme-architect + Architecture Board |
| compliance-review | no | no | Missing sections (4 of 4): Relationship, Findings, Waivers, Decision. K1, K2, K3, K4. "Open items: none", while 4 of the 7 packages lack something they promised. | programme-architect + Architecture Board |
| project-baseline | no | yes | Missing sections (4 of 4): Scope, Schedule, Cost, Approval. Two paragraphs inside another document. No schedule or cost content, only their ids. | programme-manager |
| change-control | no | no | Missing sections (3 of 3): Change requests, Impact, Decisions. K1. Leaves out the two closings and the reopening of 29 December. | pmo-lead |
| user-stories | no | yes | Missing sections (4 of 4): Personas, Stories, Scenarios, Verify. No persona section and no scenario text. The four scenarios named do not cover the work of most packages. | business-analyst |
| acceptance-criteria | no | no | Missing sections (4 of 4): Scenarios, Verify commands, Results, Status. K2. The 23 scenarios of the packages themselves are not in it. | business-analyst |
| definition-of-ready | no | no | Missing sections (7 of 7): Independent, Negotiable, Valuable, Estimable, Small, Testable, Dependencies. K1, K2. 18 nodes (now 19). Covers two plan packages, not the seven accepted ones. | programme-manager |
| definition-of-done | no | no | Missing sections (4 of 4): Acceptance criteria, Evidence at completion, Repo gate, Merge and closure. K2. Says "done" from four script results; names itself closed on a red manifest. The 13 and 10 open packages are of 29 December. | programme-manager |
| evidence | no | no | Missing sections (4 of 5): Evidence, Verification, Links, Gap. K1, K2. 18 nodes (now 19). | programme-manager |

### ARCH-DATA

| Document | Complete | True today | What is missing or false | Who can correct it |
|---|---|---|---|---|
| inception-analysis | no | no | Missing sections (3 of 4): Current state, Build vs reuse, Risks. K1, K2. 419 tables, 5,264 columns, 326 migrations, 406 isolated tables (now 423, 5,306, 335, 410). 16 nodes (now 17). | business-analyst |
| architecture-analysis | no | no | Missing sections (4 of 4): Current state, Options considered, Risks, Dependency map. K1. 419 tables (now 423). "The 21 active capabilities are database rows": no row C-01 to C-24 is live (#3147, #3117; being delivered now). | programme-architect |
| architecture-design | no | no | Missing sections (5 of 5): Context and boundary, Aggregates, tables and actions, Decisions, Acceptance, Architecture artefacts. K1. Same table counts. Table counts per context are old (knowledge 50, now 99). 21 capabilities as rows, C-11 deferred (now 24 active, none live). | programme-architect |
| statement-of-architecture-work | no | no | Missing sections (2 of 5): Acceptance criteria, Contract. K1, K4. Its own live row is still a draft. | programme-architect + Architecture Board |
| delivery-contract | no | no | Missing sections (3 of 3): Commitments, Compliance method, Approval. K1, K2, K4. Names `data_governance.sh`, which no longer exists. | programme-architect + Architecture Board |
| compliance-review | no | no | Missing sections (4 of 4): Relationship, Findings, Waivers, Decision. K1, K2, K4. All five packages lack something they promised; the review names none of it. | programme-architect + Architecture Board |
| project-baseline | no | yes | Missing sections (4 of 4): Scope, Schedule, Cost, Approval. No schedule or cost content, only their ids. Names the first of three closure gates. | programme-manager |
| change-control | no | no | Missing sections (3 of 3): Change requests, Impact, Decisions. K1. Leaves out the two reopenings and the later closings of 29 December. | pmo-lead |
| user-stories | no | no | Missing sections (4 of 4): Personas, Stories, Scenarios, Verify. Names `data_governance.sh`, which no longer exists. Ties "one service, one database" (CON-07) to a test of capability names, which cannot prove it. | business-analyst |
| acceptance-criteria | no | no | Missing sections (4 of 4): Scenarios, Verify commands, Results, Status. Scenario 2 runs a script that no longer exists; today the command only checks that a Rust test is defined. | business-analyst |
| definition-of-ready | no | no | Missing sections (7 of 7): Independent, Negotiable, Valuable, Estimable, Small, Testable, Dependencies. K1. Table counts are old. The table says `baselines: []`, the text below says approved. Names `data_governance.sh`. | programme-manager |
| definition-of-done | no | no | Missing sections (4 of 4): Acceptance criteria, Evidence at completion, Repo gate, Merge and closure. K1, K2, K5. Calls "declared outputs published" MET: 13 of the 18 are not. | programme-manager |
| evidence | no | no | Missing sections (4 of 5): Evidence, Verification, Links, Gap. K1, K2. Table counts are old. 16 nodes (now 17). Names `data_governance.sh`. | programme-manager |

### ARCH-MODEL

| Document | Complete | True today | What is missing or false | Who can correct it |
|---|---|---|---|---|
| inception-analysis | no | no | Missing sections (4 of 4): Current state, Reuse sources, Build vs reuse, Risks. K1. 19 nodes (now 20). Model mirror: 21 capabilities, no revision id (now 24 and an id). "No benefits recorded": B-ARCH-MODEL exists as a draft. | business-analyst |
| architecture-analysis | no | no | Missing sections (4 of 4): Current state, Options considered, Risks, Dependency map. K1. Mirror counts as above. Its conclusion says the live record is not yet advanced; the text above it says closed. | programme-architect |
| architecture-design | no | no | Missing sections (5 of 5): Context and boundary, Aggregates, tables and actions, Decisions, Acceptance, Architecture artefacts. K1, K2. Table says that no mandatory artefact is approved; the text below says four are, and four are live. Says the model is bound to capabilities, benefits and campaigns; the live model has 0 bindings (#3164; being delivered now). Names an approve action that is not on the allowlist. | programme-architect |
| statement-of-architecture-work | no | no | Missing sections (1 of 5): Acceptance criteria. K1, K2. Lists the draft row as "Live contract". "No recorded benefits" is no longer true. | programme-architect + Architecture Board |
| delivery-contract | no | no | Missing sections (3 of 3): Commitments, Compliance method, Approval. K1, K2, K4. One pull request per package was replaced on 31 December (ADR 0044). No benefit recorded: no longer true. 0 live bindings. | programme-architect + Architecture Board |
| compliance-review | no | no | Missing sections (4 of 4): Relationship, Findings, Waivers, Decision. K1, K2, K3, K4. Does not name the 0 bindings or the unpublished model version. | programme-architect + Architecture Board |
| project-baseline | no | no | Missing sections (4 of 4): Scope, Schedule, Cost, Approval. "No benefits recorded" is no longer true. The column "taken at" holds no date. | programme-manager |
| change-control | no | no | Missing sections (3 of 3): Change requests, Impact, Decisions. K1. Leaves out the two reopenings and the later closings of 29 December. | pmo-lead |
| user-stories | no | no | Missing sections (4 of 4): Personas, Stories, Scenarios, Verify. K1, K2. Says file and published model cannot drift; the file is ahead (24 against 21 capabilities). Names an approve action that is not on the allowlist. | business-analyst |
| acceptance-criteria | no | no | Missing sections (4 of 4): Scenarios, Verify commands, Results, Status. K2. 21 capabilities, C-11 absent (now 24). Scenario 5 contradicts itself: the title includes an approve action, the last step says none is listed. | business-analyst |
| definition-of-ready | no | no | Missing sections (7 of 7): Independent, Negotiable, Valuable, Estimable, Small, Testable, Dependencies. K1. Covers three plan packages, not the seven accepted ones. | programme-manager |
| definition-of-done | no | no | Missing sections (4 of 4): Acceptance criteria, Evidence at completion, Repo gate, Merge and closure. K1, K2, K5.  | programme-manager |
| evidence | no | no | Missing sections (3 of 5): Evidence, Verification, Gap. K1, K2. 19 nodes (now 20). Mirror without revision id (now it has one). | programme-manager |

### ARCH-PRELIM

| Document | Complete | True today | What is missing or false | Who can correct it |
|---|---|---|---|---|
| inception-analysis | no | no | Missing sections (4 of 4): Current state, Reuse sources, Build vs reuse, Risks. K1, K2. No live Design Board (active since 29 December). Procedures are drafts (14 are published). 17 nodes (now 22). 20 artefacts (now 21 approved). "Benefits are empty": B-ARCH-PRELIM exists as a draft. | business-analyst |
| architecture-analysis | no | no | Missing sections (3 of 4): Options considered, Risks, Dependency map. K1. 17 nodes (now 22), 20 artefacts (now 21 approved, other division over the phases). | programme-architect |
| architecture-design | no | no | Missing sections (4 of 5): Aggregates, tables and actions, Decisions, Acceptance, Architecture artefacts. K1. Design Board charter "live-pending" (active). 20 artefacts (now 21). | programme-architect |
| statement-of-architecture-work | no | no | Missing sections (3 of 5): Responsibilities, Acceptance criteria, Contract. K1. 21 active capabilities, C-11 deferred; 19 link ends (now 24 and 21). These stand in the approved contract, so they need a new contract version. | programme-architect + Architecture Board |
| delivery-contract | no | no | Missing sections (3 of 3): Commitments, Compliance method, Approval. K1, K3.  | programme-architect + Architecture Board |
| compliance-review | no | no | Missing sections (4 of 4): Relationship, Findings, Waivers, Decision. K1, K2, K3, K4. 17 nodes, 20 artefacts. All six packages lack something they promised; the review names none of it. | programme-architect + Architecture Board |
| project-baseline | no | yes | Missing sections (4 of 4): Scope, Schedule, Cost, Approval. No schedule or cost content, only their ids. Names the first of two closure gates. | programme-manager |
| change-control | no | no | Missing sections (2 of 3): Impact, Decisions. K1. Baseline "approved on 29 December" (it was the 28th). A later change, approved on 1 January 2027, is missing. | programme-manager |
| user-stories | no | no | Missing sections (2 of 4): Personas, Scenarios. K1. Story 4 stops at "prepared"; the board and the procedures are live, the procedures without the review that #3153 and #3155 ask for. | business-analyst |
| acceptance-criteria | no | no | Missing sections (4 of 4): Scenarios, Verify commands, Results, Status. K1, K2. Scenario 4 accepts a prepared board and drafted procedures; both are live now. | business-analyst |
| definition-of-ready | no | no | Missing sections (6 of 7): Independent, Negotiable, Valuable, Estimable, Small, Testable. K1, K2. 17 nodes (now 22). | programme-manager |
| definition-of-done | no | no | Missing sections (4 of 4): Acceptance criteria, Evidence at completion, Repo gate, Merge and closure. K1, K2.  | programme-manager |
| evidence | no | no | Missing sections (4 of 5): Evidence, Verification, Links, Gap. K1, K2, K5. 20 artefacts (now 21). "Open items: none". | programme-manager |

### ARCH-PRINCIPLES

| Document | Complete | True today | What is missing or false | Who can correct it |
|---|---|---|---|---|
| inception-analysis | no | no | Missing sections (4 of 4): Current state, Reuse sources, Build vs reuse, Risks. K1, K2. 14 nodes (now 15). | business-analyst |
| architecture-analysis | no | no | Missing sections (4 of 4): Current state, Options considered, Risks, Dependency map. K2. Says the reviews with old principle numbers are dealt with. The last recorded live check (30 December) found at least 133 such citations in 23 projects (#3120; being delivered now). | programme-architect |
| architecture-design | no | no | Missing sections (3 of 5): Aggregates, tables and actions, Decisions, Acceptance. Invariant "no old citation in a live artefact" does not hold (see above). Dual control: the live catalogue has the same account as author and reviewer, as the text itself says. | programme-architect |
| statement-of-architecture-work | no | no | Missing sections (1 of 5): Acceptance criteria. K1, K2. Its own live row is still a draft. | programme-architect + Architecture Board |
| delivery-contract | no | no | Missing sections (3 of 3): Commitments, Compliance method, Approval. K1, K2, K4. One pull request per package was replaced on 31 December (ADR 0044). | programme-architect + Architecture Board |
| compliance-review | no | no | Missing sections (4 of 4): Relationship, Findings, Waivers, Decision. K1, K2, K3, K4. Does not name the old citations that were left. | programme-architect + Architecture Board |
| project-baseline | no | no | Missing sections (4 of 4): Scope, Schedule, Cost, Approval. Heading says approved on 29 December; it was the 28th. | programme-manager |
| change-control | no | no | Missing sections (3 of 3): Change requests, Impact, Decisions. K1. Leaves out the two closings and the reopening of 29 December. | pmo-lead |
| user-stories | no | no | Missing sections (4 of 4): Personas, Stories, Scenarios, Verify. K1, K2. No story for package #3120 (old citations in live reviews). | business-analyst |
| acceptance-criteria | no | yes | Missing sections (4 of 4): Scenarios, Verify commands, Results, Status. Says openly that scenario 3 only checks that a test exists. No scenario for package #3120. | business-analyst |
| definition-of-ready | no | no | Missing sections (7 of 7): Independent, Negotiable, Valuable, Estimable, Small, Testable, Dependencies. K1, K2.  | programme-manager |
| definition-of-done | no | no | Missing sections (4 of 4): Acceptance criteria, Evidence at completion, Repo gate, Merge and closure. K1, K2, K3.  | programme-manager |
| evidence | no | no | Missing sections (2 of 5): Evidence, Gap. K1, K2, K5. 14 nodes (now 15). | programme-manager |
