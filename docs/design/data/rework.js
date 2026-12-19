window.CONVEYOR_REWORK = {
  "generated_at": "2026-12-18T17:11:17.022881+00:00",
  "git_sha": "e8e55be70dd111e8a83532858960434af875ed60",
  "packages": [
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check closed_without_closure_review:A1",
      "apply_to": "PLATFORM",
      "artefact": "closure_review",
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
          "scenario": "closed_without_closure_review:A1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "closed_without_closure_review:A1.2"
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
          "evidence": "the rule closed_without_closure_review fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P0 gap for A1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check closed_without_closure_review:A1",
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
          "item": "A closure review output is published for the project",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no closed_without_closure_review gap for the project",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "programme.json",
          "rule": "closed_without_closure_review",
          "source": "snapshot",
          "subjects": [
            "A1"
          ]
        }
      ],
      "feature": "Feature: Publish the project's closure review\n\n  @verify=closed_without_closure_review:A1.1\n  Scenario: A closure review output is published for the project\n    Given the package closed_without_closure_review:A1 covering A1 (1 subject)\n    When the remedy for closed_without_closure_review is applied\n    When the conformance audit runs again\n    Then A closure review output is published for the project\n\n  @verify=closed_without_closure_review:A1.2\n  Scenario: The audit reports no closed_without_closure_review gap for the project\n    Given the package closed_without_closure_review:A1 covering A1 (1 subject)\n    When the remedy for closed_without_closure_review is applied\n    When the conformance audit runs again\n    Then The audit reports no closed_without_closure_review gap for the project\n",
      "key": "closed_without_closure_review:A1",
      "kind": "RECORD",
      "owner_project": "A1",
      "rule": "closed_without_closure_review",
      "scenarios": [
        {
          "given": [
            "the package closed_without_closure_review:A1 covering A1 (1 subject)"
          ],
          "key": "closed_without_closure_review:A1.1",
          "name": "A closure review output is published for the project",
          "then": [
            "A closure review output is published for the project"
          ],
          "when": [
            "the remedy for closed_without_closure_review is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package closed_without_closure_review:A1 covering A1 (1 subject)"
          ],
          "key": "closed_without_closure_review:A1.2",
          "name": "The audit reports no closed_without_closure_review gap for the project",
          "then": [
            "The audit reports no closed_without_closure_review gap for the project"
          ],
          "when": [
            "the remedy for closed_without_closure_review is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "A1",
      "severity": "P0",
      "spec": "§8.4",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy closed_without_closure_review for A1",
        "benefit": "the next conformance audit reports no closed_without_closure_review gap for A1, so a P0 finding closes against evidence",
        "persona": "A1"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "project is closed but its closure review is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P0",
          "subject": "A1"
        }
      ],
      "title": "Publish the project's closure review"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check closed_without_closure_review:M1",
      "apply_to": "PLATFORM",
      "artefact": "closure_review",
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
          "scenario": "closed_without_closure_review:M1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "closed_without_closure_review:M1.2"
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
          "evidence": "the rule closed_without_closure_review fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P0 gap for M1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check closed_without_closure_review:M1",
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
          "item": "A closure review output is published for the project",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no closed_without_closure_review gap for the project",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "programme.json",
          "rule": "closed_without_closure_review",
          "source": "snapshot",
          "subjects": [
            "M1"
          ]
        }
      ],
      "feature": "Feature: Publish the project's closure review\n\n  @verify=closed_without_closure_review:M1.1\n  Scenario: A closure review output is published for the project\n    Given the package closed_without_closure_review:M1 covering M1 (1 subject)\n    When the remedy for closed_without_closure_review is applied\n    When the conformance audit runs again\n    Then A closure review output is published for the project\n\n  @verify=closed_without_closure_review:M1.2\n  Scenario: The audit reports no closed_without_closure_review gap for the project\n    Given the package closed_without_closure_review:M1 covering M1 (1 subject)\n    When the remedy for closed_without_closure_review is applied\n    When the conformance audit runs again\n    Then The audit reports no closed_without_closure_review gap for the project\n",
      "key": "closed_without_closure_review:M1",
      "kind": "RECORD",
      "owner_project": "M1",
      "rule": "closed_without_closure_review",
      "scenarios": [
        {
          "given": [
            "the package closed_without_closure_review:M1 covering M1 (1 subject)"
          ],
          "key": "closed_without_closure_review:M1.1",
          "name": "A closure review output is published for the project",
          "then": [
            "A closure review output is published for the project"
          ],
          "when": [
            "the remedy for closed_without_closure_review is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package closed_without_closure_review:M1 covering M1 (1 subject)"
          ],
          "key": "closed_without_closure_review:M1.2",
          "name": "The audit reports no closed_without_closure_review gap for the project",
          "then": [
            "The audit reports no closed_without_closure_review gap for the project"
          ],
          "when": [
            "the remedy for closed_without_closure_review is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M1",
      "severity": "P0",
      "spec": "§8.4",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy closed_without_closure_review for M1",
        "benefit": "the next conformance audit reports no closed_without_closure_review gap for M1, so a P0 finding closes against evidence",
        "persona": "M1"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "project is closed but its closure review is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P0",
          "subject": "M1"
        }
      ],
      "title": "Publish the project's closure review"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:A1",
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
          "scenario": "unpublished_declared_output:A1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:A1.2"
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
          "evidence": "closes a P1 gap for A1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:A1",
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
            "A1"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:A1.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:A1 covering A1 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:A1.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:A1 covering A1 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:A1",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:A1 covering A1 (1 subject)"
          ],
          "key": "unpublished_declared_output:A1.1",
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
            "the package unpublished_declared_output:A1 covering A1 (1 subject)"
          ],
          "key": "unpublished_declared_output:A1.2",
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
      "scope": "A1",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for A1",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for A1, so a P1 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "declared outputs are not published: acceptance-criteria, architecture-analysis, architecture-artifact, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, inception-analysis, project-baseline, project-brief, project-registers, project-wbs, statement-of-architecture-work, user-stories",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "A1"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:ASSET",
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
          "scenario": "unpublished_declared_output:ASSET.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:ASSET.2"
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
          "evidence": "closes a P1 gap for ASSET",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:ASSET",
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
            "ASSET"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:ASSET.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:ASSET covering ASSET (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:ASSET.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:ASSET covering ASSET (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:ASSET",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:ASSET covering ASSET (1 subject)"
          ],
          "key": "unpublished_declared_output:ASSET.1",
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
            "the package unpublished_declared_output:ASSET covering ASSET (1 subject)"
          ],
          "key": "unpublished_declared_output:ASSET.2",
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
      "scope": "ASSET",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for ASSET",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for ASSET, so a P1 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "declared outputs are not published: acceptance-criteria, architecture-analysis, architecture-artifact, architecture-design, change-control, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, inception-analysis, project-baseline, project-brief, project-registers, project-wbs, statement-of-architecture-work, user-stories",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "ASSET"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:C1",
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
          "scenario": "unpublished_declared_output:C1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:C1.2"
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
          "evidence": "closes a P1 gap for C1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:C1",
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
            "C1"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:C1.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:C1 covering C1 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:C1.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:C1 covering C1 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:C1",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:C1 covering C1 (1 subject)"
          ],
          "key": "unpublished_declared_output:C1.1",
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
            "the package unpublished_declared_output:C1 covering C1 (1 subject)"
          ],
          "key": "unpublished_declared_output:C1.2",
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
      "scope": "C1",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for C1",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for C1, so a P1 finding closes against evidence",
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
          "severity": "P1",
          "subject": "C1"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:C2",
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
          "scenario": "unpublished_declared_output:C2.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:C2.2"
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
          "evidence": "closes a P1 gap for C2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:C2",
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
            "C2"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:C2.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:C2 covering C2 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:C2.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:C2 covering C2 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:C2",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:C2 covering C2 (1 subject)"
          ],
          "key": "unpublished_declared_output:C2.1",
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
            "the package unpublished_declared_output:C2 covering C2 (1 subject)"
          ],
          "key": "unpublished_declared_output:C2.2",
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
      "scope": "C2",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for C2",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for C2, so a P1 finding closes against evidence",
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
          "severity": "P1",
          "subject": "C2"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:CONTENT",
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
          "scenario": "unpublished_declared_output:CONTENT.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:CONTENT.2"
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
          "evidence": "closes a P1 gap for CONTENT",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:CONTENT",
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
            "CONTENT"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:CONTENT.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:CONTENT covering CONTENT (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:CONTENT.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:CONTENT covering CONTENT (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:CONTENT",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:CONTENT covering CONTENT (1 subject)"
          ],
          "key": "unpublished_declared_output:CONTENT.1",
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
            "the package unpublished_declared_output:CONTENT covering CONTENT (1 subject)"
          ],
          "key": "unpublished_declared_output:CONTENT.2",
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
      "scope": "CONTENT",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for CONTENT",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for CONTENT, so a P1 finding closes against evidence",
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
          "severity": "P1",
          "subject": "CONTENT"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M1",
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
          "scenario": "unpublished_declared_output:M1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M1.2"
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
          "evidence": "closes a P1 gap for M1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M1",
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
            "M1"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:M1.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:M1 covering M1 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:M1.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:M1 covering M1 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:M1",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:M1 covering M1 (1 subject)"
          ],
          "key": "unpublished_declared_output:M1.1",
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
            "the package unpublished_declared_output:M1 covering M1 (1 subject)"
          ],
          "key": "unpublished_declared_output:M1.2",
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
      "scope": "M1",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for M1",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for M1, so a P1 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "declared outputs are not published: acceptance-criteria, architecture-analysis, architecture-artifact, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, inception-analysis, project-baseline, project-brief, project-registers, project-wbs, statement-of-architecture-work, user-stories",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "M1"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M3",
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
          "scenario": "unpublished_declared_output:M3.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M3.2"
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
          "evidence": "closes a P1 gap for M3",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M3",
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
            "M3"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:M3.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:M3 covering M3 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:M3.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:M3 covering M3 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:M3",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:M3 covering M3 (1 subject)"
          ],
          "key": "unpublished_declared_output:M3.1",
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
            "the package unpublished_declared_output:M3 covering M3 (1 subject)"
          ],
          "key": "unpublished_declared_output:M3.2",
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
      "scope": "M3",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for M3",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for M3, so a P1 finding closes against evidence",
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
          "severity": "P1",
          "subject": "M3"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M4",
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
          "scenario": "unpublished_declared_output:M4.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M4.2"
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
          "evidence": "closes a P1 gap for M4",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M4",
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
            "M4"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:M4.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:M4 covering M4 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:M4.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:M4 covering M4 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:M4",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:M4 covering M4 (1 subject)"
          ],
          "key": "unpublished_declared_output:M4.1",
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
            "the package unpublished_declared_output:M4 covering M4 (1 subject)"
          ],
          "key": "unpublished_declared_output:M4.2",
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
      "scope": "M4",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for M4",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for M4, so a P1 finding closes against evidence",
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
          "severity": "P1",
          "subject": "M4"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M5A",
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
          "scenario": "unpublished_declared_output:M5A.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M5A.2"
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
          "evidence": "closes a P1 gap for M5A",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M5A",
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
            "M5A"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:M5A.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:M5A covering M5A (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:M5A.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:M5A covering M5A (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:M5A",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:M5A covering M5A (1 subject)"
          ],
          "key": "unpublished_declared_output:M5A.1",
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
            "the package unpublished_declared_output:M5A covering M5A (1 subject)"
          ],
          "key": "unpublished_declared_output:M5A.2",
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
      "scope": "M5A",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for M5A",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for M5A, so a P1 finding closes against evidence",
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
          "severity": "P1",
          "subject": "M5A"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M5B",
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
          "scenario": "unpublished_declared_output:M5B.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M5B.2"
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
          "evidence": "closes a P1 gap for M5B",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M5B",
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
            "M5B"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:M5B.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:M5B covering M5B (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:M5B.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:M5B covering M5B (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:M5B",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:M5B covering M5B (1 subject)"
          ],
          "key": "unpublished_declared_output:M5B.1",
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
            "the package unpublished_declared_output:M5B covering M5B (1 subject)"
          ],
          "key": "unpublished_declared_output:M5B.2",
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
      "scope": "M5B",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for M5B",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for M5B, so a P1 finding closes against evidence",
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
          "severity": "P1",
          "subject": "M5B"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M5C",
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
          "scenario": "unpublished_declared_output:M5C.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M5C.2"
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
          "evidence": "closes a P1 gap for M5C",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M5C",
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
            "M5C"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:M5C.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:M5C covering M5C (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:M5C.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:M5C covering M5C (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:M5C",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:M5C covering M5C (1 subject)"
          ],
          "key": "unpublished_declared_output:M5C.1",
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
            "the package unpublished_declared_output:M5C covering M5C (1 subject)"
          ],
          "key": "unpublished_declared_output:M5C.2",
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
      "scope": "M5C",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for M5C",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for M5C, so a P1 finding closes against evidence",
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
          "severity": "P1",
          "subject": "M5C"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M5T",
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
          "scenario": "unpublished_declared_output:M5T.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M5T.2"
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
          "evidence": "closes a P1 gap for M5T",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M5T",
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
            "M5T"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:M5T.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:M5T covering M5T (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:M5T.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:M5T covering M5T (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:M5T",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:M5T covering M5T (1 subject)"
          ],
          "key": "unpublished_declared_output:M5T.1",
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
            "the package unpublished_declared_output:M5T covering M5T (1 subject)"
          ],
          "key": "unpublished_declared_output:M5T.2",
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
      "scope": "M5T",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for M5T",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for M5T, so a P1 finding closes against evidence",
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
          "severity": "P1",
          "subject": "M5T"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M5V",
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
          "scenario": "unpublished_declared_output:M5V.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M5V.2"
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
          "evidence": "closes a P1 gap for M5V",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M5V",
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
            "M5V"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:M5V.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:M5V covering M5V (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:M5V.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:M5V covering M5V (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:M5V",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:M5V covering M5V (1 subject)"
          ],
          "key": "unpublished_declared_output:M5V.1",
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
            "the package unpublished_declared_output:M5V covering M5V (1 subject)"
          ],
          "key": "unpublished_declared_output:M5V.2",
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
      "scope": "M5V",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for M5V",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for M5V, so a P1 finding closes against evidence",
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
          "severity": "P1",
          "subject": "M5V"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M8",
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
          "scenario": "unpublished_declared_output:M8.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M8.2"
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
          "evidence": "closes a P1 gap for M8",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M8",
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
            "M8"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:M8.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:M8 covering M8 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:M8.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:M8 covering M8 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:M8",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:M8 covering M8 (1 subject)"
          ],
          "key": "unpublished_declared_output:M8.1",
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
            "the package unpublished_declared_output:M8 covering M8 (1 subject)"
          ],
          "key": "unpublished_declared_output:M8.2",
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
      "scope": "M8",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for M8",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for M8, so a P1 finding closes against evidence",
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
          "severity": "P1",
          "subject": "M8"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:W1",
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
          "scenario": "unpublished_declared_output:W1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:W1.2"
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
          "evidence": "closes a P1 gap for W1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:W1",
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
            "W1"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:W1.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:W1 covering W1 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:W1.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:W1 covering W1 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:W1",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:W1 covering W1 (1 subject)"
          ],
          "key": "unpublished_declared_output:W1.1",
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
            "the package unpublished_declared_output:W1 covering W1 (1 subject)"
          ],
          "key": "unpublished_declared_output:W1.2",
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
      "scope": "W1",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for W1",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for W1, so a P1 finding closes against evidence",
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
          "severity": "P1",
          "subject": "W1"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check backlog_refinement_missing:tranche-15",
      "apply_to": "ASSET",
      "artefact": "programme_cadence",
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
          "scenario": "backlog_refinement_missing:tranche-15.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "backlog_refinement_missing:tranche-15.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "backlog_refinement_missing:tranche-15.3"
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
          "evidence": "the rule backlog_refinement_missing fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for tranche-15",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check backlog_refinement_missing:tranche-15",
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
          "item": "Every carrying tranche has a refinement cadence for its period",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The refinement is dated before the PI plan it feeds",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero backlog_refinement_missing gaps",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "msp.json",
          "rule": "backlog_refinement_missing",
          "source": "snapshot",
          "subjects": [
            "tranche 15"
          ]
        }
      ],
      "feature": "Feature: Refine the backlog before the PI plan\n\n  @verify=backlog_refinement_missing:tranche-15.1\n  Scenario: Every carrying tranche has a refinement cadence for its period\n    Given the package backlog_refinement_missing:tranche-15 covering tranche-15 (1 subject)\n    When the remedy for backlog_refinement_missing is applied\n    When the conformance audit runs again\n    Then Every carrying tranche has a refinement cadence for its period\n\n  @verify=backlog_refinement_missing:tranche-15.2\n  Scenario: The refinement is dated before the PI plan it feeds\n    Given the package backlog_refinement_missing:tranche-15 covering tranche-15 (1 subject)\n    When the remedy for backlog_refinement_missing is applied\n    When the conformance audit runs again\n    Then The refinement is dated before the PI plan it feeds\n\n  @verify=backlog_refinement_missing:tranche-15.3\n  Scenario: The audit reports zero backlog_refinement_missing gaps\n    Given the package backlog_refinement_missing:tranche-15 covering tranche-15 (1 subject)\n    When the remedy for backlog_refinement_missing is applied\n    When the conformance audit runs again\n    Then The audit reports zero backlog_refinement_missing gaps\n",
      "key": "backlog_refinement_missing:tranche-15",
      "kind": "RECORD",
      "owner_project": "T10",
      "rule": "backlog_refinement_missing",
      "scenarios": [
        {
          "given": [
            "the package backlog_refinement_missing:tranche-15 covering tranche-15 (1 subject)"
          ],
          "key": "backlog_refinement_missing:tranche-15.1",
          "name": "Every carrying tranche has a refinement cadence for its period",
          "then": [
            "Every carrying tranche has a refinement cadence for its period"
          ],
          "when": [
            "the remedy for backlog_refinement_missing is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package backlog_refinement_missing:tranche-15 covering tranche-15 (1 subject)"
          ],
          "key": "backlog_refinement_missing:tranche-15.2",
          "name": "The refinement is dated before the PI plan it feeds",
          "then": [
            "The refinement is dated before the PI plan it feeds"
          ],
          "when": [
            "the remedy for backlog_refinement_missing is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package backlog_refinement_missing:tranche-15 covering tranche-15 (1 subject)"
          ],
          "key": "backlog_refinement_missing:tranche-15.3",
          "name": "The audit reports zero backlog_refinement_missing gaps",
          "then": [
            "The audit reports zero backlog_refinement_missing gaps"
          ],
          "when": [
            "the remedy for backlog_refinement_missing is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "tranche-15",
      "severity": "P1",
      "spec": "§8.2",
      "standard": "SAFe",
      "status": "open",
      "story": {
        "action": "remedy backlog_refinement_missing for tranche-15",
        "benefit": "the next conformance audit reports no backlog_refinement_missing gap for tranche-15, so a P1 finding closes against evidence",
        "persona": "T10"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "the tranche has no refinement cadence for its period",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "tranche 15"
        }
      ],
      "title": "Refine the backlog before the PI plan"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check backlog_refinement_missing:tranche-16",
      "apply_to": "PLATFORM",
      "artefact": "programme_cadence",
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
          "scenario": "backlog_refinement_missing:tranche-16.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "backlog_refinement_missing:tranche-16.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "backlog_refinement_missing:tranche-16.3"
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
          "evidence": "the rule backlog_refinement_missing fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for tranche-16",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check backlog_refinement_missing:tranche-16",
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
          "item": "Every carrying tranche has a refinement cadence for its period",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The refinement is dated before the PI plan it feeds",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero backlog_refinement_missing gaps",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "msp.json",
          "rule": "backlog_refinement_missing",
          "source": "snapshot",
          "subjects": [
            "tranche 16"
          ]
        }
      ],
      "feature": "Feature: Refine the backlog before the PI plan\n\n  @verify=backlog_refinement_missing:tranche-16.1\n  Scenario: Every carrying tranche has a refinement cadence for its period\n    Given the package backlog_refinement_missing:tranche-16 covering tranche-16 (1 subject)\n    When the remedy for backlog_refinement_missing is applied\n    When the conformance audit runs again\n    Then Every carrying tranche has a refinement cadence for its period\n\n  @verify=backlog_refinement_missing:tranche-16.2\n  Scenario: The refinement is dated before the PI plan it feeds\n    Given the package backlog_refinement_missing:tranche-16 covering tranche-16 (1 subject)\n    When the remedy for backlog_refinement_missing is applied\n    When the conformance audit runs again\n    Then The refinement is dated before the PI plan it feeds\n\n  @verify=backlog_refinement_missing:tranche-16.3\n  Scenario: The audit reports zero backlog_refinement_missing gaps\n    Given the package backlog_refinement_missing:tranche-16 covering tranche-16 (1 subject)\n    When the remedy for backlog_refinement_missing is applied\n    When the conformance audit runs again\n    Then The audit reports zero backlog_refinement_missing gaps\n",
      "key": "backlog_refinement_missing:tranche-16",
      "kind": "RECORD",
      "owner_project": "T10",
      "rule": "backlog_refinement_missing",
      "scenarios": [
        {
          "given": [
            "the package backlog_refinement_missing:tranche-16 covering tranche-16 (1 subject)"
          ],
          "key": "backlog_refinement_missing:tranche-16.1",
          "name": "Every carrying tranche has a refinement cadence for its period",
          "then": [
            "Every carrying tranche has a refinement cadence for its period"
          ],
          "when": [
            "the remedy for backlog_refinement_missing is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package backlog_refinement_missing:tranche-16 covering tranche-16 (1 subject)"
          ],
          "key": "backlog_refinement_missing:tranche-16.2",
          "name": "The refinement is dated before the PI plan it feeds",
          "then": [
            "The refinement is dated before the PI plan it feeds"
          ],
          "when": [
            "the remedy for backlog_refinement_missing is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package backlog_refinement_missing:tranche-16 covering tranche-16 (1 subject)"
          ],
          "key": "backlog_refinement_missing:tranche-16.3",
          "name": "The audit reports zero backlog_refinement_missing gaps",
          "then": [
            "The audit reports zero backlog_refinement_missing gaps"
          ],
          "when": [
            "the remedy for backlog_refinement_missing is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "tranche-16",
      "severity": "P1",
      "spec": "§8.2",
      "standard": "SAFe",
      "status": "open",
      "story": {
        "action": "remedy backlog_refinement_missing for tranche-16",
        "benefit": "the next conformance audit reports no backlog_refinement_missing gap for tranche-16, so a P1 finding closes against evidence",
        "persona": "T10"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "the tranche has no refinement cadence for its period",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "tranche 16"
        }
      ],
      "title": "Refine the backlog before the PI plan"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check pi_cadence_missing:tranche-15",
      "apply_to": "ASSET",
      "artefact": "programme_cadence",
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
          "scenario": "pi_cadence_missing:tranche-15.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "pi_cadence_missing:tranche-15.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "pi_cadence_missing:tranche-15.3"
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
          "evidence": "the rule pi_cadence_missing fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for tranche-15",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check pi_cadence_missing:tranche-15",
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
          "item": "A programme_cadence row of kind pi exists for each tranche that carries projects",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The cadence names the tranche's period or number",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero pi_cadence_missing gaps",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "msp.json",
          "rule": "pi_cadence_missing",
          "source": "snapshot",
          "subjects": [
            "tranche 15"
          ]
        }
      ],
      "feature": "Feature: Give every carrying tranche a PI cadence\n\n  @verify=pi_cadence_missing:tranche-15.1\n  Scenario: A programme_cadence row of kind pi exists for each tranche that carries projects\n    Given the package pi_cadence_missing:tranche-15 covering tranche-15 (1 subject)\n    When the remedy for pi_cadence_missing is applied\n    When the conformance audit runs again\n    Then A programme_cadence row of kind pi exists for each tranche that carries projects\n\n  @verify=pi_cadence_missing:tranche-15.2\n  Scenario: The cadence names the tranche's period or number\n    Given the package pi_cadence_missing:tranche-15 covering tranche-15 (1 subject)\n    When the remedy for pi_cadence_missing is applied\n    When the conformance audit runs again\n    Then The cadence names the tranche's period or number\n\n  @verify=pi_cadence_missing:tranche-15.3\n  Scenario: The audit reports zero pi_cadence_missing gaps\n    Given the package pi_cadence_missing:tranche-15 covering tranche-15 (1 subject)\n    When the remedy for pi_cadence_missing is applied\n    When the conformance audit runs again\n    Then The audit reports zero pi_cadence_missing gaps\n",
      "key": "pi_cadence_missing:tranche-15",
      "kind": "RECORD",
      "owner_project": "T10",
      "rule": "pi_cadence_missing",
      "scenarios": [
        {
          "given": [
            "the package pi_cadence_missing:tranche-15 covering tranche-15 (1 subject)"
          ],
          "key": "pi_cadence_missing:tranche-15.1",
          "name": "A programme_cadence row of kind pi exists for each tranche that carries projects",
          "then": [
            "A programme_cadence row of kind pi exists for each tranche that carries projects"
          ],
          "when": [
            "the remedy for pi_cadence_missing is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package pi_cadence_missing:tranche-15 covering tranche-15 (1 subject)"
          ],
          "key": "pi_cadence_missing:tranche-15.2",
          "name": "The cadence names the tranche's period or number",
          "then": [
            "The cadence names the tranche's period or number"
          ],
          "when": [
            "the remedy for pi_cadence_missing is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package pi_cadence_missing:tranche-15 covering tranche-15 (1 subject)"
          ],
          "key": "pi_cadence_missing:tranche-15.3",
          "name": "The audit reports zero pi_cadence_missing gaps",
          "then": [
            "The audit reports zero pi_cadence_missing gaps"
          ],
          "when": [
            "the remedy for pi_cadence_missing is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "tranche-15",
      "severity": "P1",
      "spec": "§8.2",
      "standard": "SAFe",
      "status": "open",
      "story": {
        "action": "remedy pi_cadence_missing for tranche-15",
        "benefit": "the next conformance audit reports no pi_cadence_missing gap for tranche-15, so a P1 finding closes against evidence",
        "persona": "T10"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "the tranche carries projects but has no PI cadence for its period",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "tranche 15"
        }
      ],
      "title": "Give every carrying tranche a PI cadence"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check pi_cadence_missing:tranche-16",
      "apply_to": "PLATFORM",
      "artefact": "programme_cadence",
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
          "scenario": "pi_cadence_missing:tranche-16.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "pi_cadence_missing:tranche-16.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "pi_cadence_missing:tranche-16.3"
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
          "evidence": "the rule pi_cadence_missing fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for tranche-16",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check pi_cadence_missing:tranche-16",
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
          "item": "A programme_cadence row of kind pi exists for each tranche that carries projects",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The cadence names the tranche's period or number",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero pi_cadence_missing gaps",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "msp.json",
          "rule": "pi_cadence_missing",
          "source": "snapshot",
          "subjects": [
            "tranche 16"
          ]
        }
      ],
      "feature": "Feature: Give every carrying tranche a PI cadence\n\n  @verify=pi_cadence_missing:tranche-16.1\n  Scenario: A programme_cadence row of kind pi exists for each tranche that carries projects\n    Given the package pi_cadence_missing:tranche-16 covering tranche-16 (1 subject)\n    When the remedy for pi_cadence_missing is applied\n    When the conformance audit runs again\n    Then A programme_cadence row of kind pi exists for each tranche that carries projects\n\n  @verify=pi_cadence_missing:tranche-16.2\n  Scenario: The cadence names the tranche's period or number\n    Given the package pi_cadence_missing:tranche-16 covering tranche-16 (1 subject)\n    When the remedy for pi_cadence_missing is applied\n    When the conformance audit runs again\n    Then The cadence names the tranche's period or number\n\n  @verify=pi_cadence_missing:tranche-16.3\n  Scenario: The audit reports zero pi_cadence_missing gaps\n    Given the package pi_cadence_missing:tranche-16 covering tranche-16 (1 subject)\n    When the remedy for pi_cadence_missing is applied\n    When the conformance audit runs again\n    Then The audit reports zero pi_cadence_missing gaps\n",
      "key": "pi_cadence_missing:tranche-16",
      "kind": "RECORD",
      "owner_project": "T10",
      "rule": "pi_cadence_missing",
      "scenarios": [
        {
          "given": [
            "the package pi_cadence_missing:tranche-16 covering tranche-16 (1 subject)"
          ],
          "key": "pi_cadence_missing:tranche-16.1",
          "name": "A programme_cadence row of kind pi exists for each tranche that carries projects",
          "then": [
            "A programme_cadence row of kind pi exists for each tranche that carries projects"
          ],
          "when": [
            "the remedy for pi_cadence_missing is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package pi_cadence_missing:tranche-16 covering tranche-16 (1 subject)"
          ],
          "key": "pi_cadence_missing:tranche-16.2",
          "name": "The cadence names the tranche's period or number",
          "then": [
            "The cadence names the tranche's period or number"
          ],
          "when": [
            "the remedy for pi_cadence_missing is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package pi_cadence_missing:tranche-16 covering tranche-16 (1 subject)"
          ],
          "key": "pi_cadence_missing:tranche-16.3",
          "name": "The audit reports zero pi_cadence_missing gaps",
          "then": [
            "The audit reports zero pi_cadence_missing gaps"
          ],
          "when": [
            "the remedy for pi_cadence_missing is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "tranche-16",
      "severity": "P1",
      "spec": "§8.2",
      "standard": "SAFe",
      "status": "open",
      "story": {
        "action": "remedy pi_cadence_missing for tranche-16",
        "benefit": "the next conformance audit reports no pi_cadence_missing gap for tranche-16, so a P1 finding closes against evidence",
        "persona": "T10"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "the tranche carries projects but has no PI cadence for its period",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "tranche 16"
        }
      ],
      "title": "Give every carrying tranche a PI cadence"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check pi_objectives_missing:tranche-15",
      "apply_to": "ASSET",
      "artefact": "pi-objectives",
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
          "scenario": "pi_objectives_missing:tranche-15.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "pi_objectives_missing:tranche-15.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "pi_objectives_missing:tranche-15.3"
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
          "evidence": "the rule pi_objectives_missing fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for tranche-15",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check pi_objectives_missing:tranche-15",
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
          "item": "Every authorised tranche has a published pi-objectives output naming that tranche",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The objectives are published with the PI plan, not after delivery",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero pi_objectives_missing gaps",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "programme.json",
          "rule": "pi_objectives_missing",
          "source": "snapshot",
          "subjects": [
            "tranche 15 PI"
          ]
        }
      ],
      "feature": "Feature: Publish the PI objectives with the plan\n\n  @verify=pi_objectives_missing:tranche-15.1\n  Scenario: Every authorised tranche has a published pi-objectives output naming that tranche\n    Given the package pi_objectives_missing:tranche-15 covering tranche-15 (1 subject)\n    When the remedy for pi_objectives_missing is applied\n    When the conformance audit runs again\n    Then Every authorised tranche has a published pi-objectives output naming that tranche\n\n  @verify=pi_objectives_missing:tranche-15.2\n  Scenario: The objectives are published with the PI plan, not after delivery\n    Given the package pi_objectives_missing:tranche-15 covering tranche-15 (1 subject)\n    When the remedy for pi_objectives_missing is applied\n    When the conformance audit runs again\n    Then The objectives are published with the PI plan, not after delivery\n\n  @verify=pi_objectives_missing:tranche-15.3\n  Scenario: The audit reports zero pi_objectives_missing gaps\n    Given the package pi_objectives_missing:tranche-15 covering tranche-15 (1 subject)\n    When the remedy for pi_objectives_missing is applied\n    When the conformance audit runs again\n    Then The audit reports zero pi_objectives_missing gaps\n",
      "key": "pi_objectives_missing:tranche-15",
      "kind": "RECORD",
      "owner_project": "T10",
      "rule": "pi_objectives_missing",
      "scenarios": [
        {
          "given": [
            "the package pi_objectives_missing:tranche-15 covering tranche-15 (1 subject)"
          ],
          "key": "pi_objectives_missing:tranche-15.1",
          "name": "Every authorised tranche has a published pi-objectives output naming that tranche",
          "then": [
            "Every authorised tranche has a published pi-objectives output naming that tranche"
          ],
          "when": [
            "the remedy for pi_objectives_missing is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package pi_objectives_missing:tranche-15 covering tranche-15 (1 subject)"
          ],
          "key": "pi_objectives_missing:tranche-15.2",
          "name": "The objectives are published with the PI plan, not after delivery",
          "then": [
            "The objectives are published with the PI plan, not after delivery"
          ],
          "when": [
            "the remedy for pi_objectives_missing is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package pi_objectives_missing:tranche-15 covering tranche-15 (1 subject)"
          ],
          "key": "pi_objectives_missing:tranche-15.3",
          "name": "The audit reports zero pi_objectives_missing gaps",
          "then": [
            "The audit reports zero pi_objectives_missing gaps"
          ],
          "when": [
            "the remedy for pi_objectives_missing is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "tranche-15",
      "severity": "P1",
      "spec": "§8.2",
      "standard": "SAFe",
      "status": "open",
      "story": {
        "action": "remedy pi_objectives_missing for tranche-15",
        "benefit": "the next conformance audit reports no pi_objectives_missing gap for tranche-15, so a P1 finding closes against evidence",
        "persona": "T10"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "the PI carried by an authorised tranche has no published pi-objectives output",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "tranche 15 PI"
        }
      ],
      "title": "Publish the PI objectives with the plan"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-safe-epic-blog-b-023-visual-management-visible-without-asking:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "apply_to": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "artefact": "epic",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-safe-epic-blog-b-023-visual-management-visible-without-asking:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1"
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
          "evidence": "the rule std-safe-epic-blog-b-023-visual-management-visible-without-asking fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check std-safe-epic-blog-b-023-visual-management-visible-without-asking:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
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
          "item": "std-safe-epic-blog-b-023-visual-management-visible-without-asking: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Commissioned from docs/blog/BACKLOG.md row B-023. from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-safe-epic-blog-b-023-visual-management-visible-without-asking",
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
              "artefact": "std-safe-epic-blog-b-023-visual-management-visible-without-asking",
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
              "artefact": "std-safe-epic-blog-b-023-visual-management-visible-without-asking",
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
              "artefact": "std-safe-epic-blog-b-023-visual-management-visible-without-asking",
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
          "rule": "std-safe-epic-blog-b-023-visual-management-visible-without-asking",
          "source": "audit"
        }
      ],
      "feature": "Feature: SAFe artefact absent: epic\n\n  @verify=std-safe-epic-blog-b-023-visual-management-visible-without-asking:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1\n  Scenario: std-safe-epic-blog-b-023-visual-management-visible-without-asking: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Commissioned from docs/blog/BACKLOG.md row B-023. from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-safe-epic-blog-b-023-visual-management-visible-without-asking:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)\n    When the remedy for std-safe-epic-blog-b-023-visual-management-visible-without-asking is applied\n    When the conformance audit runs again\n    Then std-safe-epic-blog-b-023-visual-management-visible-without-asking: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Commissioned from docs/blog/BACKLOG.md row B-023. from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-safe-epic-blog-b-023-visual-management-visible-without-asking:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "kind": "RECORD",
      "owner_project": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "rule": "std-safe-epic-blog-b-023-visual-management-visible-without-asking",
      "scenarios": [
        {
          "given": [
            "the package std-safe-epic-blog-b-023-visual-management-visible-without-asking:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)"
          ],
          "key": "std-safe-epic-blog-b-023-visual-management-visible-without-asking:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1",
          "name": "std-safe-epic-blog-b-023-visual-management-visible-without-asking: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Commissioned from docs/blog/BACKLOG.md row B-023. from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-safe-epic-blog-b-023-visual-management-visible-without-asking: evidence the missing section(s) Epic, Features, Enablers, WSJF of Epic — Commissioned from docs/blog/BACKLOG.md row B-023. from artefacts.json#/documents, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-safe-epic-blog-b-023-visual-management-visible-without-asking is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "severity": "P1",
      "spec": "§8.2",
      "standard": "SAFe",
      "status": "open",
      "story": {
        "action": "remedy std-safe-epic-blog-b-023-visual-management-visible-without-asking for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
        "benefit": "the next conformance audit reports no std-safe-epic-blog-b-023-visual-management-visible-without-asking gap for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, so a P1 finding closes against evidence",
        "persona": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The epic artefact for Commissioned from docs/blog/BACKLOG.md row B-023. is absent; missing required sections: Epic, Features, Enablers, WSJF.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-safe-epic-blog-b-023-visual-management-visible-without-asking",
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
                  "artefact": "std-safe-epic-blog-b-023-visual-management-visible-without-asking",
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
                  "artefact": "std-safe-epic-blog-b-023-visual-management-visible-without-asking",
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
                  "artefact": "std-safe-epic-blog-b-023-visual-management-visible-without-asking",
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
              "rule": "std-safe-epic-blog-b-023-visual-management-visible-without-asking",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
        }
      ],
      "title": "SAFe artefact absent: epic"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:A1",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:A1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:A1.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for A1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:A1",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "A1"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:A1.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:A1 covering A1 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:A1.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:A1 covering A1 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:A1",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:A1 covering A1 (1 subject)"
          ],
          "key": "mandatory_artefacts:A1.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:A1 covering A1 (1 subject)"
          ],
          "key": "mandatory_artefacts:A1.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "A1",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for A1",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for A1, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: business_capability_map, data_entity_catalog, driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map, technology_standards",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "A1"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:ASSET",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:ASSET.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:ASSET.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for ASSET",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:ASSET",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "ASSET"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:ASSET.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:ASSET covering ASSET (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:ASSET.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:ASSET covering ASSET (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:ASSET",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:ASSET covering ASSET (1 subject)"
          ],
          "key": "mandatory_artefacts:ASSET.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:ASSET covering ASSET (1 subject)"
          ],
          "key": "mandatory_artefacts:ASSET.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "ASSET",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for ASSET",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for ASSET, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: business_capability_map, data_entity_catalog, driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map, technology_standards",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "ASSET"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:C1",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:C1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:C1.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for C1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:C1",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "C1"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:C1.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:C1 covering C1 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:C1.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:C1 covering C1 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:C1",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:C1 covering C1 (1 subject)"
          ],
          "key": "mandatory_artefacts:C1.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:C1 covering C1 (1 subject)"
          ],
          "key": "mandatory_artefacts:C1.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "C1",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for C1",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for C1, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: business_capability_map, data_entity_catalog, driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map, technology_standards",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "C1"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:C2",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:C2.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:C2.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for C2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:C2",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "C2"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:C2.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:C2 covering C2 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:C2.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:C2 covering C2 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:C2",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:C2 covering C2 (1 subject)"
          ],
          "key": "mandatory_artefacts:C2.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:C2 covering C2 (1 subject)"
          ],
          "key": "mandatory_artefacts:C2.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "C2",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for C2",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for C2, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: business_capability_map, data_entity_catalog, driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map, technology_standards",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "C2"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:CONTENT",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:CONTENT.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:CONTENT.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for CONTENT",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:CONTENT",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "CONTENT"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:CONTENT.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:CONTENT covering CONTENT (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:CONTENT.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:CONTENT covering CONTENT (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:CONTENT",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:CONTENT covering CONTENT (1 subject)"
          ],
          "key": "mandatory_artefacts:CONTENT.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:CONTENT covering CONTENT (1 subject)"
          ],
          "key": "mandatory_artefacts:CONTENT.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "CONTENT",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for CONTENT",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for CONTENT, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "CONTENT"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M1",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:M1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:M1.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for M1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M1",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "M1"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:M1.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:M1 covering M1 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:M1.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:M1 covering M1 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:M1",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:M1 covering M1 (1 subject)"
          ],
          "key": "mandatory_artefacts:M1.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:M1 covering M1 (1 subject)"
          ],
          "key": "mandatory_artefacts:M1.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M1",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for M1",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for M1, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "M1"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M3",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:M3.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:M3.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for M3",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M3",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "M3"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:M3.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:M3 covering M3 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:M3.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:M3 covering M3 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:M3",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:M3 covering M3 (1 subject)"
          ],
          "key": "mandatory_artefacts:M3.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:M3 covering M3 (1 subject)"
          ],
          "key": "mandatory_artefacts:M3.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M3",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for M3",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for M3, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "M3"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M4",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:M4.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:M4.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for M4",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M4",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "M4"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:M4.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:M4 covering M4 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:M4.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:M4 covering M4 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:M4",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:M4 covering M4 (1 subject)"
          ],
          "key": "mandatory_artefacts:M4.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:M4 covering M4 (1 subject)"
          ],
          "key": "mandatory_artefacts:M4.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M4",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for M4",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for M4, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "M4"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M5A",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:M5A.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:M5A.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for M5A",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M5A",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "M5A"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:M5A.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:M5A covering M5A (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:M5A.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:M5A covering M5A (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:M5A",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:M5A covering M5A (1 subject)"
          ],
          "key": "mandatory_artefacts:M5A.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:M5A covering M5A (1 subject)"
          ],
          "key": "mandatory_artefacts:M5A.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M5A",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for M5A",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for M5A, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "M5A"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M5B",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:M5B.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:M5B.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for M5B",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M5B",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "M5B"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:M5B.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:M5B covering M5B (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:M5B.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:M5B covering M5B (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:M5B",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:M5B covering M5B (1 subject)"
          ],
          "key": "mandatory_artefacts:M5B.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:M5B covering M5B (1 subject)"
          ],
          "key": "mandatory_artefacts:M5B.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M5B",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for M5B",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for M5B, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "M5B"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M5C",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:M5C.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:M5C.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for M5C",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M5C",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "M5C"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:M5C.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:M5C covering M5C (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:M5C.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:M5C covering M5C (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:M5C",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:M5C covering M5C (1 subject)"
          ],
          "key": "mandatory_artefacts:M5C.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:M5C covering M5C (1 subject)"
          ],
          "key": "mandatory_artefacts:M5C.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M5C",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for M5C",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for M5C, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "M5C"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M5T",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:M5T.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:M5T.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for M5T",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M5T",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "M5T"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:M5T.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:M5T covering M5T (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:M5T.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:M5T covering M5T (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:M5T",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:M5T covering M5T (1 subject)"
          ],
          "key": "mandatory_artefacts:M5T.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:M5T covering M5T (1 subject)"
          ],
          "key": "mandatory_artefacts:M5T.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M5T",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for M5T",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for M5T, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: business_capability_map, data_entity_catalog, driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map, technology_standards",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "M5T"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M5V",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:M5V.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:M5V.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for M5V",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M5V",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "M5V"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:M5V.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:M5V covering M5V (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:M5V.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:M5V covering M5V (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:M5V",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:M5V covering M5V (1 subject)"
          ],
          "key": "mandatory_artefacts:M5V.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:M5V covering M5V (1 subject)"
          ],
          "key": "mandatory_artefacts:M5V.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M5V",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for M5V",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for M5V, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: business_capability_map, data_entity_catalog, driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map, technology_standards",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "M5V"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M6",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:M6.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:M6.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for M6",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M6",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "M6"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:M6.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:M6 covering M6 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:M6.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:M6 covering M6 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:M6",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:M6 covering M6 (1 subject)"
          ],
          "key": "mandatory_artefacts:M6.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:M6 covering M6 (1 subject)"
          ],
          "key": "mandatory_artefacts:M6.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M6",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for M6",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for M6, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "M6"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M7",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:M7.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:M7.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for M7",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M7",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "M7"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:M7.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:M7 covering M7 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:M7.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:M7 covering M7 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:M7",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:M7 covering M7 (1 subject)"
          ],
          "key": "mandatory_artefacts:M7.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:M7 covering M7 (1 subject)"
          ],
          "key": "mandatory_artefacts:M7.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M7",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for M7",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for M7, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: business_capability_map, data_entity_catalog, driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map, technology_standards",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "M7"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M8",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:M8.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:M8.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for M8",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:M8",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "M8"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:M8.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:M8 covering M8 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:M8.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:M8 covering M8 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:M8",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:M8 covering M8 (1 subject)"
          ],
          "key": "mandatory_artefacts:M8.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:M8 covering M8 (1 subject)"
          ],
          "key": "mandatory_artefacts:M8.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "M8",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for M8",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for M8, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "M8"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:W1",
      "apply_to": "PLATFORM",
      "artefact": "phase_artefacts",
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
          "scenario": "mandatory_artefacts:W1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "mandatory_artefacts:W1.2"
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
          "evidence": "the rule mandatory_artefacts fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for W1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check mandatory_artefacts:W1",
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
          "item": "Every phase the projects claim has its mandatory artefact set present",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports no mandatory_artefacts gap for those projects",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "architecture.json",
          "rule": "mandatory_artefacts",
          "source": "snapshot",
          "subjects": [
            "W1"
          ]
        }
      ],
      "feature": "Feature: Complete the mandatory phase artefact sets\n\n  @verify=mandatory_artefacts:W1.1\n  Scenario: Every phase the projects claim has its mandatory artefact set present\n    Given the package mandatory_artefacts:W1 covering W1 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then Every phase the projects claim has its mandatory artefact set present\n\n  @verify=mandatory_artefacts:W1.2\n  Scenario: The audit reports no mandatory_artefacts gap for those projects\n    Given the package mandatory_artefacts:W1 covering W1 (1 subject)\n    When the remedy for mandatory_artefacts is applied\n    When the conformance audit runs again\n    Then The audit reports no mandatory_artefacts gap for those projects\n",
      "key": "mandatory_artefacts:W1",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "mandatory_artefacts",
      "scenarios": [
        {
          "given": [
            "the package mandatory_artefacts:W1 covering W1 (1 subject)"
          ],
          "key": "mandatory_artefacts:W1.1",
          "name": "Every phase the projects claim has its mandatory artefact set present",
          "then": [
            "Every phase the projects claim has its mandatory artefact set present"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package mandatory_artefacts:W1 covering W1 (1 subject)"
          ],
          "key": "mandatory_artefacts:W1.2",
          "name": "The audit reports no mandatory_artefacts gap for those projects",
          "then": [
            "The audit reports no mandatory_artefacts gap for those projects"
          ],
          "when": [
            "the remedy for mandatory_artefacts is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "W1",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy mandatory_artefacts for W1",
        "benefit": "the next conformance audit reports no mandatory_artefacts gap for W1, so a P1 finding closes against evidence",
        "persona": "T9"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "missing approved artefacts: driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "W1"
        }
      ],
      "title": "Complete the mandatory phase artefact sets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_in_unauthorised_tranche:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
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
          "scenario": "project_in_unauthorised_tranche:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_in_unauthorised_tranche:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.2"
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
          "evidence": "closes a P2 gap for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_in_unauthorised_tranche:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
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
            "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
          ]
        }
      ],
      "feature": "Feature: Authorise or re-plan a tranche that is delivering without a gate decision\n\n  @verify=project_in_unauthorised_tranche:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1\n  Scenario: The tranche has a recorded continue|pause|stop decision\n    Given the package project_in_unauthorised_tranche:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)\n    When the remedy for project_in_unauthorised_tranche is applied\n    When the conformance audit runs again\n    Then The tranche has a recorded continue|pause|stop decision\n\n  @verify=project_in_unauthorised_tranche:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.2\n  Scenario: The audit reports no project_in_unauthorised_tranche gap for that tranche\n    Given the package project_in_unauthorised_tranche:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)\n    When the remedy for project_in_unauthorised_tranche is applied\n    When the conformance audit runs again\n    Then The audit reports no project_in_unauthorised_tranche gap for that tranche\n",
      "key": "project_in_unauthorised_tranche:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "kind": "RECORD",
      "owner_project": "T12",
      "rule": "project_in_unauthorised_tranche",
      "scenarios": [
        {
          "given": [
            "the package project_in_unauthorised_tranche:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)"
          ],
          "key": "project_in_unauthorised_tranche:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1",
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
            "the package project_in_unauthorised_tranche:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)"
          ],
          "key": "project_in_unauthorised_tranche:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.2",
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
      "scope": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "severity": "P2",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy project_in_unauthorised_tranche for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
        "benefit": "the next conformance audit reports no project_in_unauthorised_tranche gap for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, so a P2 finding closes against evidence",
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
          "subject": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
        }
      ],
      "title": "Authorise or re-plan a tranche that is delivering without a gate decision"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M2",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M2",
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
          "detail": "declared outputs are not published: evidence",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M6",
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
          "scenario": "unpublished_declared_output:M6.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M6.2"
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
          "evidence": "closes a P2 gap for M6",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M6",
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
            "M6"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:M6.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:M6 covering M6 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:M6.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:M6 covering M6 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:M6",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:M6 covering M6 (1 subject)"
          ],
          "key": "unpublished_declared_output:M6.1",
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
            "the package unpublished_declared_output:M6 covering M6 (1 subject)"
          ],
          "key": "unpublished_declared_output:M6.2",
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
      "scope": "M6",
      "severity": "P2",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for M6",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for M6, so a P2 finding closes against evidence",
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
          "subject": "M6"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M7",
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
          "scenario": "unpublished_declared_output:M7.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "unpublished_declared_output:M7.2"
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
          "evidence": "closes a P2 gap for M7",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check unpublished_declared_output:M7",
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
            "M7"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project declares\n\n  @verify=unpublished_declared_output:M7.1\n  Scenario: Every category in expected_outputs and closure_outputs resolves to a published output\n    Given the package unpublished_declared_output:M7 covering M7 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then Every category in expected_outputs and closure_outputs resolves to a published output\n\n  @verify=unpublished_declared_output:M7.2\n  Scenario: The audit reports no unpublished_declared_output gap for the project\n    Given the package unpublished_declared_output:M7 covering M7 (1 subject)\n    When the remedy for unpublished_declared_output is applied\n    When the conformance audit runs again\n    Then The audit reports no unpublished_declared_output gap for the project\n",
      "key": "unpublished_declared_output:M7",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "unpublished_declared_output",
      "scenarios": [
        {
          "given": [
            "the package unpublished_declared_output:M7 covering M7 (1 subject)"
          ],
          "key": "unpublished_declared_output:M7.1",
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
            "the package unpublished_declared_output:M7 covering M7 (1 subject)"
          ],
          "key": "unpublished_declared_output:M7.2",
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
      "scope": "M7",
      "severity": "P2",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy unpublished_declared_output for M7",
        "benefit": "the next conformance audit reports no unpublished_declared_output gap for M7, so a P2 finding closes against evidence",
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
          "subject": "M7"
        }
      ],
      "title": "Publish every output the project declares"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:A1",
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
          "scenario": "project_class_outputs:A1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:A1.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:A1.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:A1.4"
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
          "evidence": "closes a P2 gap for A1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:A1",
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
            "A1"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:A1.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:A1 covering A1 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:A1.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:A1 covering A1 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:A1.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:A1 covering A1 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:A1.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:A1 covering A1 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:A1",
      "kind": "RECORD",
      "owner_project": "A1",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:A1 covering A1 (1 subject)"
          ],
          "key": "project_class_outputs:A1.1",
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
            "the package project_class_outputs:A1 covering A1 (1 subject)"
          ],
          "key": "project_class_outputs:A1.2",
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
            "the package project_class_outputs:A1 covering A1 (1 subject)"
          ],
          "key": "project_class_outputs:A1.3",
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
            "the package project_class_outputs:A1 covering A1 (1 subject)"
          ],
          "key": "project_class_outputs:A1.4",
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
      "scope": "A1",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for A1",
        "benefit": "the next conformance audit reports no project_class_outputs gap for A1, so a P2 finding closes against evidence",
        "persona": "A1"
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
          "subject": "A1"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:ASSET",
      "apply_to": "ASSET",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 17,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:ASSET.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:ASSET.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:ASSET.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:ASSET.4"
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
          "evidence": "closes a P2 gap for ASSET",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:ASSET",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "17 subject(s) in one package",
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
            "ASSET:acceptance-criteria",
            "ASSET:architecture-analysis",
            "ASSET:architecture-artifact",
            "ASSET:architecture-design",
            "ASSET:change-control",
            "ASSET:compliance-review",
            "ASSET:definition-of-done",
            "ASSET:definition-of-ready",
            "ASSET:delivery-contract",
            "ASSET:evidence",
            "ASSET:inception-analysis",
            "ASSET:project-baseline",
            "ASSET:project-brief",
            "ASSET:project-registers",
            "ASSET:project-wbs",
            "ASSET:statement-of-architecture-work",
            "ASSET:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:ASSET.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:ASSET covering ASSET (17 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:ASSET.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:ASSET covering ASSET (17 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:ASSET.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:ASSET covering ASSET (17 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:ASSET.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:ASSET covering ASSET (17 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:ASSET",
      "kind": "RECORD",
      "owner_project": "ASSET",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:ASSET covering ASSET (17 subjects)"
          ],
          "key": "project_class_outputs:ASSET.1",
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
            "the package project_class_outputs:ASSET covering ASSET (17 subjects)"
          ],
          "key": "project_class_outputs:ASSET.2",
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
            "the package project_class_outputs:ASSET covering ASSET (17 subjects)"
          ],
          "key": "project_class_outputs:ASSET.3",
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
            "the package project_class_outputs:ASSET covering ASSET (17 subjects)"
          ],
          "key": "project_class_outputs:ASSET.4",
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
      "scope": "ASSET",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for ASSET",
        "benefit": "the next conformance audit reports no project_class_outputs gap for ASSET, so a P2 finding closes against evidence",
        "persona": "ASSET"
      },
      "subject_count": 17,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:architecture-artifact"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:evidence"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "ASSET:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "apply_to": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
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
          "scenario": "project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.4"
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
          "evidence": "closes a P2 gap for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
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
            "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "kind": "RECORD",
      "owner_project": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)"
          ],
          "key": "project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1",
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
            "the package project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)"
          ],
          "key": "project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.2",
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
            "the package project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)"
          ],
          "key": "project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.3",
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
            "the package project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)"
          ],
          "key": "project_class_outputs:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.4",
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
      "scope": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
        "benefit": "the next conformance audit reports no project_class_outputs gap for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, so a P2 finding closes against evidence",
        "persona": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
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
          "subject": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:C1",
      "apply_to": "C1",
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
          "scenario": "project_class_outputs:C1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:C1.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:C1.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:C1.4"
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
          "evidence": "closes a P2 gap for C1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:C1",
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
            "C1"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:C1.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:C1 covering C1 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:C1.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:C1 covering C1 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:C1.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:C1 covering C1 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:C1.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:C1 covering C1 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:C1",
      "kind": "RECORD",
      "owner_project": "C1",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:C1 covering C1 (1 subject)"
          ],
          "key": "project_class_outputs:C1.1",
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
            "the package project_class_outputs:C1 covering C1 (1 subject)"
          ],
          "key": "project_class_outputs:C1.2",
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
            "the package project_class_outputs:C1 covering C1 (1 subject)"
          ],
          "key": "project_class_outputs:C1.3",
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
            "the package project_class_outputs:C1 covering C1 (1 subject)"
          ],
          "key": "project_class_outputs:C1.4",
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
      "scope": "C1",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for C1",
        "benefit": "the next conformance audit reports no project_class_outputs gap for C1, so a P2 finding closes against evidence",
        "persona": "C1"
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
          "subject": "C1"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:C2",
      "apply_to": "C2",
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
          "scenario": "project_class_outputs:C2.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:C2.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:C2.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:C2.4"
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
          "evidence": "closes a P2 gap for C2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:C2",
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
            "C2"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:C2.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:C2 covering C2 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:C2.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:C2 covering C2 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:C2.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:C2 covering C2 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:C2.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:C2 covering C2 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:C2",
      "kind": "RECORD",
      "owner_project": "C2",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:C2 covering C2 (1 subject)"
          ],
          "key": "project_class_outputs:C2.1",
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
            "the package project_class_outputs:C2 covering C2 (1 subject)"
          ],
          "key": "project_class_outputs:C2.2",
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
            "the package project_class_outputs:C2 covering C2 (1 subject)"
          ],
          "key": "project_class_outputs:C2.3",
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
            "the package project_class_outputs:C2 covering C2 (1 subject)"
          ],
          "key": "project_class_outputs:C2.4",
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
      "scope": "C2",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for C2",
        "benefit": "the next conformance audit reports no project_class_outputs gap for C2, so a P2 finding closes against evidence",
        "persona": "C2"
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
          "subject": "C2"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:CONTENT",
      "apply_to": "CONTENT",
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
          "scenario": "project_class_outputs:CONTENT.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:CONTENT.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:CONTENT.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:CONTENT.4"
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
          "evidence": "closes a P2 gap for CONTENT",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:CONTENT",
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
            "CONTENT"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:CONTENT.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:CONTENT covering CONTENT (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:CONTENT.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:CONTENT covering CONTENT (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:CONTENT.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:CONTENT covering CONTENT (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:CONTENT.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:CONTENT covering CONTENT (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:CONTENT",
      "kind": "RECORD",
      "owner_project": "CONTENT",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:CONTENT covering CONTENT (1 subject)"
          ],
          "key": "project_class_outputs:CONTENT.1",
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
            "the package project_class_outputs:CONTENT covering CONTENT (1 subject)"
          ],
          "key": "project_class_outputs:CONTENT.2",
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
            "the package project_class_outputs:CONTENT covering CONTENT (1 subject)"
          ],
          "key": "project_class_outputs:CONTENT.3",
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
            "the package project_class_outputs:CONTENT covering CONTENT (1 subject)"
          ],
          "key": "project_class_outputs:CONTENT.4",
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
      "scope": "CONTENT",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for CONTENT",
        "benefit": "the next conformance audit reports no project_class_outputs gap for CONTENT, so a P2 finding closes against evidence",
        "persona": "CONTENT"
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
          "subject": "CONTENT"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M1",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 18,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M1.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M1.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M1.4"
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
          "evidence": "closes a P2 gap for M1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M1",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "18 subject(s) in one package",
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
            "M1:acceptance-criteria",
            "M1:architecture-analysis",
            "M1:architecture-artifact",
            "M1:architecture-design",
            "M1:change-control",
            "M1:closure-review",
            "M1:compliance-review",
            "M1:definition-of-done",
            "M1:definition-of-ready",
            "M1:delivery-contract",
            "M1:evidence",
            "M1:inception-analysis",
            "M1:project-baseline",
            "M1:project-brief",
            "M1:project-registers",
            "M1:project-wbs",
            "M1:statement-of-architecture-work",
            "M1:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M1.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M1 covering M1 (18 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M1.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M1 covering M1 (18 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M1.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M1 covering M1 (18 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M1.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M1 covering M1 (18 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M1",
      "kind": "RECORD",
      "owner_project": "M1",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M1 covering M1 (18 subjects)"
          ],
          "key": "project_class_outputs:M1.1",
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
            "the package project_class_outputs:M1 covering M1 (18 subjects)"
          ],
          "key": "project_class_outputs:M1.2",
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
            "the package project_class_outputs:M1 covering M1 (18 subjects)"
          ],
          "key": "project_class_outputs:M1.3",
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
            "the package project_class_outputs:M1 covering M1 (18 subjects)"
          ],
          "key": "project_class_outputs:M1.4",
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
      "scope": "M1",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for M1",
        "benefit": "the next conformance audit reports no project_class_outputs gap for M1, so a P2 finding closes against evidence",
        "persona": "M1"
      },
      "subject_count": 18,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:architecture-artifact"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:closure-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:evidence"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M1:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M2",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M2",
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
            "M2:evidence"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M2.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M2 covering M2 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M2.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M2 covering M2 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M2.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M2 covering M2 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M2.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M2 covering M2 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M2",
      "kind": "RECORD",
      "owner_project": "M2",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M2 covering M2 (1 subject)"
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
            "the package project_class_outputs:M2 covering M2 (1 subject)"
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
            "the package project_class_outputs:M2 covering M2 (1 subject)"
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
            "the package project_class_outputs:M2 covering M2 (1 subject)"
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
      "subject_count": 1,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M2:evidence"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M3",
      "apply_to": "M3",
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
          "scenario": "project_class_outputs:M3.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M3.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M3.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M3.4"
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
          "evidence": "closes a P2 gap for M3",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M3",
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
            "M3:acceptance-criteria",
            "M3:architecture-analysis",
            "M3:architecture-artifact",
            "M3:architecture-design",
            "M3:change-control",
            "M3:compliance-review",
            "M3:definition-of-done",
            "M3:definition-of-ready",
            "M3:delivery-contract",
            "M3:inception-analysis",
            "M3:project-baseline",
            "M3:project-brief",
            "M3:project-registers",
            "M3:project-wbs",
            "M3:statement-of-architecture-work",
            "M3:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M3.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M3 covering M3 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M3.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M3 covering M3 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M3.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M3 covering M3 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M3.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M3 covering M3 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M3",
      "kind": "RECORD",
      "owner_project": "M3",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M3 covering M3 (16 subjects)"
          ],
          "key": "project_class_outputs:M3.1",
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
            "the package project_class_outputs:M3 covering M3 (16 subjects)"
          ],
          "key": "project_class_outputs:M3.2",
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
            "the package project_class_outputs:M3 covering M3 (16 subjects)"
          ],
          "key": "project_class_outputs:M3.3",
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
            "the package project_class_outputs:M3 covering M3 (16 subjects)"
          ],
          "key": "project_class_outputs:M3.4",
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
      "scope": "M3",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for M3",
        "benefit": "the next conformance audit reports no project_class_outputs gap for M3, so a P2 finding closes against evidence",
        "persona": "M3"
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
          "subject": "M3:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:architecture-artifact"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M3:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M4",
      "apply_to": "M4",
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
          "scenario": "project_class_outputs:M4.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M4.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M4.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M4.4"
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
          "evidence": "closes a P2 gap for M4",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M4",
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
            "M4:acceptance-criteria",
            "M4:architecture-analysis",
            "M4:architecture-artifact",
            "M4:architecture-design",
            "M4:change-control",
            "M4:compliance-review",
            "M4:definition-of-done",
            "M4:definition-of-ready",
            "M4:delivery-contract",
            "M4:inception-analysis",
            "M4:project-baseline",
            "M4:project-brief",
            "M4:project-registers",
            "M4:project-wbs",
            "M4:statement-of-architecture-work",
            "M4:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M4.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M4 covering M4 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M4.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M4 covering M4 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M4.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M4 covering M4 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M4.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M4 covering M4 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M4",
      "kind": "RECORD",
      "owner_project": "M4",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M4 covering M4 (16 subjects)"
          ],
          "key": "project_class_outputs:M4.1",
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
            "the package project_class_outputs:M4 covering M4 (16 subjects)"
          ],
          "key": "project_class_outputs:M4.2",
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
            "the package project_class_outputs:M4 covering M4 (16 subjects)"
          ],
          "key": "project_class_outputs:M4.3",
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
            "the package project_class_outputs:M4 covering M4 (16 subjects)"
          ],
          "key": "project_class_outputs:M4.4",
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
      "scope": "M4",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for M4",
        "benefit": "the next conformance audit reports no project_class_outputs gap for M4, so a P2 finding closes against evidence",
        "persona": "M4"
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
          "subject": "M4:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:architecture-artifact"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M4:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M5A",
      "apply_to": "M5A",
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
          "scenario": "project_class_outputs:M5A.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5A.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5A.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5A.4"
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
          "evidence": "closes a P2 gap for M5A",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M5A",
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
            "M5A:acceptance-criteria",
            "M5A:architecture-analysis",
            "M5A:architecture-artifact",
            "M5A:architecture-design",
            "M5A:change-control",
            "M5A:compliance-review",
            "M5A:definition-of-done",
            "M5A:definition-of-ready",
            "M5A:delivery-contract",
            "M5A:inception-analysis",
            "M5A:project-baseline",
            "M5A:project-brief",
            "M5A:project-registers",
            "M5A:project-wbs",
            "M5A:statement-of-architecture-work",
            "M5A:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M5A.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M5A covering M5A (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M5A.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M5A covering M5A (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M5A.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M5A covering M5A (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M5A.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M5A covering M5A (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M5A",
      "kind": "RECORD",
      "owner_project": "M5A",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M5A covering M5A (16 subjects)"
          ],
          "key": "project_class_outputs:M5A.1",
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
            "the package project_class_outputs:M5A covering M5A (16 subjects)"
          ],
          "key": "project_class_outputs:M5A.2",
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
            "the package project_class_outputs:M5A covering M5A (16 subjects)"
          ],
          "key": "project_class_outputs:M5A.3",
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
            "the package project_class_outputs:M5A covering M5A (16 subjects)"
          ],
          "key": "project_class_outputs:M5A.4",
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
      "scope": "M5A",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for M5A",
        "benefit": "the next conformance audit reports no project_class_outputs gap for M5A, so a P2 finding closes against evidence",
        "persona": "M5A"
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
          "subject": "M5A:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:architecture-artifact"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5A:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M5B",
      "apply_to": "M5B",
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
          "scenario": "project_class_outputs:M5B.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5B.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5B.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5B.4"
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
          "evidence": "closes a P2 gap for M5B",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M5B",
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
            "M5B:acceptance-criteria",
            "M5B:architecture-analysis",
            "M5B:architecture-artifact",
            "M5B:architecture-design",
            "M5B:change-control",
            "M5B:compliance-review",
            "M5B:definition-of-done",
            "M5B:definition-of-ready",
            "M5B:delivery-contract",
            "M5B:inception-analysis",
            "M5B:project-baseline",
            "M5B:project-brief",
            "M5B:project-registers",
            "M5B:project-wbs",
            "M5B:statement-of-architecture-work",
            "M5B:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M5B.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M5B covering M5B (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M5B.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M5B covering M5B (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M5B.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M5B covering M5B (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M5B.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M5B covering M5B (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M5B",
      "kind": "RECORD",
      "owner_project": "M5B",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M5B covering M5B (16 subjects)"
          ],
          "key": "project_class_outputs:M5B.1",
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
            "the package project_class_outputs:M5B covering M5B (16 subjects)"
          ],
          "key": "project_class_outputs:M5B.2",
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
            "the package project_class_outputs:M5B covering M5B (16 subjects)"
          ],
          "key": "project_class_outputs:M5B.3",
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
            "the package project_class_outputs:M5B covering M5B (16 subjects)"
          ],
          "key": "project_class_outputs:M5B.4",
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
      "scope": "M5B",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for M5B",
        "benefit": "the next conformance audit reports no project_class_outputs gap for M5B, so a P2 finding closes against evidence",
        "persona": "M5B"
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
          "subject": "M5B:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:architecture-artifact"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5B:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M5C",
      "apply_to": "M5C",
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
          "scenario": "project_class_outputs:M5C.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5C.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5C.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5C.4"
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
          "evidence": "closes a P2 gap for M5C",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M5C",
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
            "M5C:acceptance-criteria",
            "M5C:architecture-analysis",
            "M5C:architecture-artifact",
            "M5C:architecture-design",
            "M5C:change-control",
            "M5C:compliance-review",
            "M5C:definition-of-done",
            "M5C:definition-of-ready",
            "M5C:delivery-contract",
            "M5C:inception-analysis",
            "M5C:project-baseline",
            "M5C:project-brief",
            "M5C:project-registers",
            "M5C:project-wbs",
            "M5C:statement-of-architecture-work",
            "M5C:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M5C.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M5C covering M5C (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M5C.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M5C covering M5C (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M5C.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M5C covering M5C (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M5C.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M5C covering M5C (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M5C",
      "kind": "RECORD",
      "owner_project": "M5C",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M5C covering M5C (16 subjects)"
          ],
          "key": "project_class_outputs:M5C.1",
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
            "the package project_class_outputs:M5C covering M5C (16 subjects)"
          ],
          "key": "project_class_outputs:M5C.2",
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
            "the package project_class_outputs:M5C covering M5C (16 subjects)"
          ],
          "key": "project_class_outputs:M5C.3",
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
            "the package project_class_outputs:M5C covering M5C (16 subjects)"
          ],
          "key": "project_class_outputs:M5C.4",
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
      "scope": "M5C",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for M5C",
        "benefit": "the next conformance audit reports no project_class_outputs gap for M5C, so a P2 finding closes against evidence",
        "persona": "M5C"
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
          "subject": "M5C:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:architecture-artifact"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5C:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M5T",
      "apply_to": "M5T",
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
          "scenario": "project_class_outputs:M5T.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5T.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5T.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5T.4"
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
          "evidence": "closes a P2 gap for M5T",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M5T",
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
            "M5T:acceptance-criteria",
            "M5T:architecture-analysis",
            "M5T:architecture-artifact",
            "M5T:architecture-design",
            "M5T:change-control",
            "M5T:compliance-review",
            "M5T:definition-of-done",
            "M5T:definition-of-ready",
            "M5T:delivery-contract",
            "M5T:inception-analysis",
            "M5T:project-baseline",
            "M5T:project-brief",
            "M5T:project-registers",
            "M5T:project-wbs",
            "M5T:statement-of-architecture-work",
            "M5T:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M5T.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M5T covering M5T (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M5T.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M5T covering M5T (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M5T.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M5T covering M5T (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M5T.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M5T covering M5T (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M5T",
      "kind": "RECORD",
      "owner_project": "M5T",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M5T covering M5T (16 subjects)"
          ],
          "key": "project_class_outputs:M5T.1",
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
            "the package project_class_outputs:M5T covering M5T (16 subjects)"
          ],
          "key": "project_class_outputs:M5T.2",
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
            "the package project_class_outputs:M5T covering M5T (16 subjects)"
          ],
          "key": "project_class_outputs:M5T.3",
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
            "the package project_class_outputs:M5T covering M5T (16 subjects)"
          ],
          "key": "project_class_outputs:M5T.4",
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
      "scope": "M5T",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for M5T",
        "benefit": "the next conformance audit reports no project_class_outputs gap for M5T, so a P2 finding closes against evidence",
        "persona": "M5T"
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
          "subject": "M5T:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:architecture-artifact"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5T:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M5V",
      "apply_to": "M5V",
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
          "scenario": "project_class_outputs:M5V.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5V.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5V.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M5V.4"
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
          "evidence": "closes a P2 gap for M5V",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M5V",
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
            "M5V:acceptance-criteria",
            "M5V:architecture-analysis",
            "M5V:architecture-artifact",
            "M5V:architecture-design",
            "M5V:change-control",
            "M5V:compliance-review",
            "M5V:definition-of-done",
            "M5V:definition-of-ready",
            "M5V:delivery-contract",
            "M5V:inception-analysis",
            "M5V:project-baseline",
            "M5V:project-brief",
            "M5V:project-registers",
            "M5V:project-wbs",
            "M5V:statement-of-architecture-work",
            "M5V:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M5V.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M5V covering M5V (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M5V.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M5V covering M5V (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M5V.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M5V covering M5V (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M5V.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M5V covering M5V (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M5V",
      "kind": "RECORD",
      "owner_project": "M5V",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M5V covering M5V (16 subjects)"
          ],
          "key": "project_class_outputs:M5V.1",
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
            "the package project_class_outputs:M5V covering M5V (16 subjects)"
          ],
          "key": "project_class_outputs:M5V.2",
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
            "the package project_class_outputs:M5V covering M5V (16 subjects)"
          ],
          "key": "project_class_outputs:M5V.3",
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
            "the package project_class_outputs:M5V covering M5V (16 subjects)"
          ],
          "key": "project_class_outputs:M5V.4",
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
      "scope": "M5V",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for M5V",
        "benefit": "the next conformance audit reports no project_class_outputs gap for M5V, so a P2 finding closes against evidence",
        "persona": "M5V"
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
          "subject": "M5V:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:architecture-artifact"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M5V:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M6",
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
          "scenario": "project_class_outputs:M6.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M6.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M6.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M6.4"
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
          "evidence": "closes a P2 gap for M6",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M6",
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
            "M6:acceptance-criteria",
            "M6:architecture-analysis",
            "M6:architecture-artifact",
            "M6:architecture-design",
            "M6:change-control",
            "M6:compliance-review",
            "M6:definition-of-done",
            "M6:definition-of-ready",
            "M6:delivery-contract",
            "M6:inception-analysis",
            "M6:project-baseline",
            "M6:project-brief",
            "M6:project-registers",
            "M6:project-wbs",
            "M6:statement-of-architecture-work",
            "M6:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M6.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M6 covering M6 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M6.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M6 covering M6 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M6.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M6 covering M6 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M6.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M6 covering M6 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M6",
      "kind": "RECORD",
      "owner_project": "M6",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M6 covering M6 (16 subjects)"
          ],
          "key": "project_class_outputs:M6.1",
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
            "the package project_class_outputs:M6 covering M6 (16 subjects)"
          ],
          "key": "project_class_outputs:M6.2",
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
            "the package project_class_outputs:M6 covering M6 (16 subjects)"
          ],
          "key": "project_class_outputs:M6.3",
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
            "the package project_class_outputs:M6 covering M6 (16 subjects)"
          ],
          "key": "project_class_outputs:M6.4",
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
      "scope": "M6",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for M6",
        "benefit": "the next conformance audit reports no project_class_outputs gap for M6, so a P2 finding closes against evidence",
        "persona": "M6"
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
          "subject": "M6:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:architecture-artifact"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M6:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M7",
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
          "scenario": "project_class_outputs:M7.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M7.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M7.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M7.4"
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
          "evidence": "closes a P2 gap for M7",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M7",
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
            "M7:acceptance-criteria",
            "M7:architecture-analysis",
            "M7:architecture-artifact",
            "M7:architecture-design",
            "M7:change-control",
            "M7:compliance-review",
            "M7:definition-of-done",
            "M7:definition-of-ready",
            "M7:delivery-contract",
            "M7:inception-analysis",
            "M7:project-baseline",
            "M7:project-brief",
            "M7:project-registers",
            "M7:project-wbs",
            "M7:statement-of-architecture-work",
            "M7:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M7.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M7 covering M7 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M7.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M7 covering M7 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M7.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M7 covering M7 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M7.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M7 covering M7 (16 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M7",
      "kind": "RECORD",
      "owner_project": "M7",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M7 covering M7 (16 subjects)"
          ],
          "key": "project_class_outputs:M7.1",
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
            "the package project_class_outputs:M7 covering M7 (16 subjects)"
          ],
          "key": "project_class_outputs:M7.2",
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
            "the package project_class_outputs:M7 covering M7 (16 subjects)"
          ],
          "key": "project_class_outputs:M7.3",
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
            "the package project_class_outputs:M7 covering M7 (16 subjects)"
          ],
          "key": "project_class_outputs:M7.4",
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
      "scope": "M7",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for M7",
        "benefit": "the next conformance audit reports no project_class_outputs gap for M7, so a P2 finding closes against evidence",
        "persona": "M7"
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
          "subject": "M7:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:architecture-artifact"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M7:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M8",
      "apply_to": "M8",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 17,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M8.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M8.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M8.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:M8.4"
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
          "evidence": "closes a P2 gap for M8",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:M8",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "17 subject(s) in one package",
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
            "M8:acceptance-criteria",
            "M8:architecture-analysis",
            "M8:architecture-artifact",
            "M8:architecture-design",
            "M8:change-control",
            "M8:compliance-review",
            "M8:definition-of-done",
            "M8:definition-of-ready",
            "M8:delivery-contract",
            "M8:evidence",
            "M8:inception-analysis",
            "M8:project-baseline",
            "M8:project-brief",
            "M8:project-registers",
            "M8:project-wbs",
            "M8:statement-of-architecture-work",
            "M8:user-stories"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:M8.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:M8 covering M8 (17 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:M8.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:M8 covering M8 (17 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:M8.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:M8 covering M8 (17 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:M8.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:M8 covering M8 (17 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:M8",
      "kind": "RECORD",
      "owner_project": "M8",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:M8 covering M8 (17 subjects)"
          ],
          "key": "project_class_outputs:M8.1",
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
            "the package project_class_outputs:M8 covering M8 (17 subjects)"
          ],
          "key": "project_class_outputs:M8.2",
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
            "the package project_class_outputs:M8 covering M8 (17 subjects)"
          ],
          "key": "project_class_outputs:M8.3",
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
            "the package project_class_outputs:M8 covering M8 (17 subjects)"
          ],
          "key": "project_class_outputs:M8.4",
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
      "scope": "M8",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for M8",
        "benefit": "the next conformance audit reports no project_class_outputs gap for M8, so a P2 finding closes against evidence",
        "persona": "M8"
      },
      "subject_count": 17,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:acceptance-criteria"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:architecture-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:architecture-artifact"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:architecture-design"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:definition-of-done"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:definition-of-ready"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:evidence"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:inception-analysis"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:project-brief"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:project-registers"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:statement-of-architecture-work"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "M8:user-stories"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:W1",
      "apply_to": "W1",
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
          "scenario": "project_class_outputs:W1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:W1.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:W1.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:W1.4"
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
          "evidence": "closes a P2 gap for W1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_class_outputs:W1",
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
            "W1"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:W1.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:W1 covering W1 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:W1.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:W1 covering W1 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:W1.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:W1 covering W1 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:W1.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:W1 covering W1 (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:W1",
      "kind": "RECORD",
      "owner_project": "W1",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:W1 covering W1 (1 subject)"
          ],
          "key": "project_class_outputs:W1.1",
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
            "the package project_class_outputs:W1 covering W1 (1 subject)"
          ],
          "key": "project_class_outputs:W1.2",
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
            "the package project_class_outputs:W1 covering W1 (1 subject)"
          ],
          "key": "project_class_outputs:W1.3",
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
            "the package project_class_outputs:W1 covering W1 (1 subject)"
          ],
          "key": "project_class_outputs:W1.4",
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
      "scope": "W1",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for W1",
        "benefit": "the next conformance audit reports no project_class_outputs gap for W1, so a P2 finding closes against evidence",
        "persona": "W1"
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
          "subject": "W1"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check dependency_untyped:programme",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check dependency_untyped:programme",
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
          "detail": "28 declared dependency edge(s) carry no blocks|needs|supersedes|informs kind",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:ASSET",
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
          "scenario": "wbs_absent:ASSET.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "wbs_absent:ASSET.2"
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
          "evidence": "closes a P2 gap for ASSET",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:ASSET",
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
            "ASSET"
          ]
        }
      ],
      "feature": "Feature: Plan the project's WBS\n\n  @verify=wbs_absent:ASSET.1\n  Scenario: The project has a WBS with at least one work_package node carrying acceptance criteria\n    Given the package wbs_absent:ASSET covering ASSET (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The project has a WBS with at least one work_package node carrying acceptance criteria\n\n  @verify=wbs_absent:ASSET.2\n  Scenario: The audit reports no wbs_absent gap for the project\n    Given the package wbs_absent:ASSET covering ASSET (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The audit reports no wbs_absent gap for the project\n",
      "key": "wbs_absent:ASSET",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "wbs_absent",
      "scenarios": [
        {
          "given": [
            "the package wbs_absent:ASSET covering ASSET (1 subject)"
          ],
          "key": "wbs_absent:ASSET.1",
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
            "the package wbs_absent:ASSET covering ASSET (1 subject)"
          ],
          "key": "wbs_absent:ASSET.2",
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
      "scope": "ASSET",
      "severity": "P2",
      "spec": "§5.1",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy wbs_absent for ASSET",
        "benefit": "the next conformance audit reports no wbs_absent gap for ASSET, so a P2 finding closes against evidence",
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
          "subject": "ASSET"
        }
      ],
      "title": "Plan the project's WBS"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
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
          "scenario": "wbs_absent:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "wbs_absent:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.2"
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
          "evidence": "closes a P2 gap for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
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
            "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
          ]
        }
      ],
      "feature": "Feature: Plan the project's WBS\n\n  @verify=wbs_absent:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1\n  Scenario: The project has a WBS with at least one work_package node carrying acceptance criteria\n    Given the package wbs_absent:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The project has a WBS with at least one work_package node carrying acceptance criteria\n\n  @verify=wbs_absent:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.2\n  Scenario: The audit reports no wbs_absent gap for the project\n    Given the package wbs_absent:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The audit reports no wbs_absent gap for the project\n",
      "key": "wbs_absent:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "wbs_absent",
      "scenarios": [
        {
          "given": [
            "the package wbs_absent:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)"
          ],
          "key": "wbs_absent:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1",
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
            "the package wbs_absent:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)"
          ],
          "key": "wbs_absent:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.2",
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
      "scope": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "severity": "P2",
      "spec": "§5.1",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy wbs_absent for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
        "benefit": "the next conformance audit reports no wbs_absent gap for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, so a P2 finding closes against evidence",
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
          "subject": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
        }
      ],
      "title": "Plan the project's WBS"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:C2",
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
          "scenario": "wbs_absent:C2.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "wbs_absent:C2.2"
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
          "evidence": "closes a P2 gap for C2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:C2",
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
            "C2"
          ]
        }
      ],
      "feature": "Feature: Plan the project's WBS\n\n  @verify=wbs_absent:C2.1\n  Scenario: The project has a WBS with at least one work_package node carrying acceptance criteria\n    Given the package wbs_absent:C2 covering C2 (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The project has a WBS with at least one work_package node carrying acceptance criteria\n\n  @verify=wbs_absent:C2.2\n  Scenario: The audit reports no wbs_absent gap for the project\n    Given the package wbs_absent:C2 covering C2 (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The audit reports no wbs_absent gap for the project\n",
      "key": "wbs_absent:C2",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "wbs_absent",
      "scenarios": [
        {
          "given": [
            "the package wbs_absent:C2 covering C2 (1 subject)"
          ],
          "key": "wbs_absent:C2.1",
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
            "the package wbs_absent:C2 covering C2 (1 subject)"
          ],
          "key": "wbs_absent:C2.2",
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
      "scope": "C2",
      "severity": "P2",
      "spec": "§5.1",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy wbs_absent for C2",
        "benefit": "the next conformance audit reports no wbs_absent gap for C2, so a P2 finding closes against evidence",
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
          "subject": "C2"
        }
      ],
      "title": "Plan the project's WBS"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:CONTENT",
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
          "scenario": "wbs_absent:CONTENT.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "wbs_absent:CONTENT.2"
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
          "evidence": "closes a P2 gap for CONTENT",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check wbs_absent:CONTENT",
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
            "CONTENT"
          ]
        }
      ],
      "feature": "Feature: Plan the project's WBS\n\n  @verify=wbs_absent:CONTENT.1\n  Scenario: The project has a WBS with at least one work_package node carrying acceptance criteria\n    Given the package wbs_absent:CONTENT covering CONTENT (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The project has a WBS with at least one work_package node carrying acceptance criteria\n\n  @verify=wbs_absent:CONTENT.2\n  Scenario: The audit reports no wbs_absent gap for the project\n    Given the package wbs_absent:CONTENT covering CONTENT (1 subject)\n    When the remedy for wbs_absent is applied\n    When the conformance audit runs again\n    Then The audit reports no wbs_absent gap for the project\n",
      "key": "wbs_absent:CONTENT",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "wbs_absent",
      "scenarios": [
        {
          "given": [
            "the package wbs_absent:CONTENT covering CONTENT (1 subject)"
          ],
          "key": "wbs_absent:CONTENT.1",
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
            "the package wbs_absent:CONTENT covering CONTENT (1 subject)"
          ],
          "key": "wbs_absent:CONTENT.2",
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
      "scope": "CONTENT",
      "severity": "P2",
      "spec": "§5.1",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy wbs_absent for CONTENT",
        "benefit": "the next conformance audit reports no wbs_absent gap for CONTENT, so a P2 finding closes against evidence",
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
          "subject": "CONTENT"
        }
      ],
      "title": "Plan the project's WBS"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:A1",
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
          "scenario": "project_decision_record:A1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:A1.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:A1.3"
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
          "evidence": "closes a P2 gap for A1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:A1",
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
            "A1"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:A1.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:A1 covering A1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:A1.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:A1 covering A1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:A1.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:A1 covering A1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:A1",
      "kind": "RECORD",
      "owner_project": "A1",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:A1 covering A1 (1 subject)"
          ],
          "key": "project_decision_record:A1.1",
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
            "the package project_decision_record:A1 covering A1 (1 subject)"
          ],
          "key": "project_decision_record:A1.2",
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
            "the package project_decision_record:A1 covering A1 (1 subject)"
          ],
          "key": "project_decision_record:A1.3",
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
      "scope": "A1",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for A1",
        "benefit": "the next conformance audit reports no project_decision_record gap for A1, so a P2 finding closes against evidence",
        "persona": "A1"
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
          "subject": "A1"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:ASSET",
      "apply_to": "ASSET",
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
          "scenario": "project_decision_record:ASSET.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:ASSET.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:ASSET.3"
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
          "evidence": "closes a P2 gap for ASSET",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:ASSET",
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
            "ASSET"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:ASSET.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:ASSET covering ASSET (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:ASSET.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:ASSET covering ASSET (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:ASSET.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:ASSET covering ASSET (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:ASSET",
      "kind": "RECORD",
      "owner_project": "ASSET",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:ASSET covering ASSET (1 subject)"
          ],
          "key": "project_decision_record:ASSET.1",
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
            "the package project_decision_record:ASSET covering ASSET (1 subject)"
          ],
          "key": "project_decision_record:ASSET.2",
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
            "the package project_decision_record:ASSET covering ASSET (1 subject)"
          ],
          "key": "project_decision_record:ASSET.3",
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
      "scope": "ASSET",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for ASSET",
        "benefit": "the next conformance audit reports no project_decision_record gap for ASSET, so a P2 finding closes against evidence",
        "persona": "ASSET"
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
          "subject": "ASSET"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "apply_to": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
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
          "scenario": "project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.3"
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
          "evidence": "closes a P2 gap for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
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
            "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "kind": "RECORD",
      "owner_project": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)"
          ],
          "key": "project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.1",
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
            "the package project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)"
          ],
          "key": "project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.2",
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
            "the package project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING covering BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING (1 subject)"
          ],
          "key": "project_decision_record:BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.3",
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
      "scope": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
        "benefit": "the next conformance audit reports no project_decision_record gap for BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, so a P2 finding closes against evidence",
        "persona": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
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
          "subject": "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:C1",
      "apply_to": "C1",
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
          "scenario": "project_decision_record:C1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:C1.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:C1.3"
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
          "evidence": "closes a P2 gap for C1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:C1",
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
            "C1"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:C1.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:C1 covering C1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:C1.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:C1 covering C1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:C1.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:C1 covering C1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:C1",
      "kind": "RECORD",
      "owner_project": "C1",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:C1 covering C1 (1 subject)"
          ],
          "key": "project_decision_record:C1.1",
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
            "the package project_decision_record:C1 covering C1 (1 subject)"
          ],
          "key": "project_decision_record:C1.2",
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
            "the package project_decision_record:C1 covering C1 (1 subject)"
          ],
          "key": "project_decision_record:C1.3",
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
      "scope": "C1",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for C1",
        "benefit": "the next conformance audit reports no project_decision_record gap for C1, so a P2 finding closes against evidence",
        "persona": "C1"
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
          "subject": "C1"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:C2",
      "apply_to": "C2",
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
          "scenario": "project_decision_record:C2.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:C2.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:C2.3"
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
          "evidence": "closes a P2 gap for C2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:C2",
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
            "C2"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:C2.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:C2 covering C2 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:C2.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:C2 covering C2 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:C2.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:C2 covering C2 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:C2",
      "kind": "RECORD",
      "owner_project": "C2",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:C2 covering C2 (1 subject)"
          ],
          "key": "project_decision_record:C2.1",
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
            "the package project_decision_record:C2 covering C2 (1 subject)"
          ],
          "key": "project_decision_record:C2.2",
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
            "the package project_decision_record:C2 covering C2 (1 subject)"
          ],
          "key": "project_decision_record:C2.3",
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
      "scope": "C2",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for C2",
        "benefit": "the next conformance audit reports no project_decision_record gap for C2, so a P2 finding closes against evidence",
        "persona": "C2"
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
          "subject": "C2"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:CONTENT",
      "apply_to": "CONTENT",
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
          "scenario": "project_decision_record:CONTENT.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:CONTENT.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:CONTENT.3"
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
          "evidence": "closes a P2 gap for CONTENT",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:CONTENT",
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
            "CONTENT"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:CONTENT.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:CONTENT covering CONTENT (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:CONTENT.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:CONTENT covering CONTENT (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:CONTENT.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:CONTENT covering CONTENT (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:CONTENT",
      "kind": "RECORD",
      "owner_project": "CONTENT",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:CONTENT covering CONTENT (1 subject)"
          ],
          "key": "project_decision_record:CONTENT.1",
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
            "the package project_decision_record:CONTENT covering CONTENT (1 subject)"
          ],
          "key": "project_decision_record:CONTENT.2",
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
            "the package project_decision_record:CONTENT covering CONTENT (1 subject)"
          ],
          "key": "project_decision_record:CONTENT.3",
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
      "scope": "CONTENT",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for CONTENT",
        "benefit": "the next conformance audit reports no project_decision_record gap for CONTENT, so a P2 finding closes against evidence",
        "persona": "CONTENT"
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
          "subject": "CONTENT"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M1",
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
          "scenario": "project_decision_record:M1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M1.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M1.3"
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
          "evidence": "closes a P2 gap for M1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M1",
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
            "M1"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:M1.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:M1 covering M1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:M1.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:M1 covering M1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:M1.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:M1 covering M1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:M1",
      "kind": "RECORD",
      "owner_project": "M1",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:M1 covering M1 (1 subject)"
          ],
          "key": "project_decision_record:M1.1",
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
            "the package project_decision_record:M1 covering M1 (1 subject)"
          ],
          "key": "project_decision_record:M1.2",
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
            "the package project_decision_record:M1 covering M1 (1 subject)"
          ],
          "key": "project_decision_record:M1.3",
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
      "scope": "M1",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for M1",
        "benefit": "the next conformance audit reports no project_decision_record gap for M1, so a P2 finding closes against evidence",
        "persona": "M1"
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
          "subject": "M1"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M3",
      "apply_to": "M3",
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
          "scenario": "project_decision_record:M3.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M3.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M3.3"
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
          "evidence": "closes a P2 gap for M3",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M3",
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
            "M3"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:M3.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:M3 covering M3 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:M3.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:M3 covering M3 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:M3.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:M3 covering M3 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:M3",
      "kind": "RECORD",
      "owner_project": "M3",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:M3 covering M3 (1 subject)"
          ],
          "key": "project_decision_record:M3.1",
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
            "the package project_decision_record:M3 covering M3 (1 subject)"
          ],
          "key": "project_decision_record:M3.2",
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
            "the package project_decision_record:M3 covering M3 (1 subject)"
          ],
          "key": "project_decision_record:M3.3",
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
      "scope": "M3",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for M3",
        "benefit": "the next conformance audit reports no project_decision_record gap for M3, so a P2 finding closes against evidence",
        "persona": "M3"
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
          "subject": "M3"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M4",
      "apply_to": "M4",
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
          "scenario": "project_decision_record:M4.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M4.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M4.3"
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
          "evidence": "closes a P2 gap for M4",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M4",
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
            "M4"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:M4.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:M4 covering M4 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:M4.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:M4 covering M4 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:M4.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:M4 covering M4 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:M4",
      "kind": "RECORD",
      "owner_project": "M4",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:M4 covering M4 (1 subject)"
          ],
          "key": "project_decision_record:M4.1",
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
            "the package project_decision_record:M4 covering M4 (1 subject)"
          ],
          "key": "project_decision_record:M4.2",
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
            "the package project_decision_record:M4 covering M4 (1 subject)"
          ],
          "key": "project_decision_record:M4.3",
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
      "scope": "M4",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for M4",
        "benefit": "the next conformance audit reports no project_decision_record gap for M4, so a P2 finding closes against evidence",
        "persona": "M4"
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
          "subject": "M4"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M5A",
      "apply_to": "M5A",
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
          "scenario": "project_decision_record:M5A.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M5A.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M5A.3"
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
          "evidence": "closes a P2 gap for M5A",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M5A",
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
            "M5A"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:M5A.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:M5A covering M5A (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:M5A.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:M5A covering M5A (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:M5A.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:M5A covering M5A (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:M5A",
      "kind": "RECORD",
      "owner_project": "M5A",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:M5A covering M5A (1 subject)"
          ],
          "key": "project_decision_record:M5A.1",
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
            "the package project_decision_record:M5A covering M5A (1 subject)"
          ],
          "key": "project_decision_record:M5A.2",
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
            "the package project_decision_record:M5A covering M5A (1 subject)"
          ],
          "key": "project_decision_record:M5A.3",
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
      "scope": "M5A",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for M5A",
        "benefit": "the next conformance audit reports no project_decision_record gap for M5A, so a P2 finding closes against evidence",
        "persona": "M5A"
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
          "subject": "M5A"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M5B",
      "apply_to": "M5B",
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
          "scenario": "project_decision_record:M5B.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M5B.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M5B.3"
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
          "evidence": "closes a P2 gap for M5B",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M5B",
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
            "M5B"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:M5B.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:M5B covering M5B (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:M5B.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:M5B covering M5B (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:M5B.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:M5B covering M5B (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:M5B",
      "kind": "RECORD",
      "owner_project": "M5B",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:M5B covering M5B (1 subject)"
          ],
          "key": "project_decision_record:M5B.1",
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
            "the package project_decision_record:M5B covering M5B (1 subject)"
          ],
          "key": "project_decision_record:M5B.2",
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
            "the package project_decision_record:M5B covering M5B (1 subject)"
          ],
          "key": "project_decision_record:M5B.3",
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
      "scope": "M5B",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for M5B",
        "benefit": "the next conformance audit reports no project_decision_record gap for M5B, so a P2 finding closes against evidence",
        "persona": "M5B"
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
          "subject": "M5B"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M5C",
      "apply_to": "M5C",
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
          "scenario": "project_decision_record:M5C.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M5C.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M5C.3"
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
          "evidence": "closes a P2 gap for M5C",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M5C",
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
            "M5C"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:M5C.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:M5C covering M5C (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:M5C.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:M5C covering M5C (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:M5C.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:M5C covering M5C (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:M5C",
      "kind": "RECORD",
      "owner_project": "M5C",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:M5C covering M5C (1 subject)"
          ],
          "key": "project_decision_record:M5C.1",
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
            "the package project_decision_record:M5C covering M5C (1 subject)"
          ],
          "key": "project_decision_record:M5C.2",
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
            "the package project_decision_record:M5C covering M5C (1 subject)"
          ],
          "key": "project_decision_record:M5C.3",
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
      "scope": "M5C",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for M5C",
        "benefit": "the next conformance audit reports no project_decision_record gap for M5C, so a P2 finding closes against evidence",
        "persona": "M5C"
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
          "subject": "M5C"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M5T",
      "apply_to": "M5T",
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
          "scenario": "project_decision_record:M5T.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M5T.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M5T.3"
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
          "evidence": "closes a P2 gap for M5T",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M5T",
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
            "M5T"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:M5T.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:M5T covering M5T (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:M5T.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:M5T covering M5T (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:M5T.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:M5T covering M5T (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:M5T",
      "kind": "RECORD",
      "owner_project": "M5T",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:M5T covering M5T (1 subject)"
          ],
          "key": "project_decision_record:M5T.1",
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
            "the package project_decision_record:M5T covering M5T (1 subject)"
          ],
          "key": "project_decision_record:M5T.2",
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
            "the package project_decision_record:M5T covering M5T (1 subject)"
          ],
          "key": "project_decision_record:M5T.3",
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
      "scope": "M5T",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for M5T",
        "benefit": "the next conformance audit reports no project_decision_record gap for M5T, so a P2 finding closes against evidence",
        "persona": "M5T"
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
          "subject": "M5T"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M5V",
      "apply_to": "M5V",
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
          "scenario": "project_decision_record:M5V.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M5V.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M5V.3"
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
          "evidence": "closes a P2 gap for M5V",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M5V",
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
            "M5V"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:M5V.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:M5V covering M5V (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:M5V.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:M5V covering M5V (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:M5V.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:M5V covering M5V (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:M5V",
      "kind": "RECORD",
      "owner_project": "M5V",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:M5V covering M5V (1 subject)"
          ],
          "key": "project_decision_record:M5V.1",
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
            "the package project_decision_record:M5V covering M5V (1 subject)"
          ],
          "key": "project_decision_record:M5V.2",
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
            "the package project_decision_record:M5V covering M5V (1 subject)"
          ],
          "key": "project_decision_record:M5V.3",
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
      "scope": "M5V",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for M5V",
        "benefit": "the next conformance audit reports no project_decision_record gap for M5V, so a P2 finding closes against evidence",
        "persona": "M5V"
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
          "subject": "M5V"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M6",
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
          "scenario": "project_decision_record:M6.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M6.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M6.3"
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
          "evidence": "closes a P2 gap for M6",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M6",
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
            "M6"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:M6.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:M6 covering M6 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:M6.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:M6 covering M6 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:M6.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:M6 covering M6 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:M6",
      "kind": "RECORD",
      "owner_project": "M6",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:M6 covering M6 (1 subject)"
          ],
          "key": "project_decision_record:M6.1",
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
            "the package project_decision_record:M6 covering M6 (1 subject)"
          ],
          "key": "project_decision_record:M6.2",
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
            "the package project_decision_record:M6 covering M6 (1 subject)"
          ],
          "key": "project_decision_record:M6.3",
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
      "scope": "M6",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for M6",
        "benefit": "the next conformance audit reports no project_decision_record gap for M6, so a P2 finding closes against evidence",
        "persona": "M6"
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
          "subject": "M6"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M7",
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
          "scenario": "project_decision_record:M7.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M7.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M7.3"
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
          "evidence": "closes a P2 gap for M7",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M7",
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
            "M7"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:M7.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:M7 covering M7 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:M7.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:M7 covering M7 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:M7.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:M7 covering M7 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:M7",
      "kind": "RECORD",
      "owner_project": "M7",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:M7 covering M7 (1 subject)"
          ],
          "key": "project_decision_record:M7.1",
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
            "the package project_decision_record:M7 covering M7 (1 subject)"
          ],
          "key": "project_decision_record:M7.2",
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
            "the package project_decision_record:M7 covering M7 (1 subject)"
          ],
          "key": "project_decision_record:M7.3",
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
      "scope": "M7",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for M7",
        "benefit": "the next conformance audit reports no project_decision_record gap for M7, so a P2 finding closes against evidence",
        "persona": "M7"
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
          "subject": "M7"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M8",
      "apply_to": "M8",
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
          "scenario": "project_decision_record:M8.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M8.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:M8.3"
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
          "evidence": "closes a P2 gap for M8",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:M8",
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
            "M8"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:M8.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:M8 covering M8 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:M8.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:M8 covering M8 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:M8.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:M8 covering M8 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:M8",
      "kind": "RECORD",
      "owner_project": "M8",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:M8 covering M8 (1 subject)"
          ],
          "key": "project_decision_record:M8.1",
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
            "the package project_decision_record:M8 covering M8 (1 subject)"
          ],
          "key": "project_decision_record:M8.2",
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
            "the package project_decision_record:M8 covering M8 (1 subject)"
          ],
          "key": "project_decision_record:M8.3",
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
      "scope": "M8",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for M8",
        "benefit": "the next conformance audit reports no project_decision_record gap for M8, so a P2 finding closes against evidence",
        "persona": "M8"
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
          "subject": "M8"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:W1",
      "apply_to": "W1",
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
          "scenario": "project_decision_record:W1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:W1.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:W1.3"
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
          "evidence": "closes a P2 gap for W1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings docs/evidence/v1-conformance-findings.json --findings /tmp/tmp.xkoARbn8M4/standards-findings.json --deep-review docs/evidence/record-w3/deep-review-findings.json --deep-review docs/evidence/record-w4/deep-review-findings.json --deep-review docs/evidence/record-w5/deep-review-findings.json --rework-check project_decision_record:W1",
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
            "W1"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:W1.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:W1 covering W1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:W1.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:W1 covering W1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:W1.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:W1 covering W1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:W1",
      "kind": "RECORD",
      "owner_project": "W1",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:W1 covering W1 (1 subject)"
          ],
          "key": "project_decision_record:W1.1",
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
            "the package project_decision_record:W1 covering W1 (1 subject)"
          ],
          "key": "project_decision_record:W1.2",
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
            "the package project_decision_record:W1 covering W1 (1 subject)"
          ],
          "key": "project_decision_record:W1.3",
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
      "scope": "W1",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for W1",
        "benefit": "the next conformance audit reports no project_decision_record gap for W1, so a P2 finding closes against evidence",
        "persona": "W1"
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
          "subject": "W1"
        }
      ],
      "title": "Every project records its decisions or a determination"
    }
  ],
  "schema": "conveyor-rework/v1",
  "scorecard": {
    "MSP": {
      "findings": 0,
      "gaps": 21,
      "p0": 2,
      "p1": 15,
      "p2": 4,
      "packages": 21,
      "rules": 14,
      "rules_clean": 11,
      "rules_with_gaps": 3,
      "suppressed": 0
    },
    "PMP": {
      "findings": 0,
      "gaps": 203,
      "p0": 0,
      "p1": 0,
      "p2": 203,
      "packages": 19,
      "rules": 1,
      "rules_clean": 0,
      "rules_with_gaps": 1,
      "suppressed": 0
    },
    "SAFe": {
      "findings": 0,
      "gaps": 5,
      "p0": 0,
      "p1": 5,
      "p2": 0,
      "packages": 6,
      "rules": 8,
      "rules_clean": 5,
      "rules_with_gaps": 3,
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
      "gaps": 35,
      "p0": 0,
      "p1": 17,
      "p2": 18,
      "packages": 35,
      "rules": 11,
      "rules_clean": 9,
      "rules_with_gaps": 2,
      "suppressed": 0
    }
  },
  "snapshot": "docs/design/data",
  "summary": {
    "by_kind": {
      "RECORD": 86
    },
    "by_severity": {
      "P0": 2,
      "P1": 38,
      "P2": 46
    },
    "by_standard": {
      "MSP": 21,
      "PMP": 19,
      "SAFe": 6,
      "SPEC": 5,
      "TOGAF": 35
    },
    "by_status": {
      "open": 86
    },
    "duplicates": 0,
    "open": 86,
    "packages": 86,
    "resolved": 233,
    "subjects": 270,
    "suppressed": 0
  }
};
