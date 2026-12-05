window.CONVEYOR_REWORK = {
  "generated_at": "2026-12-04T11:43:47Z",
  "git_sha": "cdd7d09c48e3055ca91db2e3b4e6d363f0ec24ed",
  "packages": [
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check reg-benefit_group_incomplete:P0",
      "apply_to": "PLATFORM",
      "artefact": "code",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "reg-benefit_group_incomplete:P0.1"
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
          "evidence": "the rule reg-benefit_group_incomplete fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for P0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check reg-benefit_group_incomplete:P0",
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
          "item": "python3 scripts/check-registers.py --snapshot docs/design/data --only benefit --check",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "check": "benefit_group_incomplete",
              "path": "/var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json",
              "source": "check-registers",
              "subject_count": 2,
              "subjects": [
                "B1",
                "B8"
              ]
            }
          ],
          "rule": "reg-benefit_group_incomplete",
          "source": "audit"
        }
      ],
      "feature": "Feature: register: benefit_group_incomplete\n\n  @verify=reg-benefit_group_incomplete:P0.1\n  Scenario: python3 scripts/check-registers.py --snapshot docs/design/data --only benefit --check\n    Given the package reg-benefit_group_incomplete:P0 covering P0 (1 subject)\n    When the remedy for reg-benefit_group_incomplete is applied\n    When the conformance audit runs again\n    Then python3 scripts/check-registers.py --snapshot docs/design/data --only benefit --check\n",
      "key": "reg-benefit_group_incomplete:P0",
      "kind": "RECORD",
      "owner_project": "P0",
      "rule": "reg-benefit_group_incomplete",
      "scenarios": [
        {
          "given": [
            "the package reg-benefit_group_incomplete:P0 covering P0 (1 subject)"
          ],
          "key": "reg-benefit_group_incomplete:P0.1",
          "name": "python3 scripts/check-registers.py --snapshot docs/design/data --only benefit --check",
          "then": [
            "python3 scripts/check-registers.py --snapshot docs/design/data --only benefit --check"
          ],
          "when": [
            "the remedy for reg-benefit_group_incomplete is applied",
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
        "action": "remedy reg-benefit_group_incomplete for P0",
        "benefit": "the next conformance audit reports no reg-benefit_group_incomplete gap for P0, so a P1 finding closes against evidence",
        "persona": "P0"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "2 finding(s) in benefit_group_incomplete; first: missing field group(s): identification; missing field group(s): responsibility",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "check": "benefit_group_incomplete",
                  "path": "/var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json",
                  "source": "check-registers",
                  "subject_count": 2,
                  "subjects": [
                    "B1",
                    "B8"
                  ]
                }
              ],
              "rule": "reg-benefit_group_incomplete",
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
      "title": "register: benefit_group_incomplete"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check reg-benefit_post_missing:P0",
      "apply_to": "PLATFORM",
      "artefact": "code",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "reg-benefit_post_missing:P0.1"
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
          "evidence": "the rule reg-benefit_post_missing fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for P0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check reg-benefit_post_missing:P0",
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
          "item": "python3 scripts/check-registers.py --snapshot docs/design/data --only benefit --check",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "check": "benefit_post_missing",
              "path": "/var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json",
              "source": "check-registers",
              "subject_count": 1,
              "subjects": [
                "B7"
              ]
            }
          ],
          "rule": "reg-benefit_post_missing",
          "source": "audit"
        }
      ],
      "feature": "Feature: register: benefit_post_missing\n\n  @verify=reg-benefit_post_missing:P0.1\n  Scenario: python3 scripts/check-registers.py --snapshot docs/design/data --only benefit --check\n    Given the package reg-benefit_post_missing:P0 covering P0 (1 subject)\n    When the remedy for reg-benefit_post_missing is applied\n    When the conformance audit runs again\n    Then python3 scripts/check-registers.py --snapshot docs/design/data --only benefit --check\n",
      "key": "reg-benefit_post_missing:P0",
      "kind": "RECORD",
      "owner_project": "P0",
      "rule": "reg-benefit_post_missing",
      "scenarios": [
        {
          "given": [
            "the package reg-benefit_post_missing:P0 covering P0 (1 subject)"
          ],
          "key": "reg-benefit_post_missing:P0.1",
          "name": "python3 scripts/check-registers.py --snapshot docs/design/data --only benefit --check",
          "then": [
            "python3 scripts/check-registers.py --snapshot docs/design/data --only benefit --check"
          ],
          "when": [
            "the remedy for reg-benefit_post_missing is applied",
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
        "action": "remedy reg-benefit_post_missing for P0",
        "benefit": "the next conformance audit reports no reg-benefit_post_missing gap for P0, so a P1 finding closes against evidence",
        "persona": "P0"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "1 finding(s) in benefit_post_missing; first: the transition was enacted and no post measurement exists",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "check": "benefit_post_missing",
                  "path": "/var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json",
                  "source": "check-registers",
                  "subject_count": 1,
                  "subjects": [
                    "B7"
                  ]
                }
              ],
              "rule": "reg-benefit_post_missing",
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
      "title": "register: benefit_post_missing"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check reg-adr_bad_key:P0",
      "apply_to": "PLATFORM",
      "artefact": "code",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "reg-adr_bad_key:P0.1"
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
          "evidence": "the rule reg-adr_bad_key fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for P0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check reg-adr_bad_key:P0",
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
          "item": "python3 scripts/check-registers.py --snapshot docs/design/data --only adr --check",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "check": "adr_bad_key",
              "path": "/var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json",
              "source": "check-registers",
              "subject_count": 7,
              "subjects": [
                "blueprint_states",
                "correction_the_demo_credit_p1_was_resolved_before_the_gemba_walk",
                "licensing_frame",
                "options_appraisal",
                "programme_appraisal",
                "reopen_gemba_walk_the_pending_closure_review_and_the_owner_s_dir",
                "solution_intent"
              ]
            }
          ],
          "rule": "reg-adr_bad_key",
          "source": "audit"
        }
      ],
      "feature": "Feature: register: adr_bad_key\n\n  @verify=reg-adr_bad_key:P0.1\n  Scenario: python3 scripts/check-registers.py --snapshot docs/design/data --only adr --check\n    Given the package reg-adr_bad_key:P0 covering P0 (1 subject)\n    When the remedy for reg-adr_bad_key is applied\n    When the conformance audit runs again\n    Then python3 scripts/check-registers.py --snapshot docs/design/data --only adr --check\n",
      "key": "reg-adr_bad_key:P0",
      "kind": "RECORD",
      "owner_project": "P0",
      "rule": "reg-adr_bad_key",
      "scenarios": [
        {
          "given": [
            "the package reg-adr_bad_key:P0 covering P0 (1 subject)"
          ],
          "key": "reg-adr_bad_key:P0.1",
          "name": "python3 scripts/check-registers.py --snapshot docs/design/data --only adr --check",
          "then": [
            "python3 scripts/check-registers.py --snapshot docs/design/data --only adr --check"
          ],
          "when": [
            "the remedy for reg-adr_bad_key is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "P0",
      "severity": "P1",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy reg-adr_bad_key for P0",
        "benefit": "the next conformance audit reports no reg-adr_bad_key gap for P0, so a P1 finding closes against evidence",
        "persona": "P0"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "7 finding(s) in adr_bad_key; first: an ADR row's key is not adr-NNNN; an ADR row's key is not adr-NNNN; an ADR row's key is not adr-NNNN",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "check": "adr_bad_key",
                  "path": "/var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json",
                  "source": "check-registers",
                  "subject_count": 7,
                  "subjects": [
                    "blueprint_states",
                    "correction_the_demo_credit_p1_was_resolved_before_the_gemba_walk",
                    "licensing_frame",
                    "options_appraisal",
                    "programme_appraisal",
                    "reopen_gemba_walk_the_pending_closure_review_and_the_owner_s_dir",
                    "solution_intent"
                  ]
                }
              ],
              "rule": "reg-adr_bad_key",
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
      "title": "register: adr_bad_key"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check msp_assets_typed:P0",
      "apply_to": "PLATFORM",
      "artefact": "governed_asset",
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
          "scenario": "msp_assets_typed:P0.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "msp_assets_typed:P0.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "msp_assets_typed:P0.3"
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
          "evidence": "the rule msp_assets_typed fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for P0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check msp_assets_typed:P0",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "15 subject(s) in one package",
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
          "item": "Each of the 8 narrative kinds and the 7 strategy kinds is an approved governed_asset on P0",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "Each row carries meta.provenance and meta.derived_from naming its source document",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero msp_assets_typed gaps",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "artefacts.json",
          "rule": "msp_assets_typed",
          "source": "snapshot",
          "subjects": [
            "P0:benefits_realization_plan",
            "P0:benefits_strategy",
            "P0:blueprint",
            "P0:business_case",
            "P0:communications_strategy",
            "P0:information_strategy",
            "P0:issue_strategy",
            "P0:mandate",
            "P0:monitoring_strategy",
            "P0:programme_brief",
            "P0:projects_dossier",
            "P0:quality_strategy",
            "P0:refined_vision",
            "P0:resource_strategy",
            "P0:risk_strategy"
          ]
        }
      ],
      "feature": "Feature: Record the MSP definition set as typed governed assets\n\n  @verify=msp_assets_typed:P0.1\n  Scenario: Each of the 8 narrative kinds and the 7 strategy kinds is an approved governed_asset on P0\n    Given the package msp_assets_typed:P0 covering P0 (15 subjects)\n    When the remedy for msp_assets_typed is applied\n    When the conformance audit runs again\n    Then Each of the 8 narrative kinds and the 7 strategy kinds is an approved governed_asset on P0\n\n  @verify=msp_assets_typed:P0.2\n  Scenario: Each row carries meta.provenance and meta.derived_from naming its source document\n    Given the package msp_assets_typed:P0 covering P0 (15 subjects)\n    When the remedy for msp_assets_typed is applied\n    When the conformance audit runs again\n    Then Each row carries meta.provenance and meta.derived_from naming its source document\n\n  @verify=msp_assets_typed:P0.3\n  Scenario: The audit reports zero msp_assets_typed gaps\n    Given the package msp_assets_typed:P0 covering P0 (15 subjects)\n    When the remedy for msp_assets_typed is applied\n    When the conformance audit runs again\n    Then The audit reports zero msp_assets_typed gaps\n",
      "key": "msp_assets_typed:P0",
      "kind": "RECORD",
      "owner_project": "P0",
      "rule": "msp_assets_typed",
      "scenarios": [
        {
          "given": [
            "the package msp_assets_typed:P0 covering P0 (15 subjects)"
          ],
          "key": "msp_assets_typed:P0.1",
          "name": "Each of the 8 narrative kinds and the 7 strategy kinds is an approved governed_asset on P0",
          "then": [
            "Each of the 8 narrative kinds and the 7 strategy kinds is an approved governed_asset on P0"
          ],
          "when": [
            "the remedy for msp_assets_typed is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package msp_assets_typed:P0 covering P0 (15 subjects)"
          ],
          "key": "msp_assets_typed:P0.2",
          "name": "Each row carries meta.provenance and meta.derived_from naming its source document",
          "then": [
            "Each row carries meta.provenance and meta.derived_from naming its source document"
          ],
          "when": [
            "the remedy for msp_assets_typed is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package msp_assets_typed:P0 covering P0 (15 subjects)"
          ],
          "key": "msp_assets_typed:P0.3",
          "name": "The audit reports zero msp_assets_typed gaps",
          "then": [
            "The audit reports zero msp_assets_typed gaps"
          ],
          "when": [
            "the remedy for msp_assets_typed is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "P0",
      "severity": "P2",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy msp_assets_typed for P0",
        "benefit": "the next conformance audit reports no msp_assets_typed gap for P0, so a P2 finding closes against evidence",
        "persona": "P0"
      },
      "subject_count": 15,
      "subjects": [
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:benefits_realization_plan"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:benefits_strategy"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:blueprint"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:business_case"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:communications_strategy"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:information_strategy"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:issue_strategy"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:mandate"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:monitoring_strategy"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:programme_brief"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:projects_dossier"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:quality_strategy"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:refined_vision"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:resource_strategy"
        },
        {
          "detail": "no approved governed_asset of this kind is recorded on the programme project",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "P0:risk_strategy"
        }
      ],
      "title": "Record the MSP definition set as typed governed assets"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:DESIGN-PUBLISH",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 6,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:DESIGN-PUBLISH.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:DESIGN-PUBLISH.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:DESIGN-PUBLISH.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:DESIGN-PUBLISH.4"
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
          "evidence": "closes a P2 gap for DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "6 subject(s) in one package",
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
            "DESIGN-PUBLISH:change-control",
            "DESIGN-PUBLISH:compliance-review",
            "DESIGN-PUBLISH:delivery-contract",
            "DESIGN-PUBLISH:project-baseline",
            "DESIGN-PUBLISH:project-wbs",
            "DESIGN-PUBLISH:statement-of-architecture-work"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:DESIGN-PUBLISH.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:DESIGN-PUBLISH covering DESIGN-PUBLISH (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:DESIGN-PUBLISH.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:DESIGN-PUBLISH covering DESIGN-PUBLISH (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:DESIGN-PUBLISH.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:DESIGN-PUBLISH covering DESIGN-PUBLISH (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:DESIGN-PUBLISH.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:DESIGN-PUBLISH covering DESIGN-PUBLISH (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:DESIGN-PUBLISH",
      "kind": "RECORD",
      "owner_project": "DESIGN-PUBLISH",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:DESIGN-PUBLISH covering DESIGN-PUBLISH (6 subjects)"
          ],
          "key": "project_class_outputs:DESIGN-PUBLISH.1",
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
            "the package project_class_outputs:DESIGN-PUBLISH covering DESIGN-PUBLISH (6 subjects)"
          ],
          "key": "project_class_outputs:DESIGN-PUBLISH.2",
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
            "the package project_class_outputs:DESIGN-PUBLISH covering DESIGN-PUBLISH (6 subjects)"
          ],
          "key": "project_class_outputs:DESIGN-PUBLISH.3",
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
            "the package project_class_outputs:DESIGN-PUBLISH covering DESIGN-PUBLISH (6 subjects)"
          ],
          "key": "project_class_outputs:DESIGN-PUBLISH.4",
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
      "scope": "DESIGN-PUBLISH",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for DESIGN-PUBLISH",
        "benefit": "the next conformance audit reports no project_class_outputs gap for DESIGN-PUBLISH, so a P2 finding closes against evidence",
        "persona": "DESIGN-PUBLISH"
      },
      "subject_count": 6,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "DESIGN-PUBLISH:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "DESIGN-PUBLISH:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "DESIGN-PUBLISH:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "DESIGN-PUBLISH:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "DESIGN-PUBLISH:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "DESIGN-PUBLISH:statement-of-architecture-work"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:PLATFORM",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 5,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:PLATFORM.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:PLATFORM.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:PLATFORM.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:PLATFORM.4"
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
          "evidence": "closes a P2 gap for PLATFORM",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:PLATFORM",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "5 subject(s) in one package",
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
            "PLATFORM:change-control",
            "PLATFORM:delivery-contract",
            "PLATFORM:project-baseline",
            "PLATFORM:project-wbs",
            "PLATFORM:statement-of-architecture-work"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:PLATFORM.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:PLATFORM covering PLATFORM (5 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:PLATFORM.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:PLATFORM covering PLATFORM (5 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:PLATFORM.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:PLATFORM covering PLATFORM (5 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:PLATFORM.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:PLATFORM covering PLATFORM (5 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:PLATFORM",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:PLATFORM covering PLATFORM (5 subjects)"
          ],
          "key": "project_class_outputs:PLATFORM.1",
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
            "the package project_class_outputs:PLATFORM covering PLATFORM (5 subjects)"
          ],
          "key": "project_class_outputs:PLATFORM.2",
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
            "the package project_class_outputs:PLATFORM covering PLATFORM (5 subjects)"
          ],
          "key": "project_class_outputs:PLATFORM.3",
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
            "the package project_class_outputs:PLATFORM covering PLATFORM (5 subjects)"
          ],
          "key": "project_class_outputs:PLATFORM.4",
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
      "scope": "PLATFORM",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for PLATFORM",
        "benefit": "the next conformance audit reports no project_class_outputs gap for PLATFORM, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 5,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "PLATFORM:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "PLATFORM:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "PLATFORM:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "PLATFORM:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "PLATFORM:statement-of-architecture-work"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:S00",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 4,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S00.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S00.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S00.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S00.4"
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
          "evidence": "closes a P2 gap for S00",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:S00",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "4 subject(s) in one package",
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
            "S00:change-control",
            "S00:compliance-review",
            "S00:delivery-contract",
            "S00:project-baseline"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:S00.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:S00 covering S00 (4 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:S00.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:S00 covering S00 (4 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:S00.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:S00 covering S00 (4 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:S00.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:S00 covering S00 (4 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:S00",
      "kind": "RECORD",
      "owner_project": "S00",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:S00 covering S00 (4 subjects)"
          ],
          "key": "project_class_outputs:S00.1",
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
            "the package project_class_outputs:S00 covering S00 (4 subjects)"
          ],
          "key": "project_class_outputs:S00.2",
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
            "the package project_class_outputs:S00 covering S00 (4 subjects)"
          ],
          "key": "project_class_outputs:S00.3",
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
            "the package project_class_outputs:S00 covering S00 (4 subjects)"
          ],
          "key": "project_class_outputs:S00.4",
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
      "scope": "S00",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for S00",
        "benefit": "the next conformance audit reports no project_class_outputs gap for S00, so a P2 finding closes against evidence",
        "persona": "S00"
      },
      "subject_count": 4,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S00:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S00:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S00:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S00:project-baseline"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:S01",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 6,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S01.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S01.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S01.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S01.4"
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
          "evidence": "closes a P2 gap for S01",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:S01",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "6 subject(s) in one package",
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
            "S01:change-control",
            "S01:compliance-review",
            "S01:delivery-contract",
            "S01:project-baseline",
            "S01:project-wbs",
            "S01:statement-of-architecture-work"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:S01.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:S01 covering S01 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:S01.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:S01 covering S01 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:S01.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:S01 covering S01 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:S01.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:S01 covering S01 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:S01",
      "kind": "RECORD",
      "owner_project": "S01",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:S01 covering S01 (6 subjects)"
          ],
          "key": "project_class_outputs:S01.1",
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
            "the package project_class_outputs:S01 covering S01 (6 subjects)"
          ],
          "key": "project_class_outputs:S01.2",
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
            "the package project_class_outputs:S01 covering S01 (6 subjects)"
          ],
          "key": "project_class_outputs:S01.3",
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
            "the package project_class_outputs:S01 covering S01 (6 subjects)"
          ],
          "key": "project_class_outputs:S01.4",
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
      "scope": "S01",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for S01",
        "benefit": "the next conformance audit reports no project_class_outputs gap for S01, so a P2 finding closes against evidence",
        "persona": "S01"
      },
      "subject_count": 6,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S01:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S01:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S01:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S01:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S01:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S01:statement-of-architecture-work"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:S02",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 6,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S02.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S02.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S02.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S02.4"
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
          "evidence": "closes a P2 gap for S02",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:S02",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "6 subject(s) in one package",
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
            "S02:change-control",
            "S02:compliance-review",
            "S02:delivery-contract",
            "S02:project-baseline",
            "S02:project-wbs",
            "S02:statement-of-architecture-work"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:S02.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:S02 covering S02 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:S02.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:S02 covering S02 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:S02.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:S02 covering S02 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:S02.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:S02 covering S02 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:S02",
      "kind": "RECORD",
      "owner_project": "S02",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:S02 covering S02 (6 subjects)"
          ],
          "key": "project_class_outputs:S02.1",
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
            "the package project_class_outputs:S02 covering S02 (6 subjects)"
          ],
          "key": "project_class_outputs:S02.2",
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
            "the package project_class_outputs:S02 covering S02 (6 subjects)"
          ],
          "key": "project_class_outputs:S02.3",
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
            "the package project_class_outputs:S02 covering S02 (6 subjects)"
          ],
          "key": "project_class_outputs:S02.4",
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
      "scope": "S02",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for S02",
        "benefit": "the next conformance audit reports no project_class_outputs gap for S02, so a P2 finding closes against evidence",
        "persona": "S02"
      },
      "subject_count": 6,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S02:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S02:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S02:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S02:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S02:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S02:statement-of-architecture-work"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:S03",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 6,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S03.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S03.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S03.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S03.4"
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
          "evidence": "closes a P2 gap for S03",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:S03",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "6 subject(s) in one package",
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
            "S03:change-control",
            "S03:compliance-review",
            "S03:delivery-contract",
            "S03:project-baseline",
            "S03:project-wbs",
            "S03:statement-of-architecture-work"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:S03.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:S03 covering S03 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:S03.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:S03 covering S03 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:S03.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:S03 covering S03 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:S03.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:S03 covering S03 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:S03",
      "kind": "RECORD",
      "owner_project": "S03",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:S03 covering S03 (6 subjects)"
          ],
          "key": "project_class_outputs:S03.1",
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
            "the package project_class_outputs:S03 covering S03 (6 subjects)"
          ],
          "key": "project_class_outputs:S03.2",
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
            "the package project_class_outputs:S03 covering S03 (6 subjects)"
          ],
          "key": "project_class_outputs:S03.3",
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
            "the package project_class_outputs:S03 covering S03 (6 subjects)"
          ],
          "key": "project_class_outputs:S03.4",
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
      "scope": "S03",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for S03",
        "benefit": "the next conformance audit reports no project_class_outputs gap for S03, so a P2 finding closes against evidence",
        "persona": "S03"
      },
      "subject_count": 6,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S03:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S03:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S03:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S03:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S03:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S03:statement-of-architecture-work"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:S06a",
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
          "scenario": "project_class_outputs:S06a.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S06a.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S06a.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:S06a.4"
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
          "evidence": "closes a P2 gap for S06a",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:S06a",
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
            "S06a:project-brief"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:S06a.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:S06a covering S06a (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:S06a.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:S06a covering S06a (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:S06a.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:S06a covering S06a (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:S06a.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:S06a covering S06a (1 subject)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:S06a",
      "kind": "RECORD",
      "owner_project": "S06a",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:S06a covering S06a (1 subject)"
          ],
          "key": "project_class_outputs:S06a.1",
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
            "the package project_class_outputs:S06a covering S06a (1 subject)"
          ],
          "key": "project_class_outputs:S06a.2",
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
            "the package project_class_outputs:S06a covering S06a (1 subject)"
          ],
          "key": "project_class_outputs:S06a.3",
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
            "the package project_class_outputs:S06a covering S06a (1 subject)"
          ],
          "key": "project_class_outputs:S06a.4",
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
      "scope": "S06a",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for S06a",
        "benefit": "the next conformance audit reports no project_class_outputs gap for S06a, so a P2 finding closes against evidence",
        "persona": "S06a"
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
          "subject": "S06a:project-brief"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:SPEC-V2",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 7,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:SPEC-V2.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:SPEC-V2.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:SPEC-V2.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:SPEC-V2.4"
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
          "evidence": "closes a P2 gap for SPEC-V2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:SPEC-V2",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "7 subject(s) in one package",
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
            "SPEC-V2:change-control",
            "SPEC-V2:compliance-review",
            "SPEC-V2:delivery-contract",
            "SPEC-V2:evidence",
            "SPEC-V2:project-baseline",
            "SPEC-V2:project-wbs",
            "SPEC-V2:statement-of-architecture-work"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:SPEC-V2.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:SPEC-V2 covering SPEC-V2 (7 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:SPEC-V2.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:SPEC-V2 covering SPEC-V2 (7 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:SPEC-V2.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:SPEC-V2 covering SPEC-V2 (7 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:SPEC-V2.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:SPEC-V2 covering SPEC-V2 (7 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:SPEC-V2",
      "kind": "RECORD",
      "owner_project": "SPEC-V2",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:SPEC-V2 covering SPEC-V2 (7 subjects)"
          ],
          "key": "project_class_outputs:SPEC-V2.1",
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
            "the package project_class_outputs:SPEC-V2 covering SPEC-V2 (7 subjects)"
          ],
          "key": "project_class_outputs:SPEC-V2.2",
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
            "the package project_class_outputs:SPEC-V2 covering SPEC-V2 (7 subjects)"
          ],
          "key": "project_class_outputs:SPEC-V2.3",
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
            "the package project_class_outputs:SPEC-V2 covering SPEC-V2 (7 subjects)"
          ],
          "key": "project_class_outputs:SPEC-V2.4",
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
      "scope": "SPEC-V2",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for SPEC-V2",
        "benefit": "the next conformance audit reports no project_class_outputs gap for SPEC-V2, so a P2 finding closes against evidence",
        "persona": "SPEC-V2"
      },
      "subject_count": 7,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "SPEC-V2:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "SPEC-V2:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "SPEC-V2:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "SPEC-V2:evidence"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "SPEC-V2:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "SPEC-V2:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "SPEC-V2:statement-of-architecture-work"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:T0",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 6,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T0.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T0.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T0.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T0.4"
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
          "evidence": "closes a P2 gap for T0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:T0",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "6 subject(s) in one package",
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
            "T0:change-control",
            "T0:compliance-review",
            "T0:delivery-contract",
            "T0:project-baseline",
            "T0:project-wbs",
            "T0:statement-of-architecture-work"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:T0.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:T0 covering T0 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:T0.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:T0 covering T0 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:T0.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:T0 covering T0 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:T0.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:T0 covering T0 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:T0",
      "kind": "RECORD",
      "owner_project": "T0",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:T0 covering T0 (6 subjects)"
          ],
          "key": "project_class_outputs:T0.1",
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
            "the package project_class_outputs:T0 covering T0 (6 subjects)"
          ],
          "key": "project_class_outputs:T0.2",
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
            "the package project_class_outputs:T0 covering T0 (6 subjects)"
          ],
          "key": "project_class_outputs:T0.3",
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
            "the package project_class_outputs:T0 covering T0 (6 subjects)"
          ],
          "key": "project_class_outputs:T0.4",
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
      "scope": "T0",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for T0",
        "benefit": "the next conformance audit reports no project_class_outputs gap for T0, so a P2 finding closes against evidence",
        "persona": "T0"
      },
      "subject_count": 6,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T0:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T0:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T0:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T0:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T0:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T0:statement-of-architecture-work"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:T1",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 6,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T1.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T1.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T1.4"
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
          "evidence": "closes a P2 gap for T1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:T1",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "6 subject(s) in one package",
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
            "T1:change-control",
            "T1:compliance-review",
            "T1:delivery-contract",
            "T1:project-baseline",
            "T1:project-wbs",
            "T1:statement-of-architecture-work"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:T1.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:T1 covering T1 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:T1.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:T1 covering T1 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:T1.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:T1 covering T1 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:T1.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:T1 covering T1 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:T1",
      "kind": "RECORD",
      "owner_project": "T1",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:T1 covering T1 (6 subjects)"
          ],
          "key": "project_class_outputs:T1.1",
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
            "the package project_class_outputs:T1 covering T1 (6 subjects)"
          ],
          "key": "project_class_outputs:T1.2",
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
            "the package project_class_outputs:T1 covering T1 (6 subjects)"
          ],
          "key": "project_class_outputs:T1.3",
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
            "the package project_class_outputs:T1 covering T1 (6 subjects)"
          ],
          "key": "project_class_outputs:T1.4",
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
      "scope": "T1",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for T1",
        "benefit": "the next conformance audit reports no project_class_outputs gap for T1, so a P2 finding closes against evidence",
        "persona": "T1"
      },
      "subject_count": 6,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T1:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T1:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T1:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T1:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T1:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T1:statement-of-architecture-work"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:T11",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 6,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T11.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T11.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T11.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T11.4"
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
          "evidence": "closes a P2 gap for T11",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:T11",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "6 subject(s) in one package",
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
            "T11:change-control",
            "T11:compliance-review",
            "T11:delivery-contract",
            "T11:project-baseline",
            "T11:project-wbs",
            "T11:statement-of-architecture-work"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:T11.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:T11 covering T11 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:T11.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:T11 covering T11 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:T11.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:T11 covering T11 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:T11.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:T11 covering T11 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:T11",
      "kind": "RECORD",
      "owner_project": "T11",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:T11 covering T11 (6 subjects)"
          ],
          "key": "project_class_outputs:T11.1",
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
            "the package project_class_outputs:T11 covering T11 (6 subjects)"
          ],
          "key": "project_class_outputs:T11.2",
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
            "the package project_class_outputs:T11 covering T11 (6 subjects)"
          ],
          "key": "project_class_outputs:T11.3",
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
            "the package project_class_outputs:T11 covering T11 (6 subjects)"
          ],
          "key": "project_class_outputs:T11.4",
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
      "scope": "T11",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for T11",
        "benefit": "the next conformance audit reports no project_class_outputs gap for T11, so a P2 finding closes against evidence",
        "persona": "T11"
      },
      "subject_count": 6,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T11:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T11:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T11:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T11:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T11:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T11:statement-of-architecture-work"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:T13",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 3,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T13.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T13.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T13.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T13.4"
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
          "evidence": "closes a P2 gap for T13",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:T13",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "3 subject(s) in one package",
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
            "T13:compliance-review",
            "T13:delivery-contract",
            "T13:project-baseline"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:T13.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:T13 covering T13 (3 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:T13.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:T13 covering T13 (3 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:T13.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:T13 covering T13 (3 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:T13.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:T13 covering T13 (3 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:T13",
      "kind": "RECORD",
      "owner_project": "T13",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:T13 covering T13 (3 subjects)"
          ],
          "key": "project_class_outputs:T13.1",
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
            "the package project_class_outputs:T13 covering T13 (3 subjects)"
          ],
          "key": "project_class_outputs:T13.2",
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
            "the package project_class_outputs:T13 covering T13 (3 subjects)"
          ],
          "key": "project_class_outputs:T13.3",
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
            "the package project_class_outputs:T13 covering T13 (3 subjects)"
          ],
          "key": "project_class_outputs:T13.4",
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
      "scope": "T13",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for T13",
        "benefit": "the next conformance audit reports no project_class_outputs gap for T13, so a P2 finding closes against evidence",
        "persona": "T13"
      },
      "subject_count": 3,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T13:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T13:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T13:project-baseline"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:T2",
      "apply_to": "PLATFORM",
      "artefact": "output_standard_class",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 6,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T2.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T2.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T2.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_class_outputs:T2.4"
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
          "evidence": "closes a P2 gap for T2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_class_outputs:T2",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "6 subject(s) in one package",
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
            "T2:change-control",
            "T2:compliance-review",
            "T2:delivery-contract",
            "T2:project-baseline",
            "T2:project-wbs",
            "T2:statement-of-architecture-work"
          ]
        }
      ],
      "feature": "Feature: Publish every output the project's class requires\n\n  @verify=project_class_outputs:T2.1\n  Scenario: Every category in the project's output-standard class `now` set is published\n    Given the package project_class_outputs:T2 covering T2 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then Every category in the project's output-standard class `now` set is published\n\n  @verify=project_class_outputs:T2.2\n  Scenario: A closed project also publishes its class `closure` set\n    Given the package project_class_outputs:T2 covering T2 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A closed project also publishes its class `closure` set\n\n  @verify=project_class_outputs:T2.3\n  Scenario: A category the standard does not require is recorded as a determination, never silently absent\n    Given the package project_class_outputs:T2 covering T2 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then A category the standard does not require is recorded as a determination, never silently absent\n\n  @verify=project_class_outputs:T2.4\n  Scenario: The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n    Given the package project_class_outputs:T2 covering T2 (6 subjects)\n    When the remedy for project_class_outputs is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_class_outputs gaps, or #1173 carries the disposition\n",
      "key": "project_class_outputs:T2",
      "kind": "RECORD",
      "owner_project": "T2",
      "rule": "project_class_outputs",
      "scenarios": [
        {
          "given": [
            "the package project_class_outputs:T2 covering T2 (6 subjects)"
          ],
          "key": "project_class_outputs:T2.1",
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
            "the package project_class_outputs:T2 covering T2 (6 subjects)"
          ],
          "key": "project_class_outputs:T2.2",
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
            "the package project_class_outputs:T2 covering T2 (6 subjects)"
          ],
          "key": "project_class_outputs:T2.3",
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
            "the package project_class_outputs:T2 covering T2 (6 subjects)"
          ],
          "key": "project_class_outputs:T2.4",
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
      "scope": "T2",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy project_class_outputs for T2",
        "benefit": "the next conformance audit reports no project_class_outputs gap for T2, so a P2 finding closes against evidence",
        "persona": "T2"
      },
      "subject_count": 6,
      "subjects": [
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T2:change-control"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T2:compliance-review"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T2:delivery-contract"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T2:project-baseline"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T2:project-wbs"
        },
        {
          "detail": "the project's output-standard class requires this category and it is not published",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T2:statement-of-architecture-work"
        }
      ],
      "title": "Publish every output the project's class requires"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check seed_live_drift:S06",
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
          "scenario": "seed_live_drift:S06.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "seed_live_drift:S06.2"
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
          "evidence": "closes a P2 gap for S06",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check seed_live_drift:S06",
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
            "S06"
          ]
        }
      ],
      "feature": "Feature: Reconcile the seed with the live rows\n\n  @verify=seed_live_drift:S06.1\n  Scenario: The seeded project facts equal the live rows, or the drift is recorded and approved\n    Given the package seed_live_drift:S06 covering S06 (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The seeded project facts equal the live rows, or the drift is recorded and approved\n\n  @verify=seed_live_drift:S06.2\n  Scenario: The audit reports no seed_live_drift gap for the project\n    Given the package seed_live_drift:S06 covering S06 (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The audit reports no seed_live_drift gap for the project\n",
      "key": "seed_live_drift:S06",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "seed_live_drift",
      "scenarios": [
        {
          "given": [
            "the package seed_live_drift:S06 covering S06 (1 subject)"
          ],
          "key": "seed_live_drift:S06.1",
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
            "the package seed_live_drift:S06 covering S06 (1 subject)"
          ],
          "key": "seed_live_drift:S06.2",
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
      "scope": "S06",
      "severity": "P2",
      "spec": "§5.3",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy seed_live_drift for S06",
        "benefit": "the next conformance audit reports no seed_live_drift gap for S06, so a P2 finding closes against evidence",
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
          "subject": "S06"
        }
      ],
      "title": "Reconcile the seed with the live rows"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check seed_live_drift:S14",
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
          "scenario": "seed_live_drift:S14.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "seed_live_drift:S14.2"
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
          "evidence": "closes a P2 gap for S14",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check seed_live_drift:S14",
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
            "S14"
          ]
        }
      ],
      "feature": "Feature: Reconcile the seed with the live rows\n\n  @verify=seed_live_drift:S14.1\n  Scenario: The seeded project facts equal the live rows, or the drift is recorded and approved\n    Given the package seed_live_drift:S14 covering S14 (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The seeded project facts equal the live rows, or the drift is recorded and approved\n\n  @verify=seed_live_drift:S14.2\n  Scenario: The audit reports no seed_live_drift gap for the project\n    Given the package seed_live_drift:S14 covering S14 (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The audit reports no seed_live_drift gap for the project\n",
      "key": "seed_live_drift:S14",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "seed_live_drift",
      "scenarios": [
        {
          "given": [
            "the package seed_live_drift:S14 covering S14 (1 subject)"
          ],
          "key": "seed_live_drift:S14.1",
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
            "the package seed_live_drift:S14 covering S14 (1 subject)"
          ],
          "key": "seed_live_drift:S14.2",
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
      "scope": "S14",
      "severity": "P2",
      "spec": "§5.3",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy seed_live_drift for S14",
        "benefit": "the next conformance audit reports no seed_live_drift gap for S14, so a P2 finding closes against evidence",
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
          "subject": "S14"
        }
      ],
      "title": "Reconcile the seed with the live rows"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check seed_live_drift:S15",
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
          "scenario": "seed_live_drift:S15.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "seed_live_drift:S15.2"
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
          "evidence": "closes a P2 gap for S15",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check seed_live_drift:S15",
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
            "S15"
          ]
        }
      ],
      "feature": "Feature: Reconcile the seed with the live rows\n\n  @verify=seed_live_drift:S15.1\n  Scenario: The seeded project facts equal the live rows, or the drift is recorded and approved\n    Given the package seed_live_drift:S15 covering S15 (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The seeded project facts equal the live rows, or the drift is recorded and approved\n\n  @verify=seed_live_drift:S15.2\n  Scenario: The audit reports no seed_live_drift gap for the project\n    Given the package seed_live_drift:S15 covering S15 (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The audit reports no seed_live_drift gap for the project\n",
      "key": "seed_live_drift:S15",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "seed_live_drift",
      "scenarios": [
        {
          "given": [
            "the package seed_live_drift:S15 covering S15 (1 subject)"
          ],
          "key": "seed_live_drift:S15.1",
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
            "the package seed_live_drift:S15 covering S15 (1 subject)"
          ],
          "key": "seed_live_drift:S15.2",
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
      "scope": "S15",
      "severity": "P2",
      "spec": "§5.3",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy seed_live_drift for S15",
        "benefit": "the next conformance audit reports no seed_live_drift gap for S15, so a P2 finding closes against evidence",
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
          "subject": "S15"
        }
      ],
      "title": "Reconcile the seed with the live rows"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check seed_live_drift:S19",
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
          "scenario": "seed_live_drift:S19.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "seed_live_drift:S19.2"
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
          "evidence": "closes a P2 gap for S19",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check seed_live_drift:S19",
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
            "S19"
          ]
        }
      ],
      "feature": "Feature: Reconcile the seed with the live rows\n\n  @verify=seed_live_drift:S19.1\n  Scenario: The seeded project facts equal the live rows, or the drift is recorded and approved\n    Given the package seed_live_drift:S19 covering S19 (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The seeded project facts equal the live rows, or the drift is recorded and approved\n\n  @verify=seed_live_drift:S19.2\n  Scenario: The audit reports no seed_live_drift gap for the project\n    Given the package seed_live_drift:S19 covering S19 (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The audit reports no seed_live_drift gap for the project\n",
      "key": "seed_live_drift:S19",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "seed_live_drift",
      "scenarios": [
        {
          "given": [
            "the package seed_live_drift:S19 covering S19 (1 subject)"
          ],
          "key": "seed_live_drift:S19.1",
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
            "the package seed_live_drift:S19 covering S19 (1 subject)"
          ],
          "key": "seed_live_drift:S19.2",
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
      "scope": "S19",
      "severity": "P2",
      "spec": "§5.3",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy seed_live_drift for S19",
        "benefit": "the next conformance audit reports no seed_live_drift gap for S19, so a P2 finding closes against evidence",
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
          "subject": "S19"
        }
      ],
      "title": "Reconcile the seed with the live rows"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check seed_live_drift:T18",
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
          "scenario": "seed_live_drift:T18.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "seed_live_drift:T18.2"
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
          "evidence": "closes a P2 gap for T18",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check seed_live_drift:T18",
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
            "T18"
          ]
        }
      ],
      "feature": "Feature: Reconcile the seed with the live rows\n\n  @verify=seed_live_drift:T18.1\n  Scenario: The seeded project facts equal the live rows, or the drift is recorded and approved\n    Given the package seed_live_drift:T18 covering T18 (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The seeded project facts equal the live rows, or the drift is recorded and approved\n\n  @verify=seed_live_drift:T18.2\n  Scenario: The audit reports no seed_live_drift gap for the project\n    Given the package seed_live_drift:T18 covering T18 (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The audit reports no seed_live_drift gap for the project\n",
      "key": "seed_live_drift:T18",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "seed_live_drift",
      "scenarios": [
        {
          "given": [
            "the package seed_live_drift:T18 covering T18 (1 subject)"
          ],
          "key": "seed_live_drift:T18.1",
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
            "the package seed_live_drift:T18 covering T18 (1 subject)"
          ],
          "key": "seed_live_drift:T18.2",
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
      "scope": "T18",
      "severity": "P2",
      "spec": "§5.3",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy seed_live_drift for T18",
        "benefit": "the next conformance audit reports no seed_live_drift gap for T18, so a P2 finding closes against evidence",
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
          "subject": "T18"
        }
      ],
      "title": "Reconcile the seed with the live rows"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check seed_live_drift:T19F",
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
          "scenario": "seed_live_drift:T19F.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "seed_live_drift:T19F.2"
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
          "evidence": "closes a P2 gap for T19F",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check seed_live_drift:T19F",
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
            "T19F"
          ]
        }
      ],
      "feature": "Feature: Reconcile the seed with the live rows\n\n  @verify=seed_live_drift:T19F.1\n  Scenario: The seeded project facts equal the live rows, or the drift is recorded and approved\n    Given the package seed_live_drift:T19F covering T19F (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The seeded project facts equal the live rows, or the drift is recorded and approved\n\n  @verify=seed_live_drift:T19F.2\n  Scenario: The audit reports no seed_live_drift gap for the project\n    Given the package seed_live_drift:T19F covering T19F (1 subject)\n    When the remedy for seed_live_drift is applied\n    When the conformance audit runs again\n    Then The audit reports no seed_live_drift gap for the project\n",
      "key": "seed_live_drift:T19F",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "seed_live_drift",
      "scenarios": [
        {
          "given": [
            "the package seed_live_drift:T19F covering T19F (1 subject)"
          ],
          "key": "seed_live_drift:T19F.1",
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
            "the package seed_live_drift:T19F covering T19F (1 subject)"
          ],
          "key": "seed_live_drift:T19F.2",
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
      "scope": "T19F",
      "severity": "P2",
      "spec": "§5.3",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy seed_live_drift for T19F",
        "benefit": "the next conformance audit reports no seed_live_drift gap for T19F, so a P2 finding closes against evidence",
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
          "subject": "T19F"
        }
      ],
      "title": "Reconcile the seed with the live rows"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check adr_rows_complete:programme",
      "apply_to": "PLATFORM",
      "artefact": "adr",
      "baseline": {
        "disposition": "rework",
        "earliest_expires": null,
        "entries": 7,
        "owners": []
      },
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "adr_rows_complete:programme.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "adr_rows_complete:programme.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "adr_rows_complete:programme.3"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "adr_rows_complete:programme.4"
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
          "evidence": "the rule adr_rows_complete fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for programme",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check adr_rows_complete:programme",
          "met": true
        },
        {
          "criterion": "Small",
          "evidence": "7 subject(s) in one package",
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
          "item": "Every docs/decisions/NNNN-*.md has an approved adr-NNNN governed_asset",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "Every SPEC_V2 D## decision is a spec-dNN row",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "No kind-adr row carries a key outside the two grammars",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "The audit reports zero adr_rows_complete gaps",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "artefacts.json",
          "rule": "adr_rows_complete",
          "source": "snapshot",
          "subjects": [
            "blueprint_states",
            "correction_the_demo_credit_p1_was_resolved_before_the_gemba_walk",
            "licensing_frame",
            "options_appraisal",
            "programme_appraisal",
            "reopen_gemba_walk_the_pending_closure_review_and_the_owner_s_dir",
            "solution_intent"
          ]
        }
      ],
      "feature": "Feature: Every ADR source and SPEC decision is a register row under its key grammar\n\n  @verify=adr_rows_complete:programme.1\n  Scenario: Every docs/decisions/NNNN-*.md has an approved adr-NNNN governed_asset\n    Given the package adr_rows_complete:programme covering programme (7 subjects)\n    When the remedy for adr_rows_complete is applied\n    When the conformance audit runs again\n    Then Every docs/decisions/NNNN-*.md has an approved adr-NNNN governed_asset\n\n  @verify=adr_rows_complete:programme.2\n  Scenario: Every SPEC_V2 D## decision is a spec-dNN row\n    Given the package adr_rows_complete:programme covering programme (7 subjects)\n    When the remedy for adr_rows_complete is applied\n    When the conformance audit runs again\n    Then Every SPEC_V2 D## decision is a spec-dNN row\n\n  @verify=adr_rows_complete:programme.3\n  Scenario: No kind-adr row carries a key outside the two grammars\n    Given the package adr_rows_complete:programme covering programme (7 subjects)\n    When the remedy for adr_rows_complete is applied\n    When the conformance audit runs again\n    Then No kind-adr row carries a key outside the two grammars\n\n  @verify=adr_rows_complete:programme.4\n  Scenario: The audit reports zero adr_rows_complete gaps\n    Given the package adr_rows_complete:programme covering programme (7 subjects)\n    When the remedy for adr_rows_complete is applied\n    When the conformance audit runs again\n    Then The audit reports zero adr_rows_complete gaps\n",
      "key": "adr_rows_complete:programme",
      "kind": "RECORD",
      "owner_project": "P0",
      "rule": "adr_rows_complete",
      "scenarios": [
        {
          "given": [
            "the package adr_rows_complete:programme covering programme (7 subjects)"
          ],
          "key": "adr_rows_complete:programme.1",
          "name": "Every docs/decisions/NNNN-*.md has an approved adr-NNNN governed_asset",
          "then": [
            "Every docs/decisions/NNNN-*.md has an approved adr-NNNN governed_asset"
          ],
          "when": [
            "the remedy for adr_rows_complete is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package adr_rows_complete:programme covering programme (7 subjects)"
          ],
          "key": "adr_rows_complete:programme.2",
          "name": "Every SPEC_V2 D## decision is a spec-dNN row",
          "then": [
            "Every SPEC_V2 D## decision is a spec-dNN row"
          ],
          "when": [
            "the remedy for adr_rows_complete is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package adr_rows_complete:programme covering programme (7 subjects)"
          ],
          "key": "adr_rows_complete:programme.3",
          "name": "No kind-adr row carries a key outside the two grammars",
          "then": [
            "No kind-adr row carries a key outside the two grammars"
          ],
          "when": [
            "the remedy for adr_rows_complete is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package adr_rows_complete:programme covering programme (7 subjects)"
          ],
          "key": "adr_rows_complete:programme.4",
          "name": "The audit reports zero adr_rows_complete gaps",
          "then": [
            "The audit reports zero adr_rows_complete gaps"
          ],
          "when": [
            "the remedy for adr_rows_complete is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "programme",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy adr_rows_complete for programme",
        "benefit": "the next conformance audit reports no adr_rows_complete gap for programme, so a P2 finding closes against evidence",
        "persona": "P0"
      },
      "subject_count": 7,
      "subjects": [
        {
          "detail": "an adr row's key is neither adr-NNNN nor spec-dNN",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "blueprint_states"
        },
        {
          "detail": "an adr row's key is neither adr-NNNN nor spec-dNN",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "correction_the_demo_credit_p1_was_resolved_before_the_gemba_walk"
        },
        {
          "detail": "an adr row's key is neither adr-NNNN nor spec-dNN",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "licensing_frame"
        },
        {
          "detail": "an adr row's key is neither adr-NNNN nor spec-dNN",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "options_appraisal"
        },
        {
          "detail": "an adr row's key is neither adr-NNNN nor spec-dNN",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "programme_appraisal"
        },
        {
          "detail": "an adr row's key is neither adr-NNNN nor spec-dNN",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "reopen_gemba_walk_the_pending_closure_review_and_the_owner_s_dir"
        },
        {
          "detail": "an adr row's key is neither adr-NNNN nor spec-dNN",
          "disposition": "rework",
          "evidence": [],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "solution_intent"
        }
      ],
      "title": "Every ADR source and SPEC decision is a register row under its key grammar"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:DESIGN-PUBLISH",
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
          "scenario": "project_decision_record:DESIGN-PUBLISH.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:DESIGN-PUBLISH.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:DESIGN-PUBLISH.3"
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
          "evidence": "closes a P2 gap for DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:DESIGN-PUBLISH",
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
            "DESIGN-PUBLISH"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:DESIGN-PUBLISH.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:DESIGN-PUBLISH.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:DESIGN-PUBLISH.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:DESIGN-PUBLISH",
      "kind": "RECORD",
      "owner_project": "DESIGN-PUBLISH",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)"
          ],
          "key": "project_decision_record:DESIGN-PUBLISH.1",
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
            "the package project_decision_record:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)"
          ],
          "key": "project_decision_record:DESIGN-PUBLISH.2",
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
            "the package project_decision_record:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)"
          ],
          "key": "project_decision_record:DESIGN-PUBLISH.3",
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
      "scope": "DESIGN-PUBLISH",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for DESIGN-PUBLISH",
        "benefit": "the next conformance audit reports no project_decision_record gap for DESIGN-PUBLISH, so a P2 finding closes against evidence",
        "persona": "DESIGN-PUBLISH"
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
          "subject": "DESIGN-PUBLISH"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:GEMBA-WALK",
      "apply_to": "GEMBA-WALK",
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
          "scenario": "project_decision_record:GEMBA-WALK.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:GEMBA-WALK.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:GEMBA-WALK.3"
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
          "evidence": "closes a P2 gap for GEMBA-WALK",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:GEMBA-WALK",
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
            "GEMBA-WALK"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:GEMBA-WALK.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:GEMBA-WALK covering GEMBA-WALK (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:GEMBA-WALK.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:GEMBA-WALK covering GEMBA-WALK (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:GEMBA-WALK.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:GEMBA-WALK covering GEMBA-WALK (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:GEMBA-WALK",
      "kind": "RECORD",
      "owner_project": "GEMBA-WALK",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:GEMBA-WALK covering GEMBA-WALK (1 subject)"
          ],
          "key": "project_decision_record:GEMBA-WALK.1",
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
            "the package project_decision_record:GEMBA-WALK covering GEMBA-WALK (1 subject)"
          ],
          "key": "project_decision_record:GEMBA-WALK.2",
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
            "the package project_decision_record:GEMBA-WALK covering GEMBA-WALK (1 subject)"
          ],
          "key": "project_decision_record:GEMBA-WALK.3",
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
      "scope": "GEMBA-WALK",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for GEMBA-WALK",
        "benefit": "the next conformance audit reports no project_decision_record gap for GEMBA-WALK, so a P2 finding closes against evidence",
        "persona": "GEMBA-WALK"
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
          "subject": "GEMBA-WALK"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:P0",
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
          "scenario": "project_decision_record:P0.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:P0.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:P0.3"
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
          "evidence": "closes a P2 gap for P0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:P0",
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
            "P0"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:P0.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:P0 covering P0 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:P0.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:P0 covering P0 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:P0.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:P0 covering P0 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:P0",
      "kind": "RECORD",
      "owner_project": "P0",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:P0 covering P0 (1 subject)"
          ],
          "key": "project_decision_record:P0.1",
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
            "the package project_decision_record:P0 covering P0 (1 subject)"
          ],
          "key": "project_decision_record:P0.2",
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
            "the package project_decision_record:P0 covering P0 (1 subject)"
          ],
          "key": "project_decision_record:P0.3",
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
      "scope": "P0",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for P0",
        "benefit": "the next conformance audit reports no project_decision_record gap for P0, so a P2 finding closes against evidence",
        "persona": "P0"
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
          "subject": "P0"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:PLATFORM",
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
          "scenario": "project_decision_record:PLATFORM.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:PLATFORM.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:PLATFORM.3"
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
          "evidence": "closes a P2 gap for PLATFORM",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:PLATFORM",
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
            "PLATFORM"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:PLATFORM.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:PLATFORM covering PLATFORM (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:PLATFORM.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:PLATFORM covering PLATFORM (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:PLATFORM.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:PLATFORM covering PLATFORM (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:PLATFORM",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:PLATFORM covering PLATFORM (1 subject)"
          ],
          "key": "project_decision_record:PLATFORM.1",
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
            "the package project_decision_record:PLATFORM covering PLATFORM (1 subject)"
          ],
          "key": "project_decision_record:PLATFORM.2",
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
            "the package project_decision_record:PLATFORM covering PLATFORM (1 subject)"
          ],
          "key": "project_decision_record:PLATFORM.3",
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
      "scope": "PLATFORM",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for PLATFORM",
        "benefit": "the next conformance audit reports no project_decision_record gap for PLATFORM, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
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
          "subject": "PLATFORM"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S00",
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
          "scenario": "project_decision_record:S00.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S00.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S00.3"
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
          "evidence": "closes a P2 gap for S00",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S00",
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
            "S00"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S00.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S00 covering S00 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S00.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S00 covering S00 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S00.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S00 covering S00 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S00",
      "kind": "RECORD",
      "owner_project": "S00",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S00 covering S00 (1 subject)"
          ],
          "key": "project_decision_record:S00.1",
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
            "the package project_decision_record:S00 covering S00 (1 subject)"
          ],
          "key": "project_decision_record:S00.2",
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
            "the package project_decision_record:S00 covering S00 (1 subject)"
          ],
          "key": "project_decision_record:S00.3",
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
      "scope": "S00",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S00",
        "benefit": "the next conformance audit reports no project_decision_record gap for S00, so a P2 finding closes against evidence",
        "persona": "S00"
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
          "subject": "S00"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S01",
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
          "scenario": "project_decision_record:S01.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S01.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S01.3"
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
          "evidence": "closes a P2 gap for S01",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S01",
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
            "S01"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S01.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S01 covering S01 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S01.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S01 covering S01 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S01.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S01 covering S01 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S01",
      "kind": "RECORD",
      "owner_project": "S01",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S01 covering S01 (1 subject)"
          ],
          "key": "project_decision_record:S01.1",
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
            "the package project_decision_record:S01 covering S01 (1 subject)"
          ],
          "key": "project_decision_record:S01.2",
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
            "the package project_decision_record:S01 covering S01 (1 subject)"
          ],
          "key": "project_decision_record:S01.3",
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
      "scope": "S01",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S01",
        "benefit": "the next conformance audit reports no project_decision_record gap for S01, so a P2 finding closes against evidence",
        "persona": "S01"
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
          "subject": "S01"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S02",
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
          "scenario": "project_decision_record:S02.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S02.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S02.3"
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
          "evidence": "closes a P2 gap for S02",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S02",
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
            "S02"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S02.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S02 covering S02 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S02.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S02 covering S02 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S02.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S02 covering S02 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S02",
      "kind": "RECORD",
      "owner_project": "S02",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S02 covering S02 (1 subject)"
          ],
          "key": "project_decision_record:S02.1",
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
            "the package project_decision_record:S02 covering S02 (1 subject)"
          ],
          "key": "project_decision_record:S02.2",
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
            "the package project_decision_record:S02 covering S02 (1 subject)"
          ],
          "key": "project_decision_record:S02.3",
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
      "scope": "S02",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S02",
        "benefit": "the next conformance audit reports no project_decision_record gap for S02, so a P2 finding closes against evidence",
        "persona": "S02"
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
          "subject": "S02"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S03",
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
          "scenario": "project_decision_record:S03.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S03.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S03.3"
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
          "evidence": "closes a P2 gap for S03",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S03",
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
            "S03"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S03.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S03 covering S03 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S03.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S03 covering S03 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S03.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S03 covering S03 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S03",
      "kind": "RECORD",
      "owner_project": "S03",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S03 covering S03 (1 subject)"
          ],
          "key": "project_decision_record:S03.1",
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
            "the package project_decision_record:S03 covering S03 (1 subject)"
          ],
          "key": "project_decision_record:S03.2",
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
            "the package project_decision_record:S03 covering S03 (1 subject)"
          ],
          "key": "project_decision_record:S03.3",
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
      "scope": "S03",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S03",
        "benefit": "the next conformance audit reports no project_decision_record gap for S03, so a P2 finding closes against evidence",
        "persona": "S03"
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
          "subject": "S03"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S04",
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
          "scenario": "project_decision_record:S04.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S04.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S04.3"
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
          "evidence": "closes a P2 gap for S04",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S04",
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
            "S04"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S04.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S04 covering S04 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S04.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S04 covering S04 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S04.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S04 covering S04 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S04",
      "kind": "RECORD",
      "owner_project": "S04",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S04 covering S04 (1 subject)"
          ],
          "key": "project_decision_record:S04.1",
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
            "the package project_decision_record:S04 covering S04 (1 subject)"
          ],
          "key": "project_decision_record:S04.2",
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
            "the package project_decision_record:S04 covering S04 (1 subject)"
          ],
          "key": "project_decision_record:S04.3",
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
      "scope": "S04",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S04",
        "benefit": "the next conformance audit reports no project_decision_record gap for S04, so a P2 finding closes against evidence",
        "persona": "S04"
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
          "subject": "S04"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S05",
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
          "scenario": "project_decision_record:S05.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S05.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S05.3"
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
          "evidence": "closes a P2 gap for S05",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S05",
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
            "S05"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S05.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S05 covering S05 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S05.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S05 covering S05 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S05.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S05 covering S05 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S05",
      "kind": "RECORD",
      "owner_project": "S05",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S05 covering S05 (1 subject)"
          ],
          "key": "project_decision_record:S05.1",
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
            "the package project_decision_record:S05 covering S05 (1 subject)"
          ],
          "key": "project_decision_record:S05.2",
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
            "the package project_decision_record:S05 covering S05 (1 subject)"
          ],
          "key": "project_decision_record:S05.3",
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
      "scope": "S05",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S05",
        "benefit": "the next conformance audit reports no project_decision_record gap for S05, so a P2 finding closes against evidence",
        "persona": "S05"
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
          "subject": "S05"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S06",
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
          "scenario": "project_decision_record:S06.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S06.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S06.3"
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
          "evidence": "closes a P2 gap for S06",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S06",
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
            "S06"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S06.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S06 covering S06 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S06.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S06 covering S06 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S06.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S06 covering S06 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S06",
      "kind": "RECORD",
      "owner_project": "S06",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S06 covering S06 (1 subject)"
          ],
          "key": "project_decision_record:S06.1",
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
            "the package project_decision_record:S06 covering S06 (1 subject)"
          ],
          "key": "project_decision_record:S06.2",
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
            "the package project_decision_record:S06 covering S06 (1 subject)"
          ],
          "key": "project_decision_record:S06.3",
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
      "scope": "S06",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S06",
        "benefit": "the next conformance audit reports no project_decision_record gap for S06, so a P2 finding closes against evidence",
        "persona": "S06"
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
          "subject": "S06"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S06a",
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
          "scenario": "project_decision_record:S06a.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S06a.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S06a.3"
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
          "evidence": "closes a P2 gap for S06a",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S06a",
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
            "S06a"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S06a.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S06a covering S06a (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S06a.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S06a covering S06a (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S06a.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S06a covering S06a (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S06a",
      "kind": "RECORD",
      "owner_project": "S06a",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S06a covering S06a (1 subject)"
          ],
          "key": "project_decision_record:S06a.1",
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
            "the package project_decision_record:S06a covering S06a (1 subject)"
          ],
          "key": "project_decision_record:S06a.2",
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
            "the package project_decision_record:S06a covering S06a (1 subject)"
          ],
          "key": "project_decision_record:S06a.3",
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
      "scope": "S06a",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S06a",
        "benefit": "the next conformance audit reports no project_decision_record gap for S06a, so a P2 finding closes against evidence",
        "persona": "S06a"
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
          "subject": "S06a"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S06b",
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
          "scenario": "project_decision_record:S06b.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S06b.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S06b.3"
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
          "evidence": "closes a P2 gap for S06b",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S06b",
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
            "S06b"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S06b.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S06b covering S06b (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S06b.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S06b covering S06b (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S06b.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S06b covering S06b (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S06b",
      "kind": "RECORD",
      "owner_project": "S06b",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S06b covering S06b (1 subject)"
          ],
          "key": "project_decision_record:S06b.1",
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
            "the package project_decision_record:S06b covering S06b (1 subject)"
          ],
          "key": "project_decision_record:S06b.2",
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
            "the package project_decision_record:S06b covering S06b (1 subject)"
          ],
          "key": "project_decision_record:S06b.3",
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
      "scope": "S06b",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S06b",
        "benefit": "the next conformance audit reports no project_decision_record gap for S06b, so a P2 finding closes against evidence",
        "persona": "S06b"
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
          "subject": "S06b"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S06c",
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
          "scenario": "project_decision_record:S06c.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S06c.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S06c.3"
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
          "evidence": "closes a P2 gap for S06c",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S06c",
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
            "S06c"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S06c.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S06c covering S06c (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S06c.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S06c covering S06c (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S06c.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S06c covering S06c (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S06c",
      "kind": "RECORD",
      "owner_project": "S06c",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S06c covering S06c (1 subject)"
          ],
          "key": "project_decision_record:S06c.1",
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
            "the package project_decision_record:S06c covering S06c (1 subject)"
          ],
          "key": "project_decision_record:S06c.2",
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
            "the package project_decision_record:S06c covering S06c (1 subject)"
          ],
          "key": "project_decision_record:S06c.3",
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
      "scope": "S06c",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S06c",
        "benefit": "the next conformance audit reports no project_decision_record gap for S06c, so a P2 finding closes against evidence",
        "persona": "S06c"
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
          "subject": "S06c"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S06d",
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
          "scenario": "project_decision_record:S06d.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S06d.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S06d.3"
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
          "evidence": "closes a P2 gap for S06d",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S06d",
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
            "S06d"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S06d.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S06d covering S06d (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S06d.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S06d covering S06d (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S06d.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S06d covering S06d (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S06d",
      "kind": "RECORD",
      "owner_project": "S06d",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S06d covering S06d (1 subject)"
          ],
          "key": "project_decision_record:S06d.1",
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
            "the package project_decision_record:S06d covering S06d (1 subject)"
          ],
          "key": "project_decision_record:S06d.2",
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
            "the package project_decision_record:S06d covering S06d (1 subject)"
          ],
          "key": "project_decision_record:S06d.3",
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
      "scope": "S06d",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S06d",
        "benefit": "the next conformance audit reports no project_decision_record gap for S06d, so a P2 finding closes against evidence",
        "persona": "S06d"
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
          "subject": "S06d"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S07",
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
          "scenario": "project_decision_record:S07.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S07.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S07.3"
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
          "evidence": "closes a P2 gap for S07",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S07",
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
            "S07"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S07.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S07 covering S07 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S07.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S07 covering S07 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S07.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S07 covering S07 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S07",
      "kind": "RECORD",
      "owner_project": "S07",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S07 covering S07 (1 subject)"
          ],
          "key": "project_decision_record:S07.1",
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
            "the package project_decision_record:S07 covering S07 (1 subject)"
          ],
          "key": "project_decision_record:S07.2",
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
            "the package project_decision_record:S07 covering S07 (1 subject)"
          ],
          "key": "project_decision_record:S07.3",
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
      "scope": "S07",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S07",
        "benefit": "the next conformance audit reports no project_decision_record gap for S07, so a P2 finding closes against evidence",
        "persona": "S07"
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
          "subject": "S07"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S08",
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
          "scenario": "project_decision_record:S08.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S08.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S08.3"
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
          "evidence": "closes a P2 gap for S08",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S08",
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
            "S08"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S08.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S08 covering S08 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S08.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S08 covering S08 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S08.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S08 covering S08 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S08",
      "kind": "RECORD",
      "owner_project": "S08",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S08 covering S08 (1 subject)"
          ],
          "key": "project_decision_record:S08.1",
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
            "the package project_decision_record:S08 covering S08 (1 subject)"
          ],
          "key": "project_decision_record:S08.2",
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
            "the package project_decision_record:S08 covering S08 (1 subject)"
          ],
          "key": "project_decision_record:S08.3",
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
      "scope": "S08",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S08",
        "benefit": "the next conformance audit reports no project_decision_record gap for S08, so a P2 finding closes against evidence",
        "persona": "S08"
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
          "subject": "S08"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S09",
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
          "scenario": "project_decision_record:S09.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S09.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S09.3"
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
          "evidence": "closes a P2 gap for S09",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S09",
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
            "S09"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S09.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S09 covering S09 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S09.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S09 covering S09 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S09.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S09 covering S09 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S09",
      "kind": "RECORD",
      "owner_project": "S09",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S09 covering S09 (1 subject)"
          ],
          "key": "project_decision_record:S09.1",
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
            "the package project_decision_record:S09 covering S09 (1 subject)"
          ],
          "key": "project_decision_record:S09.2",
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
            "the package project_decision_record:S09 covering S09 (1 subject)"
          ],
          "key": "project_decision_record:S09.3",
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
      "scope": "S09",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S09",
        "benefit": "the next conformance audit reports no project_decision_record gap for S09, so a P2 finding closes against evidence",
        "persona": "S09"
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
          "subject": "S09"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S10",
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
          "scenario": "project_decision_record:S10.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S10.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S10.3"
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
          "evidence": "closes a P2 gap for S10",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S10",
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
            "S10"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S10.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S10 covering S10 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S10.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S10 covering S10 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S10.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S10 covering S10 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S10",
      "kind": "RECORD",
      "owner_project": "S10",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S10 covering S10 (1 subject)"
          ],
          "key": "project_decision_record:S10.1",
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
            "the package project_decision_record:S10 covering S10 (1 subject)"
          ],
          "key": "project_decision_record:S10.2",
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
            "the package project_decision_record:S10 covering S10 (1 subject)"
          ],
          "key": "project_decision_record:S10.3",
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
      "scope": "S10",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S10",
        "benefit": "the next conformance audit reports no project_decision_record gap for S10, so a P2 finding closes against evidence",
        "persona": "S10"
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
          "subject": "S10"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S11",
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
          "scenario": "project_decision_record:S11.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S11.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S11.3"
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
          "evidence": "closes a P2 gap for S11",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S11",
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
            "S11"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S11.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S11 covering S11 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S11.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S11 covering S11 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S11.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S11 covering S11 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S11",
      "kind": "RECORD",
      "owner_project": "S11",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S11 covering S11 (1 subject)"
          ],
          "key": "project_decision_record:S11.1",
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
            "the package project_decision_record:S11 covering S11 (1 subject)"
          ],
          "key": "project_decision_record:S11.2",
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
            "the package project_decision_record:S11 covering S11 (1 subject)"
          ],
          "key": "project_decision_record:S11.3",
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
      "scope": "S11",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S11",
        "benefit": "the next conformance audit reports no project_decision_record gap for S11, so a P2 finding closes against evidence",
        "persona": "S11"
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
          "subject": "S11"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S12",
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
          "scenario": "project_decision_record:S12.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S12.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S12.3"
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
          "evidence": "closes a P2 gap for S12",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S12",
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
            "S12"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S12.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S12 covering S12 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S12.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S12 covering S12 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S12.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S12 covering S12 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S12",
      "kind": "RECORD",
      "owner_project": "S12",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S12 covering S12 (1 subject)"
          ],
          "key": "project_decision_record:S12.1",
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
            "the package project_decision_record:S12 covering S12 (1 subject)"
          ],
          "key": "project_decision_record:S12.2",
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
            "the package project_decision_record:S12 covering S12 (1 subject)"
          ],
          "key": "project_decision_record:S12.3",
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
      "scope": "S12",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S12",
        "benefit": "the next conformance audit reports no project_decision_record gap for S12, so a P2 finding closes against evidence",
        "persona": "S12"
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
          "subject": "S12"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S13",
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
          "scenario": "project_decision_record:S13.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S13.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S13.3"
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
          "evidence": "closes a P2 gap for S13",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S13",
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
            "S13"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S13.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S13 covering S13 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S13.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S13 covering S13 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S13.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S13 covering S13 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S13",
      "kind": "RECORD",
      "owner_project": "S13",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S13 covering S13 (1 subject)"
          ],
          "key": "project_decision_record:S13.1",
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
            "the package project_decision_record:S13 covering S13 (1 subject)"
          ],
          "key": "project_decision_record:S13.2",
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
            "the package project_decision_record:S13 covering S13 (1 subject)"
          ],
          "key": "project_decision_record:S13.3",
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
      "scope": "S13",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S13",
        "benefit": "the next conformance audit reports no project_decision_record gap for S13, so a P2 finding closes against evidence",
        "persona": "S13"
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
          "subject": "S13"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S14",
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
          "scenario": "project_decision_record:S14.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S14.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S14.3"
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
          "evidence": "closes a P2 gap for S14",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S14",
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
            "S14"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S14.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S14 covering S14 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S14.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S14 covering S14 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S14.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S14 covering S14 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S14",
      "kind": "RECORD",
      "owner_project": "S14",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S14 covering S14 (1 subject)"
          ],
          "key": "project_decision_record:S14.1",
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
            "the package project_decision_record:S14 covering S14 (1 subject)"
          ],
          "key": "project_decision_record:S14.2",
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
            "the package project_decision_record:S14 covering S14 (1 subject)"
          ],
          "key": "project_decision_record:S14.3",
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
      "scope": "S14",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S14",
        "benefit": "the next conformance audit reports no project_decision_record gap for S14, so a P2 finding closes against evidence",
        "persona": "S14"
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
          "subject": "S14"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S15",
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
          "scenario": "project_decision_record:S15.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S15.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S15.3"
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
          "evidence": "closes a P2 gap for S15",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S15",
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
            "S15"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S15.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S15 covering S15 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S15.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S15 covering S15 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S15.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S15 covering S15 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S15",
      "kind": "RECORD",
      "owner_project": "S15",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S15 covering S15 (1 subject)"
          ],
          "key": "project_decision_record:S15.1",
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
            "the package project_decision_record:S15 covering S15 (1 subject)"
          ],
          "key": "project_decision_record:S15.2",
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
            "the package project_decision_record:S15 covering S15 (1 subject)"
          ],
          "key": "project_decision_record:S15.3",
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
      "scope": "S15",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S15",
        "benefit": "the next conformance audit reports no project_decision_record gap for S15, so a P2 finding closes against evidence",
        "persona": "S15"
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
          "subject": "S15"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S16",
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
          "scenario": "project_decision_record:S16.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S16.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S16.3"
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
          "evidence": "closes a P2 gap for S16",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S16",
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
            "S16"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S16.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S16 covering S16 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S16.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S16 covering S16 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S16.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S16 covering S16 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S16",
      "kind": "RECORD",
      "owner_project": "S16",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S16 covering S16 (1 subject)"
          ],
          "key": "project_decision_record:S16.1",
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
            "the package project_decision_record:S16 covering S16 (1 subject)"
          ],
          "key": "project_decision_record:S16.2",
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
            "the package project_decision_record:S16 covering S16 (1 subject)"
          ],
          "key": "project_decision_record:S16.3",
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
      "scope": "S16",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S16",
        "benefit": "the next conformance audit reports no project_decision_record gap for S16, so a P2 finding closes against evidence",
        "persona": "S16"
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
          "subject": "S16"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S17",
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
          "scenario": "project_decision_record:S17.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S17.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S17.3"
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
          "evidence": "closes a P2 gap for S17",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S17",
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
            "S17"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S17.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S17 covering S17 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S17.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S17 covering S17 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S17.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S17 covering S17 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S17",
      "kind": "RECORD",
      "owner_project": "S17",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S17 covering S17 (1 subject)"
          ],
          "key": "project_decision_record:S17.1",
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
            "the package project_decision_record:S17 covering S17 (1 subject)"
          ],
          "key": "project_decision_record:S17.2",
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
            "the package project_decision_record:S17 covering S17 (1 subject)"
          ],
          "key": "project_decision_record:S17.3",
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
      "scope": "S17",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S17",
        "benefit": "the next conformance audit reports no project_decision_record gap for S17, so a P2 finding closes against evidence",
        "persona": "S17"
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
          "subject": "S17"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S18",
      "apply_to": "S18",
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
          "scenario": "project_decision_record:S18.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S18.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S18.3"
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
          "evidence": "closes a P2 gap for S18",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S18",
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
            "S18"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S18.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S18 covering S18 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S18.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S18 covering S18 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S18.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S18 covering S18 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S18",
      "kind": "RECORD",
      "owner_project": "S18",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S18 covering S18 (1 subject)"
          ],
          "key": "project_decision_record:S18.1",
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
            "the package project_decision_record:S18 covering S18 (1 subject)"
          ],
          "key": "project_decision_record:S18.2",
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
            "the package project_decision_record:S18 covering S18 (1 subject)"
          ],
          "key": "project_decision_record:S18.3",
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
      "scope": "S18",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S18",
        "benefit": "the next conformance audit reports no project_decision_record gap for S18, so a P2 finding closes against evidence",
        "persona": "S18"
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
          "subject": "S18"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S19",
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
          "scenario": "project_decision_record:S19.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S19.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S19.3"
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
          "evidence": "closes a P2 gap for S19",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S19",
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
            "S19"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S19.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S19 covering S19 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S19.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S19 covering S19 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S19.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S19 covering S19 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S19",
      "kind": "RECORD",
      "owner_project": "S19",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S19 covering S19 (1 subject)"
          ],
          "key": "project_decision_record:S19.1",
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
            "the package project_decision_record:S19 covering S19 (1 subject)"
          ],
          "key": "project_decision_record:S19.2",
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
            "the package project_decision_record:S19 covering S19 (1 subject)"
          ],
          "key": "project_decision_record:S19.3",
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
      "scope": "S19",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S19",
        "benefit": "the next conformance audit reports no project_decision_record gap for S19, so a P2 finding closes against evidence",
        "persona": "S19"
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
          "subject": "S19"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S20",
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
          "scenario": "project_decision_record:S20.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S20.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S20.3"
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
          "evidence": "closes a P2 gap for S20",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S20",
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
            "S20"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S20.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S20 covering S20 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S20.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S20 covering S20 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S20.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S20 covering S20 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S20",
      "kind": "RECORD",
      "owner_project": "S20",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S20 covering S20 (1 subject)"
          ],
          "key": "project_decision_record:S20.1",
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
            "the package project_decision_record:S20 covering S20 (1 subject)"
          ],
          "key": "project_decision_record:S20.2",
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
            "the package project_decision_record:S20 covering S20 (1 subject)"
          ],
          "key": "project_decision_record:S20.3",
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
      "scope": "S20",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S20",
        "benefit": "the next conformance audit reports no project_decision_record gap for S20, so a P2 finding closes against evidence",
        "persona": "S20"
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
          "subject": "S20"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S21",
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
          "scenario": "project_decision_record:S21.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S21.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:S21.3"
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
          "evidence": "closes a P2 gap for S21",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:S21",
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
            "S21"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:S21.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:S21 covering S21 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:S21.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:S21 covering S21 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:S21.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:S21 covering S21 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:S21",
      "kind": "RECORD",
      "owner_project": "S21",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:S21 covering S21 (1 subject)"
          ],
          "key": "project_decision_record:S21.1",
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
            "the package project_decision_record:S21 covering S21 (1 subject)"
          ],
          "key": "project_decision_record:S21.2",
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
            "the package project_decision_record:S21 covering S21 (1 subject)"
          ],
          "key": "project_decision_record:S21.3",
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
      "scope": "S21",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for S21",
        "benefit": "the next conformance audit reports no project_decision_record gap for S21, so a P2 finding closes against evidence",
        "persona": "S21"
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
          "subject": "S21"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:SPEC-V2",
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
          "scenario": "project_decision_record:SPEC-V2.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:SPEC-V2.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:SPEC-V2.3"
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
          "evidence": "closes a P2 gap for SPEC-V2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:SPEC-V2",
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
            "SPEC-V2"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:SPEC-V2.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:SPEC-V2 covering SPEC-V2 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:SPEC-V2.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:SPEC-V2 covering SPEC-V2 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:SPEC-V2.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:SPEC-V2 covering SPEC-V2 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:SPEC-V2",
      "kind": "RECORD",
      "owner_project": "SPEC-V2",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:SPEC-V2 covering SPEC-V2 (1 subject)"
          ],
          "key": "project_decision_record:SPEC-V2.1",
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
            "the package project_decision_record:SPEC-V2 covering SPEC-V2 (1 subject)"
          ],
          "key": "project_decision_record:SPEC-V2.2",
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
            "the package project_decision_record:SPEC-V2 covering SPEC-V2 (1 subject)"
          ],
          "key": "project_decision_record:SPEC-V2.3",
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
      "scope": "SPEC-V2",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for SPEC-V2",
        "benefit": "the next conformance audit reports no project_decision_record gap for SPEC-V2, so a P2 finding closes against evidence",
        "persona": "SPEC-V2"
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
          "subject": "SPEC-V2"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T0",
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
          "scenario": "project_decision_record:T0.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T0.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T0.3"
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
          "evidence": "closes a P2 gap for T0",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T0",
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
            "T0"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T0.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T0 covering T0 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T0.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T0 covering T0 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T0.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T0 covering T0 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T0",
      "kind": "RECORD",
      "owner_project": "T0",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T0 covering T0 (1 subject)"
          ],
          "key": "project_decision_record:T0.1",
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
            "the package project_decision_record:T0 covering T0 (1 subject)"
          ],
          "key": "project_decision_record:T0.2",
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
            "the package project_decision_record:T0 covering T0 (1 subject)"
          ],
          "key": "project_decision_record:T0.3",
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
      "scope": "T0",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T0",
        "benefit": "the next conformance audit reports no project_decision_record gap for T0, so a P2 finding closes against evidence",
        "persona": "T0"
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
          "subject": "T0"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T1",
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
          "scenario": "project_decision_record:T1.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T1.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T1.3"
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
          "evidence": "closes a P2 gap for T1",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T1",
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
            "T1"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T1.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T1 covering T1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T1.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T1 covering T1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T1.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T1 covering T1 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T1",
      "kind": "RECORD",
      "owner_project": "T1",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T1 covering T1 (1 subject)"
          ],
          "key": "project_decision_record:T1.1",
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
            "the package project_decision_record:T1 covering T1 (1 subject)"
          ],
          "key": "project_decision_record:T1.2",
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
            "the package project_decision_record:T1 covering T1 (1 subject)"
          ],
          "key": "project_decision_record:T1.3",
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
      "scope": "T1",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T1",
        "benefit": "the next conformance audit reports no project_decision_record gap for T1, so a P2 finding closes against evidence",
        "persona": "T1"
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
          "subject": "T1"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T10",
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
          "scenario": "project_decision_record:T10.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T10.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T10.3"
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
          "evidence": "closes a P2 gap for T10",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T10",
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
            "T10"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T10.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T10 covering T10 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T10.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T10 covering T10 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T10.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T10 covering T10 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T10",
      "kind": "RECORD",
      "owner_project": "T10",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T10 covering T10 (1 subject)"
          ],
          "key": "project_decision_record:T10.1",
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
            "the package project_decision_record:T10 covering T10 (1 subject)"
          ],
          "key": "project_decision_record:T10.2",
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
            "the package project_decision_record:T10 covering T10 (1 subject)"
          ],
          "key": "project_decision_record:T10.3",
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
      "scope": "T10",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T10",
        "benefit": "the next conformance audit reports no project_decision_record gap for T10, so a P2 finding closes against evidence",
        "persona": "T10"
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
          "subject": "T10"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T11",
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
          "scenario": "project_decision_record:T11.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T11.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T11.3"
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
          "evidence": "closes a P2 gap for T11",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T11",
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
            "T11"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T11.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T11 covering T11 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T11.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T11 covering T11 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T11.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T11 covering T11 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T11",
      "kind": "RECORD",
      "owner_project": "T11",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T11 covering T11 (1 subject)"
          ],
          "key": "project_decision_record:T11.1",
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
            "the package project_decision_record:T11 covering T11 (1 subject)"
          ],
          "key": "project_decision_record:T11.2",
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
            "the package project_decision_record:T11 covering T11 (1 subject)"
          ],
          "key": "project_decision_record:T11.3",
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
      "scope": "T11",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T11",
        "benefit": "the next conformance audit reports no project_decision_record gap for T11, so a P2 finding closes against evidence",
        "persona": "T11"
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
          "subject": "T11"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T12",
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
          "scenario": "project_decision_record:T12.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T12.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T12.3"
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
          "evidence": "closes a P2 gap for T12",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T12",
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
            "T12"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T12.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T12 covering T12 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T12.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T12 covering T12 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T12.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T12 covering T12 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T12",
      "kind": "RECORD",
      "owner_project": "T12",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T12 covering T12 (1 subject)"
          ],
          "key": "project_decision_record:T12.1",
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
            "the package project_decision_record:T12 covering T12 (1 subject)"
          ],
          "key": "project_decision_record:T12.2",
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
            "the package project_decision_record:T12 covering T12 (1 subject)"
          ],
          "key": "project_decision_record:T12.3",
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
      "scope": "T12",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T12",
        "benefit": "the next conformance audit reports no project_decision_record gap for T12, so a P2 finding closes against evidence",
        "persona": "T12"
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
          "subject": "T12"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T13",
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
          "scenario": "project_decision_record:T13.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T13.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T13.3"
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
          "evidence": "closes a P2 gap for T13",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T13",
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
            "T13"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T13.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T13 covering T13 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T13.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T13 covering T13 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T13.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T13 covering T13 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T13",
      "kind": "RECORD",
      "owner_project": "T13",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T13 covering T13 (1 subject)"
          ],
          "key": "project_decision_record:T13.1",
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
            "the package project_decision_record:T13 covering T13 (1 subject)"
          ],
          "key": "project_decision_record:T13.2",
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
            "the package project_decision_record:T13 covering T13 (1 subject)"
          ],
          "key": "project_decision_record:T13.3",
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
      "scope": "T13",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T13",
        "benefit": "the next conformance audit reports no project_decision_record gap for T13, so a P2 finding closes against evidence",
        "persona": "T13"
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
          "subject": "T13"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T14",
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
          "scenario": "project_decision_record:T14.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T14.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T14.3"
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
          "evidence": "closes a P2 gap for T14",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T14",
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
            "T14"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T14.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T14 covering T14 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T14.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T14 covering T14 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T14.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T14 covering T14 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T14",
      "kind": "RECORD",
      "owner_project": "T14",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T14 covering T14 (1 subject)"
          ],
          "key": "project_decision_record:T14.1",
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
            "the package project_decision_record:T14 covering T14 (1 subject)"
          ],
          "key": "project_decision_record:T14.2",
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
            "the package project_decision_record:T14 covering T14 (1 subject)"
          ],
          "key": "project_decision_record:T14.3",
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
      "scope": "T14",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T14",
        "benefit": "the next conformance audit reports no project_decision_record gap for T14, so a P2 finding closes against evidence",
        "persona": "T14"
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
          "subject": "T14"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T15",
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
          "scenario": "project_decision_record:T15.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T15.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T15.3"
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
          "evidence": "closes a P2 gap for T15",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T15",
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
            "T15"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T15.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T15 covering T15 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T15.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T15 covering T15 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T15.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T15 covering T15 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T15",
      "kind": "RECORD",
      "owner_project": "T15",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T15 covering T15 (1 subject)"
          ],
          "key": "project_decision_record:T15.1",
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
            "the package project_decision_record:T15 covering T15 (1 subject)"
          ],
          "key": "project_decision_record:T15.2",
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
            "the package project_decision_record:T15 covering T15 (1 subject)"
          ],
          "key": "project_decision_record:T15.3",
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
      "scope": "T15",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T15",
        "benefit": "the next conformance audit reports no project_decision_record gap for T15, so a P2 finding closes against evidence",
        "persona": "T15"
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
          "subject": "T15"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T16",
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
          "scenario": "project_decision_record:T16.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T16.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T16.3"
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
          "evidence": "closes a P2 gap for T16",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T16",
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
            "T16"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T16.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T16 covering T16 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T16.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T16 covering T16 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T16.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T16 covering T16 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T16",
      "kind": "RECORD",
      "owner_project": "T16",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T16 covering T16 (1 subject)"
          ],
          "key": "project_decision_record:T16.1",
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
            "the package project_decision_record:T16 covering T16 (1 subject)"
          ],
          "key": "project_decision_record:T16.2",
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
            "the package project_decision_record:T16 covering T16 (1 subject)"
          ],
          "key": "project_decision_record:T16.3",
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
      "scope": "T16",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T16",
        "benefit": "the next conformance audit reports no project_decision_record gap for T16, so a P2 finding closes against evidence",
        "persona": "T16"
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
          "subject": "T16"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T17",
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
          "scenario": "project_decision_record:T17.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T17.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T17.3"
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
          "evidence": "closes a P2 gap for T17",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T17",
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
            "T17"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T17.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T17 covering T17 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T17.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T17 covering T17 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T17.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T17 covering T17 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T17",
      "kind": "RECORD",
      "owner_project": "T17",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T17 covering T17 (1 subject)"
          ],
          "key": "project_decision_record:T17.1",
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
            "the package project_decision_record:T17 covering T17 (1 subject)"
          ],
          "key": "project_decision_record:T17.2",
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
            "the package project_decision_record:T17 covering T17 (1 subject)"
          ],
          "key": "project_decision_record:T17.3",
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
      "scope": "T17",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T17",
        "benefit": "the next conformance audit reports no project_decision_record gap for T17, so a P2 finding closes against evidence",
        "persona": "T17"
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
          "subject": "T17"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T18",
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
          "scenario": "project_decision_record:T18.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T18.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T18.3"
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
          "evidence": "closes a P2 gap for T18",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T18",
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
            "T18"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T18.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T18 covering T18 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T18.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T18 covering T18 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T18.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T18 covering T18 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T18",
      "kind": "RECORD",
      "owner_project": "T18",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T18 covering T18 (1 subject)"
          ],
          "key": "project_decision_record:T18.1",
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
            "the package project_decision_record:T18 covering T18 (1 subject)"
          ],
          "key": "project_decision_record:T18.2",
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
            "the package project_decision_record:T18 covering T18 (1 subject)"
          ],
          "key": "project_decision_record:T18.3",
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
      "scope": "T18",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T18",
        "benefit": "the next conformance audit reports no project_decision_record gap for T18, so a P2 finding closes against evidence",
        "persona": "T18"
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
          "subject": "T18"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T19",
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
          "scenario": "project_decision_record:T19.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T19.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T19.3"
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
          "evidence": "closes a P2 gap for T19",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T19",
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
            "T19"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T19.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T19 covering T19 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T19.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T19 covering T19 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T19.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T19 covering T19 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T19",
      "kind": "RECORD",
      "owner_project": "T19",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T19 covering T19 (1 subject)"
          ],
          "key": "project_decision_record:T19.1",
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
            "the package project_decision_record:T19 covering T19 (1 subject)"
          ],
          "key": "project_decision_record:T19.2",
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
            "the package project_decision_record:T19 covering T19 (1 subject)"
          ],
          "key": "project_decision_record:T19.3",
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
      "scope": "T19",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T19",
        "benefit": "the next conformance audit reports no project_decision_record gap for T19, so a P2 finding closes against evidence",
        "persona": "T19"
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
          "subject": "T19"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T19F",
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
          "scenario": "project_decision_record:T19F.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T19F.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T19F.3"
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
          "evidence": "closes a P2 gap for T19F",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T19F",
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
            "T19F"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T19F.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T19F covering T19F (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T19F.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T19F covering T19F (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T19F.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T19F covering T19F (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T19F",
      "kind": "RECORD",
      "owner_project": "T19F",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T19F covering T19F (1 subject)"
          ],
          "key": "project_decision_record:T19F.1",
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
            "the package project_decision_record:T19F covering T19F (1 subject)"
          ],
          "key": "project_decision_record:T19F.2",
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
            "the package project_decision_record:T19F covering T19F (1 subject)"
          ],
          "key": "project_decision_record:T19F.3",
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
      "scope": "T19F",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T19F",
        "benefit": "the next conformance audit reports no project_decision_record gap for T19F, so a P2 finding closes against evidence",
        "persona": "T19F"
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
          "subject": "T19F"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T2",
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
          "scenario": "project_decision_record:T2.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T2.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T2.3"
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
          "evidence": "closes a P2 gap for T2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T2",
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
            "T2"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T2.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T2 covering T2 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T2.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T2 covering T2 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T2.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T2 covering T2 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T2",
      "kind": "RECORD",
      "owner_project": "T2",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T2 covering T2 (1 subject)"
          ],
          "key": "project_decision_record:T2.1",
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
            "the package project_decision_record:T2 covering T2 (1 subject)"
          ],
          "key": "project_decision_record:T2.2",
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
            "the package project_decision_record:T2 covering T2 (1 subject)"
          ],
          "key": "project_decision_record:T2.3",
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
      "scope": "T2",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T2",
        "benefit": "the next conformance audit reports no project_decision_record gap for T2, so a P2 finding closes against evidence",
        "persona": "T2"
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
          "subject": "T2"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T3",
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
          "scenario": "project_decision_record:T3.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T3.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T3.3"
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
          "evidence": "closes a P2 gap for T3",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T3",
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
            "T3"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T3.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T3 covering T3 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T3.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T3 covering T3 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T3.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T3 covering T3 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T3",
      "kind": "RECORD",
      "owner_project": "T3",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T3 covering T3 (1 subject)"
          ],
          "key": "project_decision_record:T3.1",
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
            "the package project_decision_record:T3 covering T3 (1 subject)"
          ],
          "key": "project_decision_record:T3.2",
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
            "the package project_decision_record:T3 covering T3 (1 subject)"
          ],
          "key": "project_decision_record:T3.3",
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
      "scope": "T3",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T3",
        "benefit": "the next conformance audit reports no project_decision_record gap for T3, so a P2 finding closes against evidence",
        "persona": "T3"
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
          "subject": "T3"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T4",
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
          "scenario": "project_decision_record:T4.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T4.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T4.3"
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
          "evidence": "closes a P2 gap for T4",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T4",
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
            "T4"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T4.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T4 covering T4 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T4.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T4 covering T4 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T4.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T4 covering T4 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T4",
      "kind": "RECORD",
      "owner_project": "T4",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T4 covering T4 (1 subject)"
          ],
          "key": "project_decision_record:T4.1",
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
            "the package project_decision_record:T4 covering T4 (1 subject)"
          ],
          "key": "project_decision_record:T4.2",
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
            "the package project_decision_record:T4 covering T4 (1 subject)"
          ],
          "key": "project_decision_record:T4.3",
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
      "scope": "T4",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T4",
        "benefit": "the next conformance audit reports no project_decision_record gap for T4, so a P2 finding closes against evidence",
        "persona": "T4"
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
          "subject": "T4"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T5",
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
          "scenario": "project_decision_record:T5.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T5.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T5.3"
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
          "evidence": "closes a P2 gap for T5",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T5",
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
            "T5"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T5.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T5 covering T5 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T5.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T5 covering T5 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T5.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T5 covering T5 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T5",
      "kind": "RECORD",
      "owner_project": "T5",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T5 covering T5 (1 subject)"
          ],
          "key": "project_decision_record:T5.1",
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
            "the package project_decision_record:T5 covering T5 (1 subject)"
          ],
          "key": "project_decision_record:T5.2",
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
            "the package project_decision_record:T5 covering T5 (1 subject)"
          ],
          "key": "project_decision_record:T5.3",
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
      "scope": "T5",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T5",
        "benefit": "the next conformance audit reports no project_decision_record gap for T5, so a P2 finding closes against evidence",
        "persona": "T5"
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
          "subject": "T5"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T6",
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
          "scenario": "project_decision_record:T6.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T6.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T6.3"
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
          "evidence": "closes a P2 gap for T6",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T6",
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
            "T6"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T6.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T6 covering T6 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T6.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T6 covering T6 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T6.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T6 covering T6 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T6",
      "kind": "RECORD",
      "owner_project": "T6",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T6 covering T6 (1 subject)"
          ],
          "key": "project_decision_record:T6.1",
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
            "the package project_decision_record:T6 covering T6 (1 subject)"
          ],
          "key": "project_decision_record:T6.2",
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
            "the package project_decision_record:T6 covering T6 (1 subject)"
          ],
          "key": "project_decision_record:T6.3",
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
      "scope": "T6",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T6",
        "benefit": "the next conformance audit reports no project_decision_record gap for T6, so a P2 finding closes against evidence",
        "persona": "T6"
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
          "subject": "T6"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T7",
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
          "scenario": "project_decision_record:T7.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T7.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T7.3"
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
          "evidence": "closes a P2 gap for T7",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T7",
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
            "T7"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T7.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T7 covering T7 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T7.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T7 covering T7 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T7.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T7 covering T7 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T7",
      "kind": "RECORD",
      "owner_project": "T7",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T7 covering T7 (1 subject)"
          ],
          "key": "project_decision_record:T7.1",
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
            "the package project_decision_record:T7 covering T7 (1 subject)"
          ],
          "key": "project_decision_record:T7.2",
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
            "the package project_decision_record:T7 covering T7 (1 subject)"
          ],
          "key": "project_decision_record:T7.3",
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
      "scope": "T7",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T7",
        "benefit": "the next conformance audit reports no project_decision_record gap for T7, so a P2 finding closes against evidence",
        "persona": "T7"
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
          "subject": "T7"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T8",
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
          "scenario": "project_decision_record:T8.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T8.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T8.3"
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
          "evidence": "closes a P2 gap for T8",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T8",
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
            "T8"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T8.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T8 covering T8 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T8.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T8 covering T8 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T8.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T8 covering T8 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T8",
      "kind": "RECORD",
      "owner_project": "T8",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T8 covering T8 (1 subject)"
          ],
          "key": "project_decision_record:T8.1",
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
            "the package project_decision_record:T8 covering T8 (1 subject)"
          ],
          "key": "project_decision_record:T8.2",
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
            "the package project_decision_record:T8 covering T8 (1 subject)"
          ],
          "key": "project_decision_record:T8.3",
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
      "scope": "T8",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T8",
        "benefit": "the next conformance audit reports no project_decision_record gap for T8, so a P2 finding closes against evidence",
        "persona": "T8"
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
          "subject": "T8"
        }
      ],
      "title": "Every project records its decisions or a determination"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T9",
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
          "scenario": "project_decision_record:T9.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T9.2"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_decision_record:T9.3"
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
          "evidence": "closes a P2 gap for T9",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings /tmp/1442-pub/tree/docs/evidence/v1-conformance-findings.json --findings docs/evidence/standards-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w3/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w4/deep-review-findings.json --deep-review /tmp/1442-pub/tree/docs/evidence/record-w5/deep-review-findings.json --registers /var/folders/by/s966gs5542x02b2s1cnjvf300000gn/T/tmp.yR6xcHmdTM/conformance/registers.json --rework-check project_decision_record:T9",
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
            "T9"
          ]
        }
      ],
      "feature": "Feature: Every project records its decisions or a determination\n\n  @verify=project_decision_record:T9.1\n  Scenario: Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n    Given the package project_decision_record:T9 covering T9 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then Each project has an approved kind-adr row carrying its project_id, or a non-empty meta.decision_record\n\n  @verify=project_decision_record:T9.2\n  Scenario: The decision row names the alternatives considered and the evidence\n    Given the package project_decision_record:T9 covering T9 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The decision row names the alternatives considered and the evidence\n\n  @verify=project_decision_record:T9.3\n  Scenario: The audit reports zero project_decision_record gaps\n    Given the package project_decision_record:T9 covering T9 (1 subject)\n    When the remedy for project_decision_record is applied\n    When the conformance audit runs again\n    Then The audit reports zero project_decision_record gaps\n",
      "key": "project_decision_record:T9",
      "kind": "RECORD",
      "owner_project": "T9",
      "rule": "project_decision_record",
      "scenarios": [
        {
          "given": [
            "the package project_decision_record:T9 covering T9 (1 subject)"
          ],
          "key": "project_decision_record:T9.1",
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
            "the package project_decision_record:T9 covering T9 (1 subject)"
          ],
          "key": "project_decision_record:T9.2",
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
            "the package project_decision_record:T9 covering T9 (1 subject)"
          ],
          "key": "project_decision_record:T9.3",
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
      "scope": "T9",
      "severity": "P2",
      "spec": "§8.1",
      "standard": "TOGAF",
      "status": "open",
      "story": {
        "action": "remedy project_decision_record for T9",
        "benefit": "the next conformance audit reports no project_decision_record gap for T9, so a P2 finding closes against evidence",
        "persona": "T9"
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
          "subject": "T9"
        }
      ],
      "title": "Every project records its decisions or a determination"
    }
  ],
  "schema": "conveyor-rework/v1",
  "scorecard": {
    "MSP": {
      "findings": 0,
      "gaps": 15,
      "p0": 0,
      "p1": 0,
      "p2": 15,
      "packages": 3,
      "rules": 14,
      "rules_clean": 13,
      "rules_with_gaps": 1,
      "suppressed": 0
    },
    "PMP": {
      "findings": 0,
      "gaps": 68,
      "p0": 0,
      "p1": 0,
      "p2": 68,
      "packages": 13,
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
      "rules_clean": 7,
      "rules_with_gaps": 1,
      "suppressed": 0
    },
    "TOGAF": {
      "findings": 0,
      "gaps": 59,
      "p0": 0,
      "p1": 0,
      "p2": 59,
      "packages": 54,
      "rules": 11,
      "rules_clean": 9,
      "rules_with_gaps": 2,
      "suppressed": 0
    }
  },
  "snapshot": "docs/design/data",
  "summary": {
    "by_kind": {
      "RECORD": 76
    },
    "by_severity": {
      "P1": 3,
      "P2": 73
    },
    "by_standard": {
      "MSP": 3,
      "PMP": 13,
      "SPEC": 6,
      "TOGAF": 54
    },
    "by_status": {
      "open": 76
    },
    "duplicates": 0,
    "open": 76,
    "packages": 76,
    "resolved": 233,
    "subjects": 151,
    "suppressed": 0
  }
};
