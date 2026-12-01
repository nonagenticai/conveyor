window.CONVEYOR_REWORK = {
  "generated_at": "2026-11-30T16:06:23.579829+00:00",
  "git_sha": "b84e4ea26f912b54d248a6f66836c2c329924b0a",
  "packages": [
    {
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-msp-benefit-transition-b8:PLATFORM",
      "apply_to": "PLATFORM",
      "artefact": "benefit-transition",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "",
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
          "evidence": "",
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
      "apply_to": "PLATFORM",
      "artefact": "project-registers",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "",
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
          "evidence": "",
          "met": false,
          "scenario": "dependency_untyped:programme.1"
        },
        {
          "evidence": "",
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
          "item": "Every edge carries blocks|needs|supersedes|informs, not an untyped declaration",
          "met": false
        },
        {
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check seed_live_drift:GEMBA-WALK",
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
          "evidence": "",
          "met": false,
          "scenario": "seed_live_drift:GEMBA-WALK.1"
        },
        {
          "evidence": "",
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
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check seed_live_drift:GEMBA-WALK",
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
          "item": "The seeded project facts equal the live rows, or the drift is recorded and approved",
          "met": false
        },
        {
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check v1-s03-2:S03",
      "apply_to": "PLATFORM",
      "artefact": "S03 domain and schema",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "",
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
      "acceptance_command": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac:PLATFORM",
      "apply_to": "PLATFORM",
      "artefact": "architecture-governance-log",
      "baseline": null,
      "definition_of_done": [
        {
          "evidence": "",
          "met": false,
          "scenario": "std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac:PLATFORM.1"
        }
      ],
      "definition_of_ready": [
        {
          "criterion": "Independent",
          "evidence": "no declared dependency",
          "met": true
        },
        {
          "criterion": "Negotiable",
          "evidence": "the rule std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac fixes the outcome; the remedy is settled at delivery",
          "met": true
        },
        {
          "criterion": "Valuable",
          "evidence": "closes a P2 gap for PLATFORM",
          "met": true
        },
        {
          "criterion": "Estimable",
          "evidence": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --findings [redacted-path] --findings docs/evidence/standards-findings.json --deep-review [redacted-path] --deep-review [redacted-path] --deep-review [redacted-path] --rework-check std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac:PLATFORM",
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
          "item": "std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac: evidence the missing section(s) Waivers of Architecture Governance Log — Architecture capability — conveyor buildout from architecture.json#/waivers, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "met": false
        }
      ],
      "evidence": [
        {
          "evidence": [
            {
              "artefact": "std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac",
              "section": "Waivers",
              "snapshot": [
                [
                  "architecture.json",
                  "/waivers",
                  0
                ],
                [
                  "architecture.json",
                  "/waivers",
                  0
                ]
              ],
              "source": "artefact"
            }
          ],
          "rule": "std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac",
          "source": "audit"
        }
      ],
      "feature": "Feature: TOGAF artefact partial: architecture-governance-log\n\n  @verify=std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac:PLATFORM.1\n  Scenario: std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac: evidence the missing section(s) Waivers of Architecture Governance Log — Architecture capability — conveyor buildout from architecture.json#/waivers, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n    Given the package std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac:PLATFORM covering PLATFORM (1 subject)\n    When the remedy for std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac is applied\n    When the conformance audit runs again\n    Then std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac: evidence the missing section(s) Waivers of Architecture Governance Log — Architecture capability — conveyor buildout from architecture.json#/waivers, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.\n",
      "key": "std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac:PLATFORM",
      "kind": "RECORD",
      "owner_project": "PLATFORM",
      "rule": "std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac",
      "scenarios": [
        {
          "given": [
            "the package std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac:PLATFORM covering PLATFORM (1 subject)"
          ],
          "key": "std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac:PLATFORM.1",
          "name": "std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac: evidence the missing section(s) Waivers of Architecture Governance Log — Architecture capability — conveyor buildout from architecture.json#/waivers, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact.",
          "then": [
            "std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac: evidence the missing section(s) Waivers of Architecture Governance Log — Architecture capability — conveyor buildout from architecture.json#/waivers, or retire the category with an owner's decision; `python3 scripts/generate-standards.py --check --snapshot docs/design/data` must then report no finding for this artefact."
          ],
          "when": [
            "the remedy for std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac is applied",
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
        "action": "remedy std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac for PLATFORM",
        "benefit": "the next conformance audit reports no std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac gap for PLATFORM, so a P2 finding closes against evidence",
        "persona": "PLATFORM"
      },
      "subject_count": 1,
      "subjects": [
        {
          "detail": "The architecture-governance-log artefact for Architecture capability — conveyor buildout is partial; missing required sections: Waivers.",
          "disposition": "rework",
          "evidence": [
            {
              "evidence": [
                {
                  "artefact": "std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac",
                  "section": "Waivers",
                  "snapshot": [
                    [
                      "architecture.json",
                      "/waivers",
                      0
                    ],
                    [
                      "architecture.json",
                      "/waivers",
                      0
                    ]
                  ],
                  "source": "artefact"
                }
              ],
              "rule": "std-togaf-architecture-governance-log-01a1d039-0d24-7d16-ae52-4841e96ccfac",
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
      "title": "TOGAF artefact partial: architecture-governance-log"
    }
  ],
  "schema": "conveyor-rework/v1",
  "scorecard": {
    "MSP": {
      "findings": 0,
      "gaps": 0,
      "p0": 0,
      "p1": 0,
      "p2": 0,
      "packages": 2,
      "rules": 13,
      "rules_clean": 13,
      "rules_with_gaps": 0,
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
      "gaps": 2,
      "p0": 0,
      "p1": 0,
      "p2": 2,
      "packages": 3,
      "rules": 8,
      "rules_clean": 6,
      "rules_with_gaps": 2,
      "suppressed": 0
    },
    "TOGAF": {
      "findings": 0,
      "gaps": 0,
      "p0": 0,
      "p1": 0,
      "p2": 0,
      "packages": 1,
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
      "RECORD": 6
    },
    "by_severity": {
      "P1": 1,
      "P2": 6
    },
    "by_standard": {
      "MSP": 2,
      "PMP": 1,
      "SPEC": 3,
      "TOGAF": 1
    },
    "by_status": {
      "open": 7
    },
    "duplicates": 0,
    "open": 7,
    "packages": 7,
    "resolved": 227,
    "subjects": 7,
    "suppressed": 0
  }
};
