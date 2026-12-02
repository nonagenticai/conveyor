window.CONVEYOR_REWORK = {
  "generated_at": "2026-12-02T16:52:06.552183+00:00",
  "git_sha": "b81b904acfa0c0f5600748153c7c9940d8d67321",
  "packages": [
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check project_in_unauthorised_tranche:T12",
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
          "scenario": "project_in_unauthorised_tranche:T12.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "project_in_unauthorised_tranche:T12.2"
        }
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
          "evidence": "closes a P0 gap for T12",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check project_in_unauthorised_tranche:T12",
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
            "T12"
          ]
        }
      ],
      "feature": "Feature: Authorise or re-plan a tranche that is delivering without a gate decision\n\n  @verify=project_in_unauthorised_tranche:T12.1\n  Scenario: The tranche has a recorded continue|pause|stop decision\n    Given the package project_in_unauthorised_tranche:T12 covering T12 (1 subject)\n    When the remedy for project_in_unauthorised_tranche is applied\n    When the conformance audit runs again\n    Then The tranche has a recorded continue|pause|stop decision\n\n  @verify=project_in_unauthorised_tranche:T12.2\n  Scenario: The audit reports no project_in_unauthorised_tranche gap for that tranche\n    Given the package project_in_unauthorised_tranche:T12 covering T12 (1 subject)\n    When the remedy for project_in_unauthorised_tranche is applied\n    When the conformance audit runs again\n    Then The audit reports no project_in_unauthorised_tranche gap for that tranche\n",
      "key": "project_in_unauthorised_tranche:T12",
      "kind": "RECORD",
      "owner_project": "T12",
      "rule": "project_in_unauthorised_tranche",
      "scenarios": [
        {
          "given": [
            "the package project_in_unauthorised_tranche:T12 covering T12 (1 subject)"
          ],
          "key": "project_in_unauthorised_tranche:T12.1",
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
            "the package project_in_unauthorised_tranche:T12 covering T12 (1 subject)"
          ],
          "key": "project_in_unauthorised_tranche:T12.2",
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
      "scope": "T12",
      "severity": "P0",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy project_in_unauthorised_tranche for T12",
        "benefit": "the next conformance audit reports no project_in_unauthorised_tranche gap for T12, so a P0 finding closes against evidence",
        "persona": "T12"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "project is closed in tranche 13 whose state is 'stopped'",
          "disposition": "rework",
          "evidence": [],
          "expires": "2027-02-18",
          "owner": "programme owner",
          "reason": "terminal tranche-13 review (2026-12-02, decision 'stop', exit green: 16 checks, member T12) cannot close the last tranche: a 'continue' needs a next tranche and 'stop' leaves it non-authorising, so the prior continue and T12's closed project read as unauthorised; accepted as rework-tracked conformance debt for the #1293 design-pack publish; the terminal-tranche close gap is a follow-up unit",
          "severity": "P0",
          "subject": "T12"
        }
      ],
      "title": "Authorise or re-plan a tranche that is delivering without a gate decision"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check tranche_review_without_authorisation:tranche-12",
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
          "scenario": "tranche_review_without_authorisation:tranche-12.1"
        },
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "tranche_review_without_authorisation:tranche-12.2"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule tranche_review_without_authorisation fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P0 gap for tranche-12",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check tranche_review_without_authorisation:tranche-12",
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
          "item": "A tranche_review row carries continue|pause|stop with its evidence for the tranche",
          "met": false
        },
        {
          "evidence": "open — no receipt",
          "item": "No project is active or closed in that tranche without the authorising decision",
          "met": false
        }
      ],
      "evidence": [
        {
          "file": "msp.json",
          "rule": "tranche_review_without_authorisation",
          "source": "snapshot",
          "subjects": [
            "tranche 12 review"
          ]
        }
      ],
      "feature": "Feature: Record the tranche gate decision\n\n  @verify=tranche_review_without_authorisation:tranche-12.1\n  Scenario: A tranche_review row carries continue|pause|stop with its evidence for the tranche\n    Given the package tranche_review_without_authorisation:tranche-12 covering tranche-12 (1 subject)\n    When the remedy for tranche_review_without_authorisation is applied\n    When the conformance audit runs again\n    Then A tranche_review row carries continue|pause|stop with its evidence for the tranche\n\n  @verify=tranche_review_without_authorisation:tranche-12.2\n  Scenario: No project is active or closed in that tranche without the authorising decision\n    Given the package tranche_review_without_authorisation:tranche-12 covering tranche-12 (1 subject)\n    When the remedy for tranche_review_without_authorisation is applied\n    When the conformance audit runs again\n    Then No project is active or closed in that tranche without the authorising decision\n",
      "key": "tranche_review_without_authorisation:tranche-12",
      "kind": "RECORD",
      "owner_project": "T12",
      "rule": "tranche_review_without_authorisation",
      "scenarios": [
        {
          "given": [
            "the package tranche_review_without_authorisation:tranche-12 covering tranche-12 (1 subject)"
          ],
          "key": "tranche_review_without_authorisation:tranche-12.1",
          "name": "A tranche_review row carries continue|pause|stop with its evidence for the tranche",
          "then": [
            "A tranche_review row carries continue|pause|stop with its evidence for the tranche"
          ],
          "when": [
            "the remedy for tranche_review_without_authorisation is applied",
            "the conformance audit runs again"
          ]
        },
        {
          "given": [
            "the package tranche_review_without_authorisation:tranche-12 covering tranche-12 (1 subject)"
          ],
          "key": "tranche_review_without_authorisation:tranche-12.2",
          "name": "No project is active or closed in that tranche without the authorising decision",
          "then": [
            "No project is active or closed in that tranche without the authorising decision"
          ],
          "when": [
            "the remedy for tranche_review_without_authorisation is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "tranche-12",
      "severity": "P0",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy tranche_review_without_authorisation for tranche-12",
        "benefit": "the next conformance audit reports no tranche_review_without_authorisation gap for tranche-12, so a P0 finding closes against evidence",
        "persona": "T12"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "continue did not authorise tranche 13: state is 'stopped'",
          "disposition": "rework",
          "evidence": [],
          "expires": "2027-02-18",
          "owner": "programme owner",
          "reason": "terminal tranche-13 review (2026-12-02, decision 'stop', exit green: 16 checks, member T12) cannot close the last tranche: a 'continue' needs a next tranche and 'stop' leaves it non-authorising, so the prior continue and T12's closed project read as unauthorised; accepted as rework-tracked conformance debt for the #1293 design-pack publish; the terminal-tranche close gap is a follow-up unit",
          "severity": "P0",
          "subject": "tranche 12 review"
        }
      ],
      "title": "Record the tranche gate decision"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-msp-benefit-transition-b8:PLATFORM",
      "apply_to": "PLATFORM",
      "artefact": "benefit-transition",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-msp-benefit-transition-b8:PLATFORM.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-msp-benefit-transition-b8 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P1 gap for PLATFORM",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-msp-benefit-transition-b8:PLATFORM",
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
          "item": "std-msp-benefit-transition-b8: evidence the missing section(s) Baseline measurement, Readiness, Transition, Post-transition measurement, Legacy retirement of Benefit Transition — Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. from msp.json#/benefit_transitions, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-msp-benefit-transition-b8",
              "section": "Baseline measurement",
              "snapshot": [
                [
                  "msp.json",
                  "/benefit_transitions",
                  0
                ],
                [
                  "msp.json",
                  "/benefit_transitions",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-msp-benefit-transition-b8",
              "section": "Readiness",
              "snapshot": [
                [
                  "msp.json",
                  "/benefit_transitions",
                  0
                ],
                [
                  "msp.json",
                  "/benefit_transitions",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-msp-benefit-transition-b8",
              "section": "Transition",
              "snapshot": [
                [
                  "msp.json",
                  "/benefit_transitions",
                  0
                ],
                [
                  "msp.json",
                  "/benefit_transitions",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-msp-benefit-transition-b8",
              "section": "Post-transition measurement",
              "snapshot": [
                [
                  "msp.json",
                  "/benefit_transitions",
                  0
                ],
                [
                  "msp.json",
                  "/benefit_transitions",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-msp-benefit-transition-b8",
              "section": "Legacy retirement",
              "snapshot": [
                [
                  "msp.json",
                  "/benefit_transitions",
                  0
                ],
                [
                  "msp.json",
                  "/benefit_transitions",
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-msp-benefit-transition-b8",
          "source": "audit"
        }
      ],
      "feature": "Feature: MSP artefact absent: benefit-transition\n\n  @verify=std-msp-benefit-transition-b8:PLATFORM.1\n  Scenario: std-msp-benefit-transition-b8: evidence the missing section(s) Baseline measurement, Readiness, Transition, Post-transition measurement, Legacy retirement of Benefit Transition — Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. from msp.json#/benefit_transitions, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-msp-benefit-transition-b8:PLATFORM covering PLATFORM (1 subject)\n    When the remedy for std-msp-benefit-transition-b8 is applied\n    When the conformance audit runs again\n    Then std-msp-benefit-transition-b8: evidence the missing section(s) Baseline measurement, Readiness, Transition, Post-transition measurement, Legacy retirement of Benefit Transition — Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. from msp.json#/benefit_transitions, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-msp-benefit-transition-b8:PLATFORM",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "std-msp-benefit-transition-b8",
      "scenarios": [
        {
          "given": [
            "the package std-msp-benefit-transition-b8:PLATFORM covering PLATFORM (1 subject)"
          ],
          "key": "std-msp-benefit-transition-b8:PLATFORM.1",
          "name": "std-msp-benefit-transition-b8: evidence the missing section(s) Baseline measurement, Readiness, Transition, Post-transition measurement, Legacy retirement of Benefit Transition — Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. from msp.json#/benefit_transitions, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-msp-benefit-transition-b8: evidence the missing section(s) Baseline measurement, Readiness, Transition, Post-transition measurement, Legacy retirement of Benefit Transition — Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. from msp.json#/benefit_transitions, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-msp-benefit-transition-b8 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "PLATFORM",
      "severity": "P1",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy std-msp-benefit-transition-b8 for PLATFORM",
        "benefit": "the next conformance audit reports no std-msp-benefit-transition-b8 gap for PLATFORM, so a P1 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The benefit-transition artefact for Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. is absent; missing required sections: Baseline measurement, Readiness, Transition, Post-transition measurement, Legacy retirement.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-msp-benefit-transition-b8",
                  "section": "Baseline measurement",
                  "snapshot": [
                    [
                      "msp.json",
                      "/benefit_transitions",
                      0
                    ],
                    [
                      "msp.json",
                      "/benefit_transitions",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-msp-benefit-transition-b8",
                  "section": "Readiness",
                  "snapshot": [
                    [
                      "msp.json",
                      "/benefit_transitions",
                      0
                    ],
                    [
                      "msp.json",
                      "/benefit_transitions",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-msp-benefit-transition-b8",
                  "section": "Transition",
                  "snapshot": [
                    [
                      "msp.json",
                      "/benefit_transitions",
                      0
                    ],
                    [
                      "msp.json",
                      "/benefit_transitions",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-msp-benefit-transition-b8",
                  "section": "Post-transition measurement",
                  "snapshot": [
                    [
                      "msp.json",
                      "/benefit_transitions",
                      0
                    ],
                    [
                      "msp.json",
                      "/benefit_transitions",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-msp-benefit-transition-b8",
                  "section": "Legacy retirement",
                  "snapshot": [
                    [
                      "msp.json",
                      "/benefit_transitions",
                      0
                    ],
                    [
                      "msp.json",
                      "/benefit_transitions",
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-msp-benefit-transition-b8",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P1",
          "subject": "PLATFORM"
        }
      ],
      "title": "MSP artefact absent: benefit-transition"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-msp-benefit-evaluation-b8:PLATFORM",
      "apply_to": "PLATFORM",
      "artefact": "benefit-evaluation",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-msp-benefit-evaluation-b8:PLATFORM.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-msp-benefit-evaluation-b8 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for PLATFORM",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-msp-benefit-evaluation-b8:PLATFORM",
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
          "item": "std-msp-benefit-evaluation-b8: evidence the missing section(s) Actuals and variance, Decision of Benefit Evaluation — Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. from msp.json#/benefit_transitions, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-msp-benefit-evaluation-b8",
              "section": "Actuals and variance",
              "snapshot": [
                [
                  "msp.json",
                  "/benefit_transitions",
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-msp-benefit-evaluation-b8",
              "section": "Decision",
              "snapshot": [
                [
                  "msp.json",
                  "/benefit_transitions",
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-msp-benefit-evaluation-b8",
          "source": "audit"
        }
      ],
      "feature": "Feature: MSP artefact partial: benefit-evaluation\n\n  @verify=std-msp-benefit-evaluation-b8:PLATFORM.1\n  Scenario: std-msp-benefit-evaluation-b8: evidence the missing section(s) Actuals and variance, Decision of Benefit Evaluation — Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. from msp.json#/benefit_transitions, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-msp-benefit-evaluation-b8:PLATFORM covering PLATFORM (1 subject)\n    When the remedy for std-msp-benefit-evaluation-b8 is applied\n    When the conformance audit runs again\n    Then std-msp-benefit-evaluation-b8: evidence the missing section(s) Actuals and variance, Decision of Benefit Evaluation — Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. from msp.json#/benefit_transitions, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-msp-benefit-evaluation-b8:PLATFORM",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "std-msp-benefit-evaluation-b8",
      "scenarios": [
        {
          "given": [
            "the package std-msp-benefit-evaluation-b8:PLATFORM covering PLATFORM (1 subject)"
          ],
          "key": "std-msp-benefit-evaluation-b8:PLATFORM.1",
          "name": "std-msp-benefit-evaluation-b8: evidence the missing section(s) Actuals and variance, Decision of Benefit Evaluation — Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. from msp.json#/benefit_transitions, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-msp-benefit-evaluation-b8: evidence the missing section(s) Actuals and variance, Decision of Benefit Evaluation — Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. from msp.json#/benefit_transitions, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-msp-benefit-evaluation-b8 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "PLATFORM",
      "severity": "P2",
      "spec": "§8.3",
      "standard": "MSP",
      "status": "open",
      "story": {
        "action": "remedy std-msp-benefit-evaluation-b8 for PLATFORM",
        "benefit": "the next conformance audit reports no std-msp-benefit-evaluation-b8 gap for PLATFORM, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The benefit-evaluation artefact for Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. is partial; missing required sections: Actuals and variance, Decision.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-msp-benefit-evaluation-b8",
                  "section": "Actuals and variance",
                  "snapshot": [
                    [
                      "msp.json",
                      "/benefit_transitions",
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-msp-benefit-evaluation-b8",
                  "section": "Decision",
                  "snapshot": [
                    [
                      "msp.json",
                      "/benefit_transitions",
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-msp-benefit-evaluation-b8",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "PLATFORM"
        }
      ],
      "title": "MSP artefact partial: benefit-evaluation"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-pmp-project-registers-gemba-walk:GEMBA-WALK",
      "apply_to": "GEMBA-WALK",
      "artefact": "project-registers",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-pmp-project-registers-gemba-walk:GEMBA-WALK.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-pmp-project-registers-gemba-walk fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for GEMBA-WALK",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-pmp-project-registers-gemba-walk:GEMBA-WALK",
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
          "item": "std-pmp-project-registers-gemba-walk: evidence the missing section(s) Benefits of Project Registers — Programme-level unit (plan: docs/plans/GEMBA-WALK.md) from msp.json#/register_items, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-pmp-project-registers-gemba-walk",
              "section": "Benefits",
              "snapshot": [
                [
                  "msp.json",
                  "/register_items",
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-pmp-project-registers-gemba-walk",
          "source": "audit"
        }
      ],
      "feature": "Feature: PMP artefact partial: project-registers\n\n  @verify=std-pmp-project-registers-gemba-walk:GEMBA-WALK.1\n  Scenario: std-pmp-project-registers-gemba-walk: evidence the missing section(s) Benefits of Project Registers — Programme-level unit (plan: docs/plans/GEMBA-WALK.md) from msp.json#/register_items, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-pmp-project-registers-gemba-walk:GEMBA-WALK covering GEMBA-WALK (1 subject)\n    When the remedy for std-pmp-project-registers-gemba-walk is applied\n    When the conformance audit runs again\n    Then std-pmp-project-registers-gemba-walk: evidence the missing section(s) Benefits of Project Registers — Programme-level unit (plan: docs/plans/GEMBA-WALK.md) from msp.json#/register_items, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-pmp-project-registers-gemba-walk:GEMBA-WALK",
      "kind": "RECORD",
      "owner_project": "GEMBA-WALK",
      "rule": "std-pmp-project-registers-gemba-walk",
      "scenarios": [
        {
          "given": [
            "the package std-pmp-project-registers-gemba-walk:GEMBA-WALK covering GEMBA-WALK (1 subject)"
          ],
          "key": "std-pmp-project-registers-gemba-walk:GEMBA-WALK.1",
          "name": "std-pmp-project-registers-gemba-walk: evidence the missing section(s) Benefits of Project Registers — Programme-level unit (plan: docs/plans/GEMBA-WALK.md) from msp.json#/register_items, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-pmp-project-registers-gemba-walk: evidence the missing section(s) Benefits of Project Registers — Programme-level unit (plan: docs/plans/GEMBA-WALK.md) from msp.json#/register_items, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-pmp-project-registers-gemba-walk is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "GEMBA-WALK",
      "severity": "P2",
      "spec": "§8.4",
      "standard": "PMP",
      "status": "open",
      "story": {
        "action": "remedy std-pmp-project-registers-gemba-walk for GEMBA-WALK",
        "benefit": "the next conformance audit reports no std-pmp-project-registers-gemba-walk gap for GEMBA-WALK, so a P2 finding closes against evidence",
        "persona": "GEMBA-WALK"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The project-registers artefact for Programme-level unit (plan: docs/plans/GEMBA-WALK.md) is partial; missing required sections: Benefits.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-pmp-project-registers-gemba-walk",
                  "section": "Benefits",
                  "snapshot": [
                    [
                      "msp.json",
                      "/register_items",
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-pmp-project-registers-gemba-walk",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "GEMBA-WALK"
        }
      ],
      "title": "PMP artefact partial: project-registers"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check dependency_untyped:programme",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check dependency_untyped:programme",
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
          "detail": "168 declared dependency edge(s) carry no blocks|needs|supersedes|informs kind",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check v1-s03-2:S03",
      "apply_to": "PLATFORM",
      "artefact": "S03 domain and schema",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "v1-s03-2:S03.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule v1-s03-2 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S03",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check v1-s03-2:S03",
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
          "item": "Restate the claim to name the two board-scan indexes that filter archived rows and list which other indexes include them deliberately (lease sweep, search); add `archived_at IS NULL` only where exclusion is actually intended.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "line": 105,
              "path": "docs/plans/slices/S03-domain-schema.md",
              "quote": "`archived_at` and `list.kind='archive'` are two depths. The **kind** is a place: a positionable lane the card can be dragged out of — the UI's archive drop target writes `list_id`, a `may_move` transition. The **stamp** is exclusion: every hot index is `WHERE archived_at IS NULL`, so a stamped card leaves the board scan and is reachable only from the restore screen. Invariant, proptested: `archived_at IS NOT NULL ⇒ list.kind='archive'`. The UI archives by list kind; only the sweep stamps.",
              "source": "code"
            },
            {
              "line": 160,
              "path": "migrations/0002_domain.sql",
              "quote": "    ON card (tenant_id, assignee_id, lease_expires_at) WHERE assignee_id IS NOT NULL;",
              "source": "code"
            },
            {
              "line": 161,
              "path": "migrations/0002_domain.sql",
              "quote": "CREATE INDEX card_tsv_idx ON card USING gin (tsv);",
              "source": "code"
            }
          ],
          "rule": "v1-s03-2",
          "source": "audit"
        }
      ],
      "feature": "Feature: The archive-exclusion claim says every hot index filters archived cards; two card indexes do not\n\n  @verify=v1-s03-2:S03.1\n  Scenario: Restate the claim to name the two board-scan indexes that filter archived rows and list which other indexes include them deliberately (lease sweep, search); add `archived_at IS NULL` only where exclusion is actually intended.\n    Given the package v1-s03-2:S03 covering S03 (1 subject)\n    When the remedy for v1-s03-2 is applied\n    When the conformance audit runs again\n    Then Restate the claim to name the two board-scan indexes that filter archived rows and list which other indexes include them deliberately (lease sweep, search); add `archived_at IS NULL` only where exclusion is actually intended.\n",
      "key": "v1-s03-2:S03",
      "kind": "CODE",
      "owner_project": "S03",
      "rule": "v1-s03-2",
      "scenarios": [
        {
          "given": [
            "the package v1-s03-2:S03 covering S03 (1 subject)"
          ],
          "key": "v1-s03-2:S03.1",
          "name": "Restate the claim to name the two board-scan indexes that filter archived rows and list which other indexes include them deliberately (lease sweep, search); add `archived_at IS NULL` only where exclusion is actually intended.",
          "then": [
            "Restate the claim to name the two board-scan indexes that filter archived rows and list which other indexes include them deliberately (lease sweep, search); add `archived_at IS NULL` only where exclusion is actually intended."
          ],
          "when": [
            "the remedy for v1-s03-2 is applied",
            "the conformance audit runs again"
          ]
        }
      ],
      "scope": "S03",
      "severity": "P2",
      "spec": "§6",
      "standard": "SPEC",
      "status": "open",
      "story": {
        "action": "remedy v1-s03-2 for S03",
        "benefit": "the next conformance audit reports no v1-s03-2 gap for S03, so a P2 finding closes against evidence",
        "persona": "S03"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The plan and `crates/domain/src/board.rs`'s module doc state that `archived_at` excludes a card from every hot index. In `0002_domain.sql` the two board-scan indexes do carry `WHERE archived_at IS NULL`, but `card_assignee_lease_idx` indexes rows by `assignee_id` and `card_tsv_idx` is a plain `gin(tsv)`; both include stamped cards. Later migrations add `card_name_trgm_idx` and `card_wbs_node_idx` without the predicate. The board-scan half is true; the absolute claim and the 'reachable only from the restore screen' inference are not proven by the schema.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "line": 105,
                  "path": "docs/plans/slices/S03-domain-schema.md",
                  "quote": "`archived_at` and `list.kind='archive'` are two depths. The **kind** is a place: a positionable lane the card can be dragged out of — the UI's archive drop target writes `list_id`, a `may_move` transition. The **stamp** is exclusion: every hot index is `WHERE archived_at IS NULL`, so a stamped card leaves the board scan and is reachable only from the restore screen. Invariant, proptested: `archived_at IS NOT NULL ⇒ list.kind='archive'`. The UI archives by list kind; only the sweep stamps.",
                  "source": "code"
                },
                {
                  "line": 160,
                  "path": "migrations/0002_domain.sql",
                  "quote": "    ON card (tenant_id, assignee_id, lease_expires_at) WHERE assignee_id IS NOT NULL;",
                  "source": "code"
                },
                {
                  "line": 161,
                  "path": "migrations/0002_domain.sql",
                  "quote": "CREATE INDEX card_tsv_idx ON card USING gin (tsv);",
                  "source": "code"
                }
              ],
              "rule": "v1-s03-2",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S03"
        }
      ],
      "title": "The archive-exclusion claim says every hot index filters archived cards; two card indexes do not"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90:T19F",
      "apply_to": "T19F",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90:T19F.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T19F",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90:T19F",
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
          "item": "std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Solution concept diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90:T19F.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Solution concept diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90:T19F covering T19F (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Solution concept diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90:T19F",
      "kind": "RECORD",
      "owner_project": "T19F",
      "rule": "std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90:T19F covering T19F (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90:T19F.1",
          "name": "std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Solution concept diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Solution concept diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90 for T19F",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90 gap for T19F, so a P2 finding closes against evidence",
        "persona": "T19F"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for T19F — Solution concept diagram is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23054-bb7b-781e-aa85-02b035ddfd90",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T19F"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200:T19F",
      "apply_to": "T19F",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200:T19F.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T19F",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200:T19F",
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
          "item": "std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200:T19F.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200:T19F covering T19F (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200:T19F",
      "kind": "RECORD",
      "owner_project": "T19F",
      "rule": "std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200:T19F covering T19F (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200:T19F.1",
          "name": "std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200 for T19F",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200 gap for T19F, so a P2 finding closes against evidence",
        "persona": "T19F"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for T19F — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23057-8111-7ac8-88fb-268994d34200",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T19F"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a:T19F",
      "apply_to": "T19F",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a:T19F.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T19F",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a:T19F",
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
          "item": "std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Business use-case diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a",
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
          "rule": "std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a:T19F.1\n  Scenario: std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Business use-case diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a:T19F covering T19F (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Business use-case diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a:T19F",
      "kind": "RECORD",
      "owner_project": "T19F",
      "rule": "std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a:T19F covering T19F (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a:T19F.1",
          "name": "std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Business use-case diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a: evidence the missing section(s) Document of Architecture Artifact Instance — T19F — Business use-case diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a for T19F",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a gap for T19F, so a P2 finding closes against evidence",
        "persona": "T19F"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for T19F — Business use-case diagram is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a",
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
              "rule": "std-togaf-architecture-artifact-instance-01a2305a-ff28-7fed-af26-643b0d6dcc4a",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T19F"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc:PLATFORM",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc:PLATFORM.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for PLATFORM",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc:PLATFORM",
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
          "item": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc: evidence the missing section(s) Entries, Links, Document of Architecture Artifact Instance — Logical Data Diagram — conveyor's canonical data architecture from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc",
              "section": "Entries",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc",
              "section": "Links",
              "snapshot": [
                [
                  null,
                  null,
                  0
                ]
              ],
              "source": "artefact"
            },
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc",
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
          "rule": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc:PLATFORM.1\n  Scenario: std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc: evidence the missing section(s) Entries, Links, Document of Architecture Artifact Instance — Logical Data Diagram — conveyor's canonical data architecture from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc:PLATFORM covering PLATFORM (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc: evidence the missing section(s) Entries, Links, Document of Architecture Artifact Instance — Logical Data Diagram — conveyor's canonical data architecture from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc:PLATFORM",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc:PLATFORM covering PLATFORM (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc:PLATFORM.1",
          "name": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc: evidence the missing section(s) Entries, Links, Document of Architecture Artifact Instance — Logical Data Diagram — conveyor's canonical data architecture from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc: evidence the missing section(s) Entries, Links, Document of Architecture Artifact Instance — Logical Data Diagram — conveyor's canonical data architecture from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc for PLATFORM",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc gap for PLATFORM, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for Logical Data Diagram — conveyor's canonical data architecture is partial; missing required sections: Entries, Links, Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc",
                  "section": "Entries",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc",
                  "section": "Links",
                  "snapshot": [
                    [
                      null,
                      null,
                      0
                    ]
                  ],
                  "source": "artefact"
                },
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc",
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
              "rule": "std-togaf-architecture-artifact-instance-01a2317b-bf99-7485-b256-1d2cd45e97bc",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "PLATFORM"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211:GEMBA-WALK",
      "apply_to": "GEMBA-WALK",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211:GEMBA-WALK.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for GEMBA-WALK",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211:GEMBA-WALK",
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
          "item": "std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Principle derivation from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211",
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
          "rule": "std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211:GEMBA-WALK.1\n  Scenario: std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Principle derivation from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211:GEMBA-WALK covering GEMBA-WALK (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Principle derivation from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211:GEMBA-WALK",
      "kind": "RECORD",
      "owner_project": "GEMBA-WALK",
      "rule": "std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211:GEMBA-WALK covering GEMBA-WALK (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211:GEMBA-WALK.1",
          "name": "std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Principle derivation from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Principle derivation from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211 for GEMBA-WALK",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211 gap for GEMBA-WALK, so a P2 finding closes against evidence",
        "persona": "GEMBA-WALK"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for GEMBA-WALK — Principle derivation is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211",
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
              "rule": "std-togaf-architecture-artifact-instance-01a231cc-8a4e-763c-84f3-c1c7f7c41211",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "GEMBA-WALK"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf:GEMBA-WALK",
      "apply_to": "GEMBA-WALK",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf:GEMBA-WALK.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for GEMBA-WALK",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf:GEMBA-WALK",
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
          "item": "std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Principle realization from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf",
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
          "rule": "std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf:GEMBA-WALK.1\n  Scenario: std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Principle realization from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf:GEMBA-WALK covering GEMBA-WALK (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Principle realization from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf:GEMBA-WALK",
      "kind": "RECORD",
      "owner_project": "GEMBA-WALK",
      "rule": "std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf:GEMBA-WALK covering GEMBA-WALK (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf:GEMBA-WALK.1",
          "name": "std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Principle realization from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Principle realization from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf for GEMBA-WALK",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf gap for GEMBA-WALK, so a P2 finding closes against evidence",
        "persona": "GEMBA-WALK"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for GEMBA-WALK — Principle realization is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf",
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
              "rule": "std-togaf-architecture-artifact-instance-01a231cc-dca0-7ddd-aad5-d77bf591c4cf",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "GEMBA-WALK"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2:GEMBA-WALK",
      "apply_to": "GEMBA-WALK",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2:GEMBA-WALK.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for GEMBA-WALK",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2:GEMBA-WALK",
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
          "item": "std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2",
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
          "rule": "std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2:GEMBA-WALK.1\n  Scenario: std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2:GEMBA-WALK covering GEMBA-WALK (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2:GEMBA-WALK",
      "kind": "RECORD",
      "owner_project": "GEMBA-WALK",
      "rule": "std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2:GEMBA-WALK covering GEMBA-WALK (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2:GEMBA-WALK.1",
          "name": "std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2 for GEMBA-WALK",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2 gap for GEMBA-WALK, so a P2 finding closes against evidence",
        "persona": "GEMBA-WALK"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for GEMBA-WALK — Solution concept is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2",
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
              "rule": "std-togaf-architecture-artifact-instance-01a231d5-3330-774b-8e9a-0e4ace2fa4c2",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "GEMBA-WALK"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488:GEMBA-WALK",
      "apply_to": "GEMBA-WALK",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488:GEMBA-WALK.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for GEMBA-WALK",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488:GEMBA-WALK",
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
          "item": "std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488",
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
          "rule": "std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488:GEMBA-WALK.1\n  Scenario: std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488:GEMBA-WALK covering GEMBA-WALK (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488:GEMBA-WALK",
      "kind": "RECORD",
      "owner_project": "GEMBA-WALK",
      "rule": "std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488:GEMBA-WALK covering GEMBA-WALK (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488:GEMBA-WALK.1",
          "name": "std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488: evidence the missing section(s) Document of Architecture Artifact Instance — GEMBA-WALK — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488 for GEMBA-WALK",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488 gap for GEMBA-WALK, so a P2 finding closes against evidence",
        "persona": "GEMBA-WALK"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for GEMBA-WALK — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488",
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
              "rule": "std-togaf-architecture-artifact-instance-01a231da-400d-7265-b210-7c14e3f7f488",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "GEMBA-WALK"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a:PLATFORM",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a:PLATFORM.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for PLATFORM",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a:PLATFORM",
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
          "item": "std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Benefits diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a",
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
          "rule": "std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a:PLATFORM.1\n  Scenario: std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Benefits diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a:PLATFORM covering PLATFORM (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Benefits diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a:PLATFORM",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a:PLATFORM covering PLATFORM (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a:PLATFORM.1",
          "name": "std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Benefits diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Benefits diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a for PLATFORM",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a gap for PLATFORM, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for PLATFORM — Benefits diagram is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a",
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
              "rule": "std-togaf-architecture-artifact-instance-01a2327b-213a-7d3f-acbb-fb758e52c57a",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "PLATFORM"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2:PLATFORM",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2:PLATFORM.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for PLATFORM",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2:PLATFORM",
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
          "item": "std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Project context diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2",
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
          "rule": "std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2:PLATFORM.1\n  Scenario: std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Project context diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2:PLATFORM covering PLATFORM (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Project context diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2:PLATFORM",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2:PLATFORM covering PLATFORM (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2:PLATFORM.1",
          "name": "std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Project context diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Project context diagram from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2 for PLATFORM",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2 gap for PLATFORM, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for PLATFORM — Project context diagram is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2",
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
              "rule": "std-togaf-architecture-artifact-instance-01a2327b-458e-75e3-86e9-9ad81088afb2",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "PLATFORM"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859:PLATFORM",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859:PLATFORM.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for PLATFORM",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859:PLATFORM",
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
          "item": "std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859:PLATFORM.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859:PLATFORM covering PLATFORM (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859:PLATFORM",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859:PLATFORM covering PLATFORM (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859:PLATFORM.1",
          "name": "std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859 for PLATFORM",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859 gap for PLATFORM, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for PLATFORM — Solution concept is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23289-1195-7f43-aa07-5ef0d474a859",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "PLATFORM"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638:PLATFORM",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638:PLATFORM.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for PLATFORM",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638:PLATFORM",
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
          "item": "std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638:PLATFORM.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638:PLATFORM covering PLATFORM (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638:PLATFORM",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638:PLATFORM covering PLATFORM (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638:PLATFORM.1",
          "name": "std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638: evidence the missing section(s) Document of Architecture Artifact Instance — PLATFORM — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638 for PLATFORM",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638 gap for PLATFORM, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for PLATFORM — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23289-bc23-7838-8570-3ac98b6ee638",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "PLATFORM"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4:S05",
      "apply_to": "S05",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4:S05.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S05",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4:S05",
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
          "item": "std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4: evidence the missing section(s) Document of Architecture Artifact Instance — S05 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4",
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
          "rule": "std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4:S05.1\n  Scenario: std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4: evidence the missing section(s) Document of Architecture Artifact Instance — S05 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4:S05 covering S05 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4: evidence the missing section(s) Document of Architecture Artifact Instance — S05 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4:S05",
      "kind": "RECORD",
      "owner_project": "S05",
      "rule": "std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4:S05 covering S05 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4:S05.1",
          "name": "std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4: evidence the missing section(s) Document of Architecture Artifact Instance — S05 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4: evidence the missing section(s) Document of Architecture Artifact Instance — S05 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4 for S05",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4 gap for S05, so a P2 finding closes against evidence",
        "persona": "S05"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S05 — Solution concept is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4",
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
              "rule": "std-togaf-architecture-artifact-instance-01a2329c-ddc0-75a5-bf10-ca4568965df4",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S05"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5:S05",
      "apply_to": "S05",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5:S05.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S05",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5:S05",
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
          "item": "std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5: evidence the missing section(s) Document of Architecture Artifact Instance — S05 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5",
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
          "rule": "std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5:S05.1\n  Scenario: std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5: evidence the missing section(s) Document of Architecture Artifact Instance — S05 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5:S05 covering S05 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5: evidence the missing section(s) Document of Architecture Artifact Instance — S05 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5:S05",
      "kind": "RECORD",
      "owner_project": "S05",
      "rule": "std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5:S05 covering S05 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5:S05.1",
          "name": "std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5: evidence the missing section(s) Document of Architecture Artifact Instance — S05 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5: evidence the missing section(s) Document of Architecture Artifact Instance — S05 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5 for S05",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5 gap for S05, so a P2 finding closes against evidence",
        "persona": "S05"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S05 — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5",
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
              "rule": "std-togaf-architecture-artifact-instance-01a2329e-5f7f-76ed-bfe6-3309f2203bd5",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S05"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17:S06",
      "apply_to": "S06",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17:S06.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S06",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17:S06",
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
          "item": "std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17: evidence the missing section(s) Document of Architecture Artifact Instance — S06 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17",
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
          "rule": "std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17:S06.1\n  Scenario: std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17: evidence the missing section(s) Document of Architecture Artifact Instance — S06 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17:S06 covering S06 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17: evidence the missing section(s) Document of Architecture Artifact Instance — S06 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17:S06",
      "kind": "RECORD",
      "owner_project": "S06",
      "rule": "std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17:S06 covering S06 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17:S06.1",
          "name": "std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17: evidence the missing section(s) Document of Architecture Artifact Instance — S06 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17: evidence the missing section(s) Document of Architecture Artifact Instance — S06 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17 for S06",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17 gap for S06, so a P2 finding closes against evidence",
        "persona": "S06"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S06 — Solution concept is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17",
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
              "rule": "std-togaf-architecture-artifact-instance-01a232f3-2df7-7548-8f41-053f1f072b17",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S06"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b:S06",
      "apply_to": "S06",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b:S06.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S06",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b:S06",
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
          "item": "std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b: evidence the missing section(s) Document of Architecture Artifact Instance — S06 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b",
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
          "rule": "std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b:S06.1\n  Scenario: std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b: evidence the missing section(s) Document of Architecture Artifact Instance — S06 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b:S06 covering S06 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b: evidence the missing section(s) Document of Architecture Artifact Instance — S06 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b:S06",
      "kind": "RECORD",
      "owner_project": "S06",
      "rule": "std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b:S06 covering S06 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b:S06.1",
          "name": "std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b: evidence the missing section(s) Document of Architecture Artifact Instance — S06 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b: evidence the missing section(s) Document of Architecture Artifact Instance — S06 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b for S06",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b gap for S06, so a P2 finding closes against evidence",
        "persona": "S06"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S06 — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b",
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
              "rule": "std-togaf-architecture-artifact-instance-01a232f4-a983-770d-80d9-42924a33124b",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S06"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293:S14",
      "apply_to": "S14",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293:S14.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S14",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293:S14",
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
          "item": "std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293: evidence the missing section(s) Document of Architecture Artifact Instance — S14 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293:S14.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293: evidence the missing section(s) Document of Architecture Artifact Instance — S14 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293:S14 covering S14 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293: evidence the missing section(s) Document of Architecture Artifact Instance — S14 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293:S14",
      "kind": "RECORD",
      "owner_project": "S14",
      "rule": "std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293:S14 covering S14 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293:S14.1",
          "name": "std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293: evidence the missing section(s) Document of Architecture Artifact Instance — S14 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293: evidence the missing section(s) Document of Architecture Artifact Instance — S14 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293 for S14",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293 gap for S14, so a P2 finding closes against evidence",
        "persona": "S14"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S14 — Solution concept is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23305-9e39-7f8b-b7f9-39eeb1885293",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S14"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b:S14",
      "apply_to": "S14",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b:S14.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S14",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b:S14",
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
          "item": "std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b: evidence the missing section(s) Document of Architecture Artifact Instance — S14 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b:S14.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b: evidence the missing section(s) Document of Architecture Artifact Instance — S14 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b:S14 covering S14 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b: evidence the missing section(s) Document of Architecture Artifact Instance — S14 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b:S14",
      "kind": "RECORD",
      "owner_project": "S14",
      "rule": "std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b:S14 covering S14 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b:S14.1",
          "name": "std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b: evidence the missing section(s) Document of Architecture Artifact Instance — S14 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b: evidence the missing section(s) Document of Architecture Artifact Instance — S14 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b for S14",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b gap for S14, so a P2 finding closes against evidence",
        "persona": "S14"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S14 — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23306-4296-772d-a5d3-44b4d760751b",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S14"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155:S15",
      "apply_to": "S15",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155:S15.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S15",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155:S15",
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
          "item": "std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155: evidence the missing section(s) Document of Architecture Artifact Instance — S15 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155:S15.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155: evidence the missing section(s) Document of Architecture Artifact Instance — S15 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155:S15 covering S15 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155: evidence the missing section(s) Document of Architecture Artifact Instance — S15 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155:S15",
      "kind": "RECORD",
      "owner_project": "S15",
      "rule": "std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155:S15 covering S15 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155:S15.1",
          "name": "std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155: evidence the missing section(s) Document of Architecture Artifact Instance — S15 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155: evidence the missing section(s) Document of Architecture Artifact Instance — S15 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155 for S15",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155 gap for S15, so a P2 finding closes against evidence",
        "persona": "S15"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S15 — Solution concept is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23346-3cf8-7f75-9366-ea8c6cbf2155",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S15"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3:S15",
      "apply_to": "S15",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3:S15.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S15",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3:S15",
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
          "item": "std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3: evidence the missing section(s) Document of Architecture Artifact Instance — S15 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3:S15.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3: evidence the missing section(s) Document of Architecture Artifact Instance — S15 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3:S15 covering S15 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3: evidence the missing section(s) Document of Architecture Artifact Instance — S15 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3:S15",
      "kind": "RECORD",
      "owner_project": "S15",
      "rule": "std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3:S15 covering S15 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3:S15.1",
          "name": "std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3: evidence the missing section(s) Document of Architecture Artifact Instance — S15 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3: evidence the missing section(s) Document of Architecture Artifact Instance — S15 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3 for S15",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3 gap for S15, so a P2 finding closes against evidence",
        "persona": "S15"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S15 — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23348-3b03-784c-855c-a0a7544b27b3",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S15"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d:S17",
      "apply_to": "S17",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d:S17.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S17",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d:S17",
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
          "item": "std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d: evidence the missing section(s) Document of Architecture Artifact Instance — S17 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d",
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
          "rule": "std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d:S17.1\n  Scenario: std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d: evidence the missing section(s) Document of Architecture Artifact Instance — S17 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d:S17 covering S17 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d: evidence the missing section(s) Document of Architecture Artifact Instance — S17 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d:S17",
      "kind": "RECORD",
      "owner_project": "S17",
      "rule": "std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d:S17 covering S17 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d:S17.1",
          "name": "std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d: evidence the missing section(s) Document of Architecture Artifact Instance — S17 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d: evidence the missing section(s) Document of Architecture Artifact Instance — S17 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d for S17",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d gap for S17, so a P2 finding closes against evidence",
        "persona": "S17"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S17 — Solution concept is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d",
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
              "rule": "std-togaf-architecture-artifact-instance-01a233a9-f62d-7fc7-8180-5e8171d0333d",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S17"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548:S17",
      "apply_to": "S17",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548:S17.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S17",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548:S17",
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
          "item": "std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548: evidence the missing section(s) Document of Architecture Artifact Instance — S17 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548",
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
          "rule": "std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548:S17.1\n  Scenario: std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548: evidence the missing section(s) Document of Architecture Artifact Instance — S17 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548:S17 covering S17 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548: evidence the missing section(s) Document of Architecture Artifact Instance — S17 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548:S17",
      "kind": "RECORD",
      "owner_project": "S17",
      "rule": "std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548:S17 covering S17 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548:S17.1",
          "name": "std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548: evidence the missing section(s) Document of Architecture Artifact Instance — S17 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548: evidence the missing section(s) Document of Architecture Artifact Instance — S17 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548 for S17",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548 gap for S17, so a P2 finding closes against evidence",
        "persona": "S17"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S17 — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548",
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
              "rule": "std-togaf-architecture-artifact-instance-01a233b2-b810-7cbd-a613-a2dfb42ae548",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S17"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202:S18",
      "apply_to": "S18",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202:S18.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S18",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202:S18",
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
          "item": "std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202: evidence the missing section(s) Document of Architecture Artifact Instance — S18 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202",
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
          "rule": "std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202:S18.1\n  Scenario: std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202: evidence the missing section(s) Document of Architecture Artifact Instance — S18 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202:S18 covering S18 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202: evidence the missing section(s) Document of Architecture Artifact Instance — S18 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202:S18",
      "kind": "RECORD",
      "owner_project": "S18",
      "rule": "std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202:S18 covering S18 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202:S18.1",
          "name": "std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202: evidence the missing section(s) Document of Architecture Artifact Instance — S18 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202: evidence the missing section(s) Document of Architecture Artifact Instance — S18 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202 for S18",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202 gap for S18, so a P2 finding closes against evidence",
        "persona": "S18"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S18 — Solution concept is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202",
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
              "rule": "std-togaf-architecture-artifact-instance-01a2352b-0761-700e-ac11-67dab1239202",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S18"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc:S18",
      "apply_to": "S18",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc:S18.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S18",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc:S18",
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
          "item": "std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc: evidence the missing section(s) Document of Architecture Artifact Instance — S18 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc",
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
          "rule": "std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc:S18.1\n  Scenario: std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc: evidence the missing section(s) Document of Architecture Artifact Instance — S18 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc:S18 covering S18 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc: evidence the missing section(s) Document of Architecture Artifact Instance — S18 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc:S18",
      "kind": "RECORD",
      "owner_project": "S18",
      "rule": "std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc:S18 covering S18 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc:S18.1",
          "name": "std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc: evidence the missing section(s) Document of Architecture Artifact Instance — S18 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc: evidence the missing section(s) Document of Architecture Artifact Instance — S18 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc for S18",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc gap for S18, so a P2 finding closes against evidence",
        "persona": "S18"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S18 — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc",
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
              "rule": "std-togaf-architecture-artifact-instance-01a2352d-67e8-75c1-b279-1811e3d825fc",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S18"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee:S19",
      "apply_to": "S19",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee:S19.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S19",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee:S19",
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
          "item": "std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee: evidence the missing section(s) Document of Architecture Artifact Instance — S19 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee",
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
          "rule": "std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee:S19.1\n  Scenario: std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee: evidence the missing section(s) Document of Architecture Artifact Instance — S19 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee:S19 covering S19 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee: evidence the missing section(s) Document of Architecture Artifact Instance — S19 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee:S19",
      "kind": "RECORD",
      "owner_project": "S19",
      "rule": "std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee:S19 covering S19 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee:S19.1",
          "name": "std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee: evidence the missing section(s) Document of Architecture Artifact Instance — S19 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee: evidence the missing section(s) Document of Architecture Artifact Instance — S19 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee for S19",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee gap for S19, so a P2 finding closes against evidence",
        "persona": "S19"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S19 — Solution concept is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee",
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
              "rule": "std-togaf-architecture-artifact-instance-01a235c4-8734-7894-88dd-f4fa056ed8ee",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S19"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560:S19",
      "apply_to": "S19",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560:S19.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S19",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560:S19",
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
          "item": "std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560: evidence the missing section(s) Document of Architecture Artifact Instance — S19 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560",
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
          "rule": "std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560:S19.1\n  Scenario: std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560: evidence the missing section(s) Document of Architecture Artifact Instance — S19 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560:S19 covering S19 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560: evidence the missing section(s) Document of Architecture Artifact Instance — S19 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560:S19",
      "kind": "RECORD",
      "owner_project": "S19",
      "rule": "std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560:S19 covering S19 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560:S19.1",
          "name": "std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560: evidence the missing section(s) Document of Architecture Artifact Instance — S19 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560: evidence the missing section(s) Document of Architecture Artifact Instance — S19 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560 for S19",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560 gap for S19, so a P2 finding closes against evidence",
        "persona": "S19"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S19 — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560",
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
              "rule": "std-togaf-architecture-artifact-instance-01a235c6-fd84-715a-bcce-5a4c0886d560",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S19"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b:S21",
      "apply_to": "S21",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b:S21.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S21",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b:S21",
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
          "item": "std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b: evidence the missing section(s) Document of Architecture Artifact Instance — S21 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b",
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
          "rule": "std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b:S21.1\n  Scenario: std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b: evidence the missing section(s) Document of Architecture Artifact Instance — S21 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b:S21 covering S21 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b: evidence the missing section(s) Document of Architecture Artifact Instance — S21 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b:S21",
      "kind": "RECORD",
      "owner_project": "S21",
      "rule": "std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b:S21 covering S21 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b:S21.1",
          "name": "std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b: evidence the missing section(s) Document of Architecture Artifact Instance — S21 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b: evidence the missing section(s) Document of Architecture Artifact Instance — S21 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b for S21",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b gap for S21, so a P2 finding closes against evidence",
        "persona": "S21"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S21 — Solution concept is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b",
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
              "rule": "std-togaf-architecture-artifact-instance-01a235d9-1373-708a-85b6-bad4a3b5b64b",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S21"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667:S21",
      "apply_to": "S21",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667:S21.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for S21",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667:S21",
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
          "item": "std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667: evidence the missing section(s) Document of Architecture Artifact Instance — S21 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667",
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
          "rule": "std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667:S21.1\n  Scenario: std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667: evidence the missing section(s) Document of Architecture Artifact Instance — S21 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667:S21 covering S21 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667: evidence the missing section(s) Document of Architecture Artifact Instance — S21 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667:S21",
      "kind": "RECORD",
      "owner_project": "S21",
      "rule": "std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667:S21 covering S21 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667:S21.1",
          "name": "std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667: evidence the missing section(s) Document of Architecture Artifact Instance — S21 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667: evidence the missing section(s) Document of Architecture Artifact Instance — S21 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667 for S21",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667 gap for S21, so a P2 finding closes against evidence",
        "persona": "S21"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for S21 — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667",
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
              "rule": "std-togaf-architecture-artifact-instance-01a235db-d996-77fd-a083-a227b7c1d667",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "S21"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06:T17",
      "apply_to": "T17",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06:T17.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T17",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06:T17",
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
          "item": "std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06: evidence the missing section(s) Document of Architecture Artifact Instance — T17 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06:T17.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06: evidence the missing section(s) Document of Architecture Artifact Instance — T17 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06:T17 covering T17 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06: evidence the missing section(s) Document of Architecture Artifact Instance — T17 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06:T17",
      "kind": "RECORD",
      "owner_project": "T17",
      "rule": "std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06:T17 covering T17 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06:T17.1",
          "name": "std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06: evidence the missing section(s) Document of Architecture Artifact Instance — T17 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06: evidence the missing section(s) Document of Architecture Artifact Instance — T17 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06 for T17",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06 gap for T17, so a P2 finding closes against evidence",
        "persona": "T17"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for T17 — Solution concept is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23685-0a51-7461-86c9-08a2c40a6d06",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T17"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597:T17",
      "apply_to": "T17",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597:T17.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T17",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597:T17",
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
          "item": "std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597: evidence the missing section(s) Document of Architecture Artifact Instance — T17 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597:T17.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597: evidence the missing section(s) Document of Architecture Artifact Instance — T17 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597:T17 covering T17 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597: evidence the missing section(s) Document of Architecture Artifact Instance — T17 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597:T17",
      "kind": "RECORD",
      "owner_project": "T17",
      "rule": "std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597:T17 covering T17 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597:T17.1",
          "name": "std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597: evidence the missing section(s) Document of Architecture Artifact Instance — T17 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597: evidence the missing section(s) Document of Architecture Artifact Instance — T17 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597 for T17",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597 gap for T17, so a P2 finding closes against evidence",
        "persona": "T17"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for T17 — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23687-c61d-706a-869b-099f409b8597",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T17"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15:T18",
      "apply_to": "T18",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15:T18.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T18",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15:T18",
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
          "item": "std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15: evidence the missing section(s) Document of Architecture Artifact Instance — T18 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15",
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
          "rule": "std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15:T18.1\n  Scenario: std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15: evidence the missing section(s) Document of Architecture Artifact Instance — T18 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15:T18 covering T18 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15: evidence the missing section(s) Document of Architecture Artifact Instance — T18 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15:T18",
      "kind": "RECORD",
      "owner_project": "T18",
      "rule": "std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15:T18 covering T18 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15:T18.1",
          "name": "std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15: evidence the missing section(s) Document of Architecture Artifact Instance — T18 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15: evidence the missing section(s) Document of Architecture Artifact Instance — T18 — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15 for T18",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15 gap for T18, so a P2 finding closes against evidence",
        "persona": "T18"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for T18 — Solution concept is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15",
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
              "rule": "std-togaf-architecture-artifact-instance-01a2372d-d58f-770d-91d0-7d1d19a84e15",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T18"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608:T18",
      "apply_to": "T18",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608:T18.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for T18",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608:T18",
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
          "item": "std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608: evidence the missing section(s) Document of Architecture Artifact Instance — T18 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608:T18.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608: evidence the missing section(s) Document of Architecture Artifact Instance — T18 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608:T18 covering T18 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608: evidence the missing section(s) Document of Architecture Artifact Instance — T18 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608:T18",
      "kind": "RECORD",
      "owner_project": "T18",
      "rule": "std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608:T18 covering T18 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608:T18.1",
          "name": "std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608: evidence the missing section(s) Document of Architecture Artifact Instance — T18 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608: evidence the missing section(s) Document of Architecture Artifact Instance — T18 — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608 for T18",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608 gap for T18, so a P2 finding closes against evidence",
        "persona": "T18"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for T18 — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23731-42ed-77e4-aff1-b0b975f13608",
              "source": "audit"
            }
          ],
          "expires": null,
          "owner": null,
          "reason": null,
          "severity": "P2",
          "subject": "T18"
        }
      ],
      "title": "TOGAF artefact partial: architecture-artifact-instance"
    },
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14:DESIGN-PUBLISH",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14:DESIGN-PUBLISH.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14:DESIGN-PUBLISH",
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
          "item": "std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14:DESIGN-PUBLISH.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14:DESIGN-PUBLISH",
      "kind": "RECORD",
      "owner_project": "DESIGN-PUBLISH",
      "rule": "std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14:DESIGN-PUBLISH.1",
          "name": "std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Solution concept from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14 for DESIGN-PUBLISH",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14 gap for DESIGN-PUBLISH, so a P2 finding closes against evidence",
        "persona": "DESIGN-PUBLISH"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for DESIGN-PUBLISH — Solution concept is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23779-40ab-7866-a409-f785bf1a9a14",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f:DESIGN-PUBLISH",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f:DESIGN-PUBLISH.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f:DESIGN-PUBLISH",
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
          "item": "std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f",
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
          "rule": "std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f:DESIGN-PUBLISH.1\n  Scenario: std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f:DESIGN-PUBLISH",
      "kind": "RECORD",
      "owner_project": "DESIGN-PUBLISH",
      "rule": "std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f:DESIGN-PUBLISH.1",
          "name": "std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Business capability map from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f for DESIGN-PUBLISH",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f gap for DESIGN-PUBLISH, so a P2 finding closes against evidence",
        "persona": "DESIGN-PUBLISH"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for DESIGN-PUBLISH — Business capability map is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f",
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
              "rule": "std-togaf-architecture-artifact-instance-01a2377c-1f46-7c37-9257-3194e49d285f",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08:DESIGN-PUBLISH",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08:DESIGN-PUBLISH.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08:DESIGN-PUBLISH",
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
          "item": "std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Benefits from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08:DESIGN-PUBLISH.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Benefits from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Benefits from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08:DESIGN-PUBLISH",
      "kind": "RECORD",
      "owner_project": "DESIGN-PUBLISH",
      "rule": "std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08:DESIGN-PUBLISH.1",
          "name": "std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Benefits from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Benefits from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08 for DESIGN-PUBLISH",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08 gap for DESIGN-PUBLISH, so a P2 finding closes against evidence",
        "persona": "DESIGN-PUBLISH"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for DESIGN-PUBLISH — Benefits is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23784-0fcd-75e5-a8a7-27ebbe5bee08",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b:DESIGN-PUBLISH",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b:DESIGN-PUBLISH.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for DESIGN-PUBLISH",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b:DESIGN-PUBLISH",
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
          "item": "std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Project context from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b",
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
          "rule": "std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b:DESIGN-PUBLISH.1\n  Scenario: std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Project context from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Project context from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b:DESIGN-PUBLISH",
      "kind": "RECORD",
      "owner_project": "DESIGN-PUBLISH",
      "rule": "std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b:DESIGN-PUBLISH covering DESIGN-PUBLISH (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b:DESIGN-PUBLISH.1",
          "name": "std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Project context from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b: evidence the missing section(s) Document of Architecture Artifact Instance — DESIGN-PUBLISH — Project context from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b for DESIGN-PUBLISH",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b gap for DESIGN-PUBLISH, so a P2 finding closes against evidence",
        "persona": "DESIGN-PUBLISH"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-artifact-instance artefact for DESIGN-PUBLISH — Project context is partial; missing required sections: Document.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b",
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
              "rule": "std-togaf-architecture-artifact-instance-01a23784-6593-7fc1-9ccc-cc4adfd6e68b",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2:SPEC-V2",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2:SPEC-V2.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for SPEC-V2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2:SPEC-V2",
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
          "item": "std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Delivery-unit lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2",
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
          "rule": "std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2:SPEC-V2.1\n  Scenario: std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Delivery-unit lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2:SPEC-V2 covering SPEC-V2 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Delivery-unit lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2:SPEC-V2",
      "kind": "RECORD",
      "owner_project": "SPEC-V2",
      "rule": "std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2:SPEC-V2 covering SPEC-V2 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2:SPEC-V2.1",
          "name": "std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Delivery-unit lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Delivery-unit lifecycle from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2 for SPEC-V2",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2 gap for SPEC-V2, so a P2 finding closes against evidence",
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
                  "artefact": "std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2",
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
              "rule": "std-togaf-architecture-artifact-instance-01a237aa-0fdc-775c-8a92-2b0eebfda7f2",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e:SPEC-V2",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e:SPEC-V2.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for SPEC-V2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e:SPEC-V2",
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
          "item": "std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Tranche review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e",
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
          "rule": "std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e:SPEC-V2.1\n  Scenario: std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Tranche review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e:SPEC-V2 covering SPEC-V2 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Tranche review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e:SPEC-V2",
      "kind": "RECORD",
      "owner_project": "SPEC-V2",
      "rule": "std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e:SPEC-V2 covering SPEC-V2 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e:SPEC-V2.1",
          "name": "std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Tranche review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Tranche review from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e for SPEC-V2",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e gap for SPEC-V2, so a P2 finding closes against evidence",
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
                  "artefact": "std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e",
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
              "rule": "std-togaf-architecture-artifact-instance-01a237aa-c726-7601-b4dd-f9aeb1faad0e",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687:SPEC-V2",
      "apply_to": "PLATFORM",
      "artefact": "architecture-artifact-instance",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "open — no receipt",
          "met": false,
          "scenario": "std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687:SPEC-V2.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687 fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for SPEC-V2",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687:SPEC-V2",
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
          "item": "std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Close gate from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687",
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
          "rule": "std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-artifact-instance\n\n  @verify=std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687:SPEC-V2.1\n  Scenario: std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Close gate from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687:SPEC-V2 covering SPEC-V2 (1 subject)\n    When the remedy for std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687 is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Close gate from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687:SPEC-V2",
      "kind": "RECORD",
      "owner_project": "SPEC-V2",
      "rule": "std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687:SPEC-V2 covering SPEC-V2 (1 subject)"
          ],
          "key": "std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687:SPEC-V2.1",
          "name": "std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Close gate from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687: evidence the missing section(s) Links of Architecture Artifact Instance — SPEC-V2 — Close gate from seed/output-standard.json#architecture-artifact-instance, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687 is applied",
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
        "action": "remedy std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687 for SPEC-V2",
        "benefit": "the next conformance audit reports no std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687 gap for SPEC-V2, so a P2 finding closes against evidence",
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
                  "artefact": "std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687",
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
              "rule": "std-togaf-architecture-artifact-instance-01a237ab-c400-70d2-973b-4ac4cde3b687",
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
      "gaps": 2,
      "p0": 2,
      "p1": 0,
      "p2": 0,
      "packages": 4,
      "rules": 13,
      "rules_clean": 11,
      "rules_with_gaps": 2,
      "suppressed": 0
    },
    "PMP": {
      "findings": 0,
      "gaps": 0,
      "p0": 0,
      "p1": 0,
      "p2": 0,
      "packages": 1,
      "rules": 0,
      "rules_clean": 0,
      "rules_with_gaps": 0,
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
      "findings": 1,
      "gaps": 1,
      "p0": 0,
      "p1": 0,
      "p2": 1,
      "packages": 2,
      "rules": 8,
      "rules_clean": 7,
      "rules_with_gaps": 1,
      "suppressed": 0
    },
    "TOGAF": {
      "findings": 0,
      "gaps": 0,
      "p0": 0,
      "p1": 0,
      "p2": 0,
      "packages": 39,
      "rules": 9,
      "rules_clean": 9,
      "rules_with_gaps": 0,
      "suppressed": 0
    }
  },
  "snapshot": "docs/design/data",
  "summary": {
    "by_kind": {
      "CODE": 1,
      "RECORD": 45
    },
    "by_severity": {
      "P0": 2,
      "P1": 1,
      "P2": 43
    },
    "by_standard": {
      "MSP": 4,
      "PMP": 1,
      "SPEC": 2,
      "TOGAF": 39
    },
    "by_status": {
      "open": 46
    },
    "duplicates": 0,
    "open": 46,
    "packages": 46,
    "resolved": 227,
    "subjects": 46,
    "suppressed": 0
  }
};
