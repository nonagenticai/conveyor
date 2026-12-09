window.CONVEYOR_REWORK = {
  "generated_at": "2026-12-09T02:27:39Z",
  "git_sha": "6a5199d1b4fea99af0d1515156b5977184a55908",
  "packages": [
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_in_unauthorised_tranche:M0",
      "apply_to": "PLATFORM",
      "artefact": "tranche_review",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": "2027-02-18",
        "entries": 1,
        "owners": [
          "programme owner"
        ]
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_in_unauthorised_tranche:M0.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_in_unauthorised_tranche:M0.2"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule project_in_unauthorised_tranche fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for M0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_in_unauthorised_tranche:M0",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 2 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "The tranche has a recorded continue|pause|stop decision",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no project_in_unauthorised_tranche gap for that tranche",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "msp.json",
          "rule": "project_in_unauthorised_tranche",
          "source": "snapshot",
          "subjects": [
            "M0"
          ]
        }
      ],
      "feature": "Feature: Authorise or re-plan a tranche that is delivering without a gate decision\n\n  @verify=project_in_unauthorised_tranche:M0.1\n  Scenario: The tranche has a recorded continue|pause|stop decision\n    Given the package project_in_unauthorised_tranche:M0 covering M0 (1 subject)\n    When the remedy for project_in_unauthorised_tranche is applied\n    When the conformance audit runs again\n    Then The tranche has a recorded continue|pause|stop decision\n\n  @verify=project_in_unauthorised_tranche:M0.2\n  Scenario: The audit reports no project_in_unauthorised_tranche gap for that tranche\n    Given the package project_in_unauthorised_tranche:M0 covering M0 (1 subject)\n    When the remedy for project_in_unauthorised_tranche is applied\n    When the conformance audit runs again\n    Then The audit reports no project_in_unauthorised_tranche gap for that tranche\n",
      "key": "project_in_unauthorised_tranche:M0",
      "kind": "RECORD",
      "owner_project": "T12",
      "rule": "project_in_unauthorised_tranche",
      "scenarios": [
        {
          "given": [
            "the package project_in_unauthorised_tranche:M0 covering M0 (1 subject)"
          ],
          "key": "project_in_unauthorised_tranche:M0.1",
          "name": "The tranche has a recorded continue|pause|stop decision",
          "then": [
            "The tranche has a recorded continue|pause|stop decision"
          ],
          "when": [
            "the remedy for project_in_unauthorised_tranche is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_in_unauthorised_tranche:M0 covering M0 (1 subject)"
          ],
          "key": "project_in_unauthorised_tranche:M0.2",
          "name": "The audit reports no project_in_unauthorised_tranche gap for that tranche",
          "then": [
            "The audit reports no project_in_unauthorised_tranche gap for that tranche"
          ],
          "when": [
            "the remedy for project_in_unauthorised_tranche is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M0",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy project_in_unauthorised_tranche for M0",
        "benefit": "the next conformance audit reports no project_in_unauthorised_tranche gap for M0, so a P1 finding closes against evidence",
        "persona": "T12"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "project is active in tranche 14 whose state is 'planned'",
          "disposition": "rework",
          "evidence": [],
          "expires": "2027-02-18",
          "owner": "programme owner",
          "reason": "M0 is active in tranche 14 (state planned); the tranche-13 review recorded close, so tranches.authorise cannot authorise 14 from it. Accepted to 2027-02-18 pending the merqi increment's tranche-14 authorisation (#1513).",
          "severity": "P1",
          "subject": "M0"
        }
      ],
      "title": "Authorise or re-plan a tranche that is delivering without a gate decision"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check reg-risk_review_overdue:P0",
      "apply_to": "PLATFORM",
      "artefact": "code",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "reg-risk_review_overdue:P0.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule reg-risk_review_overdue fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for P0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check reg-risk_review_overdue:P0",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "python3 scripts/check-registers.py --snapshot docs/design/data --only risk --check",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "check": "risk_review_overdue",
              "path": "/var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json",
              "source": "check-registers",
              "subject_count": 3,
              "subjects": [
                "T14-R2",
                "T16-R2",
                "T4-R2"
              ]
            }
          ],
          "rule": "reg-risk_review_overdue",
          "source": "audit"
        }
      ],
      "feature": "Feature: register: risk_review_overdue\n\n  @verify=reg-risk_review_overdue:P0.1\n  Scenario: python3 scripts/check-registers.py --snapshot docs/design/data --only risk --check\n    Given the package reg-risk_review_overdue:P0 covering P0 (1 subject)\n    When the remedy for reg-risk_review_overdue is applied\n    When the conformance audit runs again\n    Then python3 scripts/check-registers.py --snapshot docs/design/data --only risk --check\n",
      "key": "reg-risk_review_overdue:P0",
      "kind": "RECORD",
      "owner_project": "P0",
      "rule": "reg-risk_review_overdue",
      "scenarios": [
        {
          "given": [
            "the package reg-risk_review_overdue:P0 covering P0 (1 subject)"
          ],
          "key": "reg-risk_review_overdue:P0.1",
          "name": "python3 scripts/check-registers.py --snapshot docs/design/data --only risk --check",
          "then": [
            "python3 scripts/check-registers.py --snapshot docs/design/data --only risk --check"
          ],
          "when": [
            "the remedy for reg-risk_review_overdue is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "P0",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy reg-risk_review_overdue for P0",
        "benefit": "the next conformance audit reports no reg-risk_review_overdue gap for P0, so a P1 finding closes against evidence",
        "persona": "P0"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "3 finding(s) in risk_review_overdue; first: review_at 2026-12-08 is before 2026-12-09; review_at 2026-12-08 is before 2026-12-09; review_at 2026-12-08 is before 2026-12-09",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "check": "risk_review_overdue",
                  "path": "/var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json",
                  "source": "check-registers",
                  "subject_count": 3,
                  "subjects": [
                    "T14-R2",
                    "T16-R2",
                    "T4-R2"
                  ]
                }
              ],
              "rule": "reg-risk_review_overdue",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "P0"
        }
      ],
      "title": "register: risk_review_overdue"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check unpublished_declared_output:M0",
      "apply_to": "PLATFORM",
      "artefact": "published_output",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": "2027-02-18",
        "entries": 1,
        "owners": [
          "programme owner"
        ]
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M0.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M0.2"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule unpublished_declared_output fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for M0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check unpublished_declared_output:M0",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 2 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "Every category in expected_outputs and closure_outputs resolves to a published output",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no unpublished_declared_output gap for the project",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "programme.json",
          "rule": "unpublished_declared_output",
          "source": "snapshot",
          "subjects": [
            "M0"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:M0.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:M0 covering M0 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:M0.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:M0 covering M0 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:M0",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:M0 covering M0 (1 subject)"
          ],
          "key": "unpublished_declared_output:M0.1",
          "name": "Every category in expected_outputs and closure_outputs resolves to a published output",
          "then": [
            "Every category in expected_outputs and closure_outputs resolves to a published output"
          ],
          "when": [
            "the remedy for unpublished_declared_output is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package unpublished_declared_output:M0 covering M0 (1 subject)"
          ],
          "key": "unpublished_declared_output:M0.2",
          "name": "The audit reports no unpublished_declared_output gap for the project",
          "then": [
            "The audit reports no unpublished_declared_output gap for the project"
          ],
          "when": [
            "the remedy for unpublished_declared_output is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M0",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for M0",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for M0, so a P1 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "declared outputs are not published: benefit-profile, benefits-map, benefits-strategy, blueprint, brief-template, governance, inception-analysis, programme-plan, project-brief, projects-dossier, realization-plan, reuse-map, stakeholder-profiles, tranche-plan, tranche-review",
          "disposition": "rework",
          "evidence": [],
          "expires": "2027-02-18",
          "owner": "programme owner",
          "reason": "M0's 15 declared outputs are the merqi definition set (#1513). Accepted to 2027-02-18 by the #1608 owner-proxy acceptance; prunes as each is published.",
          "severity": "P1",
          "subject": "M0"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check unpublished_declared_output:T20",
      "apply_to": "PLATFORM",
      "artefact": "published_output",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": "2027-02-18",
        "entries": 1,
        "owners": [
          "programme owner"
        ]
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:T20.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:T20.2"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule unpublished_declared_output fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for T20",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check unpublished_declared_output:T20",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 2 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "Every category in expected_outputs and closure_outputs resolves to a published output",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no unpublished_declared_output gap for the project",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "programme.json",
          "rule": "unpublished_declared_output",
          "source": "snapshot",
          "subjects": [
            "T20"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:T20.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:T20 covering T20 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:T20.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:T20 covering T20 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:T20",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:T20 covering T20 (1 subject)"
          ],
          "key": "unpublished_declared_output:T20.1",
          "name": "Every category in expected_outputs and closure_outputs resolves to a published output",
          "then": [
            "Every category in expected_outputs and closure_outputs resolves to a published output"
          ],
          "when": [
            "the remedy for unpublished_declared_output is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package unpublished_declared_output:T20 covering T20 (1 subject)"
          ],
          "key": "unpublished_declared_output:T20.2",
          "name": "The audit reports no unpublished_declared_output gap for the project",
          "then": [
            "The audit reports no unpublished_declared_output gap for the project"
          ],
          "when": [
            "the remedy for unpublished_declared_output is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T20",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for T20",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for T20, so a P1 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "declared outputs are not published: acceptance-criteria, architecture-analysis, architecture-design, change-control, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, inception-analysis, project-baseline, project-brief, project-registers, project-wbs, statement-of-architecture-work, user-stories",
          "disposition": "rework",
          "evidence": [],
          "expires": "2027-02-18",
          "owner": "programme owner",
          "reason": "T20's 17 declared outputs are its delivery set. Accepted to 2027-02-18 by the #1608 owner-proxy acceptance; prunes as each is published.",
          "severity": "P1",
          "subject": "T20"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_in_unauthorised_tranche:CONVEYOR-1921-SRE-GRANT-PROBE",
      "apply_to": "PLATFORM",
      "artefact": "tranche_review",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_in_unauthorised_tranche:CONVEYOR-1921-SRE-GRANT-PROBE.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_in_unauthorised_tranche:CONVEYOR-1921-SRE-GRANT-PROBE.2"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule project_in_unauthorised_tranche fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for CONVEYOR-1921-SRE-GRANT-PROBE",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_in_unauthorised_tranche:CONVEYOR-1921-SRE-GRANT-PROBE",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 2 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "The tranche has a recorded continue|pause|stop decision",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no project_in_unauthorised_tranche gap for that tranche",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "msp.json",
          "rule": "project_in_unauthorised_tranche",
          "source": "snapshot",
          "subjects": [
            "CONVEYOR-1921-SRE-GRANT-PROBE"
          ]
        }
      ],
      "feature": "Feature: Authorise or re-plan a tranche that is delivering without a gate decision\n\n  @verify=project_in_unauthorised_tranche:CONVEYOR-1921-SRE-GRANT-PROBE.1\n  Scenario: The tranche has a recorded continue|pause|stop decision\n    Given the package project_in_unauthorised_tranche:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)\n    When the remedy for project_in_unauthorised_tranche is applied\n    When the conformance audit runs again\n    Then The tranche has a recorded continue|pause|stop decision\n\n  @verify=project_in_unauthorised_tranche:CONVEYOR-1921-SRE-GRANT-PROBE.2\n  Scenario: The audit reports no project_in_unauthorised_tranche gap for that tranche\n    Given the package project_in_unauthorised_tranche:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)\n    When the remedy for project_in_unauthorised_tranche is applied\n    When the conformance audit runs again\n    Then The audit reports no project_in_unauthorised_tranche gap for that tranche\n",
      "key": "project_in_unauthorised_tranche:CONVEYOR-1921-SRE-GRANT-PROBE",
      "kind": "RECORD",
      "owner_project": "T12",
      "rule": "project_in_unauthorised_tranche",
      "scenarios": [
        {
          "given": [
            "the package project_in_unauthorised_tranche:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)"
          ],
          "key": "project_in_unauthorised_tranche:CONVEYOR-1921-SRE-GRANT-PROBE.1",
          "name": "The tranche has a recorded continue|pause|stop decision",
          "then": [
            "The tranche has a recorded continue|pause|stop decision"
          ],
          "when": [
            "the remedy for project_in_unauthorised_tranche is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_in_unauthorised_tranche:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)"
          ],
          "key": "project_in_unauthorised_tranche:CONVEYOR-1921-SRE-GRANT-PROBE.2",
          "name": "The audit reports no project_in_unauthorised_tranche gap for that tranche",
          "then": [
            "The audit reports no project_in_unauthorised_tranche gap for that tranche"
          ],
          "when": [
            "the remedy for project_in_unauthorised_tranche is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "CONVEYOR-1921-SRE-GRANT-PROBE",
      "severity": "P2",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy project_in_unauthorised_tranche for CONVEYOR-1921-SRE-GRANT-PROBE",
        "benefit": "the next conformance audit reports no project_in_unauthorised_tranche gap for CONVEYOR-1921-SRE-GRANT-PROBE, so a P2 finding closes against evidence",
        "persona": "T12"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "no tranche is declared",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "CONVEYOR-1921-SRE-GRANT-PROBE"
        }
      ],
      "title": "Authorise or re-plan a tranche that is delivering without a gate decision"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_class_outputs:BLOG-PROGRAMME",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:BLOG-PROGRAMME.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:BLOG-PROGRAMME.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:BLOG-PROGRAMME.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:BLOG-PROGRAMME.4"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule project_class_outputs fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for BLOG-PROGRAMME",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_class_outputs:BLOG-PROGRAMME",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 4 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "Every category in the project's output-standard class `now` set is published",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "A closed project also publishes its class `closure` set",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "A category the standard does not require is recorded as a determination, never silently absent",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero project_class_outputs gaps, or #1173 carries the disposition",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "outputs.js",
          "rule": "project_class_outputs",
          "source": "snapshot",
          "subjects": [
            "BLOG-PROGRAMME"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:BLOG-PROGRAMME.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:BLOG-PROGRAMME.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:BLOG-PROGRAMME.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:BLOG-PROGRAMME.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:BLOG-PROGRAMME",
      "kind": "RECORD",
      "owner_project": "BLOG-PROGRAMME",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)"
          ],
          "key": "project_class_outputs:BLOG-PROGRAMME.1",
          "name": "Every category in the project's output-standard class `now` set is published",
          "then": [
            "Every category in the project's output-standard class `now` set is published"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_class_outputs:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)"
          ],
          "key": "project_class_outputs:BLOG-PROGRAMME.2",
          "name": "A closed project also publishes its class `closure` set",
          "then": [
            "A closed project also publishes its class `closure` set"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_class_outputs:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)"
          ],
          "key": "project_class_outputs:BLOG-PROGRAMME.3",
          "name": "A category the standard does not require is recorded as a determination, never silently absent",
          "then": [
            "A category the standard does not require is recorded as a determination, never silently absent"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_class_outputs:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)"
          ],
          "key": "project_class_outputs:BLOG-PROGRAMME.4",
          "name": "The audit reports zero project_class_outputs gaps, or #1173 carries the disposition",
          "then": [
            "The audit reports zero project_class_outputs gaps, or #1173 carries the disposition"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "BLOG-PROGRAMME",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for BLOG-PROGRAMME",
        "benefit": "the next conformance audit reports no project_class_outputs gap for BLOG-PROGRAMME, so a P2 finding closes against evidence",
        "persona": "BLOG-PROGRAMME"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "no output-standard class matches the project's facts",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "BLOG-PROGRAMME"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE",
      "apply_to": "CONVEYOR-1921-SRE-GRANT-PROBE",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE.4"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule project_class_outputs fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for CONVEYOR-1921-SRE-GRANT-PROBE",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 4 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "Every category in the project's output-standard class `now` set is published",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "A closed project also publishes its class `closure` set",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "A category the standard does not require is recorded as a determination, never silently absent",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero project_class_outputs gaps, or #1173 carries the disposition",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "outputs.js",
          "rule": "project_class_outputs",
          "source": "snapshot",
          "subjects": [
            "CONVEYOR-1921-SRE-GRANT-PROBE"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE",
      "kind": "RECORD",
      "owner_project": "CONVEYOR-1921-SRE-GRANT-PROBE",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)"
          ],
          "key": "project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE.1",
          "name": "Every category in the project's output-standard class `now` set is published",
          "then": [
            "Every category in the project's output-standard class `now` set is published"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)"
          ],
          "key": "project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE.2",
          "name": "A closed project also publishes its class `closure` set",
          "then": [
            "A closed project also publishes its class `closure` set"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)"
          ],
          "key": "project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE.3",
          "name": "A category the standard does not require is recorded as a determination, never silently absent",
          "then": [
            "A category the standard does not require is recorded as a determination, never silently absent"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)"
          ],
          "key": "project_class_outputs:CONVEYOR-1921-SRE-GRANT-PROBE.4",
          "name": "The audit reports zero project_class_outputs gaps, or #1173 carries the disposition",
          "then": [
            "The audit reports zero project_class_outputs gaps, or #1173 carries the disposition"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "CONVEYOR-1921-SRE-GRANT-PROBE",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for CONVEYOR-1921-SRE-GRANT-PROBE",
        "benefit": "the next conformance audit reports no project_class_outputs gap for CONVEYOR-1921-SRE-GRANT-PROBE, so a P2 finding closes against evidence",
        "persona": "CONVEYOR-1921-SRE-GRANT-PROBE"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "no output-standard class matches the project's facts",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "CONVEYOR-1921-SRE-GRANT-PROBE"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_class_outputs:M0",
      "apply_to": "M0",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 15,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M0.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M0.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M0.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M0.4"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule project_class_outputs fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for M0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_class_outputs:M0",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "15 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 4 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "Every category in the project's output-standard class `now` set is published",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "A closed project also publishes its class `closure` set",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "A category the standard does not require is recorded as a determination, never silently absent",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero project_class_outputs gaps, or #1173 carries the disposition",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "outputs.js",
          "rule": "project_class_outputs",
          "source": "snapshot",
          "subjects": [
            "M0:benefit-profile",
            "M0:benefits-map",
            "M0:benefits-strategy",
            "M0:blueprint",
            "M0:brief-template",
            "M0:governance",
            "M0:inception-analysis",
            "M0:programme-plan",
            "M0:project-brief",
            "M0:projects-dossier",
            "M0:realization-plan",
            "M0:reuse-map",
            "M0:stakeholder-profiles",
            "M0:tranche-plan",
            "M0:tranche-review"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M0.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M0 covering M0 (15 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M0.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M0 covering M0 (15 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M0.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M0 covering M0 (15 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M0.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M0 covering M0 (15 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M0",
      "kind": "RECORD",
      "owner_project": "M0",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M0 covering M0 (15 subjects)"
          ],
          "key": "project_class_outputs:M0.1",
          "name": "Every category in the project's output-standard class `now` set is published",
          "then": [
            "Every category in the project's output-standard class `now` set is published"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_class_outputs:M0 covering M0 (15 subjects)"
          ],
          "key": "project_class_outputs:M0.2",
          "name": "A closed project also publishes its class `closure` set",
          "then": [
            "A closed project also publishes its class `closure` set"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_class_outputs:M0 covering M0 (15 subjects)"
          ],
          "key": "project_class_outputs:M0.3",
          "name": "A category the standard does not require is recorded as a determination, never silently absent",
          "then": [
            "A category the standard does not require is recorded as a determination, never silently absent"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_class_outputs:M0 covering M0 (15 subjects)"
          ],
          "key": "project_class_outputs:M0.4",
          "name": "The audit reports zero project_class_outputs gaps, or #1173 carries the disposition",
          "then": [
            "The audit reports zero project_class_outputs gaps, or #1173 carries the disposition"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M0",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for M0",
        "benefit": "the next conformance audit reports no project_class_outputs gap for M0, so a P2 finding closes against evidence",
        "persona": "M0"
      },
      "subject_count": 15,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:benefit-profile"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:benefits-map"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:benefits-strategy"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:blueprint"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:brief-template"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:governance"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:programme-plan"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:projects-dossier"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:realization-plan"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:reuse-map"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:stakeholder-profiles"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:tranche-plan"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0:tranche-review"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_class_outputs:T20",
      "apply_to": "T20",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 16,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T20.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T20.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T20.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T20.4"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule project_class_outputs fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T20",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_class_outputs:T20",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "16 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 4 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "Every category in the project's output-standard class `now` set is published",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "A closed project also publishes its class `closure` set",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "A category the standard does not require is recorded as a determination, never silently absent",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero project_class_outputs gaps, or #1173 carries the disposition",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "outputs.js",
          "rule": "project_class_outputs",
          "source": "snapshot",
          "subjects": [
            "T20:acceptance-criteria",
            "T20:architecture-analysis",
            "T20:architecture-design",
            "T20:change-control",
            "T20:compliance-review",
            "T20:definition-of-done",
            "T20:definition-of-ready",
            "T20:delivery-contract",
            "T20:evidence",
            "T20:inception-analysis",
            "T20:project-baseline",
            "T20:project-brief",
            "T20:project-registers",
            "T20:project-wbs",
            "T20:statement-of-architecture-work",
            "T20:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:T20.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:T20 covering T20 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:T20.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:T20 covering T20 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:T20.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:T20 covering T20 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:T20.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:T20 covering T20 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:T20",
      "kind": "RECORD",
      "owner_project": "T20",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:T20 covering T20 (16 subjects)"
          ],
          "key": "project_class_outputs:T20.1",
          "name": "Every category in the project's output-standard class `now` set is published",
          "then": [
            "Every category in the project's output-standard class `now` set is published"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_class_outputs:T20 covering T20 (16 subjects)"
          ],
          "key": "project_class_outputs:T20.2",
          "name": "A closed project also publishes its class `closure` set",
          "then": [
            "A closed project also publishes its class `closure` set"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_class_outputs:T20 covering T20 (16 subjects)"
          ],
          "key": "project_class_outputs:T20.3",
          "name": "A category the standard does not require is recorded as a determination, never silently absent",
          "then": [
            "A category the standard does not require is recorded as a determination, never silently absent"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_class_outputs:T20 covering T20 (16 subjects)"
          ],
          "key": "project_class_outputs:T20.4",
          "name": "The audit reports zero project_class_outputs gaps, or #1173 carries the disposition",
          "then": [
            "The audit reports zero project_class_outputs gaps, or #1173 carries the disposition"
          ],
          "when": [
            "the remedy for project_class_outputs is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T20",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for T20",
        "benefit": "the next conformance audit reports no project_class_outputs gap for T20, so a P2 finding closes against evidence",
        "persona": "T20"
      },
      "subject_count": 16,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:evidence"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check seed_live_drift:GEMBA-WALK",
      "apply_to": "PLATFORM",
      "artefact": "seed_reconciliation",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "seed_live_drift:GEMBA-WALK.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "seed_live_drift:GEMBA-WALK.2"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule seed_live_drift fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for GEMBA-WALK",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check seed_live_drift:GEMBA-WALK",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 2 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "The seeded project facts equal the live rows, or the drift is recorded and approved",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no seed_live_drift gap for the project",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "programme.json",
          "rule": "seed_live_drift",
          "source": "snapshot",
          "subjects": [
            "GEMBA-WALK"
          ]
        }
      ],
      "feature": "Feature: Reconcile the seed with the live rows\n\n  @verify=seed_live_drift:GEMBA-WALK.1\n  Scenario: The seeded project facts equal the live rows, or the drift is recorded and approved\n    Given the package seed_live_drift:GEMBA-WALK covering GEMBA-WALK (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The seeded project facts equal the live rows, or the drift is recorded and approved\n\n  @verify=seed_live_drift:GEMBA-WALK.2\n  Scenario: The audit reports no seed_live_drift gap for the project\n    Given the package seed_live_drift:GEMBA-WALK covering GEMBA-WALK (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The audit reports no seed_live_drift gap for the project\n",
      "key": "seed_live_drift:GEMBA-WALK",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "seed_live_drift",
      "scenarios": [
        {
          "given": [
            "the package seed_live_drift:GEMBA-WALK covering GEMBA-WALK (1 subject)"
          ],
          "key": "seed_live_drift:GEMBA-WALK.1",
          "name": "The seeded project facts equal the live rows, or the drift is recorded and approved",
          "then": [
            "The seeded project facts equal the live rows, or the drift is recorded and approved"
          ],
          "when": [
            "the remedy for seed_live_drift is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package seed_live_drift:GEMBA-WALK covering GEMBA-WALK (1 subject)"
          ],
          "key": "seed_live_drift:GEMBA-WALK.2",
          "name": "The audit reports no seed_live_drift gap for the project",
          "then": [
            "The audit reports no seed_live_drift gap for the project"
          ],
          "when": [
            "the remedy for seed_live_drift is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "GEMBA-WALK",
      "severity": "P2",
      "spec": "§5.3",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy seed_live_drift for GEMBA-WALK",
        "benefit": "the next conformance audit reports no seed_live_drift gap for GEMBA-WALK, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "seed status 'active' != live status 'closed'",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "GEMBA-WALK"
        }
      ],
      "title": "Reconcile the seed with the live rows"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check seed_live_drift:PLATFORM",
      "apply_to": "PLATFORM",
      "artefact": "seed_reconciliation",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "seed_live_drift:PLATFORM.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "seed_live_drift:PLATFORM.2"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule seed_live_drift fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for PLATFORM",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check seed_live_drift:PLATFORM",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 2 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "The seeded project facts equal the live rows, or the drift is recorded and approved",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no seed_live_drift gap for the project",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "programme.json",
          "rule": "seed_live_drift",
          "source": "snapshot",
          "subjects": [
            "PLATFORM"
          ]
        }
      ],
      "feature": "Feature: Reconcile the seed with the live rows\n\n  @verify=seed_live_drift:PLATFORM.1\n  Scenario: The seeded project facts equal the live rows, or the drift is recorded and approved\n    Given the package seed_live_drift:PLATFORM covering PLATFORM (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The seeded project facts equal the live rows, or the drift is recorded and approved\n\n  @verify=seed_live_drift:PLATFORM.2\n  Scenario: The audit reports no seed_live_drift gap for the project\n    Given the package seed_live_drift:PLATFORM covering PLATFORM (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The audit reports no seed_live_drift gap for the project\n",
      "key": "seed_live_drift:PLATFORM",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "seed_live_drift",
      "scenarios": [
        {
          "given": [
            "the package seed_live_drift:PLATFORM covering PLATFORM (1 subject)"
          ],
          "key": "seed_live_drift:PLATFORM.1",
          "name": "The seeded project facts equal the live rows, or the drift is recorded and approved",
          "then": [
            "The seeded project facts equal the live rows, or the drift is recorded and approved"
          ],
          "when": [
            "the remedy for seed_live_drift is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package seed_live_drift:PLATFORM covering PLATFORM (1 subject)"
          ],
          "key": "seed_live_drift:PLATFORM.2",
          "name": "The audit reports no seed_live_drift gap for the project",
          "then": [
            "The audit reports no seed_live_drift gap for the project"
          ],
          "when": [
            "the remedy for seed_live_drift is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "PLATFORM",
      "severity": "P2",
      "spec": "§5.3",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy seed_live_drift for PLATFORM",
        "benefit": "the next conformance audit reports no seed_live_drift gap for PLATFORM, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "seed status 'active' != live status 'closed'",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "PLATFORM"
        }
      ],
      "title": "Reconcile the seed with the live rows"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check seed_live_drift:S18",
      "apply_to": "PLATFORM",
      "artefact": "seed_reconciliation",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "seed_live_drift:S18.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "seed_live_drift:S18.2"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule seed_live_drift fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S18",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check seed_live_drift:S18",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 2 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "The seeded project facts equal the live rows, or the drift is recorded and approved",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no seed_live_drift gap for the project",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "programme.json",
          "rule": "seed_live_drift",
          "source": "snapshot",
          "subjects": [
            "S18"
          ]
        }
      ],
      "feature": "Feature: Reconcile the seed with the live rows\n\n  @verify=seed_live_drift:S18.1\n  Scenario: The seeded project facts equal the live rows, or the drift is recorded and approved\n    Given the package seed_live_drift:S18 covering S18 (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The seeded project facts equal the live rows, or the drift is recorded and approved\n\n  @verify=seed_live_drift:S18.2\n  Scenario: The audit reports no seed_live_drift gap for the project\n    Given the package seed_live_drift:S18 covering S18 (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The audit reports no seed_live_drift gap for the project\n",
      "key": "seed_live_drift:S18",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "seed_live_drift",
      "scenarios": [
        {
          "given": [
            "the package seed_live_drift:S18 covering S18 (1 subject)"
          ],
          "key": "seed_live_drift:S18.1",
          "name": "The seeded project facts equal the live rows, or the drift is recorded and approved",
          "then": [
            "The seeded project facts equal the live rows, or the drift is recorded and approved"
          ],
          "when": [
            "the remedy for seed_live_drift is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package seed_live_drift:S18 covering S18 (1 subject)"
          ],
          "key": "seed_live_drift:S18.2",
          "name": "The audit reports no seed_live_drift gap for the project",
          "then": [
            "The audit reports no seed_live_drift gap for the project"
          ],
          "when": [
            "the remedy for seed_live_drift is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S18",
      "severity": "P2",
      "spec": "§5.3",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy seed_live_drift for S18",
        "benefit": "the next conformance audit reports no seed_live_drift gap for S18, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "seed status 'active' != live status 'closed'",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S18"
        }
      ],
      "title": "Reconcile the seed with the live rows"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check wbs_absent:CONVEYOR-1921-SRE-GRANT-PROBE",
      "apply_to": "PLATFORM",
      "artefact": "wbs_node",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "wbs_absent:CONVEYOR-1921-SRE-GRANT-PROBE.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "wbs_absent:CONVEYOR-1921-SRE-GRANT-PROBE.2"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule wbs_absent fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for CONVEYOR-1921-SRE-GRANT-PROBE",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check wbs_absent:CONVEYOR-1921-SRE-GRANT-PROBE",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 2 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "The project has a WBS with at least one work_package node carrying acceptance criteria",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no wbs_absent gap for the project",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "work.json",
          "rule": "wbs_absent",
          "source": "snapshot",
          "subjects": [
            "CONVEYOR-1921-SRE-GRANT-PROBE"
          ]
        }
      ],
      "feature": "Feature: Plan the project's WBS\n\n  @verify=wbs_absent:CONVEYOR-1921-SRE-GRANT-PROBE.1\n  Scenario: The project has a WBS with at least one work_package node carrying acceptance criteria\n    Given the package wbs_absent:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The project has a WBS with at least one work_package node carrying acceptance criteria\n\n  @verify=wbs_absent:CONVEYOR-1921-SRE-GRANT-PROBE.2\n  Scenario: The audit reports no wbs_absent gap for the project\n    Given the package wbs_absent:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The audit reports no wbs_absent gap for the project\n",
      "key": "wbs_absent:CONVEYOR-1921-SRE-GRANT-PROBE",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "wbs_absent",
      "scenarios": [
        {
          "given": [
            "the package wbs_absent:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)"
          ],
          "key": "wbs_absent:CONVEYOR-1921-SRE-GRANT-PROBE.1",
          "name": "The project has a WBS with at least one work_package node carrying acceptance criteria",
          "then": [
            "The project has a WBS with at least one work_package node carrying acceptance criteria"
          ],
          "when": [
            "the remedy for wbs_absent is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package wbs_absent:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)"
          ],
          "key": "wbs_absent:CONVEYOR-1921-SRE-GRANT-PROBE.2",
          "name": "The audit reports no wbs_absent gap for the project",
          "then": [
            "The audit reports no wbs_absent gap for the project"
          ],
          "when": [
            "the remedy for wbs_absent is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "CONVEYOR-1921-SRE-GRANT-PROBE",
      "severity": "P2",
      "spec": "§5.1",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy wbs_absent for CONVEYOR-1921-SRE-GRANT-PROBE",
        "benefit": "the next conformance audit reports no wbs_absent gap for CONVEYOR-1921-SRE-GRANT-PROBE, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "no WBS node is published for the active project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "CONVEYOR-1921-SRE-GRANT-PROBE"
        }
      ],
      "title": "Plan the project's WBS"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check wbs_absent:M0",
      "apply_to": "PLATFORM",
      "artefact": "wbs_node",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "wbs_absent:M0.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "wbs_absent:M0.2"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule wbs_absent fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for M0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check wbs_absent:M0",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 2 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "The project has a WBS with at least one work_package node carrying acceptance criteria",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no wbs_absent gap for the project",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "work.json",
          "rule": "wbs_absent",
          "source": "snapshot",
          "subjects": [
            "M0"
          ]
        }
      ],
      "feature": "Feature: Plan the project's WBS\n\n  @verify=wbs_absent:M0.1\n  Scenario: The project has a WBS with at least one work_package node carrying acceptance criteria\n    Given the package wbs_absent:M0 covering M0 (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The project has a WBS with at least one work_package node carrying acceptance criteria\n\n  @verify=wbs_absent:M0.2\n  Scenario: The audit reports no wbs_absent gap for the project\n    Given the package wbs_absent:M0 covering M0 (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The audit reports no wbs_absent gap for the project\n",
      "key": "wbs_absent:M0",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "wbs_absent",
      "scenarios": [
        {
          "given": [
            "the package wbs_absent:M0 covering M0 (1 subject)"
          ],
          "key": "wbs_absent:M0.1",
          "name": "The project has a WBS with at least one work_package node carrying acceptance criteria",
          "then": [
            "The project has a WBS with at least one work_package node carrying acceptance criteria"
          ],
          "when": [
            "the remedy for wbs_absent is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package wbs_absent:M0 covering M0 (1 subject)"
          ],
          "key": "wbs_absent:M0.2",
          "name": "The audit reports no wbs_absent gap for the project",
          "then": [
            "The audit reports no wbs_absent gap for the project"
          ],
          "when": [
            "the remedy for wbs_absent is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M0",
      "severity": "P2",
      "spec": "§5.1",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy wbs_absent for M0",
        "benefit": "the next conformance audit reports no wbs_absent gap for M0, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "no WBS node is published for the active project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0"
        }
      ],
      "title": "Plan the project's WBS"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check wbs_absent:T20",
      "apply_to": "PLATFORM",
      "artefact": "wbs_node",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "wbs_absent:T20.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "wbs_absent:T20.2"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule wbs_absent fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T20",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check wbs_absent:T20",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 2 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "The project has a WBS with at least one work_package node carrying acceptance criteria",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no wbs_absent gap for the project",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "work.json",
          "rule": "wbs_absent",
          "source": "snapshot",
          "subjects": [
            "T20"
          ]
        }
      ],
      "feature": "Feature: Plan the project's WBS\n\n  @verify=wbs_absent:T20.1\n  Scenario: The project has a WBS with at least one work_package node carrying acceptance criteria\n    Given the package wbs_absent:T20 covering T20 (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The project has a WBS with at least one work_package node carrying acceptance criteria\n\n  @verify=wbs_absent:T20.2\n  Scenario: The audit reports no wbs_absent gap for the project\n    Given the package wbs_absent:T20 covering T20 (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The audit reports no wbs_absent gap for the project\n",
      "key": "wbs_absent:T20",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "wbs_absent",
      "scenarios": [
        {
          "given": [
            "the package wbs_absent:T20 covering T20 (1 subject)"
          ],
          "key": "wbs_absent:T20.1",
          "name": "The project has a WBS with at least one work_package node carrying acceptance criteria",
          "then": [
            "The project has a WBS with at least one work_package node carrying acceptance criteria"
          ],
          "when": [
            "the remedy for wbs_absent is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package wbs_absent:T20 covering T20 (1 subject)"
          ],
          "key": "wbs_absent:T20.2",
          "name": "The audit reports no wbs_absent gap for the project",
          "then": [
            "The audit reports no wbs_absent gap for the project"
          ],
          "when": [
            "the remedy for wbs_absent is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T20",
      "severity": "P2",
      "spec": "§5.1",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy wbs_absent for T20",
        "benefit": "the next conformance audit reports no wbs_absent gap for T20, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "no WBS node is published for the active project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20"
        }
      ],
      "title": "Plan the project's WBS"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_decision_record:BLOG-PROGRAMME",
      "apply_to": "PLATFORM",
      "artefact": "decision_record",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:BLOG-PROGRAMME.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:BLOG-PROGRAMME.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:BLOG-PROGRAMME.3"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule project_decision_record fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for BLOG-PROGRAMME",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_decision_record:BLOG-PROGRAMME",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 3 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The decision row names the alternatives considered and the evidence",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero project_decision_record gaps",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "artefacts.json",
          "rule": "project_decision_record",
          "source": "snapshot",
          "subjects": [
            "BLOG-PROGRAMME"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:BLOG-PROGRAMME.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:BLOG-PROGRAMME.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:BLOG-PROGRAMME.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:BLOG-PROGRAMME",
      "kind": "RECORD",
      "owner_project": "BLOG-PROGRAMME",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)"
          ],
          "key": "project_decision_record:BLOG-PROGRAMME.1",
          "name": "Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record",
          "then": [
            "Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record"
          ],
          "when": [
            "the remedy for project_decision_record is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_decision_record:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)"
          ],
          "key": "project_decision_record:BLOG-PROGRAMME.2",
          "name": "The decision row names the alternatives considered and the evidence",
          "then": [
            "The decision row names the alternatives considered and the evidence"
          ],
          "when": [
            "the remedy for project_decision_record is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_decision_record:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)"
          ],
          "key": "project_decision_record:BLOG-PROGRAMME.3",
          "name": "The audit reports zero project_decision_record gaps",
          "then": [
            "The audit reports zero project_decision_record gaps"
          ],
          "when": [
            "the remedy for project_decision_record is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "BLOG-PROGRAMME",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for BLOG-PROGRAMME",
        "benefit": "the next conformance audit reports no project_decision_record gap for BLOG-PROGRAMME, so a P2 finding closes against evidence",
        "persona": "BLOG-PROGRAMME"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "no approved decision row names this project and no decision_record determination is recorded",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "BLOG-PROGRAMME"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE",
      "apply_to": "CONVEYOR-1921-SRE-GRANT-PROBE",
      "artefact": "decision_record",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE.3"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule project_decision_record fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for CONVEYOR-1921-SRE-GRANT-PROBE",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 3 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The decision row names the alternatives considered and the evidence",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero project_decision_record gaps",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "artefacts.json",
          "rule": "project_decision_record",
          "source": "snapshot",
          "subjects": [
            "CONVEYOR-1921-SRE-GRANT-PROBE"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE",
      "kind": "RECORD",
      "owner_project": "CONVEYOR-1921-SRE-GRANT-PROBE",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)"
          ],
          "key": "project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE.1",
          "name": "Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record",
          "then": [
            "Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record"
          ],
          "when": [
            "the remedy for project_decision_record is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)"
          ],
          "key": "project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE.2",
          "name": "The decision row names the alternatives considered and the evidence",
          "then": [
            "The decision row names the alternatives considered and the evidence"
          ],
          "when": [
            "the remedy for project_decision_record is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE covering CONVEYOR-1921-SRE-GRANT-PROBE (1 subject)"
          ],
          "key": "project_decision_record:CONVEYOR-1921-SRE-GRANT-PROBE.3",
          "name": "The audit reports zero project_decision_record gaps",
          "then": [
            "The audit reports zero project_decision_record gaps"
          ],
          "when": [
            "the remedy for project_decision_record is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "CONVEYOR-1921-SRE-GRANT-PROBE",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for CONVEYOR-1921-SRE-GRANT-PROBE",
        "benefit": "the next conformance audit reports no project_decision_record gap for CONVEYOR-1921-SRE-GRANT-PROBE, so a P2 finding closes against evidence",
        "persona": "CONVEYOR-1921-SRE-GRANT-PROBE"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "no approved decision row names this project and no decision_record determination is recorded",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "CONVEYOR-1921-SRE-GRANT-PROBE"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_decision_record:M0",
      "apply_to": "M0",
      "artefact": "decision_record",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M0.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M0.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M0.3"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule project_decision_record fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for M0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_decision_record:M0",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 3 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The decision row names the alternatives considered and the evidence",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero project_decision_record gaps",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "artefacts.json",
          "rule": "project_decision_record",
          "source": "snapshot",
          "subjects": [
            "M0"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:M0.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:M0 covering M0 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:M0.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:M0 covering M0 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:M0.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:M0 covering M0 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:M0",
      "kind": "RECORD",
      "owner_project": "M0",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:M0 covering M0 (1 subject)"
          ],
          "key": "project_decision_record:M0.1",
          "name": "Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record",
          "then": [
            "Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record"
          ],
          "when": [
            "the remedy for project_decision_record is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_decision_record:M0 covering M0 (1 subject)"
          ],
          "key": "project_decision_record:M0.2",
          "name": "The decision row names the alternatives considered and the evidence",
          "then": [
            "The decision row names the alternatives considered and the evidence"
          ],
          "when": [
            "the remedy for project_decision_record is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_decision_record:M0 covering M0 (1 subject)"
          ],
          "key": "project_decision_record:M0.3",
          "name": "The audit reports zero project_decision_record gaps",
          "then": [
            "The audit reports zero project_decision_record gaps"
          ],
          "when": [
            "the remedy for project_decision_record is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M0",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for M0",
        "benefit": "the next conformance audit reports no project_decision_record gap for M0, so a P2 finding closes against evidence",
        "persona": "M0"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "no approved decision row names this project and no decision_record determination is recorded",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M0"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_decision_record:T20",
      "apply_to": "T20",
      "artefact": "decision_record",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T20.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T20.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T20.3"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule project_decision_record fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T20",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check project_decision_record:T20",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 3 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The decision row names the alternatives considered and the evidence",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero project_decision_record gaps",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "artefacts.json",
          "rule": "project_decision_record",
          "source": "snapshot",
          "subjects": [
            "T20"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T20.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T20 covering T20 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T20.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T20 covering T20 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T20.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T20 covering T20 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T20",
      "kind": "RECORD",
      "owner_project": "T20",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T20 covering T20 (1 subject)"
          ],
          "key": "project_decision_record:T20.1",
          "name": "Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record",
          "then": [
            "Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record"
          ],
          "when": [
            "the remedy for project_decision_record is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_decision_record:T20 covering T20 (1 subject)"
          ],
          "key": "project_decision_record:T20.2",
          "name": "The decision row names the alternatives considered and the evidence",
          "then": [
            "The decision row names the alternatives considered and the evidence"
          ],
          "when": [
            "the remedy for project_decision_record is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package project_decision_record:T20 covering T20 (1 subject)"
          ],
          "key": "project_decision_record:T20.3",
          "name": "The audit reports zero project_decision_record gaps",
          "then": [
            "The audit reports zero project_decision_record gaps"
          ],
          "when": [
            "the remedy for project_decision_record is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T20",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T20",
        "benefit": "the next conformance audit reports no project_decision_record gap for T20, so a P2 finding closes against evidence",
        "persona": "T20"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "no approved decision row names this project and no decision_record determination is recorded",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f:DESIGN-PUBLISH",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f:DESIGN-PUBLISH.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f:DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f: evidence the missing section(s) Links of Architecture Artifact Instance — Driver / Goal / Objective Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f:DESIGN-PUBLISH.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f: evidence the missing section(s) Links of Architecture Artifact Instance — Driver / Goal / Objective Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f: evidence the missing section(s) Links of Architecture Artifact Instance — Driver / Goal / Objective Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f:DESIGN-PUBLISH",
      "kind": "RECORD",
      "owner_project": "DESIGN-PUBLISH",
      "rule": "std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f:DESIGN-PUBLISH.1",
          "name": "std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f: evidence the missing section(s) Links of Architecture Artifact Instance — Driver / Goal / Objective Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f: evidence the missing section(s) Links of Architecture Artifact Instance — Driver / Goal / Objective Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "DESIGN-PUBLISH",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f for DESIGN-PUBLISH",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f gap for DESIGN-PUBLISH, so a P2 finding closes against evidence",
        "persona": "DESIGN-PUBLISH"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Driver / Goal / Objective Catalog — DESIGN-PUBLISH is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249be-51c9-7856-a334-571ce5ec8e2f",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "DESIGN-PUBLISH"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e:S02",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e:S02.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S02",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e:S02",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e: evidence the missing section(s) Links of Architecture Artifact Instance — Driver / Goal / Objective Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e:S02.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e: evidence the missing section(s) Links of Architecture Artifact Instance — Driver / Goal / Objective Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e:S02 covering S02 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e: evidence the missing section(s) Links of Architecture Artifact Instance — Driver / Goal / Objective Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e:S02",
      "kind": "RECORD",
      "owner_project": "S02",
      "rule": "std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e:S02 covering S02 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e:S02.1",
          "name": "std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e: evidence the missing section(s) Links of Architecture Artifact Instance — Driver / Goal / Objective Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e: evidence the missing section(s) Links of Architecture Artifact Instance — Driver / Goal / Objective Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S02",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e for S02",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e gap for S02, so a P2 finding closes against evidence",
        "persona": "S02"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Driver / Goal / Objective Catalog — S02 Skeleton (retrospective, 2026-11-21) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249be-86b8-7199-8ff0-fed7e070044e",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S02"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9:P0",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9:P0.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for P0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9:P0",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9: evidence the missing section(s) Links of Architecture Artifact Instance — Driver, goal and objective catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9:P0.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9: evidence the missing section(s) Links of Architecture Artifact Instance — Driver, goal and objective catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9:P0 covering P0 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9: evidence the missing section(s) Links of Architecture Artifact Instance — Driver, goal and objective catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9:P0",
      "kind": "RECORD",
      "owner_project": "P0",
      "rule": "std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9:P0 covering P0 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9:P0.1",
          "name": "std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9: evidence the missing section(s) Links of Architecture Artifact Instance — Driver, goal and objective catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9: evidence the missing section(s) Links of Architecture Artifact Instance — Driver, goal and objective catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "P0",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9 for P0",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9 gap for P0, so a P2 finding closes against evidence",
        "persona": "P0"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Driver, goal and objective catalogue — P0 (retrospective, U5a) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249be-bc3a-7c54-95e0-4222fc13b0c9",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0:T1",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0:T1.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0:T1",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0: evidence the missing section(s) Links of Architecture Artifact Instance — Driver/Goal/Objective Catalog — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0:T1.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0: evidence the missing section(s) Links of Architecture Artifact Instance — Driver/Goal/Objective Catalog — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0:T1 covering T1 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0: evidence the missing section(s) Links of Architecture Artifact Instance — Driver/Goal/Objective Catalog — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0:T1",
      "kind": "RECORD",
      "owner_project": "T1",
      "rule": "std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0:T1 covering T1 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0:T1.1",
          "name": "std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0: evidence the missing section(s) Links of Architecture Artifact Instance — Driver/Goal/Objective Catalog — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0: evidence the missing section(s) Links of Architecture Artifact Instance — Driver/Goal/Objective Catalog — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T1",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0 for T1",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0 gap for T1, so a P2 finding closes against evidence",
        "persona": "T1"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Driver/Goal/Objective Catalog — T1 Plan spine (Phase A) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249be-f025-79c1-be9d-ceb3b82a11f0",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T1"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef:T11",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef:T11.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T11",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef:T11",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef: evidence the missing section(s) Links of Architecture Artifact Instance — Driver/Goal/Objective Catalog — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef:T11.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef: evidence the missing section(s) Links of Architecture Artifact Instance — Driver/Goal/Objective Catalog — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef:T11 covering T11 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef: evidence the missing section(s) Links of Architecture Artifact Instance — Driver/Goal/Objective Catalog — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef:T11",
      "kind": "RECORD",
      "owner_project": "T11",
      "rule": "std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef:T11 covering T11 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef:T11.1",
          "name": "std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef: evidence the missing section(s) Links of Architecture Artifact Instance — Driver/Goal/Objective Catalog — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef: evidence the missing section(s) Links of Architecture Artifact Instance — Driver/Goal/Objective Catalog — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T11",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef for T11",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef gap for T11, so a P2 finding closes against evidence",
        "persona": "T11"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Driver/Goal/Objective Catalog — T11 Metrics, metering and maturity (Phase A) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249bf-24aa-7f94-932b-810032c7c4ef",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T11"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee:DESIGN-PUBLISH",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee:DESIGN-PUBLISH.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee:DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee:DESIGN-PUBLISH.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee:DESIGN-PUBLISH",
      "kind": "RECORD",
      "owner_project": "DESIGN-PUBLISH",
      "rule": "std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee:DESIGN-PUBLISH.1",
          "name": "std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "DESIGN-PUBLISH",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee for DESIGN-PUBLISH",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee gap for DESIGN-PUBLISH, so a P2 finding closes against evidence",
        "persona": "DESIGN-PUBLISH"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Requirements Catalog — DESIGN-PUBLISH is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249bf-9224-7122-9586-c716a0b091ee",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "DESIGN-PUBLISH"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611:S02",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611:S02.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S02",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611:S02",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611:S02.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611:S02 covering S02 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611:S02",
      "kind": "RECORD",
      "owner_project": "S02",
      "rule": "std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611:S02 covering S02 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611:S02.1",
          "name": "std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S02",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611 for S02",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611 gap for S02, so a P2 finding closes against evidence",
        "persona": "S02"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Requirements Catalog — S02 Skeleton (retrospective, 2026-11-21) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249bf-c648-721f-9eef-05bd9e250611",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S02"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c:T1",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c:T1.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c:T1",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c:T1.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c:T1 covering T1 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c:T1",
      "kind": "RECORD",
      "owner_project": "T1",
      "rule": "std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c:T1 covering T1 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c:T1.1",
          "name": "std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T1",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c for T1",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c gap for T1, so a P2 finding closes against evidence",
        "persona": "T1"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Requirements Catalog — T1 Plan spine (Phase A) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249bf-fb25-7edc-a4ed-9a0fbfcf201c",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T1"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29:T11",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29:T11.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T11",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29:T11",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29:T11.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29:T11 covering T11 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29:T11",
      "kind": "RECORD",
      "owner_project": "T11",
      "rule": "std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29:T11 covering T11 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29:T11.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements Catalog — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T11",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29 for T11",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29 gap for T11, so a P2 finding closes against evidence",
        "persona": "T11"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Requirements Catalog — T11 Metrics, metering and maturity (Phase A) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c0-3194-7d41-8700-3ff634e73f29",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T11"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45:P0",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45:P0.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for P0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45:P0",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45:P0.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45:P0 covering P0 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45:P0",
      "kind": "RECORD",
      "owner_project": "P0",
      "rule": "std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45:P0 covering P0 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45:P0.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45: evidence the missing section(s) Links of Architecture Artifact Instance — Requirements catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "P0",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45 for P0",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45 gap for P0, so a P2 finding closes against evidence",
        "persona": "P0"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Requirements catalogue — P0 (retrospective, U5a) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c0-6673-7ee6-ac51-f46e49201a45",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29:S04",
      "apply_to": "S04",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29:S04.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S04",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29:S04",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Driver, Goal and Objective Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29:S04.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Driver, Goal and Objective Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29:S04 covering S04 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Driver, Goal and Objective Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29:S04",
      "kind": "RECORD",
      "owner_project": "S04",
      "rule": "std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29:S04 covering S04 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29:S04.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Driver, Goal and Objective Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Driver, Goal and Objective Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S04",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29 for S04",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29 gap for S04, so a P2 finding closes against evidence",
        "persona": "S04"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S04 Driver, Goal and Objective Catalogue is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c0-9a43-7917-9f87-11edb6544c29",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S04"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce:S04",
      "apply_to": "S04",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce:S04.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S04",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce:S04",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Requirements Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce:S04.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Requirements Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce:S04 covering S04 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Requirements Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce:S04",
      "kind": "RECORD",
      "owner_project": "S04",
      "rule": "std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce:S04 covering S04 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce:S04.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Requirements Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Requirements Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S04",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce for S04",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce gap for S04, so a P2 finding closes against evidence",
        "persona": "S04"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S04 Requirements Catalogue is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c0-ceed-734b-944b-d8799c2011ce",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S04"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10:S04",
      "apply_to": "S04",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10:S04.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S04",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10:S04",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Stakeholder Map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10:S04.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Stakeholder Map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10:S04 covering S04 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Stakeholder Map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10:S04",
      "kind": "RECORD",
      "owner_project": "S04",
      "rule": "std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10:S04 covering S04 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10:S04.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Stakeholder Map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Stakeholder Map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S04",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10 for S04",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10 gap for S04, so a P2 finding closes against evidence",
        "persona": "S04"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S04 Stakeholder Map is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c1-03cc-79d9-a46d-e58801f80b10",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S04"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77:S04",
      "apply_to": "S04",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77:S04.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S04",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77:S04",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77: evidence the missing section(s) Links of Architecture Artifact Instance — S04 — Action registry solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77:S04.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77: evidence the missing section(s) Links of Architecture Artifact Instance — S04 — Action registry solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77:S04 covering S04 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77: evidence the missing section(s) Links of Architecture Artifact Instance — S04 — Action registry solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77:S04",
      "kind": "RECORD",
      "owner_project": "S04",
      "rule": "std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77:S04 covering S04 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77:S04.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77: evidence the missing section(s) Links of Architecture Artifact Instance — S04 — Action registry solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77: evidence the missing section(s) Links of Architecture Artifact Instance — S04 — Action registry solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S04",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77 for S04",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77 gap for S04, so a P2 finding closes against evidence",
        "persona": "S04"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S04 — Action registry solution concept is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c1-3910-7e1a-9ff8-0f3124a5da77",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S04"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28:DESIGN-PUBLISH",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28:DESIGN-PUBLISH.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28:DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28:DESIGN-PUBLISH.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28:DESIGN-PUBLISH",
      "kind": "RECORD",
      "owner_project": "DESIGN-PUBLISH",
      "rule": "std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28:DESIGN-PUBLISH.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "DESIGN-PUBLISH",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28 for DESIGN-PUBLISH",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28 gap for DESIGN-PUBLISH, so a P2 finding closes against evidence",
        "persona": "DESIGN-PUBLISH"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Stakeholder Map — DESIGN-PUBLISH is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c1-7163-7a88-a517-76af70766f28",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "DESIGN-PUBLISH"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e:S02",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e:S02.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S02",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e:S02",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e:S02.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e:S02 covering S02 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e:S02",
      "kind": "RECORD",
      "owner_project": "S02",
      "rule": "std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e:S02 covering S02 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e:S02.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S02",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e for S02",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e gap for S02, so a P2 finding closes against evidence",
        "persona": "S02"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Stakeholder Map — S02 Skeleton (retrospective, 2026-11-21) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c1-a5bc-7065-9607-b74ba5155a4e",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S02"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b:T1",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b:T1.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b:T1",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b:T1.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b:T1 covering T1 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b:T1",
      "kind": "RECORD",
      "owner_project": "T1",
      "rule": "std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b:T1 covering T1 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b:T1.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — T1 Plan spine (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T1",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b for T1",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b gap for T1, so a P2 finding closes against evidence",
        "persona": "T1"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Stakeholder Map — T1 Plan spine (Phase A) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c1-da96-792a-b2a2-cdc36d178a6b",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T1"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475:T11",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475:T11.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T11",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475:T11",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475:T11.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475:T11 covering T11 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475:T11",
      "kind": "RECORD",
      "owner_project": "T11",
      "rule": "std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475:T11 covering T11 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475:T11.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder Map — T11 Metrics, metering and maturity (Phase A) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T11",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475 for T11",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475 gap for T11, so a P2 finding closes against evidence",
        "persona": "T11"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Stakeholder Map — T11 Metrics, metering and maturity (Phase A) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c2-0f14-711a-9af3-9206c7f7a475",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T11"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161:P0",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161:P0.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for P0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161:P0",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder map — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161:P0.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder map — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161:P0 covering P0 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder map — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161:P0",
      "kind": "RECORD",
      "owner_project": "P0",
      "rule": "std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161:P0 covering P0 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161:P0.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder map — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161: evidence the missing section(s) Links of Architecture Artifact Instance — Stakeholder map — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "P0",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161 for P0",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161 gap for P0, so a P2 finding closes against evidence",
        "persona": "P0"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Stakeholder map — P0 (retrospective, U5a) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c2-4835-736e-9b50-7946c0c4c161",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a:S04",
      "apply_to": "S04",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a:S04.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S04",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a:S04",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a: evidence the missing section(s) Links of Architecture Artifact Instance — S04 — Action registry capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a:S04.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a: evidence the missing section(s) Links of Architecture Artifact Instance — S04 — Action registry capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a:S04 covering S04 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a: evidence the missing section(s) Links of Architecture Artifact Instance — S04 — Action registry capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a:S04",
      "kind": "RECORD",
      "owner_project": "S04",
      "rule": "std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a:S04 covering S04 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a:S04.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a: evidence the missing section(s) Links of Architecture Artifact Instance — S04 — Action registry capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a: evidence the missing section(s) Links of Architecture Artifact Instance — S04 — Action registry capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S04",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a for S04",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a gap for S04, so a P2 finding closes against evidence",
        "persona": "S04"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S04 — Action registry capability map is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c2-afa8-7299-a977-36b6a7ca6e8a",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S04"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b:S02",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b:S02.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S02",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b:S02",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity / Data Component Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b:S02.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity / Data Component Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b:S02 covering S02 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity / Data Component Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b:S02",
      "kind": "RECORD",
      "owner_project": "S02",
      "rule": "std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b:S02 covering S02 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b:S02.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity / Data Component Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity / Data Component Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S02",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b for S02",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b gap for S02, so a P2 finding closes against evidence",
        "persona": "S02"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Data Entity / Data Component Catalog — S02 Skeleton (retrospective, 2026-11-21) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c2-e07c-744e-be7d-cb5aab9a458b",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S02"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3:T1",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3:T1.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3:T1",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity/Data Component Catalog — T1 Plan spine (Phase C) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3:T1.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity/Data Component Catalog — T1 Plan spine (Phase C) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3:T1 covering T1 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity/Data Component Catalog — T1 Plan spine (Phase C) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3:T1",
      "kind": "RECORD",
      "owner_project": "T1",
      "rule": "std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3:T1 covering T1 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3:T1.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity/Data Component Catalog — T1 Plan spine (Phase C) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity/Data Component Catalog — T1 Plan spine (Phase C) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T1",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3 for T1",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3 gap for T1, so a P2 finding closes against evidence",
        "persona": "T1"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Data Entity/Data Component Catalog — T1 Plan spine (Phase C) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c3-541c-745b-9b67-5c634093d4b3",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T1"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257:T11",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257:T11.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T11",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257:T11",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity/Data Component Catalog — T11 Metrics, metering and maturity (Phase C) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257:T11.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity/Data Component Catalog — T11 Metrics, metering and maturity (Phase C) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257:T11 covering T11 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity/Data Component Catalog — T11 Metrics, metering and maturity (Phase C) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257:T11",
      "kind": "RECORD",
      "owner_project": "T11",
      "rule": "std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257:T11 covering T11 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257:T11.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity/Data Component Catalog — T11 Metrics, metering and maturity (Phase C) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity/Data Component Catalog — T11 Metrics, metering and maturity (Phase C) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T11",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257 for T11",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257 gap for T11, so a P2 finding closes against evidence",
        "persona": "T11"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Data Entity/Data Component Catalog — T11 Metrics, metering and maturity (Phase C) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c3-8c9e-787a-b15f-fb68651bb257",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T11"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db:P0",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db:P0.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for P0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db:P0",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db: evidence the missing section(s) Links of Architecture Artifact Instance — Data entity catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db:P0.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db: evidence the missing section(s) Links of Architecture Artifact Instance — Data entity catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db:P0 covering P0 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db: evidence the missing section(s) Links of Architecture Artifact Instance — Data entity catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db:P0",
      "kind": "RECORD",
      "owner_project": "P0",
      "rule": "std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db:P0 covering P0 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db:P0.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db: evidence the missing section(s) Links of Architecture Artifact Instance — Data entity catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db: evidence the missing section(s) Links of Architecture Artifact Instance — Data entity catalogue — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "P0",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db for P0",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db gap for P0, so a P2 finding closes against evidence",
        "persona": "P0"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Data entity catalogue — P0 (retrospective, U5a) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c3-c5f2-7c72-a89d-d2b43485d2db",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89:S04",
      "apply_to": "S04",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89:S04.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S04",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89:S04",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Data Entity Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89:S04.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Data Entity Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89:S04 covering S04 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Data Entity Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89:S04",
      "kind": "RECORD",
      "owner_project": "S04",
      "rule": "std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89:S04 covering S04 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89:S04.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Data Entity Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Data Entity Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S04",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89 for S04",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89 gap for S04, so a P2 finding closes against evidence",
        "persona": "S04"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S04 Data Entity Catalogue is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c3-fb5a-7d2c-ba88-60172dc1ff89",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S04"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3:DESIGN-PUBLISH",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3:DESIGN-PUBLISH.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3:DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity / Data Component Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3:DESIGN-PUBLISH.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity / Data Component Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity / Data Component Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3:DESIGN-PUBLISH",
      "kind": "RECORD",
      "owner_project": "DESIGN-PUBLISH",
      "rule": "std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3:DESIGN-PUBLISH.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity / Data Component Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3: evidence the missing section(s) Links of Architecture Artifact Instance — Data Entity / Data Component Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "DESIGN-PUBLISH",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3 for DESIGN-PUBLISH",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3 gap for DESIGN-PUBLISH, so a P2 finding closes against evidence",
        "persona": "DESIGN-PUBLISH"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Data Entity / Data Component Catalog — DESIGN-PUBLISH is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c4-3167-791a-ba77-e89e8a1817e3",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "DESIGN-PUBLISH"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861:S04",
      "apply_to": "S04",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861:S04.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S04",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861:S04",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Technology Standards Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861:S04.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Technology Standards Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861:S04 covering S04 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Technology Standards Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861:S04",
      "kind": "RECORD",
      "owner_project": "S04",
      "rule": "std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861:S04 covering S04 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861:S04.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Technology Standards Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861: evidence the missing section(s) Links of Architecture Artifact Instance — S04 Technology Standards Catalogue from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S04",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861 for S04",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861 gap for S04, so a P2 finding closes against evidence",
        "persona": "S04"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S04 Technology Standards Catalogue is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c4-69f5-7978-b218-3a5d7639a861",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S04"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4:S02",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4:S02.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S02",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4:S02",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4:S02.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4:S02 covering S02 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4:S02",
      "kind": "RECORD",
      "owner_project": "S02",
      "rule": "std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4:S02 covering S02 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4:S02.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — S02 Skeleton (retrospective, 2026-11-21) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S02",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4 for S02",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4 gap for S02, so a P2 finding closes against evidence",
        "persona": "S02"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Technology Standards Catalog — S02 Skeleton (retrospective, 2026-11-21) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c4-a37f-722a-8456-6acade27a2a4",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S02"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a:T1",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a:T1.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a:T1",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — T1 Plan spine (Phase D) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a:T1.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — T1 Plan spine (Phase D) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a:T1 covering T1 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — T1 Plan spine (Phase D) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a:T1",
      "kind": "RECORD",
      "owner_project": "T1",
      "rule": "std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a:T1 covering T1 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a:T1.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — T1 Plan spine (Phase D) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — T1 Plan spine (Phase D) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T1",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a for T1",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a gap for T1, so a P2 finding closes against evidence",
        "persona": "T1"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Technology Standards Catalog — T1 Plan spine (Phase D) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c4-dc3d-737d-ae2d-a2a6e418809a",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T1"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1:T11",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1:T11.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T11",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1:T11",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — T11 Metrics, metering and maturity (Phase D) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1:T11.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — T11 Metrics, metering and maturity (Phase D) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1:T11 covering T11 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — T11 Metrics, metering and maturity (Phase D) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1:T11",
      "kind": "RECORD",
      "owner_project": "T11",
      "rule": "std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1:T11 covering T11 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1:T11.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — T11 Metrics, metering and maturity (Phase D) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — T11 Metrics, metering and maturity (Phase D) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T11",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1 for T11",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1 gap for T11, so a P2 finding closes against evidence",
        "persona": "T11"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Technology Standards Catalog — T11 Metrics, metering and maturity (Phase D) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c5-11c7-73b5-88e4-15fad93f61c1",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T11"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47:P0",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47:P0.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for P0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47:P0",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47: evidence the missing section(s) Links of Architecture Artifact Instance — Technology standards — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47:P0.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47: evidence the missing section(s) Links of Architecture Artifact Instance — Technology standards — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47:P0 covering P0 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47: evidence the missing section(s) Links of Architecture Artifact Instance — Technology standards — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47:P0",
      "kind": "RECORD",
      "owner_project": "P0",
      "rule": "std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47:P0 covering P0 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47:P0.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47: evidence the missing section(s) Links of Architecture Artifact Instance — Technology standards — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47: evidence the missing section(s) Links of Architecture Artifact Instance — Technology standards — P0 (retrospective, U5a) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "P0",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47 for P0",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47 gap for P0, so a P2 finding closes against evidence",
        "persona": "P0"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Technology standards — P0 (retrospective, U5a) is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c5-46d3-7157-a315-831bba953c47",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688:DESIGN-PUBLISH",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688:DESIGN-PUBLISH.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688:DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688:DESIGN-PUBLISH.1\n  Scenario: std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688:DESIGN-PUBLISH",
      "kind": "RECORD",
      "owner_project": "DESIGN-PUBLISH",
      "rule": "std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688:DESIGN-PUBLISH.1",
          "name": "std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688: evidence the missing section(s) Links of Architecture Artifact Instance — Technology Standards Catalog — DESIGN-PUBLISH from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "DESIGN-PUBLISH",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688 for DESIGN-PUBLISH",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688 gap for DESIGN-PUBLISH, so a P2 finding closes against evidence",
        "persona": "DESIGN-PUBLISH"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Technology Standards Catalog — DESIGN-PUBLISH is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a249c5-7beb-7783-8b7a-c6b1e3065688",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "DESIGN-PUBLISH"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151:SPEC-V2",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151:SPEC-V2.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for SPEC-V2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151:SPEC-V2",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Tranche review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151:SPEC-V2.1\n  Scenario: std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Tranche review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151:SPEC-V2 covering SPEC-V2 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Tranche review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151:SPEC-V2",
      "kind": "RECORD",
      "owner_project": "SPEC-V2",
      "rule": "std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151:SPEC-V2 covering SPEC-V2 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151:SPEC-V2.1",
          "name": "std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Tranche review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Tranche review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "SPEC-V2",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151 for SPEC-V2",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151 gap for SPEC-V2, so a P2 finding closes against evidence",
        "persona": "SPEC-V2"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for SPEC-V2 — Tranche review is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a24d76-ea8e-7212-90fa-854be1fe7151",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "SPEC-V2"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19:T10",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19:T10.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T10",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19:T10",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19: evidence the missing section(s) Links of Architecture Artifact Instance — T10 — Programme cadence and tranche-review lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19:T10.1\n  Scenario: std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19: evidence the missing section(s) Links of Architecture Artifact Instance — T10 — Programme cadence and tranche-review lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19:T10 covering T10 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19: evidence the missing section(s) Links of Architecture Artifact Instance — T10 — Programme cadence and tranche-review lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19:T10",
      "kind": "RECORD",
      "owner_project": "T10",
      "rule": "std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19:T10 covering T10 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19:T10.1",
          "name": "std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19: evidence the missing section(s) Links of Architecture Artifact Instance — T10 — Programme cadence and tranche-review lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19: evidence the missing section(s) Links of Architecture Artifact Instance — T10 — Programme cadence and tranche-review lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T10",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19 for T10",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19 gap for T10, so a P2 finding closes against evidence",
        "persona": "T10"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for T10 — Programme cadence and tranche-review lifecycle is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a24d82-d2e3-77ee-9a50-6552c9292e19",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T10"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785:BLOG-PROGRAMME",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785:BLOG-PROGRAMME.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for BLOG-PROGRAMME",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785:BLOG-PROGRAMME",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Article production from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785:BLOG-PROGRAMME.1\n  Scenario: std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Article production from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Article production from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785:BLOG-PROGRAMME",
      "kind": "RECORD",
      "owner_project": "BLOG-PROGRAMME",
      "rule": "std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785:BLOG-PROGRAMME.1",
          "name": "std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Article production from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Article production from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "BLOG-PROGRAMME",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785 for BLOG-PROGRAMME",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785 gap for BLOG-PROGRAMME, so a P2 finding closes against evidence",
        "persona": "BLOG-PROGRAMME"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for BLOG-PROGRAMME — Article production is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "BLOG-PROGRAMME"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7:BLOG-PROGRAMME",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7:BLOG-PROGRAMME.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for BLOG-PROGRAMME",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7:BLOG-PROGRAMME",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Editorial review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7:BLOG-PROGRAMME.1\n  Scenario: std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Editorial review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Editorial review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7:BLOG-PROGRAMME",
      "kind": "RECORD",
      "owner_project": "BLOG-PROGRAMME",
      "rule": "std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7:BLOG-PROGRAMME.1",
          "name": "std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Editorial review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Editorial review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "BLOG-PROGRAMME",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7 for BLOG-PROGRAMME",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7 gap for BLOG-PROGRAMME, so a P2 finding closes against evidence",
        "persona": "BLOG-PROGRAMME"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for BLOG-PROGRAMME — Editorial review is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "BLOG-PROGRAMME"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b:BLOG-PROGRAMME",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b:BLOG-PROGRAMME.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for BLOG-PROGRAMME",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b:BLOG-PROGRAMME",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Publish and verify from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b:BLOG-PROGRAMME.1\n  Scenario: std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Publish and verify from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Publish and verify from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b:BLOG-PROGRAMME",
      "kind": "RECORD",
      "owner_project": "BLOG-PROGRAMME",
      "rule": "std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b:BLOG-PROGRAMME.1",
          "name": "std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Publish and verify from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Publish and verify from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "BLOG-PROGRAMME",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b for BLOG-PROGRAMME",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b gap for BLOG-PROGRAMME, so a P2 finding closes against evidence",
        "persona": "BLOG-PROGRAMME"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for BLOG-PROGRAMME — Publish and verify is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a24dc2-9385-7d69-a8e5-4c98b4eae30b",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "BLOG-PROGRAMME"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5:T20",
      "apply_to": "T20",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5:T20.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T20",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5:T20",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Stakeholder map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5",
              "section": "Document",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5:T20.1\n  Scenario: std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Stakeholder map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5:T20 covering T20 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Stakeholder map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5:T20",
      "kind": "RECORD",
      "owner_project": "T20",
      "rule": "std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5:T20 covering T20 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5:T20.1",
          "name": "std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Stakeholder map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Stakeholder map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T20",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5 for T20",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5 gap for T20, so a P2 finding closes against evidence",
        "persona": "T20"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for T20 — Stakeholder map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5",
                  "section": "Document",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863:T20",
      "apply_to": "T20",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863:T20.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T20",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863:T20",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Drivers, goals and objectives from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863",
              "section": "Document",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863:T20.1\n  Scenario: std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Drivers, goals and objectives from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863:T20 covering T20 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Drivers, goals and objectives from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863:T20",
      "kind": "RECORD",
      "owner_project": "T20",
      "rule": "std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863:T20 covering T20 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863:T20.1",
          "name": "std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Drivers, goals and objectives from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Drivers, goals and objectives from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T20",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863 for T20",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863 gap for T20, so a P2 finding closes against evidence",
        "persona": "T20"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for T20 — Drivers, goals and objectives is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863",
                  "section": "Document",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96:T20",
      "apply_to": "T20",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96:T20.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T20",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96:T20",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Requirements catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96",
              "section": "Document",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96:T20.1\n  Scenario: std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Requirements catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96:T20 covering T20 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Requirements catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96:T20",
      "kind": "RECORD",
      "owner_project": "T20",
      "rule": "std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96:T20 covering T20 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96:T20.1",
          "name": "std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Requirements catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Requirements catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T20",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96 for T20",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96 gap for T20, so a P2 finding closes against evidence",
        "persona": "T20"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for T20 — Requirements catalog is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96",
                  "section": "Document",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5:T20",
      "apply_to": "T20",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5:T20.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T20",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5:T20",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Data entity catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5",
              "section": "Document",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5:T20.1\n  Scenario: std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Data entity catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5:T20 covering T20 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Data entity catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5:T20",
      "kind": "RECORD",
      "owner_project": "T20",
      "rule": "std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5:T20 covering T20 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5:T20.1",
          "name": "std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Data entity catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Data entity catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T20",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5 for T20",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5 gap for T20, so a P2 finding closes against evidence",
        "persona": "T20"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for T20 — Data entity catalog is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5",
                  "section": "Document",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858:T20",
      "apply_to": "T20",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858:T20.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T20",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858:T20",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Technology standards from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858",
              "section": "Document",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858:T20.1\n  Scenario: std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Technology standards from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858:T20 covering T20 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Technology standards from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858:T20",
      "kind": "RECORD",
      "owner_project": "T20",
      "rule": "std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858:T20 covering T20 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858:T20.1",
          "name": "std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Technology standards from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858: evidence the missing section(s) Document of Architecture Artifact Instance — T20 — Technology standards from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T20",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858 for T20",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858 gap for T20, so a P2 finding closes against evidence",
        "persona": "T20"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for T20 — Technology standards is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858",
                  "section": "Document",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T20"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73:SPEC-V2",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73:SPEC-V2.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for SPEC-V2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73:SPEC-V2",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Delivery-unit lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73:SPEC-V2.1\n  Scenario: std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Delivery-unit lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73:SPEC-V2 covering SPEC-V2 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Delivery-unit lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73:SPEC-V2",
      "kind": "RECORD",
      "owner_project": "SPEC-V2",
      "rule": "std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73:SPEC-V2 covering SPEC-V2 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73:SPEC-V2.1",
          "name": "std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Delivery-unit lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Delivery-unit lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "SPEC-V2",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73 for SPEC-V2",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73 gap for SPEC-V2, so a P2 finding closes against evidence",
        "persona": "SPEC-V2"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for SPEC-V2 — Delivery-unit lifecycle is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a2521f-56e0-70be-b0fe-51aff70e6c73",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "SPEC-V2"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5:SPEC-V2",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5:SPEC-V2.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for SPEC-V2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.TCrjJK4td6/conformance/registers.json --rework-check std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5:SPEC-V2",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "1 subject(s) in one package",
          "met": true
        },
        {
          "criterion": "Testable",
          "evidence": "each of the 1 scenario(s) carries @verify",
          "met": true
        }
      ],
      "depends_on": [],
      "disposition": "rework",
      "dod": [
        {
          "evidence": "open — no receipt",
          "item": "std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Close gate from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5:SPEC-V2.1\n  Scenario: std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Close gate from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5:SPEC-V2 covering SPEC-V2 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Close gate from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5:SPEC-V2",
      "kind": "RECORD",
      "owner_project": "SPEC-V2",
      "rule": "std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5:SPEC-V2 covering SPEC-V2 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5:SPEC-V2.1",
          "name": "std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Close gate from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Close gate from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "SPEC-V2",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5 for SPEC-V2",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5 gap for SPEC-V2, so a P2 finding closes against evidence",
        "persona": "SPEC-V2"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for SPEC-V2 — Close gate is partial; missing required sections: Links.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-artifact-instance-01a25220-c225-734f-b320-ee4a43170ba5",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "SPEC-V2"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    }
  ],
  "schema": "conveyor-rework/v1",
  "scorecard": {
    "MSP": {
      "findings": 0,
      "gaps": 4,
      "p0": 0,
      "p1": 3,
      "p2": 1,
      "packages": 5,
      "rules": 14,
      "rules_clean": 12,
      "rules_with_gaps": 2,
      "suppressed": 0
    },
    "PMP": {
      "findings": 0,
      "gaps": 33,
      "p0": 0,
      "p1": 0,
      "p2": 33,
      "packages": 4,
      "rules": 1,
      "rules_clean": 0,
      "rules_with_gaps": 1,
      "suppressed": 0
    },
    "SAFe": {
      "findings": 0,
      "gaps": 0,
      "p0": 0,
      "p1": 0,
      "p2": 0,
      "packages": 0,
      "rules": 8,
      "rules_clean": 8,
      "rules_with_gaps": 0,
      "suppressed": 0
    },
    "SPEC": {
      "findings": 0,
      "gaps": 6,
      "p0": 0,
      "p1": 0,
      "p2": 6,
      "packages": 6,
      "rules": 8,
      "rules_clean": 6,
      "rules_with_gaps": 2,
      "suppressed": 0
    },
    "TOGAF": {
      "findings": 0,
      "gaps": 4,
      "p0": 0,
      "p1": 0,
      "p2": 4,
      "packages": 48,
      "rules": 11,
      "rules_clean": 10,
      "rules_with_gaps": 1,
      "suppressed": 0
    }
  },
  "snapshot": "docs/design/data",
  "summary": {
    "by_kind": {
      "RECORD": 63
    },
    "by_severity": {
      "P1": 4,
      "P2": 59
    },
    "by_standard": {
      "MSP": 5,
      "PMP": 4,
      "SPEC": 6,
      "TOGAF": 48
    },
    "by_status": {
      "open": 63
    },
    "duplicates": 0,
    "open": 63,
    "packages": 63,
    "resolved": 233,
    "subjects": 92,
    "suppressed": 0
  }
};
