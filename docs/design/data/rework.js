window.CONVEYOR_REWORK = {
  "generated_at": "2026-12-12T06:48:40.506471+00:00",
  "git_sha": "7c145fb41a67ec07fec922cd49beeb7c1fae7038",
  "packages": [
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_in_unauthorised_tranche:M0",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_in_unauthorised_tranche:M0",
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
          "reason": "proposed at the U1 baseline; accepted or amended in the authority-repair unit",
          "severity": "P1",
          "subject": "M0"
        }
      ],
      "title": "Authorise or re-plan a tranche that is delivering without a gate decision"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M0",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M0",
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
          "reason": "proposed at the U1 baseline; accepted or amended in the authority-repair unit",
          "severity": "P1",
          "subject": "M0"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:T20",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:T20",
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
          "reason": "proposed at the U1 baseline; accepted or amended in the authority-repair unit",
          "severity": "P1",
          "subject": "T20"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-safe-epic-coding-drill:CODING-DRILL",
      "apply_to": "CODING-DRILL",
      "artefact": "epic",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-safe-epic-coding-drill:CODING-DRILL.1"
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
          "evidence": "the rule std-safe-epic-coding-drill fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for CODING-DRILL",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-safe-epic-coding-drill:CODING-DRILL",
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
          "item": "std-safe-epic-coding-drill: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Live ladder proof: an agent provisions a repo in the coding tool. Throwaway probe. from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-safe-epic-coding-drill",
              "section": "Epic",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-safe-epic-coding-drill",
              "section": "Features",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-safe-epic-coding-drill",
              "section": "Enablers",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-safe-epic-coding-drill",
              "section": "WSJF",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-safe-epic-coding-drill",
          "source": "audit"
        }
      ],
      "feature": "Feature: SAFe artefact absent: epic\n\n  @verify=std-safe-epic-coding-drill:CODING-DRILL.1\n  Scenario: std-safe-epic-coding-drill: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Live ladder proof: an agent provisions a repo in the coding tool. Throwaway probe. from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-safe-epic-coding-drill:CODING-DRILL covering CODING-DRILL (1 subject)\n    When the remedy for std-safe-epic-coding-drill is applied\n    When the conformance audit runs again\n    Then std-safe-epic-coding-drill: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Live ladder proof: an agent provisions a repo in the coding tool. Throwaway probe. from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-safe-epic-coding-drill:CODING-DRILL",
      "kind": "RECORD",
      "owner_project": "CODING-DRILL",
      "rule": "std-safe-epic-coding-drill",
      "scenarios": [
        {
          "given": [
            "the package std-safe-epic-coding-drill:CODING-DRILL covering CODING-DRILL (1 subject)"
          ],
          "key": "std-safe-epic-coding-drill:CODING-DRILL.1",
          "name": "std-safe-epic-coding-drill: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Live ladder proof: an agent provisions a repo in the coding tool. Throwaway probe. from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-safe-epic-coding-drill: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Live ladder proof: an agent provisions a repo in the coding tool. Throwaway probe. from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-safe-epic-coding-drill is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "CODING-DRILL",
      "severity": "P1",
      "spec": "§8.2",
      "standard": "SAFe",
      "status": "open",
      "story": {
        "action": "remedy std-safe-epic-coding-drill for CODING-DRILL",
        "benefit": "the next conformance audit reports no std-safe-epic-coding-drill gap for CODING-DRILL, so a P1 finding closes against evidence",
        "persona": "CODING-DRILL"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The epic artefact for Live ladder proof: an agent provisions a repo in the coding tool. Throwaway probe. is absent; missing required sections: Epic, Features, Enablers, WSJF.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-safe-epic-coding-drill",
                  "section": "Epic",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-safe-epic-coding-drill",
                  "section": "Features",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-safe-epic-coding-drill",
                  "section": "Enablers",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-safe-epic-coding-drill",
                  "section": "WSJF",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-safe-epic-coding-drill",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "CODING-DRILL"
        }
      ],
      "title": "SAFe artefact absent: epic"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-safe-epic-s04:S04",
      "apply_to": "S04",
      "artefact": "epic",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-safe-epic-s04:S04.1"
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
          "evidence": "the rule std-safe-epic-s04 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for S04",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-safe-epic-s04:S04",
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
          "item": "std-safe-epic-s04: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Plan: docs/plans/slices/S04-action-registry.md from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-safe-epic-s04",
              "section": "Epic",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-safe-epic-s04",
              "section": "Features",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-safe-epic-s04",
              "section": "Enablers",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-safe-epic-s04",
              "section": "WSJF",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-safe-epic-s04",
          "source": "audit"
        }
      ],
      "feature": "Feature: SAFe artefact absent: epic\n\n  @verify=std-safe-epic-s04:S04.1\n  Scenario: std-safe-epic-s04: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Plan: docs/plans/slices/S04-action-registry.md from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-safe-epic-s04:S04 covering S04 (1 subject)\n    When the remedy for std-safe-epic-s04 is applied\n    When the conformance audit runs again\n    Then std-safe-epic-s04: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Plan: docs/plans/slices/S04-action-registry.md from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-safe-epic-s04:S04",
      "kind": "RECORD",
      "owner_project": "S04",
      "rule": "std-safe-epic-s04",
      "scenarios": [
        {
          "given": [
            "the package std-safe-epic-s04:S04 covering S04 (1 subject)"
          ],
          "key": "std-safe-epic-s04:S04.1",
          "name": "std-safe-epic-s04: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Plan: docs/plans/slices/S04-action-registry.md from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-safe-epic-s04: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Plan: docs/plans/slices/S04-action-registry.md from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-safe-epic-s04 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S04",
      "severity": "P1",
      "spec": "§8.2",
      "standard": "SAFe",
      "status": "open",
      "story": {
        "action": "remedy std-safe-epic-s04 for S04",
        "benefit": "the next conformance audit reports no std-safe-epic-s04 gap for S04, so a P1 finding closes against evidence",
        "persona": "S04"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The epic artefact for Plan: docs/plans/slices/S04-action-registry.md is absent; missing required sections: Epic, Features, Enablers, WSJF.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-safe-epic-s04",
                  "section": "Epic",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-safe-epic-s04",
                  "section": "Features",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-safe-epic-s04",
                  "section": "Enablers",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-safe-epic-s04",
                  "section": "WSJF",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-safe-epic-s04",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "S04"
        }
      ],
      "title": "SAFe artefact absent: epic"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-safe-epic-t3:T3",
      "apply_to": "T3",
      "artefact": "epic",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-safe-epic-t3:T3.1"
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
          "evidence": "the rule std-safe-epic-t3 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for T3",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-safe-epic-t3:T3",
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
          "item": "std-safe-epic-t3: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — SPEC_V2 slice T3 (docs/SPEC_V2.md §12) from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-safe-epic-t3",
              "section": "Epic",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-safe-epic-t3",
              "section": "Features",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-safe-epic-t3",
              "section": "Enablers",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-safe-epic-t3",
              "section": "WSJF",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-safe-epic-t3",
          "source": "audit"
        }
      ],
      "feature": "Feature: SAFe artefact absent: epic\n\n  @verify=std-safe-epic-t3:T3.1\n  Scenario: std-safe-epic-t3: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — SPEC_V2 slice T3 (docs/SPEC_V2.md §12) from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-safe-epic-t3:T3 covering T3 (1 subject)\n    When the remedy for std-safe-epic-t3 is applied\n    When the conformance audit runs again\n    Then std-safe-epic-t3: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — SPEC_V2 slice T3 (docs/SPEC_V2.md §12) from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-safe-epic-t3:T3",
      "kind": "RECORD",
      "owner_project": "T3",
      "rule": "std-safe-epic-t3",
      "scenarios": [
        {
          "given": [
            "the package std-safe-epic-t3:T3 covering T3 (1 subject)"
          ],
          "key": "std-safe-epic-t3:T3.1",
          "name": "std-safe-epic-t3: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — SPEC_V2 slice T3 (docs/SPEC_V2.md §12) from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-safe-epic-t3: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — SPEC_V2 slice T3 (docs/SPEC_V2.md §12) from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-safe-epic-t3 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "T3",
      "severity": "P1",
      "spec": "§8.2",
      "standard": "SAFe",
      "status": "open",
      "story": {
        "action": "remedy std-safe-epic-t3 for T3",
        "benefit": "the next conformance audit reports no std-safe-epic-t3 gap for T3, so a P1 finding closes against evidence",
        "persona": "T3"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The epic artefact for SPEC_V2 slice T3 (docs/SPEC_V2.md §12) is absent; missing required sections: Epic, Features, Enablers, WSJF.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-safe-epic-t3",
                  "section": "Epic",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-safe-epic-t3",
                  "section": "Features",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-safe-epic-t3",
                  "section": "Enablers",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-safe-epic-t3",
                  "section": "WSJF",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-safe-epic-t3",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "T3"
        }
      ],
      "title": "SAFe artefact absent: epic"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-safe-epic-website-prospects:WEBSITE-PROSPECTS",
      "apply_to": "WEBSITE-PROSPECTS",
      "artefact": "epic",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-safe-epic-website-prospects:WEBSITE-PROSPECTS.1"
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
          "evidence": "the rule std-safe-epic-website-prospects fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for WEBSITE-PROSPECTS",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-safe-epic-website-prospects:WEBSITE-PROSPECTS",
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
          "item": "std-safe-epic-website-prospects: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — WEBSITE-PROSPECTS from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-safe-epic-website-prospects",
              "section": "Epic",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-safe-epic-website-prospects",
              "section": "Features",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-safe-epic-website-prospects",
              "section": "Enablers",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-safe-epic-website-prospects",
              "section": "WSJF",
              "snapshot": [
                [
                  "artefacts.json",
                  "/documents",
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-safe-epic-website-prospects",
          "source": "audit"
        }
      ],
      "feature": "Feature: SAFe artefact absent: epic\n\n  @verify=std-safe-epic-website-prospects:WEBSITE-PROSPECTS.1\n  Scenario: std-safe-epic-website-prospects: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — WEBSITE-PROSPECTS from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-safe-epic-website-prospects:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)\n    When the remedy for std-safe-epic-website-prospects is applied\n    When the conformance audit runs again\n    Then std-safe-epic-website-prospects: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — WEBSITE-PROSPECTS from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-safe-epic-website-prospects:WEBSITE-PROSPECTS",
      "kind": "RECORD",
      "owner_project": "WEBSITE-PROSPECTS",
      "rule": "std-safe-epic-website-prospects",
      "scenarios": [
        {
          "given": [
            "the package std-safe-epic-website-prospects:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)"
          ],
          "key": "std-safe-epic-website-prospects:WEBSITE-PROSPECTS.1",
          "name": "std-safe-epic-website-prospects: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — WEBSITE-PROSPECTS from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-safe-epic-website-prospects: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — WEBSITE-PROSPECTS from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-safe-epic-website-prospects is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "WEBSITE-PROSPECTS",
      "severity": "P1",
      "spec": "§8.2",
      "standard": "SAFe",
      "status": "open",
      "story": {
        "action": "remedy std-safe-epic-website-prospects for WEBSITE-PROSPECTS",
        "benefit": "the next conformance audit reports no std-safe-epic-website-prospects gap for WEBSITE-PROSPECTS, so a P1 finding closes against evidence",
        "persona": "WEBSITE-PROSPECTS"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The epic artefact for WEBSITE-PROSPECTS is absent; missing required sections: Epic, Features, Enablers, WSJF.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-safe-epic-website-prospects",
                  "section": "Epic",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-safe-epic-website-prospects",
                  "section": "Features",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-safe-epic-website-prospects",
                  "section": "Enablers",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-safe-epic-website-prospects",
                  "section": "WSJF",
                  "snapshot": [
                    [
                      "artefacts.json",
                      "/documents",
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-safe-epic-website-prospects",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "WEBSITE-PROSPECTS"
        }
      ],
      "title": "SAFe artefact absent: epic"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_in_unauthorised_tranche:CODING-DRILL",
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
          "scenario": "project_in_unauthorised_tranche:CODING-DRILL.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_in_unauthorised_tranche:CODING-DRILL.2"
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
          "evidence": "closes a P2 gap for CODING-DRILL",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_in_unauthorised_tranche:CODING-DRILL",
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
            "CODING-DRILL"
          ]
        }
      ],
      "feature": "Feature: Authorise or re-plan a tranche that is delivering without a gate decision\n\n  @verify=project_in_unauthorised_tranche:CODING-DRILL.1\n  Scenario: The tranche has a recorded continue|pause|stop decision\n    Given the package project_in_unauthorised_tranche:CODING-DRILL covering CODING-DRILL (1 subject)\n    When the remedy for project_in_unauthorised_tranche is applied\n    When the conformance audit runs again\n    Then The tranche has a recorded continue|pause|stop decision\n\n  @verify=project_in_unauthorised_tranche:CODING-DRILL.2\n  Scenario: The audit reports no project_in_unauthorised_tranche gap for that tranche\n    Given the package project_in_unauthorised_tranche:CODING-DRILL covering CODING-DRILL (1 subject)\n    When the remedy for project_in_unauthorised_tranche is applied\n    When the conformance audit runs again\n    Then The audit reports no project_in_unauthorised_tranche gap for that tranche\n",
      "key": "project_in_unauthorised_tranche:CODING-DRILL",
      "kind": "RECORD",
      "owner_project": "T12",
      "rule": "project_in_unauthorised_tranche",
      "scenarios": [
        {
          "given": [
            "the package project_in_unauthorised_tranche:CODING-DRILL covering CODING-DRILL (1 subject)"
          ],
          "key": "project_in_unauthorised_tranche:CODING-DRILL.1",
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
            "the package project_in_unauthorised_tranche:CODING-DRILL covering CODING-DRILL (1 subject)"
          ],
          "key": "project_in_unauthorised_tranche:CODING-DRILL.2",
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
      "scope": "CODING-DRILL",
      "severity": "P2",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy project_in_unauthorised_tranche for CODING-DRILL",
        "benefit": "the next conformance audit reports no project_in_unauthorised_tranche gap for CODING-DRILL, so a P2 finding closes against evidence",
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
          "subject": "CODING-DRILL"
        }
      ],
      "title": "Authorise or re-plan a tranche that is delivering without a gate decision"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_in_unauthorised_tranche:WEBSITE-PROSPECTS",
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
          "scenario": "project_in_unauthorised_tranche:WEBSITE-PROSPECTS.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_in_unauthorised_tranche:WEBSITE-PROSPECTS.2"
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
          "evidence": "closes a P2 gap for WEBSITE-PROSPECTS",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_in_unauthorised_tranche:WEBSITE-PROSPECTS",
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
            "WEBSITE-PROSPECTS"
          ]
        }
      ],
      "feature": "Feature: Authorise or re-plan a tranche that is delivering without a gate decision\n\n  @verify=project_in_unauthorised_tranche:WEBSITE-PROSPECTS.1\n  Scenario: The tranche has a recorded continue|pause|stop decision\n    Given the package project_in_unauthorised_tranche:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)\n    When the remedy for project_in_unauthorised_tranche is applied\n    When the conformance audit runs again\n    Then The tranche has a recorded continue|pause|stop decision\n\n  @verify=project_in_unauthorised_tranche:WEBSITE-PROSPECTS.2\n  Scenario: The audit reports no project_in_unauthorised_tranche gap for that tranche\n    Given the package project_in_unauthorised_tranche:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)\n    When the remedy for project_in_unauthorised_tranche is applied\n    When the conformance audit runs again\n    Then The audit reports no project_in_unauthorised_tranche gap for that tranche\n",
      "key": "project_in_unauthorised_tranche:WEBSITE-PROSPECTS",
      "kind": "RECORD",
      "owner_project": "T12",
      "rule": "project_in_unauthorised_tranche",
      "scenarios": [
        {
          "given": [
            "the package project_in_unauthorised_tranche:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)"
          ],
          "key": "project_in_unauthorised_tranche:WEBSITE-PROSPECTS.1",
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
            "the package project_in_unauthorised_tranche:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)"
          ],
          "key": "project_in_unauthorised_tranche:WEBSITE-PROSPECTS.2",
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
      "scope": "WEBSITE-PROSPECTS",
      "severity": "P2",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy project_in_unauthorised_tranche for WEBSITE-PROSPECTS",
        "benefit": "the next conformance audit reports no project_in_unauthorised_tranche gap for WEBSITE-PROSPECTS, so a P2 finding closes against evidence",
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
          "subject": "WEBSITE-PROSPECTS"
        }
      ],
      "title": "Authorise or re-plan a tranche that is delivering without a gate decision"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M2",
      "apply_to": "PLATFORM",
      "artefact": "published_output",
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
          "scenario": "unpublished_declared_output:M2.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M2.2"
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
          "evidence": "closes a P2 gap for M2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M2",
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
            "M2"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:M2.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:M2 covering M2 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:M2.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:M2 covering M2 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:M2",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:M2 covering M2 (1 subject)"
          ],
          "key": "unpublished_declared_output:M2.1",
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
            "the package unpublished_declared_output:M2 covering M2 (1 subject)"
          ],
          "key": "unpublished_declared_output:M2.2",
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
      "scope": "M2",
      "severity": "P2",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for M2",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for M2, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "declared outputs are not published: acceptance-criteria, architecture-analysis, architecture-artifact, architecture-design, change-control, compliance-review, definition-of-done, definition-of-ready, delivery-contract, inception-analysis, project-baseline, project-brief, project-registers, project-wbs, statement-of-architecture-work, user-stories",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:BLOG-PROGRAMME",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:BLOG-PROGRAMME",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:CODING-DRILL",
      "apply_to": "CODING-DRILL",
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
          "scenario": "project_class_outputs:CODING-DRILL.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:CODING-DRILL.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:CODING-DRILL.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:CODING-DRILL.4"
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
          "evidence": "closes a P2 gap for CODING-DRILL",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:CODING-DRILL",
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
            "CODING-DRILL"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:CODING-DRILL.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:CODING-DRILL covering CODING-DRILL (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:CODING-DRILL.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:CODING-DRILL covering CODING-DRILL (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:CODING-DRILL.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:CODING-DRILL covering CODING-DRILL (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:CODING-DRILL.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:CODING-DRILL covering CODING-DRILL (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:CODING-DRILL",
      "kind": "RECORD",
      "owner_project": "CODING-DRILL",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:CODING-DRILL covering CODING-DRILL (1 subject)"
          ],
          "key": "project_class_outputs:CODING-DRILL.1",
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
            "the package project_class_outputs:CODING-DRILL covering CODING-DRILL (1 subject)"
          ],
          "key": "project_class_outputs:CODING-DRILL.2",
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
            "the package project_class_outputs:CODING-DRILL covering CODING-DRILL (1 subject)"
          ],
          "key": "project_class_outputs:CODING-DRILL.3",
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
            "the package project_class_outputs:CODING-DRILL covering CODING-DRILL (1 subject)"
          ],
          "key": "project_class_outputs:CODING-DRILL.4",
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
      "scope": "CODING-DRILL",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for CODING-DRILL",
        "benefit": "the next conformance audit reports no project_class_outputs gap for CODING-DRILL, so a P2 finding closes against evidence",
        "persona": "CODING-DRILL"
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
          "subject": "CODING-DRILL"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M0",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M0",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M2",
      "apply_to": "PLATFORM",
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
          "scenario": "project_class_outputs:M2.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M2.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M2.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M2.4"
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
          "evidence": "closes a P2 gap for M2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M2",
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
            "M2:acceptance-criteria",
            "M2:architecture-analysis",
            "M2:architecture-artifact",
            "M2:architecture-design",
            "M2:change-control",
            "M2:compliance-review",
            "M2:definition-of-done",
            "M2:definition-of-ready",
            "M2:delivery-contract",
            "M2:inception-analysis",
            "M2:project-baseline",
            "M2:project-brief",
            "M2:project-registers",
            "M2:project-wbs",
            "M2:statement-of-architecture-work",
            "M2:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M2.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M2 covering M2 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M2.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M2 covering M2 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M2.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M2 covering M2 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M2.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M2 covering M2 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M2",
      "kind": "RECORD",
      "owner_project": "M2",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M2 covering M2 (16 subjects)"
          ],
          "key": "project_class_outputs:M2.1",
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
            "the package project_class_outputs:M2 covering M2 (16 subjects)"
          ],
          "key": "project_class_outputs:M2.2",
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
            "the package project_class_outputs:M2 covering M2 (16 subjects)"
          ],
          "key": "project_class_outputs:M2.3",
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
            "the package project_class_outputs:M2 covering M2 (16 subjects)"
          ],
          "key": "project_class_outputs:M2.4",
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
      "scope": "M2",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for M2",
        "benefit": "the next conformance audit reports no project_class_outputs gap for M2, so a P2 finding closes against evidence",
        "persona": "M2"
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
          "subject": "M2:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:architecture-artifact"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:T20",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:T20",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:WEBSITE-PROSPECTS",
      "apply_to": "WEBSITE-PROSPECTS",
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
          "scenario": "project_class_outputs:WEBSITE-PROSPECTS.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:WEBSITE-PROSPECTS.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:WEBSITE-PROSPECTS.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:WEBSITE-PROSPECTS.4"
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
          "evidence": "closes a P2 gap for WEBSITE-PROSPECTS",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:WEBSITE-PROSPECTS",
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
            "WEBSITE-PROSPECTS"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:WEBSITE-PROSPECTS.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:WEBSITE-PROSPECTS.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:WEBSITE-PROSPECTS.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:WEBSITE-PROSPECTS.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:WEBSITE-PROSPECTS",
      "kind": "RECORD",
      "owner_project": "WEBSITE-PROSPECTS",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)"
          ],
          "key": "project_class_outputs:WEBSITE-PROSPECTS.1",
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
            "the package project_class_outputs:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)"
          ],
          "key": "project_class_outputs:WEBSITE-PROSPECTS.2",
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
            "the package project_class_outputs:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)"
          ],
          "key": "project_class_outputs:WEBSITE-PROSPECTS.3",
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
            "the package project_class_outputs:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)"
          ],
          "key": "project_class_outputs:WEBSITE-PROSPECTS.4",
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
      "scope": "WEBSITE-PROSPECTS",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for WEBSITE-PROSPECTS",
        "benefit": "the next conformance audit reports no project_class_outputs gap for WEBSITE-PROSPECTS, so a P2 finding closes against evidence",
        "persona": "WEBSITE-PROSPECTS"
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
          "subject": "WEBSITE-PROSPECTS"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check dependency_untyped:programme",
      "apply_to": "PLATFORM",
      "artefact": "project_dependency",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 1,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "applied to card 01a20ec6-c8c2-7235-8ccd-88ee6c92806f at 2026-11-24T18:17:19+00:00; awaiting the audit's clear",
          "met": false,
          "scenario": "dependency_untyped:programme.1"
        },
        {
          "evidence": "applied to card 01a20ec6-c8c2-7235-8ccd-88ee6c92806f at 2026-11-24T18:17:19+00:00; awaiting the audit's clear",
          "met": false,
          "scenario": "dependency_untyped:programme.2"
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
          "evidence": "the rule dependency_untyped fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for programme",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check dependency_untyped:programme",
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
          "evidence": "applied to card 01a20ec6-c8c2-7235-8ccd-88ee6c92806f at 2026-11-24T18:17:19+00:00; awaiting the audit's clear",
          "item": "Every edge carries blocks|needs|supersedes|informs, not an untyped declaration",
          "met": false
        },
        {
          "evidence": "applied to card 01a20ec6-c8c2-7235-8ccd-88ee6c92806f at 2026-11-24T18:17:19+00:00; awaiting the audit's clear",
          "item": "The audit reports zero dependency_untyped gaps",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "programme.json",
          "rule": "dependency_untyped",
          "source": "snapshot",
          "subjects": [
            "programme"
          ]
        }
      ],
      "feature": "Feature: Type the declared project dependencies\n\n  @verify=dependency_untyped:programme.1\n  Scenario: Every edge carries blocks|needs|supersedes|informs, not an untyped declaration\n    Given the package dependency_untyped:programme covering programme (1 subject)\n    When the remedy for dependency_untyped is applied\n    When the conformance audit runs again\n    Then Every edge carries blocks|needs|supersedes|informs, not an untyped declaration\n\n  @verify=dependency_untyped:programme.2\n  Scenario: The audit reports zero dependency_untyped gaps\n    Given the package dependency_untyped:programme covering programme (1 subject)\n    When the remedy for dependency_untyped is applied\n    When the conformance audit runs again\n    Then The audit reports zero dependency_untyped gaps\n",
      "key": "dependency_untyped:programme",
      "kind": "RECORD",
      "owner_project": "T12",
      "rule": "dependency_untyped",
      "scenarios": [
        {
          "given": [
            "the package dependency_untyped:programme covering programme (1 subject)"
          ],
          "key": "dependency_untyped:programme.1",
          "name": "Every edge carries blocks|needs|supersedes|informs, not an untyped declaration",
          "then": [
            "Every edge carries blocks|needs|supersedes|informs, not an untyped declaration"
          ],
          "when": [
            "the remedy for dependency_untyped is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package dependency_untyped:programme covering programme (1 subject)"
          ],
          "key": "dependency_untyped:programme.2",
          "name": "The audit reports zero dependency_untyped gaps",
          "then": [
            "The audit reports zero dependency_untyped gaps"
          ],
          "when": [
            "the remedy for dependency_untyped is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "programme",
      "severity": "P2",
      "spec": "§5.1",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy dependency_untyped for programme",
        "benefit": "the next conformance audit reports no dependency_untyped gap for programme, so a P2 finding closes against evidence",
        "persona": "T12"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "1 declared dependency edge(s) carry no blocks|needs|supersedes|informs kind",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "programme"
        }
      ],
      "title": "Type the declared project dependencies"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:CODING-DRILL",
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
          "scenario": "wbs_absent:CODING-DRILL.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "wbs_absent:CODING-DRILL.2"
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
          "evidence": "closes a P2 gap for CODING-DRILL",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:CODING-DRILL",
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
            "CODING-DRILL"
          ]
        }
      ],
      "feature": "Feature: Plan the project's WBS\n\n  @verify=wbs_absent:CODING-DRILL.1\n  Scenario: The project has a WBS with at least one work_package node carrying acceptance criteria\n    Given the package wbs_absent:CODING-DRILL covering CODING-DRILL (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The project has a WBS with at least one work_package node carrying acceptance criteria\n\n  @verify=wbs_absent:CODING-DRILL.2\n  Scenario: The audit reports no wbs_absent gap for the project\n    Given the package wbs_absent:CODING-DRILL covering CODING-DRILL (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The audit reports no wbs_absent gap for the project\n",
      "key": "wbs_absent:CODING-DRILL",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "wbs_absent",
      "scenarios": [
        {
          "given": [
            "the package wbs_absent:CODING-DRILL covering CODING-DRILL (1 subject)"
          ],
          "key": "wbs_absent:CODING-DRILL.1",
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
            "the package wbs_absent:CODING-DRILL covering CODING-DRILL (1 subject)"
          ],
          "key": "wbs_absent:CODING-DRILL.2",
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
      "scope": "CODING-DRILL",
      "severity": "P2",
      "spec": "§5.1",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy wbs_absent for CODING-DRILL",
        "benefit": "the next conformance audit reports no wbs_absent gap for CODING-DRILL, so a P2 finding closes against evidence",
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
          "subject": "CODING-DRILL"
        }
      ],
      "title": "Plan the project's WBS"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:M0",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:M0",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:T20",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:T20",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:WEBSITE-PROSPECTS",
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
          "scenario": "wbs_absent:WEBSITE-PROSPECTS.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "wbs_absent:WEBSITE-PROSPECTS.2"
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
          "evidence": "closes a P2 gap for WEBSITE-PROSPECTS",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:WEBSITE-PROSPECTS",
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
            "WEBSITE-PROSPECTS"
          ]
        }
      ],
      "feature": "Feature: Plan the project's WBS\n\n  @verify=wbs_absent:WEBSITE-PROSPECTS.1\n  Scenario: The project has a WBS with at least one work_package node carrying acceptance criteria\n    Given the package wbs_absent:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The project has a WBS with at least one work_package node carrying acceptance criteria\n\n  @verify=wbs_absent:WEBSITE-PROSPECTS.2\n  Scenario: The audit reports no wbs_absent gap for the project\n    Given the package wbs_absent:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The audit reports no wbs_absent gap for the project\n",
      "key": "wbs_absent:WEBSITE-PROSPECTS",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "wbs_absent",
      "scenarios": [
        {
          "given": [
            "the package wbs_absent:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)"
          ],
          "key": "wbs_absent:WEBSITE-PROSPECTS.1",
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
            "the package wbs_absent:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)"
          ],
          "key": "wbs_absent:WEBSITE-PROSPECTS.2",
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
      "scope": "WEBSITE-PROSPECTS",
      "severity": "P2",
      "spec": "§5.1",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy wbs_absent for WEBSITE-PROSPECTS",
        "benefit": "the next conformance audit reports no wbs_absent gap for WEBSITE-PROSPECTS, so a P2 finding closes against evidence",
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
          "subject": "WEBSITE-PROSPECTS"
        }
      ],
      "title": "Plan the project's WBS"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:BLOG-PROGRAMME",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:BLOG-PROGRAMME",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:CODING-DRILL",
      "apply_to": "CODING-DRILL",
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
          "scenario": "project_decision_record:CODING-DRILL.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:CODING-DRILL.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:CODING-DRILL.3"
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
          "evidence": "closes a P2 gap for CODING-DRILL",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:CODING-DRILL",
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
            "CODING-DRILL"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:CODING-DRILL.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:CODING-DRILL covering CODING-DRILL (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:CODING-DRILL.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:CODING-DRILL covering CODING-DRILL (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:CODING-DRILL.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:CODING-DRILL covering CODING-DRILL (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:CODING-DRILL",
      "kind": "RECORD",
      "owner_project": "CODING-DRILL",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:CODING-DRILL covering CODING-DRILL (1 subject)"
          ],
          "key": "project_decision_record:CODING-DRILL.1",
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
            "the package project_decision_record:CODING-DRILL covering CODING-DRILL (1 subject)"
          ],
          "key": "project_decision_record:CODING-DRILL.2",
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
            "the package project_decision_record:CODING-DRILL covering CODING-DRILL (1 subject)"
          ],
          "key": "project_decision_record:CODING-DRILL.3",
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
      "scope": "CODING-DRILL",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for CODING-DRILL",
        "benefit": "the next conformance audit reports no project_decision_record gap for CODING-DRILL, so a P2 finding closes against evidence",
        "persona": "CODING-DRILL"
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
          "subject": "CODING-DRILL"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M0",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M0",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M2",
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
          "scenario": "project_decision_record:M2.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M2.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M2.3"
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
          "evidence": "closes a P2 gap for M2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M2",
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
            "M2"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:M2.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:M2 covering M2 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:M2.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:M2 covering M2 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:M2.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:M2 covering M2 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:M2",
      "kind": "RECORD",
      "owner_project": "M2",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:M2 covering M2 (1 subject)"
          ],
          "key": "project_decision_record:M2.1",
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
            "the package project_decision_record:M2 covering M2 (1 subject)"
          ],
          "key": "project_decision_record:M2.2",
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
            "the package project_decision_record:M2 covering M2 (1 subject)"
          ],
          "key": "project_decision_record:M2.3",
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
      "scope": "M2",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for M2",
        "benefit": "the next conformance audit reports no project_decision_record gap for M2, so a P2 finding closes against evidence",
        "persona": "M2"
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
          "subject": "M2"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:T20",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:T20",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:WEBSITE-PROSPECTS",
      "apply_to": "WEBSITE-PROSPECTS",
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
          "scenario": "project_decision_record:WEBSITE-PROSPECTS.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:WEBSITE-PROSPECTS.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:WEBSITE-PROSPECTS.3"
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
          "evidence": "closes a P2 gap for WEBSITE-PROSPECTS",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:WEBSITE-PROSPECTS",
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
            "WEBSITE-PROSPECTS"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:WEBSITE-PROSPECTS.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:WEBSITE-PROSPECTS.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:WEBSITE-PROSPECTS.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:WEBSITE-PROSPECTS",
      "kind": "RECORD",
      "owner_project": "WEBSITE-PROSPECTS",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)"
          ],
          "key": "project_decision_record:WEBSITE-PROSPECTS.1",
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
            "the package project_decision_record:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)"
          ],
          "key": "project_decision_record:WEBSITE-PROSPECTS.2",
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
            "the package project_decision_record:WEBSITE-PROSPECTS covering WEBSITE-PROSPECTS (1 subject)"
          ],
          "key": "project_decision_record:WEBSITE-PROSPECTS.3",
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
      "scope": "WEBSITE-PROSPECTS",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for WEBSITE-PROSPECTS",
        "benefit": "the next conformance audit reports no project_decision_record gap for WEBSITE-PROSPECTS, so a P2 finding closes against evidence",
        "persona": "WEBSITE-PROSPECTS"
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
          "subject": "WEBSITE-PROSPECTS"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785:BLOG-PROGRAMME",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a24dc1-4e58-7933-8388-c27c83c48785:BLOG-PROGRAMME",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7:BLOG-PROGRAMME",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a24dc1-ed7a-7c6b-afd1-3ab3596c0ef7:BLOG-PROGRAMME",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5:T20",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a25031-00d1-7a2b-8ad4-4703fd7156c5:T20",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863:T20",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a25031-4050-7675-8617-fde9cf974863:T20",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96:T20",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a25031-a276-7687-b3a0-c0ca52f1de96:T20",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5:T20",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a25034-e2d0-7740-9f2e-85a75831a7a5:T20",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858:T20",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a25034-f203-76fa-bdaf-31380cda2858:T20",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150:M2",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150:M2.1"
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
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for M2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150:M2",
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
          "item": "std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Capability map and coverage partition (matrix) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150",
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
          "rule": "std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150:M2.1\n  Scenario: std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Capability map and coverage partition (matrix) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150:M2 covering M2 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Capability map and coverage partition (matrix) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150:M2",
      "kind": "RECORD",
      "owner_project": "M2",
      "rule": "std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150:M2 covering M2 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150:M2.1",
          "name": "std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Capability map and coverage partition (matrix) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Capability map and coverage partition (matrix) from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M2",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150 for M2",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150 gap for M2, so a P2 finding closes against evidence",
        "persona": "M2"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for M2 — Capability map and coverage partition (matrix) is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150",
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
              "rule": "std-togaf-architecture-artifact-instance-01a260fa-6e53-704a-96ce-2d3ef382b150",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0:BLOG-PROGRAMME",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0:BLOG-PROGRAMME.1"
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
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for BLOG-PROGRAMME",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0:BLOG-PROGRAMME",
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
          "item": "std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Publish and verify from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0",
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
          "rule": "std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0:BLOG-PROGRAMME.1\n  Scenario: std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Publish and verify from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Publish and verify from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0:BLOG-PROGRAMME",
      "kind": "RECORD",
      "owner_project": "BLOG-PROGRAMME",
      "rule": "std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0:BLOG-PROGRAMME covering BLOG-PROGRAMME (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0:BLOG-PROGRAMME.1",
          "name": "std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Publish and verify from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0: evidence the missing section(s) Links of Architecture Artifact Instance — BLOG-PROGRAMME — Publish and verify from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0 for BLOG-PROGRAMME",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0 gap for BLOG-PROGRAMME, so a P2 finding closes against evidence",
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
                  "artefact": "std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0",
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
              "rule": "std-togaf-architecture-artifact-instance-01a26147-f3d1-7ffc-9156-0982be143cd0",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675:M2",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675:M2.1"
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
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for M2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675:M2",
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
          "item": "std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Stakeholder map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675",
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
          "rule": "std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675:M2.1\n  Scenario: std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Stakeholder map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675:M2 covering M2 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Stakeholder map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675:M2",
      "kind": "RECORD",
      "owner_project": "M2",
      "rule": "std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675:M2 covering M2 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675:M2.1",
          "name": "std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Stakeholder map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Stakeholder map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M2",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675 for M2",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675 gap for M2, so a P2 finding closes against evidence",
        "persona": "M2"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for M2 — Stakeholder map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675",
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
              "rule": "std-togaf-architecture-artifact-instance-01a26171-bd78-7465-9a7d-3ee6adcae675",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c:M2",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c:M2.1"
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
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for M2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c:M2",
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
          "item": "std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Drivers, goals and objectives from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c",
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
          "rule": "std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c:M2.1\n  Scenario: std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Drivers, goals and objectives from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c:M2 covering M2 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Drivers, goals and objectives from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c:M2",
      "kind": "RECORD",
      "owner_project": "M2",
      "rule": "std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c:M2 covering M2 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c:M2.1",
          "name": "std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Drivers, goals and objectives from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Drivers, goals and objectives from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M2",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c for M2",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c gap for M2, so a P2 finding closes against evidence",
        "persona": "M2"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for M2 — Drivers, goals and objectives is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c",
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
              "rule": "std-togaf-architecture-artifact-instance-01a26171-c8dc-74c2-b9c9-4262f068335c",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4:M2",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4:M2.1"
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
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for M2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.Mjiz5YXpyA/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4:M2",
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
          "item": "std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Requirements catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4",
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
          "rule": "std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4:M2.1\n  Scenario: std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Requirements catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4:M2 covering M2 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Requirements catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4:M2",
      "kind": "RECORD",
      "owner_project": "M2",
      "rule": "std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4:M2 covering M2 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4:M2.1",
          "name": "std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Requirements catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4: evidence the missing section(s) Document of Architecture Artifact Instance — M2 — Requirements catalog from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M2",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4 for M2",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4 gap for M2, so a P2 finding closes against evidence",
        "persona": "M2"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for M2 — Requirements catalog is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4",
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
              "rule": "std-togaf-architecture-artifact-instance-01a26171-d450-7f9e-8a48-b726640d38c4",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    }
  ],
  "schema": "conveyor-rework/v1",
  "scorecard": {
    "MSP": {
      "findings": 0,
      "gaps": 6,
      "p0": 0,
      "p1": 3,
      "p2": 3,
      "packages": 6,
      "rules": 14,
      "rules_clean": 12,
      "rules_with_gaps": 2,
      "suppressed": 0
    },
    "PMP": {
      "findings": 0,
      "gaps": 50,
      "p0": 0,
      "p1": 0,
      "p2": 50,
      "packages": 6,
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
      "packages": 4,
      "rules": 8,
      "rules_clean": 8,
      "rules_with_gaps": 0,
      "suppressed": 0
    },
    "SPEC": {
      "findings": 0,
      "gaps": 5,
      "p0": 0,
      "p1": 0,
      "p2": 5,
      "packages": 5,
      "rules": 8,
      "rules_clean": 6,
      "rules_with_gaps": 2,
      "suppressed": 0
    },
    "TOGAF": {
      "findings": 0,
      "gaps": 6,
      "p0": 0,
      "p1": 0,
      "p2": 6,
      "packages": 18,
      "rules": 11,
      "rules_clean": 10,
      "rules_with_gaps": 1,
      "suppressed": 0
    }
  },
  "snapshot": "docs/design/data",
  "summary": {
    "by_kind": {
      "RECORD": 39
    },
    "by_severity": {
      "P1": 7,
      "P2": 32
    },
    "by_standard": {
      "MSP": 6,
      "PMP": 6,
      "SAFe": 4,
      "SPEC": 5,
      "TOGAF": 18
    },
    "by_status": {
      "open": 39
    },
    "duplicates": 0,
    "open": 39,
    "packages": 39,
    "resolved": 233,
    "subjects": 83,
    "suppressed": 0
  }
};
