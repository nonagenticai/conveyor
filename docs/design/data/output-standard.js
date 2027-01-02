window.CONVEYOR_OUTPUT_STANDARD = {
  "version": 7,
  "scope": {
    "through_tranche": 8,
    "note": "Tranches 0-8 are due, including the next two as forward evidence; 9-13 are scheduled and produce no finding."
  },
  "standards": {
    "note": "The editions and concepts the output standard is measured against (D79). An `implemented` concept resolves to a migration table or a registered action; an `excluded` concept names why. Checked by scripts/check-output-standard.py and crates/actions/tests/framework_targets.rs.",
    "editions": {
      "SAFe": "6.0",
      "TOGAF": "10",
      "MSP": "5th edition",
      "PMP": "PMBOK Guide 7th edition",
      "SPEC": "V2",
      "Delivery": "03-DELIVERY"
    },
    "concepts": [
      {
        "key": "portfolio",
        "standard": "SAFe",
        "level": "portfolio",
        "status": "implemented",
        "implementation": {
          "table": "portfolio"
        }
      },
      {
        "key": "programme",
        "standard": "SAFe",
        "level": "programme",
        "status": "implemented",
        "implementation": {
          "table": "programme"
        }
      },
      {
        "key": "project",
        "standard": "SAFe",
        "level": "project",
        "status": "implemented",
        "implementation": {
          "table": "project"
        }
      },
      {
        "key": "story",
        "standard": "SAFe",
        "level": "work_package",
        "status": "implemented",
        "implementation": {
          "table": "card"
        }
      },
      {
        "key": "cadence",
        "standard": "SAFe",
        "level": "programme",
        "status": "implemented",
        "implementation": {
          "table": "programme_cadence"
        }
      },
      {
        "key": "tranche",
        "standard": "SAFe",
        "level": "art",
        "status": "implemented",
        "implementation": {
          "table": "programme_tranche"
        }
      },
      {
        "key": "business_capability",
        "standard": "SAFe",
        "level": "portfolio",
        "status": "implemented",
        "implementation": {
          "table": "capability"
        }
      },
      {
        "key": "epic",
        "standard": "SAFe",
        "level": "portfolio",
        "status": "implemented",
        "implementation": {
          "table": "epic"
        }
      },
      {
        "key": "feature",
        "standard": "SAFe",
        "level": "art",
        "status": "implemented",
        "implementation": {
          "table": "feature"
        }
      },
      {
        "key": "system_demo_credit",
        "standard": "SAFe",
        "level": "programme",
        "status": "implemented",
        "implementation": {
          "table": "programme_demo_credit"
        }
      },
      {
        "key": "approval_gate",
        "standard": "MSP",
        "level": "programme",
        "status": "implemented",
        "implementation": {
          "table": "approval"
        }
      },
      {
        "key": "traceability",
        "standard": "Delivery",
        "level": "work_package",
        "status": "implemented",
        "implementation": {
          "table": "trace_link"
        }
      },
      {
        "key": "solution_train",
        "standard": "SAFe",
        "level": "large_solution",
        "status": "excluded",
        "reason": "The Large Solution level is excluded: conveyor runs a single value stream, so no solution train is modelled."
      },
      {
        "key": "solution_intent",
        "standard": "SAFe",
        "level": "large_solution",
        "status": "excluded",
        "reason": "A solution-intent row belongs to the Large Solution level; a programme-level statement of intent remains an optional governed asset, not a claimed SAFe row."
      },
      {
        "key": "supplier_coordination",
        "standard": "SAFe",
        "level": "large_solution",
        "status": "excluded",
        "reason": "No supplier or solution-train chain is modelled; the programme supplies its own delivery."
      },
      {
        "key": "value_stream",
        "standard": "SAFe",
        "level": "portfolio",
        "status": "implemented",
        "implementation": {
          "table": "value_stream"
        }
      },
      {
        "key": "team",
        "standard": "SAFe",
        "level": "team",
        "status": "implemented",
        "implementation": {
          "table": "team"
        }
      },
      {
        "key": "strategic_theme",
        "standard": "SAFe",
        "level": "portfolio",
        "status": "implemented",
        "implementation": {
          "table": "strategic_theme"
        }
      },
      {
        "key": "value_stream_budget",
        "standard": "SAFe",
        "level": "portfolio",
        "status": "implemented",
        "implementation": {
          "table": "value_stream_budget"
        }
      },
      {
        "key": "pi_objective",
        "standard": "SAFe",
        "level": "art",
        "status": "implemented",
        "implementation": {
          "table": "pi_objective"
        }
      },
      {
        "key": "pi_risk",
        "standard": "SAFe",
        "level": "art",
        "status": "implemented",
        "implementation": {
          "table": "pi_risk"
        }
      },
      {
        "key": "pi_confidence_vote",
        "standard": "SAFe",
        "level": "art",
        "status": "implemented",
        "implementation": {
          "table": "pi_confidence_vote"
        }
      },
      {
        "key": "nonfunctional_requirement",
        "standard": "SAFe",
        "level": "programme",
        "status": "implemented",
        "implementation": {
          "table": "nonfunctional_requirement"
        }
      },
      {
        "key": "architectural_runway",
        "standard": "SAFe",
        "level": "art",
        "status": "implemented",
        "implementation": {
          "actions": [
            "features.create",
            "trace_links.create"
          ]
        }
      }
    ]
  },
  "categories": [
    "project-brief",
    "inception-analysis",
    "architecture-design",
    "decision",
    "evidence",
    "closure-review",
    "vision",
    "blueprint",
    "business-case",
    "programme-plan",
    "governance",
    "reuse-map",
    "brief-template",
    "architecture-analysis",
    "spec",
    "benefit-profile",
    "benefits-map",
    "benefits-registry",
    "benefit-evaluation",
    "projects-dossier",
    "tranche-plan",
    "tranche-review",
    "benefits-strategy",
    "realization-plan",
    "stakeholder-profiles",
    "architecture-principles",
    "adm-profile",
    "artifact-standard",
    "architecture-artifact",
    "architecture-artifact-instance",
    "statement-of-architecture-work",
    "compliance-review",
    "waiver",
    "maturity-assessment",
    "skills-assessment",
    "programme-brief",
    "mandate",
    "refined-vision",
    "programme-baselines",
    "programme-strategies",
    "programme-risk-register",
    "benefit-transition",
    "programme-report",
    "requirements-catalog",
    "architecture-capability",
    "architecture-governance-log",
    "adr-register",
    "delivery-contract",
    "statement-of-intent",
    "request-for-architecture-work",
    "safe-portfolio",
    "safe-art",
    "safe-cadence",
    "project-wbs",
    "project-baseline",
    "project-registers",
    "change-control",
    "phase-preliminary",
    "phase-a",
    "phase-b",
    "phase-c",
    "phase-d",
    "candidate-solutions",
    "project-context-diagram",
    "benefits-diagram",
    "gap-analysis",
    "phase-e",
    "phase-f",
    "phase-g",
    "phase-h",
    "pi-plan",
    "pi-objectives",
    "system-demo",
    "inspect-adapt",
    "epic",
    "user-stories",
    "acceptance-criteria",
    "definition-of-ready",
    "definition-of-done",
    "work-package-spec",
    "project-dossier",
    "tranche-summary",
    "information-plan",
    "communications-plan",
    "quality-plan",
    "resource-plan",
    "business-model-canvas",
    "target-operating-model",
    "go-to-market",
    "three-horizon-planning",
    "enterprise-continuum",
    "swot-balanced-scorecard",
    "strategic-workshop-sequence"
  ],
  "aliases": {
    "brief": "project-brief",
    "analysis": "inception-analysis",
    "architecture": "architecture-design"
  },
  "classes": [
    {
      "name": "archived",
      "when": {
        "measured_status": "archived"
      },
      "now": [
        "project-brief"
      ],
      "closure": []
    },
    {
      "name": "p0",
      "when": {
        "key": "P0"
      },
      "now": [
        "vision",
        "blueprint",
        "business-case",
        "programme-plan",
        "governance",
        "reuse-map",
        "brief-template",
        "architecture-analysis",
        "benefit-profile",
        "benefits-map",
        "projects-dossier",
        "tranche-plan",
        "tranche-review",
        "benefits-strategy",
        "realization-plan",
        "stakeholder-profiles",
        "architecture-principles",
        "adm-profile",
        "artifact-standard",
        "maturity-assessment",
        "skills-assessment",
        "project-brief",
        "inception-analysis",
        "architecture-design",
        "architecture-artifact",
        "statement-of-architecture-work",
        "delivery-contract",
        "compliance-review",
        "project-wbs",
        "project-baseline",
        "project-registers",
        "change-control",
        "user-stories",
        "acceptance-criteria",
        "definition-of-ready",
        "definition-of-done"
      ],
      "closure": [
        "evidence",
        "closure-review"
      ]
    },
    {
      "name": "spec",
      "when": {
        "key": "SPEC-V2"
      },
      "now": [
        "spec",
        "project-brief",
        "inception-analysis",
        "architecture-analysis",
        "architecture-design",
        "architecture-artifact",
        "statement-of-architecture-work",
        "delivery-contract",
        "compliance-review",
        "project-wbs",
        "project-baseline",
        "project-registers",
        "change-control",
        "user-stories",
        "acceptance-criteria",
        "definition-of-ready",
        "definition-of-done"
      ],
      "closure": [
        "evidence",
        "closure-review"
      ]
    },
    {
      "name": "t9",
      "when": {
        "key": "T9"
      },
      "now": [
        "project-brief",
        "inception-analysis",
        "architecture-design",
        "architecture-principles",
        "adm-profile",
        "artifact-standard",
        "architecture-artifact",
        "statement-of-architecture-work",
        "compliance-review",
        "waiver",
        "maturity-assessment",
        "skills-assessment",
        "architecture-analysis",
        "delivery-contract",
        "project-wbs",
        "project-baseline",
        "project-registers",
        "change-control",
        "user-stories",
        "acceptance-criteria",
        "definition-of-ready",
        "definition-of-done"
      ],
      "closure": [
        "evidence",
        "closure-review"
      ]
    },
    {
      "name": "v2-proposed",
      "when": {
        "track": "v2",
        "measured_status": "proposed"
      },
      "now": [
        "project-brief",
        "inception-analysis",
        "architecture-design",
        "architecture-analysis",
        "architecture-artifact",
        "statement-of-architecture-work",
        "delivery-contract",
        "compliance-review",
        "project-wbs",
        "project-baseline",
        "project-registers",
        "change-control",
        "user-stories",
        "acceptance-criteria",
        "definition-of-ready",
        "definition-of-done"
      ],
      "closure": [
        "evidence",
        "closure-review"
      ]
    },
    {
      "name": "v2-built",
      "when": {
        "track": "v2"
      },
      "now": [
        "project-brief",
        "evidence",
        "inception-analysis",
        "architecture-analysis",
        "architecture-design",
        "architecture-artifact",
        "statement-of-architecture-work",
        "delivery-contract",
        "compliance-review",
        "project-wbs",
        "project-baseline",
        "project-registers",
        "change-control",
        "user-stories",
        "acceptance-criteria",
        "definition-of-ready",
        "definition-of-done"
      ],
      "closure": [
        "closure-review"
      ]
    },
    {
      "name": "v1-active",
      "when": {
        "track": "v1",
        "measured_status": "partial"
      },
      "now": [
        "project-brief",
        "evidence",
        "inception-analysis",
        "architecture-analysis",
        "architecture-design",
        "architecture-artifact",
        "statement-of-architecture-work",
        "delivery-contract",
        "compliance-review",
        "project-wbs",
        "project-baseline",
        "project-registers",
        "change-control",
        "user-stories",
        "acceptance-criteria",
        "definition-of-ready",
        "definition-of-done"
      ],
      "closure": [
        "closure-review"
      ]
    },
    {
      "name": "v1-built",
      "when": {
        "track": "v1"
      },
      "now": [
        "project-brief",
        "evidence",
        "inception-analysis",
        "architecture-analysis",
        "architecture-design",
        "architecture-artifact",
        "statement-of-architecture-work",
        "delivery-contract",
        "compliance-review",
        "project-wbs",
        "project-baseline",
        "project-registers",
        "change-control",
        "user-stories",
        "acceptance-criteria",
        "definition-of-ready",
        "definition-of-done"
      ],
      "closure": [
        "closure-review"
      ]
    },
    {
      "name": "programme",
      "when": {
        "track": "programme"
      },
      "now": [
        "project-brief",
        "evidence",
        "inception-analysis",
        "architecture-analysis",
        "architecture-design",
        "architecture-artifact",
        "statement-of-architecture-work",
        "delivery-contract",
        "compliance-review",
        "project-wbs",
        "project-baseline",
        "project-registers",
        "change-control",
        "user-stories",
        "acceptance-criteria",
        "definition-of-ready",
        "definition-of-done"
      ],
      "closure": [
        "closure-review"
      ]
    },
    {
      "name": "merqi-definition",
      "when": {
        "key": "M0"
      },
      "now": [
        "blueprint",
        "projects-dossier",
        "programme-plan",
        "tranche-plan",
        "tranche-review",
        "governance",
        "reuse-map",
        "brief-template",
        "stakeholder-profiles",
        "benefits-strategy",
        "realization-plan",
        "benefit-profile",
        "benefits-map",
        "project-brief",
        "inception-analysis"
      ],
      "closure": [
        "evidence",
        "closure-review"
      ]
    },
    {
      "name": "merqi-proposed",
      "when": {
        "track": "merqi",
        "measured_status": "proposed"
      },
      "now": [
        "project-brief",
        "inception-analysis",
        "architecture-design",
        "architecture-analysis",
        "architecture-artifact",
        "statement-of-architecture-work",
        "delivery-contract",
        "compliance-review",
        "project-wbs",
        "project-baseline",
        "project-registers",
        "change-control",
        "user-stories",
        "acceptance-criteria",
        "definition-of-ready",
        "definition-of-done"
      ],
      "closure": [
        "evidence",
        "closure-review"
      ]
    },
    {
      "name": "merqi-built",
      "when": {
        "track": "merqi"
      },
      "now": [
        "project-brief",
        "evidence",
        "inception-analysis",
        "architecture-analysis",
        "architecture-design",
        "architecture-artifact",
        "statement-of-architecture-work",
        "delivery-contract",
        "compliance-review",
        "project-wbs",
        "project-baseline",
        "project-registers",
        "change-control",
        "user-stories",
        "acceptance-criteria",
        "definition-of-ready",
        "definition-of-done"
      ],
      "closure": [
        "closure-review"
      ]
    }
  ],
  "templates": {
    "project-brief": {
      "required": [
        "Outcome",
        "Boundary",
        "Reuse sources",
        "Inception units",
        "Dependencies",
        "Acceptance",
        "Capabilities",
        "Plan"
      ],
      "optional": [
        "Risks",
        "Links"
      ],
      "skeleton": "# Project brief\n\nOne page: what this project changes, what it reuses, and how it is accepted.\n\n## Outcome\n\nOne sentence: what is true after this project that is not true now.\n\n## Boundary\n\nWhat is out of scope, and which existing surfaces this project must not fork.\n\n## Reuse sources\n\nExisting paths, estate services or upstream crates to analyse first; one line each.\n\n## Inception units\n\nThe analysis and architecture claims this project starts with.\n\n## Dependencies\n\nTyped: blocked-by, acceptance-blocked-by, blocks, related.\n\n## Acceptance\n\nA BDD scenario per part, each with its `Verify:` command.\n\n## Capabilities\n\nThe organisation positions or capabilities that own the outcome.\n\n## Plan\n\nThe slice plan path or the spec section this project is held to.\n\n## Risks\n\nWhat could stop the project, and the first check for each.\n\n## Links\n\nIssues, plans and evidence.\n",
      "standard": "PMP",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.4",
      "document_category": "project-brief",
      "sources": {
        "Outcome": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-brief",
              "scope": "subject"
            }
          }
        ],
        "Boundary": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-brief",
              "scope": "subject"
            }
          }
        ],
        "Reuse sources": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-brief",
              "scope": "subject"
            }
          }
        ],
        "Inception units": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-brief",
              "scope": "subject"
            }
          }
        ],
        "Dependencies": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-brief",
              "scope": "subject"
            }
          }
        ],
        "Acceptance": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-brief",
              "scope": "subject"
            }
          }
        ],
        "Capabilities": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-brief",
              "scope": "subject"
            }
          }
        ],
        "Plan": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-brief",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category project-brief",
      "document_authored": true
    },
    "inception-analysis": {
      "required": [
        "Current state",
        "Reuse sources",
        "Build vs reuse",
        "Risks"
      ],
      "optional": [
        "Open questions",
        "Links"
      ],
      "skeleton": "# Inception analysis\n\nCurrent state and reuse for this project's capability: what already exists, what is refused, and what is claimed.\n\n## Current state\n\nThe code that exists today, citing `path:symbol` inside the repository; outside the repository name the capability, never a private host.\n\n## Reuse sources\n\nReuse inside the repository, in the wider estate, and upstream, each with the analysis question.\n\n## Build vs reuse\n\nThe decision per candidate, the boundary, and the licence or contract constraint.\n\n## Risks\n\nWhat breaks if this is built the obvious way, and the check that would reveal it.\n\n## Open questions\n\nQuestions the architecture must answer.\n\n## Links\n\nBrief, issues, coverage rows.\n",
      "standard": "PMP",
      "level": "project",
      "subject_kind": "project",
      "mandatory": false,
      "spec": "§8.4",
      "document_category": "inception-analysis",
      "sources": {
        "Current state": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "inception-analysis",
              "scope": "subject"
            }
          }
        ],
        "Reuse sources": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "inception-analysis",
              "scope": "subject"
            }
          }
        ],
        "Build vs reuse": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "inception-analysis",
              "scope": "subject"
            }
          }
        ],
        "Risks": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "inception-analysis",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category inception-analysis",
      "document_authored": true
    },
    "architecture-design": {
      "required": [
        "Context and boundary",
        "Aggregates, tables and actions",
        "Decisions",
        "Acceptance",
        "Architecture artefacts"
      ],
      "optional": [
        "Migration and rollout",
        "Links"
      ],
      "skeleton": "# Architecture design\n\nThis project's design to the architecture artefact standard: the to-be it adds to the blueprint.\n\n## Context and boundary\n\nWhat this design owns, what it must not duplicate, and the blueprint it fits.\n\n## Aggregates, tables and actions\n\nThe rows, invariants, actions and events; names must match the registry.\n\n## Decisions\n\nEach decision with its alternative and consequence, linked to its decision record.\n\n## Acceptance\n\nThe scenarios that prove the design, each with its `Verify:` command.\n\n## Architecture artefacts\n\nThe typed artefacts (catalogue, matrix or diagram) this phase and plateau require, with owner, reviewer and review date.\n\n## Migration and rollout\n\nOrder of deployment and the rollback.\n\n## Links\n\nContracts, brief, plan.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "project",
      "mandatory": false,
      "spec": "§8.1",
      "document_category": "architecture-design",
      "sources": {
        "Context and boundary": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-design",
              "scope": "subject"
            }
          }
        ],
        "Aggregates, tables and actions": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-design",
              "scope": "subject"
            }
          }
        ],
        "Decisions": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-design",
              "scope": "subject"
            }
          }
        ],
        "Acceptance": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-design",
              "scope": "subject"
            }
          }
        ],
        "Architecture artefacts": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-design",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category architecture-design",
      "document_authored": true
    },
    "decision": {
      "required": [
        "Context",
        "Decision",
        "Consequences",
        "Evidence"
      ],
      "optional": [
        "Alternatives",
        "Links"
      ],
      "skeleton": "# Decision record\n\nOne decision, its context and its consequences, so the programme can be read without the conversation that made it.\n\n## Context\n\nThe situation, the constraints and what forced a choice.\n\n## Decision\n\nWhat was decided, in the active voice.\n\n## Consequences\n\nWhat becomes true, what becomes impossible, and what must be revisited.\n\n## Evidence\n\nThe measurement, spec section or artefact that supports the decision.\n\n## Alternatives\n\nThe options considered and why they lost.\n\n## Links\n\nThe artefacts and issues this decision governs.\n",
      "standard": "SPEC",
      "level": "work_package",
      "subject_kind": "card",
      "mandatory": true,
      "spec": "§10.4",
      "document_category": "decision",
      "sources": {
        "Context": [
          {
            "kind": "computed",
            "name": "card_decisions"
          }
        ],
        "Decision": [
          {
            "kind": "computed",
            "name": "card_decisions"
          }
        ],
        "Consequences": [
          {
            "kind": "computed",
            "name": "card_decisions"
          }
        ],
        "Evidence": [
          {
            "kind": "computed",
            "name": "card_decisions"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category decision",
      "document_authored": true
    },
    "evidence": {
      "required": [
        "Claim",
        "Evidence",
        "Verification",
        "Links",
        "Gap"
      ],
      "optional": [],
      "skeleton": "# Evidence\n\nWhat was claimed, what was measured, and what remains a gap.\n\n## Claim\n\nThe claim in one sentence.\n\n## Evidence\n\nThe measured result, with the command or path that produced it.\n\n## Verification\n\nHow an independent reader can repeat the check.\n\n## Links\n\nThe published page, contract, issue or artefact.\n\n## Gap\n\nWhat is not evidenced; `none` only when the claim is fully covered.\n",
      "standard": "Delivery",
      "level": "work_package",
      "subject_kind": "card",
      "mandatory": true,
      "spec": "§8.5",
      "document_category": "evidence",
      "sources": {
        "Claim": [
          {
            "kind": "computed",
            "name": "evidence_runs"
          }
        ],
        "Evidence": [
          {
            "kind": "computed",
            "name": "evidence_runs"
          }
        ],
        "Verification": [
          {
            "kind": "computed",
            "name": "evidence_runs"
          }
        ],
        "Links": [
          {
            "kind": "computed",
            "name": "evidence_runs"
          }
        ],
        "Gap": [
          {
            "kind": "computed",
            "name": "evidence_gap"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category evidence",
      "document_authored": true
    },
    "closure-review": {
      "required": [
        "Outcome vs acceptance",
        "Evidence",
        "Open items",
        "Decision"
      ],
      "optional": [],
      "skeleton": "# Closure review\n\nWhether a project delivered its acceptance, on its evidence, and the decision that follows.\n\n## Outcome vs acceptance\n\nEach acceptance criterion, its evidence, and pass or fail.\n\n## Evidence\n\nThe measured artefacts: checks, pages, runs.\n\n## Open items\n\nWhat remains, with an owner and a next step; `none` when nothing does.\n\n## Decision\n\nClose, hold or return, and the reason.\n",
      "standard": "PMP",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.4",
      "document_category": "closure-review",
      "sources": {
        "Outcome vs acceptance": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "closure-review",
              "scope": "subject"
            }
          }
        ],
        "Evidence": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "closure-review",
              "scope": "subject"
            }
          }
        ],
        "Open items": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "closure-review",
              "scope": "subject"
            }
          }
        ],
        "Decision": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "closure-review",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category closure-review",
      "document_authored": true
    },
    "vision": {
      "required": [
        "Purpose",
        "Outcomes",
        "Boundary",
        "Who it serves"
      ],
      "optional": [
        "Mandate",
        "Links"
      ],
      "skeleton": "# Vision and mandate\n\nWhy the programme exists, what it changes, and who it serves.\n\n## Purpose\n\nThe reason the programme exists, in one paragraph.\n\n## Outcomes\n\nThe outcomes the programme is judged on, not the capabilities it delivers.\n\n## Boundary\n\nWhat is in scope, what is explicitly out, and the licensing frame.\n\n## Who it serves\n\nThe stakeholders, their interest and the value each receives.\n\n## Mandate\n\nThe authority and its limits.\n\n## Links\n\nBlueprint, business case, programme plan.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "vision",
      "sources": {
        "Purpose": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "vision",
              "scope": "programme"
            }
          }
        ],
        "Outcomes": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "vision",
              "scope": "programme"
            }
          }
        ],
        "Boundary": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "vision",
              "scope": "programme"
            }
          }
        ],
        "Who it serves": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "vision",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category vision",
      "document_authored": true
    },
    "blueprint": {
      "required": [
        "Aggregates and services",
        "Action registry and data model",
        "Deployment estate",
        "The to-be the projects deliver",
        "Organisation and skills",
        "Current, intermediate and target states"
      ],
      "optional": [
        "Decisions",
        "Links"
      ],
      "skeleton": "# Blueprint\n\nThe target architecture and operating model the projects are held to.\n\n## Aggregates and services\n\nThe bounded contexts, their data ownership and the service boundaries.\n\n## Action registry and data model\n\nThe actions, tables, invariants and events that form the contract.\n\n## Deployment estate\n\nWhere each service runs and what it depends on.\n\n## The to-be the projects deliver\n\nEach project's contribution to this blueprint, and the gap it closes.\n\n## Organisation and skills\n\nThe organisation, roles and skills the target state requires.\n\n## Current, intermediate and target states\n\nThe current, intermediate and target states and what separates them.\n\n## Decisions\n\nThe architecture decisions this blueprint rests on.\n\n## Links\n\nArtefacts, contracts, coverage.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "blueprint",
      "sources": {
        "Aggregates and services": [
          {
            "kind": "rows",
            "file": "config.json",
            "pointer": "/capabilities"
          }
        ],
        "Action registry and data model": [
          {
            "kind": "computed",
            "name": "action_registry"
          }
        ],
        "Deployment estate": [
          {
            "kind": "rows",
            "file": "programme.json",
            "pointer": "/projects",
            "match": {
              "programme_id": "$programme_id"
            }
          },
          {
            "kind": "rows",
            "file": "organisation.json",
            "pointer": "/jobs"
          }
        ],
        "The to-be the projects deliver": [
          {
            "kind": "rows",
            "file": "programme.json",
            "pointer": "/projects",
            "match": {
              "programme_id": "$programme_id"
            }
          }
        ],
        "Organisation and skills": [
          {
            "kind": "rows",
            "file": "organisation.json",
            "pointer": "/jobs"
          },
          {
            "kind": "rows",
            "file": "organisation.json",
            "pointer": "/departments"
          }
        ],
        "Current, intermediate and target states": [
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/governed_assets",
            "match": {
              "kind": "adr",
              "key": "blueprint_states"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category blueprint"
    },
    "business-case": {
      "required": [
        "Why now",
        "Benefit map",
        "Cost and risk posture",
        "Licensing frame",
        "Options, including doing nothing",
        "Investment appraisal and cash flow",
        "Capabilities the benefits depend on"
      ],
      "optional": [
        "Decision",
        "Options"
      ],
      "skeleton": "# Business case\n\nWhy now, what it buys, what it costs and the risk posture.\n\n## Why now\n\nThe problem, the cost of doing nothing, and the trigger for action.\n\n## Benefit map\n\nEach benefit, its mechanism and its measure; a benefit with no measure is a wish.\n\n## Cost and risk posture\n\nThe engineering cost, the recurring cost, and the exposure accepted.\n\n## Licensing frame\n\nThe public, opt-in and tenant boundary of the investment.\n\n## Options, including doing nothing\n\nThe options considered including doing nothing.\n\n## Investment appraisal and cash flow\n\nThe appraisal, the cash flow and the basis of both.\n\n## Capabilities the benefits depend on\n\nThe capabilities and business changes the benefits require, and who delivers them.\n\n## Decision\n\nThe investment decision and its authority.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "business-case",
      "sources": {
        "Why now": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "kind": "issue"
            }
          },
          {
            "kind": "rows",
            "file": "programme.json",
            "pointer": "/programme"
          }
        ],
        "Benefit map": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_links"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles"
          }
        ],
        "Cost and risk posture": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "kind": "risk"
            }
          }
        ],
        "Licensing frame": [
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/governed_assets",
            "match": {
              "kind": "adr",
              "key": "licensing_frame"
            }
          }
        ],
        "Options, including doing nothing": [
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/governed_assets",
            "match": {
              "kind": "adr",
              "key": "options_appraisal"
            }
          }
        ],
        "Investment appraisal and cash flow": [
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/governed_assets",
            "match": {
              "kind": "adr",
              "key": "programme_appraisal"
            }
          }
        ],
        "Capabilities the benefits depend on": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_links"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category business-case"
    },
    "programme-plan": {
      "required": [
        "Tranches",
        "Projects and sequencing",
        "Gates",
        "First three months"
      ],
      "optional": [
        "Baseline",
        "Links"
      ],
      "skeleton": "# Programme plan\n\nThe projects, their sequence and the gates between them.\n\n## Tranches\n\nEach tranche, its theme and its review point.\n\n## Projects and sequencing\n\nEvery project, its tranche, its dependencies and its deliverable.\n\n## Gates\n\nThe gate that lets each tranche start and what closes it.\n\n## First three months\n\nThe first units, their order and the evidence each must produce.\n\n## Baseline\n\nThe plan this one is measured against.\n\n## Links\n\nThe seed and the coverage instrument.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "programme-plan",
      "sources": {
        "Tranches": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranches"
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "programme-plan",
              "scope": "programme"
            }
          }
        ],
        "Projects and sequencing": [
          {
            "kind": "rows",
            "file": "programme.json",
            "pointer": "/projects",
            "match": {
              "programme_id": "$programme_id"
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/project_dependencies"
          }
        ],
        "Gates": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranche_reviews"
          },
          {
            "kind": "rows",
            "file": "work.json",
            "pointer": "/approvals"
          }
        ],
        "First three months": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranches",
            "match": {
              "number": 0
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranches",
            "match": {
              "number": 1
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category programme-plan"
    },
    "governance": {
      "required": [
        "Roles",
        "Decision ladder",
        "Assurance",
        "The unit protocol"
      ],
      "optional": [
        "Board",
        "Links"
      ],
      "skeleton": "# Governance and organisation\n\nThe roles, the decision rights and the assurance that make the programme accountable.\n\n## Roles\n\nThe positions, who holds each, and their decision limits.\n\n## Decision ladder\n\nThe rule, the automated layer, the generation and the human decision that closes it.\n\n## Assurance\n\nWho reviews what, on which evidence, and how refusal is recorded.\n\n## The unit protocol\n\nHow a unit is claimed, built, verified and merged.\n\n## Board\n\nThe architecture and programme boards, their charter and their limits.\n\n## Links\n\nThe organisation seed and the authority rows.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "governance",
      "sources": {
        "Roles": [
          {
            "kind": "rows",
            "file": "organisation.json",
            "pointer": "/jobs"
          },
          {
            "kind": "rows",
            "file": "organisation.json",
            "pointer": "/bindings"
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "governance",
              "scope": "programme"
            }
          }
        ],
        "Decision ladder": [
          {
            "kind": "rows",
            "file": "work.json",
            "pointer": "/approvals",
            "match": {
              "status": "approved"
            }
          }
        ],
        "Assurance": [
          {
            "kind": "rows",
            "file": "work.json",
            "pointer": "/approvals"
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/compliance_reviews"
          }
        ],
        "The unit protocol": [
          {
            "kind": "rows",
            "file": "work.json",
            "pointer": "/card_types"
          },
          {
            "kind": "rows",
            "file": "work.json",
            "pointer": "/lists"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category governance"
    },
    "reuse-map": {
      "required": [
        "Reuse candidates",
        "Boundary",
        "Licence and contract constraints"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Reuse map\n\nWhat exists that can be reused, what it costs to reuse, and where the boundary is.\n\n## Reuse candidates\n\nOne row per candidate: source, what to reuse, boundary, licence or contract constraint.\n\n## Boundary\n\nWhat must not be reused, and the reason.\n\n## Licence and contract constraints\n\nThe terms that decide whether reuse is allowed.\n\n## Links\n\nThe repository, estate services, upstream crates.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": false,
      "spec": "§8.1",
      "document_category": "reuse-map",
      "sources": {
        "Reuse candidates": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "reuse-map",
              "scope": "programme"
            }
          }
        ],
        "Boundary": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "reuse-map",
              "scope": "programme"
            }
          }
        ],
        "Licence and contract constraints": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "reuse-map",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category reuse-map",
      "document_authored": true
    },
    "brief-template": {
      "required": [
        "Mandatory fields",
        "Inception units",
        "Plan"
      ],
      "optional": [],
      "skeleton": "# Brief template\n\nThe mandatory shape of a delivery brief, so every project is described the same way.\n\n## Mandatory fields\n\nOutcome, boundary, reuse sources, inception units, dependencies, acceptance, capabilities, plan.\n\n## Inception units\n\nThe analysis and architecture pair every project starts with.\n\n## Plan\n\nWhere the project's plan lives and how it is kept current.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": false,
      "spec": "§8.3",
      "document_category": "brief-template",
      "sources": {
        "Mandatory fields": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "brief-template",
              "scope": "programme"
            }
          }
        ],
        "Inception units": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "brief-template",
              "scope": "programme"
            }
          }
        ],
        "Plan": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "brief-template",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category brief-template",
      "document_authored": true
    },
    "architecture-analysis": {
      "required": [
        "Current state",
        "Options considered",
        "Risks",
        "Dependency map"
      ],
      "optional": [
        "Decisions",
        "Artefacts"
      ],
      "skeleton": "# Architecture and analysis pack\n\nThe current state, the options, the risks and the dependency map the blueprint rests on.\n\n## Current state\n\nWhat exists today, measured and cited.\n\n## Options considered\n\nThe build, reuse and buy options, with their trade-offs.\n\n## Risks\n\nThe risks that shape the architecture, with the check for each.\n\n## Dependency map\n\nThe project dependencies and the order they force.\n\n## Decisions\n\nThe decisions this pack records.\n\n## Artefacts\n\nThe typed artefacts that support it.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "project",
      "mandatory": false,
      "spec": "§8.1",
      "document_category": "architecture-analysis",
      "sources": {
        "Current state": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-analysis",
              "scope": "subject"
            }
          }
        ],
        "Options considered": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-analysis",
              "scope": "subject"
            }
          }
        ],
        "Risks": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-analysis",
              "scope": "subject"
            }
          }
        ],
        "Dependency map": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-analysis",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category architecture-analysis",
      "document_authored": true
    },
    "spec": {
      "required": [
        "Context",
        "Requirements",
        "Design",
        "Acceptance"
      ],
      "optional": [],
      "skeleton": "# Specification\n\nA binding specification: what must be true, not how it is built.\n\n## Context\n\nThe problem and the boundary of this specification.\n\n## Requirements\n\nEach requirement is testable; name the condition, constraint or delta.\n\n## Design\n\nThe chosen design and the decisions that constrain it.\n\n## Acceptance\n\nThe scenarios that prove the requirements, each with its `Verify:` command.\n",
      "standard": "SPEC",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": false,
      "spec": "§5",
      "document_category": "spec",
      "sources": {
        "Context": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "spec",
              "scope": "programme"
            }
          }
        ],
        "Requirements": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "spec",
              "scope": "programme"
            }
          }
        ],
        "Design": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "spec",
              "scope": "programme"
            }
          }
        ],
        "Acceptance": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "spec",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category spec",
      "document_authored": true
    },
    "benefit-profile": {
      "required": [
        "Identification and purpose",
        "Performance",
        "Cost",
        "Conditions",
        "Uncertainty and dependencies",
        "Responsibility and attribution"
      ],
      "optional": [],
      "skeleton": "# Benefit profile\n\nOne benefit, measured, owned and attributed. A profile missing a baseline, target, method or owner is refused.\n\n## Identification and purpose\n\nReference, description, category, objectives and the observable outcome.\n\n## Performance\n\nAffected KPIs, the baseline (or the literal `not measured`), the target, the measurement method, the financial value where expressible.\n\n## Cost\n\nThe cost of realizing the benefit, including the business change it needs.\n\n## Conditions\n\nCapabilities required, outcomes that must already exist, and the operating-practice change.\n\n## Uncertainty and dependencies\n\nRelated risks and issues, and dependencies outside the programme.\n\n## Responsibility and attribution\n\nWho realizes it, the BCM owner, and the operational area the improvement is attributed to.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "benefit",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "benefit-profile",
      "sources": {
        "Identification and purpose": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles",
            "match": {
              "id": "$subject_id"
            }
          }
        ],
        "Performance": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles",
            "match": {
              "id": "$subject_id"
            }
          }
        ],
        "Cost": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles",
            "match": {
              "id": "$subject_id"
            }
          }
        ],
        "Conditions": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles",
            "match": {
              "id": "$subject_id"
            }
          }
        ],
        "Uncertainty and dependencies": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles",
            "match": {
              "id": "$subject_id"
            }
          }
        ],
        "Responsibility and attribution": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles",
            "match": {
              "id": "$subject_id"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category benefit-profile"
    },
    "benefits-map": {
      "required": [
        "Benefit paths",
        "Dependencies",
        "Benefits at risk"
      ],
      "optional": [],
      "skeleton": "# Benefits map\n\nEvery path from a project output to a strategic objective, and the benefits put at risk when a project slips.\n\n## Benefit paths\n\nEach path: output → capability → operational outcome → benefit or disbenefit → strategic objective.\n\n## Dependencies\n\nThe dependencies between benefits and on project outputs.\n\n## Benefits at risk\n\nWhich benefits a slipping project or capability puts at risk, and the early warning.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "benefits-map",
      "sources": {
        "Benefit paths": [
          {
            "kind": "computed",
            "name": "benefit_map"
          }
        ],
        "Dependencies": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_links"
          }
        ],
        "Benefits at risk": [
          {
            "kind": "computed",
            "name": "benefit_map"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category benefits-map"
    },
    "benefits-registry": {
      "required": [
        "Benefit profiles",
        "Map",
        "Ownership"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Benefits Registry\n\nThe programme's benefits, indexed to their profiles and linked through the benefits map. A benefit with no profile is a wish, not a benefit.\n\n## Benefit profiles\n\nEvery benefit profile, with its reference, measurable improvement and owner.\n\n## Map\n\nThe output, capability, operational outcome and strategic objective each benefit links through.\n\n## Ownership\n\nThe benefit owner, the operational area the improvement is attributed to, and who realizes it.\n\n## Links\n\nThe projects and tranches the benefits depend on.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "benefits-registry",
      "sources": {
        "Benefit profiles": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles"
          }
        ],
        "Map": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_links"
          }
        ],
        "Ownership": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category benefits-registry"
    },
    "benefit-evaluation": {
      "required": [
        "Baseline and target",
        "Measurement method",
        "Actuals and variance",
        "Decision"
      ],
      "optional": [],
      "skeleton": "# Benefit Evaluation\n\nOne benefit measured against its profile: the baseline and target, the method, the actual performance and the decision the comparison supports.\n\n## Baseline and target\n\nThe baseline measured before the transition and the target the profile names; a placeholder baseline cannot claim an improvement.\n\n## Measurement method\n\nThe instrument and cadence that produce the measurement.\n\n## Actuals and variance\n\nThe post-transition measurement, the delta against the baseline, and the variance against the target.\n\n## Decision\n\nContinue, correct or stop, with the evidence and the owner of the next measurement.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "benefit",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "benefit-evaluation",
      "sources": {
        "Baseline and target": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles",
            "match": {
              "reference": "$subject_key"
            }
          }
        ],
        "Measurement method": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles",
            "match": {
              "reference": "$subject_key"
            }
          }
        ],
        "Actuals and variance": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_transitions",
            "match": {
              "benefit_id": "$subject_id"
            }
          }
        ],
        "Decision": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_transitions",
            "match": {
              "benefit_id": "$subject_id"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category benefit-evaluation"
    },
    "projects-dossier": {
      "required": [
        "Projects",
        "Tranches and dependencies",
        "Resources and budget",
        "Delivery risks"
      ],
      "optional": [],
      "skeleton": "# Projects dossier\n\nEvery project, its outputs, resources, dependencies and contribution to the blueprint.\n\n## Projects\n\nOne row per project: key, output, tranche, status and plan.\n\n## Tranches and dependencies\n\nThe tranche each project sits in and its typed dependencies.\n\n## Resources and budget\n\nThe resource assumption and the budget posture; an unknown is stated as unknown.\n\n## Delivery risks\n\nThe risks affecting delivery and the first check for each.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "projects-dossier",
      "sources": {
        "Projects": [
          {
            "kind": "rows",
            "file": "programme.json",
            "pointer": "/projects",
            "match": {
              "programme_id": "$programme_id"
            }
          }
        ],
        "Tranches and dependencies": [
          {
            "kind": "rows",
            "file": "programme.json",
            "pointer": "/projects",
            "match": {
              "programme_id": "$programme_id"
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/project_dependencies"
          }
        ],
        "Resources and budget": [
          {
            "kind": "computed",
            "name": "programme_summary"
          }
        ],
        "Delivery risks": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "kind": "risk"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category projects-dossier"
    },
    "tranche-plan": {
      "required": [
        "Tranches",
        "Entry and exit criteria",
        "Review dates",
        "Sequencing"
      ],
      "optional": [],
      "skeleton": "# Tranche plan\n\nThe tranche sequence, its criteria and its review dates. It adopts the programme seed; it never invents a parallel list.\n\n## Tranches\n\nNumber, theme and the projects each contains.\n\n## Entry and exit criteria\n\nWhat must be true to start and to close each tranche.\n\n## Review dates\n\nThe end-of-tranche review date and the evidence it will judge.\n\n## Sequencing\n\nWhy this order, and which dependency forces it.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "tranche-plan",
      "sources": {
        "Tranches": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranches",
            "match": {
              "programme_id": "$programme_id"
            }
          }
        ],
        "Entry and exit criteria": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranches",
            "match": {
              "programme_id": "$programme_id"
            }
          }
        ],
        "Review dates": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranches",
            "match": {
              "programme_id": "$programme_id"
            }
          }
        ],
        "Sequencing": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranches",
            "match": {
              "programme_id": "$programme_id"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category tranche-plan"
    },
    "tranche-review": {
      "required": [
        "Evidence",
        "Benefit status",
        "Risk and issue register",
        "Decision"
      ],
      "optional": [],
      "skeleton": "# Tranche review\n\nThe end-of-tranche approval: continue, pause or stop, on evidence. A review with no evidence is refused.\n\n## Evidence\n\nThe baselines, the benefit status and the risk and issue register the review judged.\n\n## Benefit status\n\nEach benefit against its profile: measured, on track, at risk or unmeasured.\n\n## Risk and issue register\n\nThe open risks and issues, with owners.\n\n## Decision\n\nContinue, pause or stop, with the reason and the conditions.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "tranche",
      "scope": "tranche",
      "due_states": [
        "closed"
      ],
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "tranche-review",
      "sources": {
        "Evidence": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranche_reviews",
            "match": {
              "tranche_id": "$subject_id"
            }
          }
        ],
        "Benefit status": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles"
          }
        ],
        "Risk and issue register": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "kind": "risk"
            }
          }
        ],
        "Decision": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranche_reviews",
            "match": {
              "tranche_id": "$subject_id"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category tranche-review"
    },
    "benefits-strategy": {
      "required": [
        "Measurement methods",
        "Review cycle",
        "Roles and assessment",
        "Realization process"
      ],
      "optional": [],
      "skeleton": "# Benefits management strategy\n\nHow benefits are measured, reviewed and judged, and who owns each step.\n\n## Measurement methods\n\nThe method and source for each KPI; a method that does not exist yet is named as a gap.\n\n## Review cycle\n\nWhen benefits are reviewed, at which gate, and against which baseline.\n\n## Roles and assessment\n\nThe BCM, the SRO and the assessor for each review.\n\n## Realization process\n\nBaseline, monitor, transition, readiness, enact, measure, retire and keep measuring.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "benefits-strategy",
      "sources": {
        "Measurement methods": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "benefits-strategy",
              "scope": "programme"
            }
          }
        ],
        "Review cycle": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "benefits-strategy",
              "scope": "programme"
            }
          }
        ],
        "Roles and assessment": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "benefits-strategy",
              "scope": "programme"
            }
          }
        ],
        "Realization process": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "benefits-strategy",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category benefits-strategy",
      "document_authored": true
    },
    "realization-plan": {
      "required": [
        "Transition",
        "Embedding",
        "Post-closure measurement",
        "Ownership"
      ],
      "optional": [],
      "skeleton": "# Benefits realization plan\n\nThe transition, the embedding, and who keeps measuring after the programme closes.\n\n## Transition\n\nEach benefit's transition entry, its readiness check and its handover.\n\n## Embedding\n\nThe operating-practice changes and the activities that embed them.\n\n## Post-closure measurement\n\nWho measures after closure, with which method and which cadence.\n\n## Ownership\n\nThe benefit owner, the operational owner and the date each takes over.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "realization-plan",
      "sources": {
        "Transition": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "realization-plan",
              "scope": "programme"
            }
          }
        ],
        "Embedding": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "realization-plan",
              "scope": "programme"
            }
          }
        ],
        "Post-closure measurement": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "realization-plan",
              "scope": "programme"
            }
          }
        ],
        "Ownership": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "realization-plan",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category realization-plan",
      "document_authored": true
    },
    "stakeholder-profiles": {
      "required": [
        "Stakeholders",
        "Concerns and sensitivities",
        "Influence and interest",
        "Support and engagement",
        "Benefits and disbenefits"
      ],
      "optional": [],
      "skeleton": "# Stakeholder profiles\n\nWho the programme serves, what they care about, and how each group is engaged.\n\n## Stakeholders\n\nEach group or position with its role in the programme.\n\n## Concerns and sensitivities\n\nWhat each group cares about and what would lose its support.\n\n## Influence and interest\n\nImportance, influence, interest and exposure, each rated.\n\n## Support and engagement\n\nSupport level and trend, the engagement target, and the engagement action.\n\n## Benefits and disbenefits\n\nThe benefits and disbenefits distributed to each group.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "stakeholder-profiles",
      "sources": {
        "Stakeholders": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/stakeholder_profiles"
          }
        ],
        "Concerns and sensitivities": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/stakeholder_profiles"
          }
        ],
        "Influence and interest": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/stakeholder_profiles"
          }
        ],
        "Support and engagement": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/stakeholder_profiles"
          }
        ],
        "Benefits and disbenefits": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/stakeholder_profiles"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category stakeholder-profiles"
    },
    "architecture-principles": {
      "required": [
        "Principles",
        "Approval",
        "Application"
      ],
      "optional": [],
      "skeleton": "# Architecture principles\n\nThe principles the Architecture Board applies, each with its rationale and implications.\n\n## Principles\n\nEach principle: statement, rationale and implications; a principle without implications is a slogan.\n\n## Approval\n\nThe board, the date and the decision that adopted the catalogue.\n\n## Application\n\nHow a deviation is detected, and the waiver or decision that handles it.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "capability",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "architecture-principles",
      "sources": {
        "Principles": [
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Approval": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-principles",
              "scope": "programme"
            }
          }
        ],
        "Application": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-principles",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category architecture-principles",
      "document_authored": true
    },
    "adm-profile": {
      "required": [
        "Phases",
        "Artefacts by phase and plateau",
        "Contracts",
        "Adoption"
      ],
      "optional": [],
      "skeleton": "# Tailored ADM profile\n\nWhich ADM phases run, which artefacts each phase and plateau requires, and which contract closes it.\n\n## Phases\n\nThe phases that run for this organisation and the order they run in.\n\n## Artefacts by phase and plateau\n\nThe mandatory artefacts per phase and per plateau: project start, high-level design and solution design.\n\n## Contracts\n\nThe contract kind that closes each phase and who approves it.\n\n## Adoption\n\nThe board decision that adopted this profile and the review date.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "capability",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "adm-profile",
      "sources": {
        "Phases": [
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Artefacts by phase and plateau": [
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Contracts": [
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Adoption": [
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category adm-profile"
    },
    "artifact-standard": {
      "required": [
        "Common metadata",
        "Catalogues",
        "Matrices",
        "Diagrams",
        "Links",
        "Repository"
      ],
      "optional": [],
      "skeleton": "# Artefact standard\n\nThe typed artefact standard the programme adopts: metadata, the three types, the plateaus and the links.\n\n## Common metadata\n\nTitle, status, version, author and date, reviewer and review date, related initiative, rationale and the document or contract it sits under.\n\n## Catalogues\n\nThe unique identifier, item name and description of use or structure.\n\n## Matrices\n\nThe two axes and the relationship the matrix records.\n\n## Diagrams\n\nThe building block or metamodel and the viewpoint.\n\n## Links\n\nDerivation, realization, reuse and dependency edges between artefacts.\n\n## Repository\n\nWhere artefacts live and how the standard is adopted and versioned.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "capability",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "artifact-standard",
      "sources": {
        "Common metadata": [
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Catalogues": [
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Matrices": [
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Diagrams": [
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Links": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/links"
          }
        ],
        "Repository": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/artifacts"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category artifact-standard"
    },
    "architecture-artifact": {
      "required": [
        "Metadata",
        "Entries",
        "Links",
        "Document"
      ],
      "optional": [],
      "skeleton": "# Architecture artefact\n\nOne typed artefact: a catalogue, a matrix or a diagram, with its metadata, entries and links.\n\n## Metadata\n\nType, title, version, owner, reviewer and review date, phase, plateau and the related project.\n\n## Entries\n\nThe rows: the item and its description, the two axes and their value, or the element and its viewpoint.\n\n## Links\n\nWhat this artefact derives from, realizes, reuses or depends on.\n\n## Document\n\nThe published document or contract this artefact sits under.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "architecture-artifact",
      "sources": {
        "Metadata": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/artifacts",
            "match": {
              "project_id": "$subject_id"
            }
          }
        ],
        "Entries": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/artifacts",
            "match": {
              "project_id": "$subject_id"
            }
          }
        ],
        "Links": [
          {
            "kind": "computed",
            "name": "project_artifact_links"
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/links"
          }
        ],
        "Document": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact-instance",
              "scope": "subject"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category architecture-artifact",
      "document_authored": true
    },
    "architecture-artifact-instance": {
      "required": [
        "Metadata",
        "Entries",
        "Links",
        "Document"
      ],
      "optional": [],
      "skeleton": "# Architecture artefact\n\nOne typed TOGAF artefact — a catalog, a matrix or a diagram — as its own record, with the metadata that identifies it, the entries that make it queryable, the links that place it in the repository, and the document or contract it sits under. The catalogue's `architecture-artifact` page is the project's index; this page is the artefact itself.\n\n## Metadata\n\nThe artefact's type, title, version, status, phase, plateau and related change initiative. A reviewer can tell what it is and whether it has been approved without opening the document.\n\n## Entries\n\nThe catalogue items (one axis) or matrix cells (two axes) the artefact carries. A catalog is queryable and a matrix is joinable because these are rows, not a picture.\n\n## Links\n\nWhat this artefact derives from, realizes, reuses or depends on. These edges are the architecture repository's trace; an artefact with no link is an orphan.\n\n## Document\n\nThe published document or contract the artefact sits under. A typed artefact without a document is metadata about something a reader cannot inspect.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "artifact",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "architecture-artifact-instance",
      "sources": {
        "Metadata": [
          {
            "kind": "computed",
            "name": "artifact_metadata"
          }
        ],
        "Entries": [
          {
            "kind": "computed",
            "name": "artifact_entries"
          }
        ],
        "Links": [
          {
            "kind": "computed",
            "name": "artifact_links"
          }
        ],
        "Document": [
          {
            "kind": "computed",
            "name": "artifact_document"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category architecture-artifact-instance"
    },
    "statement-of-architecture-work": {
      "required": [
        "Assignment",
        "Scope",
        "Responsibilities",
        "Acceptance criteria",
        "Contract"
      ],
      "optional": [],
      "skeleton": "# Statement of Architecture Work\n\nThe Phase A contract: the assignment, its scope and the criteria by which the architecture is accepted.\n\n## Assignment\n\nWhat the architecture work is asked to deliver and for whom.\n\n## Scope\n\nThe boundaries, the artefacts expected and the phase set.\n\n## Responsibilities\n\nWho does the work and who accepts it.\n\n## Acceptance criteria\n\nThe conditions the architecture must meet to close Phase A.\n\n## Contract\n\nThe contract record, its version and its approval.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "statement-of-architecture-work",
      "sources": {
        "Assignment": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "statement_of_architecture_work",
              "phase_code": "a",
              "project_id": "$subject_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "statement_of_architecture_work",
              "phase_code": "a"
            }
          }
        ],
        "Scope": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "statement_of_architecture_work",
              "phase_code": "a",
              "project_id": "$subject_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "statement_of_architecture_work",
              "phase_code": "a"
            }
          }
        ],
        "Responsibilities": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "statement_of_architecture_work",
              "phase_code": "a",
              "project_id": "$subject_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "statement_of_architecture_work",
              "phase_code": "a"
            }
          }
        ],
        "Acceptance criteria": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "statement_of_architecture_work",
              "phase_code": "a",
              "project_id": "$subject_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "statement_of_architecture_work",
              "phase_code": "a"
            }
          }
        ],
        "Contract": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "statement_of_architecture_work",
              "phase_code": "a",
              "project_id": "$subject_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "statement_of_architecture_work",
              "phase_code": "a"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category statement-of-architecture-work"
    },
    "compliance-review": {
      "required": [
        "Relationship",
        "Findings",
        "Waivers",
        "Decision"
      ],
      "optional": [],
      "skeleton": "# Compliance review\n\nThe Phase G review of one delivery against its governing architecture contract.\n\n## Relationship\n\nExactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.\n\n## Findings\n\nThe evidence for each finding, against the contract.\n\n## Waivers\n\nEach accepted deviation with its owner, reason, cost, risk and reassessment date.\n\n## Decision\n\nThe outcome and the conditions that attach to it.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "compliance-review",
      "sources": {
        "Relationship": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/compliance_reviews",
            "optional": true,
            "match": {
              "project_id": "$subject_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/compliance_reviews",
            "match": {
              "project_id": "$subject_id"
            }
          }
        ],
        "Findings": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/compliance_reviews",
            "optional": true,
            "match": {
              "project_id": "$subject_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/compliance_reviews",
            "match": {
              "project_id": "$subject_id"
            }
          }
        ],
        "Waivers": [
          {
            "kind": "computed",
            "name": "waiver_status"
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/waivers",
            "match": {
              "project_id": "$subject_id"
            }
          },
          {
            "kind": "absence",
            "fallback": true,
            "record": "No waiver is recorded for this project: its compliance position is carried by the findings and the decision, and a waiver would be the programme's forbidden disposition (ADR 0012)."
          }
        ],
        "Decision": [
          {
            "kind": "computed",
            "name": "governing_review"
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/compliance_reviews",
            "match": {
              "project_id": "$subject_id"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category compliance-review"
    },
    "waiver": {
      "required": [
        "Deviation",
        "Accepting owner",
        "Reason and impact",
        "Reassessment"
      ],
      "optional": [],
      "skeleton": "# Architecture waiver\n\nAn accepted deviation from the architecture contract, with an owner and a date to revisit it.\n\n## Deviation\n\nWhat deviates from which contract clause.\n\n## Accepting owner\n\nThe asset owner who accepts the deviation and the scope of their authority.\n\n## Reason and impact\n\nWhy the deviation is needed, the additional cost and the risk.\n\n## Reassessment\n\nThe reassessment date and the condition that ends the waiver.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "project",
      "mandatory": false,
      "spec": "§8.1",
      "sources": {
        "Deviation": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "waiver",
              "scope": "subject"
            }
          }
        ],
        "Accepting owner": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "waiver",
              "scope": "subject"
            }
          }
        ],
        "Reason and impact": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "waiver",
              "scope": "subject"
            }
          }
        ],
        "Reassessment": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "waiver",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category waiver",
      "document_category": "waiver",
      "document_authored": true
    },
    "maturity-assessment": {
      "required": [
        "Dimensions",
        "Scores",
        "Baseline",
        "Milestones"
      ],
      "optional": [],
      "skeleton": "# Architecture maturity assessment\n\nThe nine-dimension maturity baseline, scored 0–5 with evidence and a development plan.\n\n## Dimensions\n\nArchitecture process, architecture development, business linkage, senior-management involvement, operating-unit participation, architecture communication, IT security, architecture governance, and IT investment and acquisition strategy.\n\n## Scores\n\nEach dimension's score from 0 (none) to 5 (measured), with the evidence for the rating.\n\n## Baseline\n\nThe dated baseline the next assessment is compared with.\n\n## Milestones\n\nThe development milestones a tranche review can hold the capability to.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "capability",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "maturity-assessment",
      "sources": {
        "Dimensions": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/maturity"
          }
        ],
        "Scores": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/maturity"
          }
        ],
        "Baseline": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/maturity"
          }
        ],
        "Milestones": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/maturity"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category maturity-assessment"
    },
    "skills-assessment": {
      "required": [
        "Categories",
        "Proficiency by role",
        "Baseline",
        "Development milestones"
      ],
      "optional": [],
      "skeleton": "# Architecture skills assessment\n\nThe seven-category skills baseline per role, with proficiency and development milestones.\n\n## Categories\n\nGeneral; business skills and methods; architecture skills; programme and project management; general IT knowledge; technical IT skills; legal environment.\n\n## Proficiency by role\n\nEach role's proficiency per category, with the evidence.\n\n## Baseline\n\nThe dated baseline and its scope.\n\n## Development milestones\n\nThe development plan and the milestones a review can measure.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "capability",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "skills-assessment",
      "sources": {
        "Categories": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/skills"
          }
        ],
        "Proficiency by role": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/skills"
          }
        ],
        "Baseline": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/skills"
          }
        ],
        "Development milestones": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/skills"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category skills-assessment"
    },
    "programme-brief": {
      "required": [
        "Vision and outcomes",
        "Benefit categories",
        "Cost, timescale and effort",
        "Risks and support",
        "Delivery options",
        "Candidate projects and timing"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Programme Brief\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Vision and outcomes\n\nThe record the section derives from, or an explicit absence.\n\n## Benefit categories\n\nThe record the section derives from, or an explicit absence.\n\n## Cost, timescale and effort\n\nThe record the section derives from, or an explicit absence.\n\n## Risks and support\n\nThe record the section derives from, or an explicit absence.\n\n## Delivery options\n\nThe record the section derives from, or an explicit absence.\n\n## Candidate projects and timing\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "programme-brief",
      "sources": {
        "Candidate projects and timing": [
          {
            "kind": "rows",
            "file": "programme.json",
            "pointer": "/projects",
            "match": {
              "programme_id": "$programme_id"
            }
          }
        ],
        "Vision and outcomes": [
          {
            "kind": "rows",
            "file": "programme.json",
            "pointer": "/programme"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles"
          }
        ],
        "Benefit categories": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles"
          }
        ],
        "Cost, timescale and effort": [
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/governed_assets",
            "match": {
              "kind": "adr",
              "key": "programme_appraisal"
            }
          }
        ],
        "Risks and support": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "kind": "risk"
            }
          }
        ],
        "Delivery options": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranches"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category programme-brief"
    },
    "mandate": {
      "required": [
        "Strategic fit",
        "Drivers",
        "Deliverables and boundaries",
        "Success and constraints"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Mandate\n\nThe programme's authority to proceed: strategic fit, drivers, deliverables and boundaries, and the success and constraints the sponsoring group authorised.\n\n## Strategic fit\n\nHow the programme serves the organisation's strategy and the current position it starts from.\n\n## Drivers\n\nThe internal and external drivers that make the programme necessary now.\n\n## Deliverables and boundaries\n\nWhat the programme delivers, what it explicitly excludes, and the delivery and assurance approach.\n\n## Success and constraints\n\nThe success criteria, the constraints the programme accepts, and the assumptions it depends on.\n\n## Links\n\nThe governing assets and decisions the mandate authorises.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "mandate",
      "sources": {
        "Strategic fit": [
          {
            "kind": "rows",
            "file": "programme.json",
            "pointer": "/programme"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles",
            "match": {
              "status": "active"
            }
          },
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/governed_assets",
            "match": {
              "kind": "mandate"
            }
          }
        ],
        "Drivers": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "kind": [
                "risk",
                "issue"
              ]
            }
          },
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/governed_assets",
            "match": {
              "kind": "mandate"
            }
          }
        ],
        "Deliverables and boundaries": [
          {
            "kind": "rows",
            "file": "programme.json",
            "pointer": "/projects",
            "match": {
              "programme_id": "$programme_id"
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranches"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/programme_baselines",
            "match": {
              "kind": "boundary"
            }
          },
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/governed_assets",
            "match": {
              "kind": "mandate"
            }
          }
        ],
        "Success and constraints": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles",
            "match": {
              "status": "active"
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/programme_baselines",
            "match": {
              "kind": "boundary"
            }
          },
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/governed_assets",
            "match": {
              "kind": "mandate"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category mandate"
    },
    "refined-vision": {
      "required": [
        "Refined vision",
        "Changes from the mandate"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Refined Vision\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Refined vision\n\nThe record the section derives from, or an explicit absence.\n\n## Changes from the mandate\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "refined-vision",
      "sources": {
        "Refined vision": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranche_reviews"
          }
        ],
        "Changes from the mandate": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "kind": "change"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category refined-vision"
    },
    "programme-baselines": {
      "required": [
        "Management baseline",
        "Governance baseline",
        "Boundary baseline"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Programme Baselines\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Management baseline\n\nThe record the section derives from, or an explicit absence.\n\n## Governance baseline\n\nThe record the section derives from, or an explicit absence.\n\n## Boundary baseline\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "programme-baselines",
      "sources": {
        "Management baseline": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/programme_baselines",
            "match": {
              "kind": "management"
            }
          }
        ],
        "Governance baseline": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/programme_baselines",
            "match": {
              "kind": "governance"
            }
          }
        ],
        "Boundary baseline": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/programme_baselines",
            "match": {
              "kind": "boundary"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category programme-baselines"
    },
    "programme-strategies": {
      "required": [
        "Information strategy",
        "Risk strategy",
        "Issue strategy",
        "Monitoring strategy",
        "Communications strategy",
        "Quality strategy",
        "Resource strategy"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Programme Strategies\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Information strategy\n\nThe record the section derives from, or an explicit absence.\n\n## Risk strategy\n\nThe record the section derives from, or an explicit absence.\n\n## Issue strategy\n\nThe record the section derives from, or an explicit absence.\n\n## Monitoring strategy\n\nThe record the section derives from, or an explicit absence.\n\n## Communications strategy\n\nThe record the section derives from, or an explicit absence.\n\n## Quality strategy\n\nThe record the section derives from, or an explicit absence.\n\n## Resource strategy\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "programme-strategies",
      "sources": {
        "Information strategy": [
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/documents"
          }
        ],
        "Risk strategy": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "kind": "risk"
            }
          }
        ],
        "Issue strategy": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "kind": "issue"
            }
          }
        ],
        "Monitoring strategy": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/cadences"
          }
        ],
        "Communications strategy": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/stakeholder_profiles"
          }
        ],
        "Quality strategy": [
          {
            "kind": "rows",
            "file": "work.json",
            "pointer": "/approvals",
            "match": {
              "status": "approved"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/compliance_reviews"
          }
        ],
        "Resource strategy": [
          {
            "kind": "rows",
            "file": "programme.json",
            "pointer": "/projects",
            "match": {
              "programme_id": "$programme_id"
            }
          },
          {
            "kind": "rows",
            "file": "measure.json",
            "pointer": "/inference/by_project"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category programme-strategies"
    },
    "programme-risk-register": {
      "required": [
        "Register",
        "Owners and review dates"
      ],
      "optional": [
        "Categories",
        "Escalations",
        "Links"
      ],
      "skeleton": "# Programme Risk Register\n\nThe programme's risks, categorized and owned, with the dates they are reviewed and the escalations they forced.\n\n## Register\n\nEvery open and closed risk, with its impact, probability, status and mitigation.\n\n## Categories\n\nThe categories the risks are grouped by, and the category each risk belongs to.\n\n## Owners and review dates\n\nWho owns each risk and the date it is next reviewed; a risk with no owner or review date is refused.\n\n## Escalations\n\nThe risks escalated to the programme board, the sponsoring group or the SRO, with the decision each escalation seeks.\n\n## Links\n\nThe artefacts and issues the register informs.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "programme-risk-register",
      "sources": {
        "Register": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "kind": "risk"
            }
          }
        ],
        "Categories": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "kind": "risk"
            }
          }
        ],
        "Owners and review dates": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "kind": "risk"
            }
          }
        ],
        "Escalations": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "kind": "risk"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category programme-risk-register"
    },
    "benefit-transition": {
      "required": [
        "Baseline measurement",
        "Readiness",
        "Transition",
        "Post-transition measurement",
        "Legacy retirement"
      ],
      "optional": [
        "Owner after programme closure"
      ],
      "skeleton": "# Benefit Transition\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Baseline measurement\n\nThe record the section derives from, or an explicit absence.\n\n## Readiness\n\nThe record the section derives from, or an explicit absence.\n\n## Transition\n\nThe record the section derives from, or an explicit absence.\n\n## Post-transition measurement\n\nThe record the section derives from, or an explicit absence.\n\n## Legacy retirement\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "benefit",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "benefit-transition",
      "sources": {
        "Baseline measurement": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_transitions",
            "match": {
              "benefit_id": "$subject_id"
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_transitions",
            "match": {
              "benefit_profile_id": "$subject_id"
            }
          }
        ],
        "Readiness": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_transitions",
            "match": {
              "benefit_id": "$subject_id"
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_transitions",
            "match": {
              "benefit_profile_id": "$subject_id"
            }
          }
        ],
        "Transition": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_transitions",
            "match": {
              "benefit_id": "$subject_id"
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_transitions",
            "match": {
              "benefit_profile_id": "$subject_id"
            }
          }
        ],
        "Post-transition measurement": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_transitions",
            "match": {
              "benefit_id": "$subject_id"
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_transitions",
            "match": {
              "benefit_profile_id": "$subject_id"
            }
          }
        ],
        "Legacy retirement": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_transitions",
            "match": {
              "benefit_id": "$subject_id"
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_transitions",
            "match": {
              "benefit_profile_id": "$subject_id"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category benefit-transition"
    },
    "programme-report": {
      "required": [
        "Status",
        "Tranche decisions",
        "Benefits",
        "Cost"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Programme Report\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Status\n\nThe record the section derives from, or an explicit absence.\n\n## Tranche decisions\n\nThe record the section derives from, or an explicit absence.\n\n## Benefits\n\nThe record the section derives from, or an explicit absence.\n\n## Cost\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": false,
      "spec": "§8.3",
      "sources": {
        "Status": [
          {
            "kind": "computed",
            "name": "programme_summary"
          }
        ],
        "Tranche decisions": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranche_reviews"
          }
        ],
        "Benefits": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/benefit_profiles"
          }
        ],
        "Cost": [
          {
            "kind": "computed",
            "name": "programme_summary"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category programme-report"
    },
    "requirements-catalog": {
      "required": [
        "Requirements",
        "Types",
        "Trace links"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Requirements Catalog\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Requirements\n\nThe record the section derives from, or an explicit absence.\n\n## Types\n\nThe record the section derives from, or an explicit absence.\n\n## Trace links\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "requirements-catalog",
      "sources": {
        "Requirements": [
          {
            "kind": "computed",
            "name": "requirements_catalog"
          }
        ],
        "Types": [
          {
            "kind": "computed",
            "name": "requirements_catalog"
          }
        ],
        "Trace links": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/links",
            "match": {
              "kind": [
                "derivation",
                "realization"
              ]
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/links"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category requirements-catalog"
    },
    "architecture-capability": {
      "required": [
        "Principles",
        "Tailored ADM",
        "Artefact standard",
        "Architecture Board",
        "Governance and contracts",
        "Maturity and skills"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Architecture capability\n\nThe Preliminary phase is a capability before it is a project: the principles, the tailored ADM, the artefact standard, the Architecture Board, the governance and contracts, and the maturity and skills baseline. Each is a row, and each is approved by the body that owns it.\n\n## Principles\n\nThe architecture principles catalogue, each with its statement, rationale and implications. The Board approves the catalogue; a principle without a rationale or its implications is not a principle.\n\n## Tailored ADM\n\nThe adopted `adm_profile`: which phases this organisation runs, which artefacts are mandatory per phase and plateau, and which contract closes each phase. A profile that cannot be adopted is a draft, not the capability.\n\n## Artefact standard\n\nThe `artifact_type` catalogue the repository is seeded from: each type's phase, plateau and mandatory flag. The standard is adopted once and grows with the assessed maturity.\n\n## Architecture Board\n\nThe `governance_body` of kind architecture board: membership, charter, commissioning authority and decision limits. A draft board cannot govern.\n\n## Governance and contracts\n\nThe architecture contracts (Statement of Architecture Work, delivery contract, statement of intent, Request for Architecture Work) and the waivers that accept a deviation for a period. A waiver names its accepting owner and reassessment date.\n\n## Maturity and skills\n\nThe nine-dimension maturity assessment (0–5) and the seven-category skills assessment, each a dated row with evidence. The development plan is a set of milestones a tranche review can hold the capability to.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "capability",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "architecture-capability",
      "sources": {
        "Principles": [
          {
            "kind": "computed",
            "name": "architecture_principles"
          },
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Tailored ADM": [
          {
            "kind": "computed",
            "name": "architecture_profile"
          },
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Artefact standard": [
          {
            "kind": "computed",
            "name": "artifact_standard"
          },
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Architecture Board": [
          {
            "kind": "computed",
            "name": "architecture_board"
          },
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Governance and contracts": [
          {
            "kind": "computed",
            "name": "architecture_governance"
          },
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Maturity and skills": [
          {
            "kind": "computed",
            "name": "architecture_maturity_skills"
          },
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category architecture-capability"
    },
    "architecture-governance-log": {
      "required": [
        "Decisions",
        "Reviews",
        "Waivers"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Architecture Governance Log\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Decisions\n\nThe record the section derives from, or an explicit absence.\n\n## Reviews\n\nThe record the section derives from, or an explicit absence.\n\n## Waivers\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "capability",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "architecture-governance-log",
      "sources": {
        "Decisions": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/board",
            "optional": true
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-governance-log",
              "scope": "programme"
            }
          }
        ],
        "Reviews": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/compliance_reviews",
            "optional": true
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/compliance_reviews",
            "optional": true
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-governance-log",
              "scope": "programme"
            }
          }
        ],
        "Waivers": [
          {
            "kind": "computed",
            "name": "waiver_status"
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-governance-log",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category architecture-governance-log",
      "document_authored": true
    },
    "adr-register": {
      "required": [
        "Register",
        "Status and supersession",
        "Decisions"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# ADR Register\n\nThe architecture decisions of record, their status, and the decision each supersedes or is superseded by. An ADR without a status is refused.\n\n## Register\n\nEvery architecture decision record, with its reference, title, date and governing project.\n\n## Status and supersession\n\nEach ADR's status and the ADR it supersedes or is superseded by; a superseded ADR names its replacement.\n\n## Decisions\n\nThe decision statement each ADR records, with its rationale and consequences.\n\n## Links\n\nThe artefacts, contracts and issues each decision governs.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "adr-register",
      "sources": {
        "Register": [
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/governed_assets",
            "match": {
              "kind": "adr"
            }
          }
        ],
        "Status and supersession": [
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/governed_assets",
            "match": {
              "kind": "adr"
            }
          }
        ],
        "Decisions": [
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/governed_assets",
            "match": {
              "kind": "adr"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category adr-register"
    },
    "delivery-contract": {
      "required": [
        "Commitments",
        "Compliance method",
        "Approval"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Delivery Contract\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Commitments\n\nThe record the section derives from, or an explicit absence.\n\n## Compliance method\n\nThe record the section derives from, or an explicit absence.\n\n## Approval\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "delivery-contract",
      "sources": {
        "Commitments": [
          {
            "kind": "computed",
            "name": "contract_field",
            "field": "commitments"
          },
          {
            "kind": "absence",
            "fallback": true,
            "record": "the contract's commitment list: a commitments field on the delivery contract body"
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "delivery_contract",
              "project_id": "$subject_id"
            }
          }
        ],
        "Compliance method": [
          {
            "kind": "computed",
            "name": "contract_field",
            "field": "compliance"
          },
          {
            "kind": "absence",
            "fallback": true,
            "record": "the contract's compliance method: a compliance field on the delivery contract body"
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "delivery_contract",
              "project_id": "$subject_id"
            }
          }
        ],
        "Approval": [
          {
            "kind": "computed",
            "name": "contract_approval"
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "delivery_contract",
              "project_id": "$subject_id"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category delivery-contract"
    },
    "statement-of-intent": {
      "required": [
        "Intended use",
        "Ownership",
        "Measures of effectiveness"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Statement Of Intent\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Intended use\n\nThe record the section derives from, or an explicit absence.\n\n## Ownership\n\nThe record the section derives from, or an explicit absence.\n\n## Measures of effectiveness\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "project",
      "mandatory": false,
      "spec": "§8.1",
      "sources": {
        "Intended use": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "statement_of_intent",
              "project_id": "$subject_id"
            }
          }
        ],
        "Ownership": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "statement_of_intent",
              "project_id": "$subject_id"
            }
          }
        ],
        "Measures of effectiveness": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "statement_of_intent",
              "project_id": "$subject_id"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category statement-of-intent"
    },
    "request-for-architecture-work": {
      "required": [
        "Purpose",
        "Scope",
        "Decision"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Request For Architecture Work\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Purpose\n\nThe record the section derives from, or an explicit absence.\n\n## Scope\n\nThe record the section derives from, or an explicit absence.\n\n## Decision\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "project",
      "mandatory": false,
      "spec": "§8.1",
      "sources": {
        "Purpose": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "request_for_architecture",
              "project_id": "$subject_id"
            }
          }
        ],
        "Scope": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "request_for_architecture",
              "project_id": "$subject_id"
            }
          }
        ],
        "Decision": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "request_for_architecture",
              "project_id": "$subject_id"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category request-for-architecture-work"
    },
    "safe-portfolio": {
      "required": [
        "Portfolio canvas",
        "Strategic themes",
        "Value streams"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Safe Portfolio\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Portfolio canvas\n\nThe record the section derives from, or an explicit absence.\n\n## Strategic themes\n\nThe record the section derives from, or an explicit absence.\n\n## Value streams\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "SAFe",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.2",
      "document_category": "safe-portfolio",
      "sources": {
        "Portfolio canvas": [
          {
            "kind": "computed",
            "name": "programme_summary"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/business_capabilities",
            "projection": "live"
          }
        ],
        "Strategic themes": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/strategic_themes",
            "projection": "live",
            "optional": true
          }
        ],
        "Value streams": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/value_streams",
            "projection": "live"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/value_stream_budgets",
            "projection": "live",
            "optional": true
          }
        ]
      },
      "verifier": "generate-standards.py --check-category safe-portfolio"
    },
    "safe-art": {
      "required": [
        "ART charter",
        "Backlog with WSJF",
        "Shared configuration"
      ],
      "optional": [
        "Links",
        "Solution intent"
      ],
      "skeleton": "# Safe Art\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## ART charter\n\nThe record the section derives from, or an explicit absence.\n\n## Solution intent\n\nThe record the section derives from, or an explicit absence.\n\n## Backlog with WSJF\n\nThe record the section derives from, or an explicit absence.\n\n## Shared configuration\n\nThe programme values every project inherits and the keys it locks against override.\n",
      "standard": "SAFe",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.2",
      "document_category": "safe-art",
      "sources": {
        "ART charter": [
          {
            "kind": "computed",
            "name": "programme_charter"
          },
          {
            "kind": "rows",
            "file": "programme.json",
            "pointer": "/programme"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranche_teams",
            "projection": "live"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/teams",
            "projection": "live"
          }
        ],
        "Solution intent": [
          {
            "kind": "rows",
            "file": "artefacts.json",
            "pointer": "/governed_assets",
            "match": {
              "kind": "adr",
              "key": "solution_intent"
            }
          },
          {
            "kind": "computed",
            "name": "programme_summary"
          }
        ],
        "Backlog with WSJF": [
          {
            "kind": "computed",
            "name": "wsjf_order",
            "severity": "P1",
            "match": {
              "status": "accepted"
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/wbs_nodes"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/epics",
            "projection": "live"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/features",
            "projection": "live"
          }
        ],
        "Shared configuration": [
          {
            "kind": "computed",
            "name": "shared_config",
            "severity": "P1"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category safe-art"
    },
    "safe-cadence": {
      "required": [
        "PI plan",
        "System demo",
        "Inspect and adapt",
        "Lean governance"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Safe Cadence\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## PI plan\n\nThe record the section derives from, or an explicit absence.\n\n## System demo\n\nThe record the section derives from, or an explicit absence.\n\n## Inspect and adapt\n\nThe record the section derives from, or an explicit absence.\n\n## Lean governance\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "SAFe",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.2",
      "document_category": "safe-cadence",
      "sources": {
        "PI plan": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/cadences",
            "match": {
              "kind": "pi"
            }
          }
        ],
        "System demo": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/cadences",
            "match": {
              "kind": "demo"
            }
          }
        ],
        "Inspect and adapt": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/cadences",
            "match": {
              "kind": "retro"
            }
          }
        ],
        "Lean governance": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/tranche_reviews"
          },
          {
            "kind": "rows",
            "file": "work.json",
            "pointer": "/approvals",
            "match": {
              "gate": "tranche_review"
            }
          },
          {
            "kind": "rows",
            "file": "work.json",
            "pointer": "/approvals",
            "match": {
              "gate": "tranche_review"
            }
          },
          {
            "kind": "rows",
            "file": "work.json",
            "pointer": "/approvals"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category safe-cadence"
    },
    "project-wbs": {
      "required": [
        "Work packages",
        "Acceptance",
        "Status"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Project Wbs\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Work packages\n\nThe record the section derives from, or an explicit absence.\n\n## Acceptance\n\nThe record the section derives from, or an explicit absence.\n\n## Status\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "PMP",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.4",
      "document_category": "project-wbs",
      "sources": {
        "Work packages": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/wbs_nodes",
            "match": {
              "project_id": "$subject_id"
            }
          }
        ],
        "Acceptance": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/wbs_nodes",
            "match": {
              "project_id": "$subject_id"
            }
          }
        ],
        "Status": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/wbs_nodes",
            "match": {
              "project_id": "$subject_id"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category project-wbs"
    },
    "project-baseline": {
      "required": [
        "Scope",
        "Schedule",
        "Cost",
        "Approval"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Project Baseline\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Scope\n\nThe record the section derives from, or an explicit absence.\n\n## Schedule\n\nThe record the section derives from, or an explicit absence.\n\n## Cost\n\nThe record the section derives from, or an explicit absence.\n\n## Approval\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "PMP",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.4",
      "document_category": "project-baseline",
      "sources": {
        "Scope": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/project_baselines",
            "match": {
              "project_id": "$subject_id",
              "kind": "scope"
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/project_baselines",
            "match": {
              "project_id": "$subject_id"
            }
          }
        ],
        "Schedule": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/project_baselines",
            "match": {
              "project_id": "$subject_id",
              "kind": "schedule"
            }
          },
          {
            "kind": "absence",
            "fallback": true,
            "record": "the project schedule baseline: a project_baseline row of kind schedule"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/project_baselines",
            "match": {
              "project_id": "$subject_id"
            }
          }
        ],
        "Cost": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/project_baselines",
            "match": {
              "project_id": "$subject_id",
              "kind": "cost"
            }
          },
          {
            "kind": "absence",
            "fallback": true,
            "record": "the project cost baseline: a project_baseline row of kind cost"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/project_baselines",
            "match": {
              "project_id": "$subject_id"
            }
          }
        ],
        "Approval": [
          {
            "kind": "rows",
            "file": "work.json",
            "pointer": "/approvals",
            "match": {
              "project_id": "$subject_id",
              "gate": "baseline"
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/project_baselines",
            "match": {
              "project_id": "$subject_id"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category project-baseline"
    },
    "project-registers": {
      "required": [
        "Risks",
        "Issues",
        "Assumptions",
        "Dependencies",
        "Benefits",
        "Changes"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Project Registers\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Risks\n\nThe record the section derives from, or an explicit absence.\n\n## Issues\n\nThe record the section derives from, or an explicit absence.\n\n## Assumptions\n\nThe record the section derives from, or an explicit absence.\n\n## Dependencies\n\nThe record the section derives from, or an explicit absence.\n\n## Benefits\n\nThe record the section derives from, or an explicit absence.\n\n## Changes\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "PMP",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.4",
      "document_category": "project-registers",
      "sources": {
        "Risks": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "project_id": "$subject_id",
              "kind": "risk"
            }
          }
        ],
        "Issues": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "project_id": "$subject_id",
              "kind": "issue"
            }
          }
        ],
        "Assumptions": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "project_id": "$subject_id",
              "kind": "assumption"
            }
          }
        ],
        "Dependencies": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "project_id": "$subject_id",
              "kind": "dependency"
            }
          }
        ],
        "Benefits": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "project_id": "$subject_id",
              "kind": "benefit"
            }
          }
        ],
        "Changes": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "project_id": "$subject_id",
              "kind": "change"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category project-registers"
    },
    "change-control": {
      "required": [
        "Change requests",
        "Impact",
        "Decisions"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Change Control\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Change requests\n\nThe record the section derives from, or an explicit absence.\n\n## Impact\n\nThe record the section derives from, or an explicit absence.\n\n## Decisions\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "PMP",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.4",
      "document_category": "change-control",
      "sources": {
        "Change requests": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "project_id": "$subject_id",
              "kind": "change"
            }
          }
        ],
        "Impact": [
          {
            "kind": "computed",
            "name": "change_impact",
            "match": {
              "project_id": "$subject_id",
              "kind": "change"
            }
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "project_id": "$subject_id",
              "kind": "change"
            }
          }
        ],
        "Decisions": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/register_items",
            "match": {
              "project_id": "$subject_id",
              "kind": "change"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category change-control"
    },
    "phase-preliminary": {
      "required": [
        "Mandatory artefacts",
        "Contract and gate",
        "Evidence"
      ],
      "optional": [
        "Findings"
      ],
      "skeleton": "# Phase Preliminary\n\nThe capability that makes architecture work possible: the principles, the tailored ADM, the artefact standard, the Board, governance and the maturity and skills baseline. Preliminary closes when the capability is adopted, not when a document is filed.\n\n## Mandatory artefacts\n\nThe preliminary artefact types the adopted profile requires, each evidenced by an artefact of that type in this phase. A required type with no artefact is missing; the package names it.\n\n## Contract and gate\n\nThe Board and the adopted profile are the gate objects: the Board's charter is approved and the profile is adopted. A draft board or an unadopted profile is not a gate.\n\n## Evidence\n\nThe preliminary artifacts and the adopted profile, with their status. This is what the Board approved.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "capability",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "phase-preliminary",
      "sources": {
        "Mandatory artefacts": [
          {
            "kind": "computed",
            "name": "phase_artefacts",
            "phase": "preliminary"
          },
          {
            "kind": "computed",
            "name": "architecture_capability"
          }
        ],
        "Contract and gate": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/board"
          }
        ],
        "Evidence": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/artifacts",
            "match": {
              "phase_code": "preliminary"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/profiles"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category phase-preliminary"
    },
    "phase-a": {
      "required": [
        "Mandatory artefacts",
        "Contract and gate",
        "Evidence"
      ],
      "optional": [
        "Findings"
      ],
      "skeleton": "# Phase A\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Mandatory artefacts\n\nThe record the section derives from, or an explicit absence.\n\n## Contract and gate\n\nThe record the section derives from, or an explicit absence.\n\n## Evidence\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "phase",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "phase-a",
      "sources": {
        "Mandatory artefacts": [
          {
            "kind": "computed",
            "name": "phase_artefacts",
            "phase": "a"
          }
        ],
        "Contract and gate": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "phase_code": "a"
            }
          }
        ],
        "Evidence": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/artifacts",
            "match": {
              "phase_code": "a"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact-instance",
              "scope": "subject"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category phase-a"
    },
    "phase-b": {
      "required": [
        "Mandatory artefacts",
        "Contract and gate",
        "Evidence"
      ],
      "optional": [
        "Findings"
      ],
      "skeleton": "# Phase B\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Mandatory artefacts\n\nThe record the section derives from, or an explicit absence.\n\n## Contract and gate\n\nThe record the section derives from, or an explicit absence.\n\n## Evidence\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "phase",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "phase-b",
      "sources": {
        "Mandatory artefacts": [
          {
            "kind": "computed",
            "name": "phase_artefacts",
            "phase": "b"
          }
        ],
        "Contract and gate": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "delivery_contract",
              "project_id": "$project_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "phase_code": "b"
            }
          }
        ],
        "Evidence": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/artifacts",
            "match": {
              "phase_code": "b"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact-instance",
              "scope": "subject"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category phase-b"
    },
    "phase-c": {
      "required": [
        "Mandatory artefacts",
        "Contract and gate",
        "Evidence"
      ],
      "optional": [
        "Findings"
      ],
      "skeleton": "# Phase C\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Mandatory artefacts\n\nThe record the section derives from, or an explicit absence.\n\n## Contract and gate\n\nThe record the section derives from, or an explicit absence.\n\n## Evidence\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "phase",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "phase-c",
      "sources": {
        "Mandatory artefacts": [
          {
            "kind": "computed",
            "name": "phase_artefacts",
            "phase": "c"
          }
        ],
        "Contract and gate": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "delivery_contract",
              "project_id": "$project_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "phase_code": "c"
            }
          }
        ],
        "Evidence": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/artifacts",
            "match": {
              "phase_code": "c"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact-instance",
              "scope": "subject"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category phase-c"
    },
    "phase-d": {
      "required": [
        "Mandatory artefacts",
        "Contract and gate",
        "Evidence"
      ],
      "optional": [
        "Findings"
      ],
      "skeleton": "# Phase D\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Mandatory artefacts\n\nThe record the section derives from, or an explicit absence.\n\n## Contract and gate\n\nThe record the section derives from, or an explicit absence.\n\n## Evidence\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "phase",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "phase-d",
      "sources": {
        "Mandatory artefacts": [
          {
            "kind": "computed",
            "name": "phase_artefacts",
            "phase": "d"
          }
        ],
        "Contract and gate": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "delivery_contract",
              "project_id": "$project_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "phase_code": "d"
            }
          }
        ],
        "Evidence": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/artifacts",
            "match": {
              "phase_code": "d"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact-instance",
              "scope": "subject"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category phase-d"
    },
    "candidate-solutions": {
      "required": [
        "Candidates",
        "Criteria",
        "Options rejected"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Candidate Solutions\n\nThe solution options the phase evaluated, the criteria they were judged on, and the options rejected.\n\n## Candidates\n\nEach candidate solution, with the capabilities it delivers and the work packages it implies.\n\n## Criteria\n\nThe criteria the candidates were judged on, with the score or verdict for each candidate.\n\n## Options rejected\n\nEach rejected option, with the reason it lost and the condition that would reopen it.\n\n## Links\n\nThe drivers, requirements and architecture artefacts the candidates answer.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "candidate-solutions",
      "sources": {
        "Candidates": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "candidate-solutions",
              "scope": "subject"
            }
          }
        ],
        "Criteria": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "candidate-solutions",
              "scope": "subject"
            }
          }
        ],
        "Options rejected": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "candidate-solutions",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category candidate-solutions",
      "document_authored": true
    },
    "project-context-diagram": {
      "required": [
        "Context",
        "Affected organisation",
        "Affected systems"
      ],
      "optional": [],
      "skeleton": "# Project Context Diagram\n\nThe work package against the affected organisation, functions, services, applications, data and technology. A context diagram with no affected system is refused.\n\n## Context\n\nThe work package and the boundary of the solution the diagram describes.\n\n## Affected organisation\n\nThe actors, roles and organisational units the solution changes or serves.\n\n## Affected systems\n\nThe applications, data and technology the solution touches, with the interface or change at each.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "project-context-diagram",
      "sources": {
        "Context": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-context-diagram",
              "scope": "subject"
            }
          }
        ],
        "Affected organisation": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-context-diagram",
              "scope": "subject"
            }
          }
        ],
        "Affected systems": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-context-diagram",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category project-context-diagram",
      "document_authored": true
    },
    "benefits-diagram": {
      "required": [
        "Goals and outcomes",
        "Measures",
        "Benefits and sub-benefits"
      ],
      "optional": [],
      "skeleton": "# Benefits Diagram\n\nThe goals and outcomes a solution serves, their measures, and the benefits and sub-benefits that follow.\n\n## Goals and outcomes\n\nThe goals and measurable outcomes the solution contributes to.\n\n## Measures\n\nThe measure and target for each outcome, with the instrument that reads it.\n\n## Benefits and sub-benefits\n\nThe benefits and sub-benefits the outcomes realise, and how each decomposes into the next.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "benefits-diagram",
      "sources": {
        "Goals and outcomes": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "benefits-diagram",
              "scope": "subject"
            }
          }
        ],
        "Measures": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "benefits-diagram",
              "scope": "subject"
            }
          }
        ],
        "Benefits and sub-benefits": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "benefits-diagram",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category benefits-diagram",
      "document_authored": true
    },
    "gap-analysis": {
      "required": [
        "Baseline",
        "Target",
        "Gaps and work packages"
      ],
      "optional": [],
      "skeleton": "# Gap Analysis\n\nThe baseline and target states, the gaps between them, and the work packages that close each gap.\n\n## Baseline\n\nThe current state, with the evidence that establishes it.\n\n## Target\n\nThe target state the architecture specifies, with the plateau it belongs to.\n\n## Gaps and work packages\n\nEach gap between baseline and target, and the work package that closes it.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "gap-analysis",
      "sources": {
        "Baseline": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "gap-analysis",
              "scope": "subject"
            }
          }
        ],
        "Target": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "gap-analysis",
              "scope": "subject"
            }
          }
        ],
        "Gaps and work packages": [
          {
            "kind": "computed",
            "name": "gap-analysis",
            "severity": "P1"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category gap-analysis",
      "document_authored": true
    },
    "phase-e": {
      "required": [
        "Mandatory artefacts",
        "Contract and gate",
        "Evidence",
        "Gap analysis",
        "Candidate solutions",
        "Project context diagram",
        "Benefits diagram",
        "Work packages"
      ],
      "optional": [
        "Findings"
      ],
      "skeleton": "# Phase E\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Mandatory artefacts\n\nThe record the section derives from, or an explicit absence.\n\n## Contract and gate\n\nThe record the section derives from, or an explicit absence.\n\n## Evidence\n\nThe record the section derives from, or an explicit absence.\n\n## Gap analysis\n\nThe baseline, the target and the gaps the work packages close.\n\n## Candidate solutions\n\nThe options evaluated, the criteria they were judged on and the options rejected.\n\n## Project context diagram\n\nThe work package against the affected organisation and systems.\n\n## Benefits diagram\n\nThe goals, outcomes, measures and benefits the solution serves.\n\n## Work packages\n\nThe work packages that close the gaps, with their WBS rows and owners.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "phase",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "phase-e",
      "sources": {
        "Mandatory artefacts": [
          {
            "kind": "computed",
            "name": "phase_artefacts",
            "phase": "e"
          }
        ],
        "Contract and gate": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "delivery_contract",
              "project_id": "$project_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "phase_code": "e"
            }
          }
        ],
        "Evidence": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/artifacts",
            "match": {
              "phase_code": "e"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact-instance",
              "scope": "subject"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact",
              "scope": "subject"
            }
          }
        ],
        "Gap analysis": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "require_heading": false,
            "match": {
              "category": "gap-analysis",
              "scope": "subject"
            }
          }
        ],
        "Candidate solutions": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "require_heading": false,
            "match": {
              "category": "candidate-solutions",
              "scope": "subject"
            }
          }
        ],
        "Project context diagram": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "require_heading": false,
            "match": {
              "category": "project-context-diagram",
              "scope": "subject"
            }
          }
        ],
        "Benefits diagram": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "require_heading": false,
            "match": {
              "category": "benefits-diagram",
              "scope": "subject"
            }
          }
        ],
        "Work packages": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/wbs_nodes",
            "match": {
              "project_id": "$project_id"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category phase-e"
    },
    "phase-f": {
      "required": [
        "Mandatory artefacts",
        "Contract and gate",
        "Evidence"
      ],
      "optional": [
        "Findings"
      ],
      "skeleton": "# Phase F\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Mandatory artefacts\n\nThe record the section derives from, or an explicit absence.\n\n## Contract and gate\n\nThe record the section derives from, or an explicit absence.\n\n## Evidence\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "phase",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "phase-f",
      "sources": {
        "Mandatory artefacts": [
          {
            "kind": "computed",
            "name": "phase_artefacts",
            "phase": "f"
          }
        ],
        "Contract and gate": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "phase_code": "f"
            }
          }
        ],
        "Evidence": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/artifacts",
            "match": {
              "phase_code": "f"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact-instance",
              "scope": "subject"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category phase-f"
    },
    "phase-g": {
      "required": [
        "Contract and gate",
        "Evidence",
        "Mandatory artefacts"
      ],
      "optional": [
        "Findings"
      ],
      "skeleton": "# Phase G\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Mandatory artefacts\n\nThe record the section derives from, or an explicit absence.\n\n## Contract and gate\n\nThe record the section derives from, or an explicit absence.\n\n## Evidence\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "phase",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "phase-g",
      "sources": {
        "Mandatory artefacts": [
          {
            "kind": "computed",
            "name": "phase_artefacts",
            "phase": "g"
          }
        ],
        "Contract and gate": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "delivery_contract",
              "project_id": "$project_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "phase_code": "g"
            }
          }
        ],
        "Evidence": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/compliance_reviews",
            "match": {
              "project_id": "$project_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/artifacts",
            "match": {
              "phase_code": "g"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact-instance",
              "scope": "subject"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category phase-g"
    },
    "phase-h": {
      "required": [
        "Mandatory artefacts",
        "Contract and gate",
        "Evidence"
      ],
      "optional": [
        "Findings"
      ],
      "skeleton": "# Phase H\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Mandatory artefacts\n\nThe record the section derives from, or an explicit absence.\n\n## Contract and gate\n\nThe record the section derives from, or an explicit absence.\n\n## Evidence\n\nThe record the section derives from, or an explicit absence.\n",
      "standard": "TOGAF",
      "level": "project",
      "subject_kind": "phase",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "phase-h",
      "sources": {
        "Mandatory artefacts": [
          {
            "kind": "computed",
            "name": "phase_artefacts",
            "phase": "h"
          }
        ],
        "Contract and gate": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "kind": "delivery_contract",
              "project_id": "$project_id"
            }
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/contracts",
            "match": {
              "phase_code": "h"
            }
          }
        ],
        "Evidence": [
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/artifacts",
            "match": {
              "phase_code": "h"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact-instance",
              "scope": "subject"
            }
          },
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "architecture-artifact",
              "scope": "subject"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category phase-h"
    },
    "pi-plan": {
      "required": [
        "Objectives",
        "Plan",
        "WSJF order",
        "Capacity and WIP",
        "Evidence",
        "Dependencies",
        "Backlog refinement"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# PI plan\n\nThe plan for one programme increment: the deliverables selected from the backlog, ordered by WSJF, within the WIP limit.\n\n## Objectives\n\nThe PI objectives this plan is judged against, with their planned business value.\n\n## Plan\n\nThe deliverables materialised for this increment, one per WBS node, with their project and acceptance.\n\n## WSJF order\n\nThe four typed inputs per candidate — business value, time criticality, risk reduction and job size — in the order the plan takes them. The score is computed, never stored.\n\n## Capacity and WIP\n\nThe capacity the plan is bounded by and the WIP limit it respects.\n\n## Evidence\n\nThe backlog rows, the cadence row and the approval that made this the plan.\n\n## Dependencies\n\nThe cross-project dependencies the order is constrained by.\n\n## Links\n\nThe cadence, the objectives and the tranche this plan belongs to.\n\n## Backlog refinement\n\nThe refinement cadence that re-scored the backlog before this plan was taken.\n",
      "standard": "SAFe",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.2",
      "document_category": "pi-plan",
      "sources": {
        "Objectives": [
          {
            "kind": "documents",
            "match": {
              "category": "pi-plan",
              "scope": "programme"
            },
            "file": "artefacts.json",
            "pointer": "/documents"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/pi_objectives",
            "projection": "live",
            "optional": true
          }
        ],
        "Plan": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/wbs_nodes"
          }
        ],
        "WSJF order": [
          {
            "kind": "computed",
            "name": "wsjf_order",
            "severity": "P1",
            "match": {
              "status": "accepted"
            }
          }
        ],
        "Capacity and WIP": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/cadences",
            "match": {
              "kind": "pi"
            }
          }
        ],
        "Evidence": [
          {
            "kind": "documents",
            "match": {
              "category": "pi-plan",
              "scope": "programme"
            },
            "file": "artefacts.json",
            "pointer": "/documents"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/cadences"
          }
        ],
        "Dependencies": [
          {
            "kind": "computed",
            "name": "dependency_graph",
            "severity": "P1"
          }
        ],
        "Backlog refinement": [
          {
            "kind": "computed",
            "name": "refinement_cadence",
            "severity": "P1"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category pi-plan",
      "document_authored": true
    },
    "pi-objectives": {
      "required": [
        "Objectives",
        "Business value",
        "Measurement",
        "Evidence"
      ],
      "optional": [
        "Risks",
        "Links"
      ],
      "skeleton": "# PI objectives\n\nThe objectives for one programme increment, planned before delivery and assessed at its close.\n\n## Objectives\n\nEach objective, in outcome form: what is true after the increment that is not true now.\n\n## Business value\n\nThe planned business value per objective, typed as an integer; the actual value is recorded at the close.\n\n## Measurement\n\nHow each objective is judged: the acceptance manifest, the evidence and the check that decides it.\n\n## Evidence\n\nThe verification runs and the records that support the assessment.\n\n## Risks\n\nThe objectives at risk and what would move them.\n\n## Links\n\nThe PI plan, the tranche review and the project records.\n",
      "standard": "SAFe",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.2",
      "document_category": "pi-objectives",
      "sources": {
        "Objectives": [
          {
            "kind": "documents",
            "match": {
              "category": "pi-objectives",
              "scope": "programme"
            },
            "file": "artefacts.json",
            "pointer": "/documents"
          }
        ],
        "Business value": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/wbs_nodes"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/pi_objectives",
            "projection": "live",
            "optional": true
          }
        ],
        "Measurement": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/demo_credits",
            "severity": "P1",
            "projection": "live"
          }
        ],
        "Evidence": [
          {
            "kind": "documents",
            "match": {
              "category": "pi-objectives",
              "scope": "programme"
            },
            "file": "artefacts.json",
            "pointer": "/documents"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/demo_credits",
            "severity": "P1",
            "projection": "live"
          },
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/pi_confidence_votes",
            "projection": "live",
            "optional": true
          }
        ],
        "Risks": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/pi_risks",
            "projection": "live",
            "optional": true
          }
        ]
      },
      "verifier": "generate-standards.py --check-category pi-objectives",
      "document_authored": true
    },
    "system-demo": {
      "required": [
        "Demonstrated",
        "Evidence",
        "Credits",
        "Findings"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# System demo\n\nThe demo record for one programme increment: every completed deliverable exhibits its evidence. No demo, no credit.\n\n## Demonstrated\n\nEach completed deliverable presented, with its project and the outcome it evidences.\n\n## Evidence\n\nThe evidence each deliverable exhibited: the acceptance manifest run, the published output and the record.\n\n## Credits\n\nThe demo credits recorded per accepted deliverable, copied from the deliverable's evidence.\n\n## Findings\n\nWhat the demo exposed: defects, gaps and follow-ups, with owners.\n\n## Links\n\nThe cadence row, the deliverables and the tranche review.\n",
      "standard": "SAFe",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.2",
      "document_category": "system-demo",
      "sources": {
        "Demonstrated": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/wbs_nodes",
            "match": {
              "status": "accepted"
            }
          }
        ],
        "Evidence": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/demo_credits",
            "severity": "P1",
            "projection": "live"
          }
        ],
        "Credits": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/demo_credits",
            "severity": "P1",
            "projection": "live"
          }
        ],
        "Findings": [
          {
            "kind": "documents",
            "match": {
              "category": "system-demo",
              "scope": "programme"
            },
            "file": "artefacts.json",
            "pointer": "/documents"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category system-demo",
      "document_authored": true
    },
    "inspect-adapt": {
      "required": [
        "What went well",
        "What did not",
        "Lessons",
        "Actions",
        "Kata candidates"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Inspect and adapt\n\nThe retro record for one programme increment: what the evidence showed, the lessons it produced and the actions it set.\n\n## What went well\n\nThe practices and decisions the evidence supports keeping.\n\n## What did not\n\nThe failures, delays and bypasses the evidence exposed, named plainly.\n\n## Lessons\n\nOne lesson per finding, as the organisational-memory record; a retro with no lessons is refused.\n\n## Actions\n\nThe actions, owners and dates that follow from the lessons.\n\n## Links\n\nThe retro cadence, the lessons and the tranche review.\n\n## Kata candidates\n\nThe systemic classes the retro raises as kata candidates, each with its evidence.\n",
      "standard": "SAFe",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.2",
      "document_category": "inspect-adapt",
      "sources": {
        "What went well": [
          {
            "kind": "documents",
            "match": {
              "category": "inspect-adapt",
              "scope": "programme"
            },
            "file": "artefacts.json",
            "pointer": "/documents"
          }
        ],
        "What did not": [
          {
            "kind": "documents",
            "match": {
              "category": "inspect-adapt",
              "scope": "programme"
            },
            "file": "artefacts.json",
            "pointer": "/documents"
          }
        ],
        "Lessons": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/lessons",
            "severity": "P1",
            "projection": "live"
          }
        ],
        "Actions": [
          {
            "kind": "rows",
            "file": "msp.json",
            "pointer": "/lessons",
            "severity": "P1",
            "projection": "live"
          }
        ],
        "Kata candidates": [
          {
            "kind": "computed",
            "name": "kata_candidates",
            "severity": "P1"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category inspect-adapt",
      "document_authored": true
    },
    "epic": {
      "required": [
        "Epic",
        "Features",
        "Enablers",
        "WSJF"
      ],
      "optional": [
        "Dependencies",
        "PI objectives",
        "Demo evidence",
        "Inspect & adapt",
        "Links"
      ],
      "skeleton": "# Epic\n\nOne standards artefact, derived from the record or explicitly absent.\n\n## Epic\n\nThe outcome this epic delivers, stated so its completion is observable.\n\n## Features\n\nThe features it delivers, each with its acceptance.\n\n## Enablers\n\nThe enablers the features depend on.\n\n## WSJF\n\nThe weighted shortest job first inputs and the resulting order.\n\n## Dependencies\n\nWhat this epic depends on and what depends on it.\n\n## PI objectives\n\nThe PI objectives this epic contributes to.\n\n## Demo evidence\n\nThe demo that shows the epic working.\n\n## Inspect & adapt\n\nThe retrospective outcome and any change it produced.\n\n## Links\n\nThe published record, the plan and the issues.\n",
      "standard": "SAFe",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.2",
      "document_category": "epic",
      "document_authored": true,
      "verifier": "generate-standards.py --check-category epic",
      "sources": {
        "Epic": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "epic",
              "scope": "subject"
            }
          }
        ],
        "Features": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "epic",
              "scope": "subject"
            }
          }
        ],
        "Enablers": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "epic",
              "scope": "subject"
            }
          }
        ],
        "WSJF": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "epic",
              "scope": "subject"
            }
          }
        ]
      }
    },
    "user-stories": {
      "required": [
        "Personas",
        "Stories",
        "Scenarios",
        "Verify"
      ],
      "optional": [
        "Links",
        "Notes"
      ],
      "skeleton": "# User stories\n\nThe BDD user stories this project delivers, each with the scenario that accepts it.\n\n## Personas\n\nWho the stories serve, and the role each persona plays in the outcome.\n\n## Stories\n\nAs a persona, I want the capability, so that the value — one story per delivered part.\n\n## Scenarios\n\nGiven the state, when the action, then the observable outcome; one scenario per story.\n\n## Verify\n\nThe exact command or test for each scenario; a scenario with no verification is not acceptance.\n\n## Links\n\nThe project brief, the units and the evidence rows the stories are accepted by.\n\n## Notes\n\nWhat the stories deliberately leave out of scope.\n",
      "standard": "Delivery",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§5.8",
      "document_category": "user-stories",
      "sources": {
        "Personas": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "user-stories",
              "scope": "subject"
            }
          }
        ],
        "Stories": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "user-stories",
              "scope": "subject"
            }
          }
        ],
        "Scenarios": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "user-stories",
              "scope": "subject"
            }
          }
        ],
        "Verify": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "user-stories",
              "scope": "subject"
            }
          }
        ],
        "Links": [
          {
            "kind": "computed",
            "name": "governing_links"
          }
        ],
        "Notes": [
          {
            "kind": "computed",
            "name": "scope_notes"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category user-stories",
      "document_authored": true
    },
    "acceptance-criteria": {
      "required": [
        "Scenarios",
        "Verify commands",
        "Results",
        "Status"
      ],
      "optional": [
        "Links",
        "Waivers"
      ],
      "skeleton": "# Acceptance criteria\n\nThe acceptance criteria the project is judged by, one scenario per criterion with its command.\n\n## Scenarios\n\nGiven the state, when the action, then the observable outcome; one scenario per criterion.\n\n## Verify commands\n\nThe exact command or test per scenario, runnable at the recorded baseline.\n\n## Results\n\nThe measured result per scenario, with date and commit, or an explicit not-run.\n\n## Status\n\nmet, not met or waived; a waiver names its approval.\n\n## Links\n\nThe units, evidence rows and pages the criteria are recorded on.\n\n## Waivers\n\nEach waiver, its reason, its approver and its reassessment date.\n",
      "standard": "Delivery",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§5.8",
      "document_category": "acceptance-criteria",
      "sources": {
        "Scenarios": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "acceptance-criteria",
              "scope": "subject"
            }
          }
        ],
        "Verify commands": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "acceptance-criteria",
              "scope": "subject"
            }
          }
        ],
        "Results": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "acceptance-criteria",
              "scope": "subject"
            }
          }
        ],
        "Status": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "acceptance-criteria",
              "scope": "subject"
            }
          }
        ],
        "Links": [
          {
            "kind": "computed",
            "name": "governing_links"
          }
        ],
        "Waivers": [
          {
            "kind": "computed",
            "name": "waiver_status"
          },
          {
            "kind": "rows",
            "file": "architecture.json",
            "pointer": "/waivers",
            "match": {
              "project_id": "$subject_id"
            }
          },
          {
            "kind": "absence",
            "fallback": true,
            "record": "No waiver is recorded for this project: its compliance position is carried by the findings and the decision, and a waiver would be the programme's forbidden disposition (ADR 0012)."
          }
        ]
      },
      "verifier": "generate-standards.py --check-category acceptance-criteria",
      "document_authored": true
    },
    "definition-of-ready": {
      "required": [
        "Independent",
        "Negotiable",
        "Valuable",
        "Estimable",
        "Small",
        "Testable",
        "Dependencies"
      ],
      "optional": [
        "Notes"
      ],
      "skeleton": "# Definition of ready\n\nThe INVEST test every unit of this project must pass before it is claimed.\n\n## Independent\n\nThe unit can land without another unit's files; any real ordering is a typed dependency.\n\n## Negotiable\n\nThe outcome is fixed; the implementation is settled at delivery, not in the brief.\n\n## Valuable\n\nThe outcome is true after the unit and maps to a benefit or removes a named gap.\n\n## Estimable\n\nThe baseline and every file are named, so the work can be sized.\n\n## Small\n\nOne issue, one branch, one PR; a split is the written exception.\n\n## Testable\n\nEvery part carries a BDD scenario with a Verify command.\n\n## Dependencies\n\nblocked-by, acceptance-blocked-by, blocks and related, each cited.\n\n## Notes\n\nProject-specific readiness rules that add to, never subtract from, the six.\n",
      "standard": "Delivery",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§5.8",
      "document_category": "definition-of-ready",
      "sources": {
        "Independent": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "definition-of-ready",
              "scope": "subject"
            }
          }
        ],
        "Negotiable": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "definition-of-ready",
              "scope": "subject"
            }
          }
        ],
        "Valuable": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "definition-of-ready",
              "scope": "subject"
            }
          }
        ],
        "Estimable": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "definition-of-ready",
              "scope": "subject"
            }
          }
        ],
        "Small": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "definition-of-ready",
              "scope": "subject"
            }
          }
        ],
        "Testable": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "definition-of-ready",
              "scope": "subject"
            }
          }
        ],
        "Dependencies": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "definition-of-ready",
              "scope": "subject"
            }
          }
        ],
        "Notes": [
          {
            "kind": "computed",
            "name": "scope_notes"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category definition-of-ready",
      "document_authored": true
    },
    "definition-of-done": {
      "required": [
        "Acceptance criteria",
        "Evidence at completion",
        "Repo gate",
        "Merge and closure"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Definition of done\n\nThe acceptance-based closure test: every criterion evidenced at the merge head.\n\n## Acceptance criteria\n\nOne row per scenario in the issue, with its Verify command.\n\n## Evidence at completion\n\nThe command, result and SHA for each scenario at the PR head.\n\n## Repo gate\n\nThe compile and test verdict at the exact head; docs checked; no skipped test.\n\n## Merge and closure\n\nOne PR merged, the issue closed by it, the branch deleted.\n\n## Links\n\nThe PR, the CI runs and the evidence page.\n",
      "standard": "Delivery",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§5.8",
      "document_category": "definition-of-done",
      "sources": {
        "Acceptance criteria": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "definition-of-done",
              "scope": "subject"
            }
          }
        ],
        "Evidence at completion": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "definition-of-done",
              "scope": "subject"
            }
          }
        ],
        "Repo gate": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "definition-of-done",
              "scope": "subject"
            }
          }
        ],
        "Merge and closure": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "definition-of-done",
              "scope": "subject"
            }
          }
        ],
        "Links": [
          {
            "kind": "computed",
            "name": "governing_links"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category definition-of-done",
      "document_authored": true
    },
    "work-package-spec": {
      "required": [
        "User story",
        "Acceptance criteria",
        "Definition of ready",
        "Definition of done"
      ],
      "optional": [
        "Tasks",
        "Links"
      ],
      "skeleton": "# Work package spec\n\nThe work package's §5.8 delivery artefacts: one story, its Gherkin acceptance, the six INVEST rows and the derived Definition of Done.\n\n## User story\n\nAs a role, I want the capability, so that the value.\n\n## Acceptance criteria\n\nOne Gherkin scenario per criterion, each with its @verify id.\n\n## Definition of ready\n\nThe six INVEST criteria with the work package's own evidence.\n\n## Definition of done\n\nOne row per scenario, with its evidence.\n\n## Tasks\n\nThe work package's checklists, in position order, with their done state.\n\n## Links\n\nThe card and the work package's issue.\n",
      "standard": "Delivery",
      "level": "work_package",
      "subject_kind": "work_package",
      "mandatory": true,
      "spec": "§5.8",
      "document_category": "work-package-spec",
      "sources": {
        "User story": [
          {
            "kind": "computed",
            "name": "work_package_spec",
            "part": "story"
          },
          {
            "kind": "absence",
            "fallback": true,
            "record": "422 work_package_dor_unmet — no §5.8 spec is authored for this work package"
          }
        ],
        "Acceptance criteria": [
          {
            "kind": "computed",
            "name": "work_package_spec",
            "part": "scenarios"
          },
          {
            "kind": "absence",
            "fallback": true,
            "record": "422 work_package_dor_unmet — no §5.8 spec is authored for this work package"
          }
        ],
        "Definition of ready": [
          {
            "kind": "computed",
            "name": "work_package_spec",
            "part": "dor"
          },
          {
            "kind": "absence",
            "fallback": true,
            "record": "422 work_package_dor_unmet — no §5.8 spec is authored for this work package"
          }
        ],
        "Definition of done": [
          {
            "kind": "computed",
            "name": "work_package_spec",
            "part": "dod"
          },
          {
            "kind": "absence",
            "fallback": true,
            "record": "422 work_package_dor_unmet — no §5.8 spec is authored for this work package"
          }
        ],
        "Tasks": [
          {
            "kind": "computed",
            "name": "work_package_spec",
            "part": "tasks"
          }
        ]
      },
      "verifier": "generate-standards.py --check-category work-package-spec"
    },
    "project-dossier": {
      "required": [
        "Why",
        "What was delivered",
        "Outcome",
        "Links"
      ],
      "optional": [],
      "skeleton": "# Project dossier\n\nOne project's choices, delivery and outcome, read from the record.\n\n## Why\n\nThe decisions and their sources, or an explicit absence of a decision record.\n\n## What was delivered\n\nThe contracts, work packages, documents and artefacts, each citing its row.\n\n## Outcome\n\nThe benefit realisation or the closure evidence, citing its rows.\n\n## Links\n\nThe row ids and paths the sections derive from.\n",
      "standard": "Delivery",
      "level": "project",
      "subject_kind": "project",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "project-dossier",
      "sources": {
        "Why": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-dossier",
              "scope": "subject"
            }
          }
        ],
        "What was delivered": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-dossier",
              "scope": "subject"
            }
          }
        ],
        "Outcome": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-dossier",
              "scope": "subject"
            }
          }
        ],
        "Links": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "project-dossier",
              "scope": "subject"
            }
          }
        ]
      },
      "document_authored": true,
      "verifier": "generate-standards.py --check-category project-dossier"
    },
    "tranche-summary": {
      "required": [
        "Decisions",
        "Reviews",
        "Metrics",
        "Exceptions"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Tranche summary\n\nOne tranche's decisions, reviews and gate integrity, read from the record.\n\n## Decisions\n\nThe tranche's decisions, each citing its row.\n\n## Reviews\n\nThe tranche's reviews, verdicts and reviewers.\n\n## Metrics\n\nThe gate metrics, each naming the rows it counts.\n\n## Exceptions\n\nEvery exception, with its disposition or its open gap.\n\n## Links\n\nThe row ids the sections derive from.\n",
      "standard": "Delivery",
      "level": "programme",
      "subject_kind": "tranche",
      "mandatory": true,
      "spec": "§8.1",
      "document_category": "tranche-summary",
      "sources": {
        "Decisions": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "tranche-summary",
              "scope": "subject"
            }
          }
        ],
        "Reviews": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "tranche-summary",
              "scope": "subject"
            }
          }
        ],
        "Metrics": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "tranche-summary",
              "scope": "subject"
            }
          }
        ],
        "Exceptions": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "tranche-summary",
              "scope": "subject"
            }
          }
        ]
      },
      "document_authored": true,
      "verifier": "generate-standards.py --check-category tranche-summary"
    },
    "information-plan": {
      "required": [
        "Schedule",
        "Reviews and templates",
        "Responsibilities",
        "Monitoring"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Information plan\n\nThe dates, templates and responsibilities that make the information strategy operational.\n\n## Schedule\n\nWhen storage, configuration and release management, information change control, naming, security, filing and documentation structures happen.\n\n## Reviews and templates\n\nThe governance templates and the extraction and delivery of information for each review.\n\n## Responsibilities\n\nWho performs each scheduled action.\n\n## Monitoring\n\nHow and when information management is monitored and reported, including alerts for serious violations.\n\n## Links\n\nThe strategy this plan implements.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "information-plan",
      "sources": {
        "Schedule": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "information-plan",
              "scope": "programme"
            }
          }
        ],
        "Reviews and templates": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "information-plan",
              "scope": "programme"
            }
          }
        ],
        "Responsibilities": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "information-plan",
              "scope": "programme"
            }
          }
        ],
        "Monitoring": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "information-plan",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category information-plan",
      "document_authored": true
    },
    "communications-plan": {
      "required": [
        "Schedule",
        "Audience and reaction",
        "Effort and cost",
        "Sources of record"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Communications plan\n\nThe schedule, audiences and feedback that carry the programme's communications.\n\n## Schedule\n\nEach communication: its objective, key messages, level of detail, timing, channel and sender.\n\n## Audience and reaction\n\nThe audience, its sensitivities, the likely reaction and how objections and feedback are handled.\n\n## Effort and cost\n\nThe estimated effort and cost of the plan.\n\n## Sources of record\n\nThe information storage systems and the related project and operational communications.\n\n## Links\n\nThe strategy this plan implements.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "communications-plan",
      "sources": {
        "Schedule": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "communications-plan",
              "scope": "programme"
            }
          }
        ],
        "Audience and reaction": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "communications-plan",
              "scope": "programme"
            }
          }
        ],
        "Effort and cost": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "communications-plan",
              "scope": "programme"
            }
          }
        ],
        "Sources of record": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "communications-plan",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category communications-plan",
      "document_authored": true
    },
    "quality-plan": {
      "required": [
        "Schedule",
        "Assigned activities",
        "Audits and health checks",
        "Monitoring and cost"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Quality plan\n\nThe schedule and assignments that make the quality and assurance strategy operational.\n\n## Schedule\n\nThe implementation of the strategy and the assurance reviews.\n\n## Assigned activities\n\nQuality assurance, review and control activities assigned to named roles and aligned with the plans that produce the reviewed items.\n\n## Audits and health checks\n\nWhen audits, health checks and reviews run, including independent assessments.\n\n## Monitoring and cost\n\nThe collection, aggregation and analysis of quality data, and the effort and cost.\n\n## Links\n\nThe strategy this plan implements.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "quality-plan",
      "sources": {
        "Schedule": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "quality-plan",
              "scope": "programme"
            }
          }
        ],
        "Assigned activities": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "quality-plan",
              "scope": "programme"
            }
          }
        ],
        "Audits and health checks": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "quality-plan",
              "scope": "programme"
            }
          }
        ],
        "Monitoring and cost": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "quality-plan",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category quality-plan",
      "document_authored": true
    },
    "resource-plan": {
      "required": [
        "Schedule",
        "Responsibilities",
        "Pooled resources",
        "Effort and cost"
      ],
      "optional": [
        "Links"
      ],
      "skeleton": "# Resource plan\n\nThe schedule and assignments that make the resource strategy operational.\n\n## Schedule\n\nResource activities and the reviews of usage against the programme plan.\n\n## Responsibilities\n\nProcurement, contracting, recruitment, budgeting and resource-sharing responsibilities by name.\n\n## Pooled resources\n\nWhich resources are pooled and which are managed by individual projects.\n\n## Effort and cost\n\nThe estimated effort and cost of the plan.\n\n## Links\n\nThe strategy this plan implements.\n",
      "standard": "MSP",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "spec": "§8.3",
      "document_category": "resource-plan",
      "sources": {
        "Schedule": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "resource-plan",
              "scope": "programme"
            }
          }
        ],
        "Responsibilities": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "resource-plan",
              "scope": "programme"
            }
          }
        ],
        "Pooled resources": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "resource-plan",
              "scope": "programme"
            }
          }
        ],
        "Effort and cost": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "resource-plan",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category resource-plan",
      "document_authored": true
    },
    "business-model-canvas": {
      "required": [
        "Planning horizons",
        "Key partners",
        "Key activities",
        "Value propositions",
        "Customer relationships",
        "Customer segments",
        "Key resources",
        "Channels",
        "Cost structure",
        "Revenue streams"
      ],
      "optional": [
        "ArchiMate anchors",
        "Gaps",
        "Links"
      ],
      "skeleton": "# Business Model Canvas by planning horizon\n\nOne canvas for each planning horizon (slide 55 note): H1, H2 and H3, each carrying the nine Canvas building blocks (slide 55; 3 canvases x 9 blocks = 27 cells). Cells stay GAP until a workshop or the owner fills them; no content is invented (TC-GAP-01).\n\n## Planning horizons\n\nH1 - Horizon 1 - Improvements to the current situation: shared strategy GAP; department strategy GAP (body cells blank in deck slide 54; TC-GAP-01).\nH2 - Horizon 2 - Renewal and new business: shared strategy GAP; department strategy GAP (body cells blank in deck slide 54; TC-GAP-01).\nH3 - Horizon 3 - Innovation and future developments: shared strategy GAP; department strategy GAP (body cells blank in deck slide 54; TC-GAP-01).\n\n## Key partners\n\nGAP - no horizon-allocated content in the package sources (TC-GAP-01). Source prompt: partners and suppliers. ArchiMate anchor: GAP (TC-GAP-02).\n\n## Key activities\n\nGAP - no horizon-allocated content in the package sources (TC-GAP-01). Source prompt: activities. ArchiMate anchor: `capability` - put the key capabilities needed for the business model here (articles §4); capabilities C-01…C-22 are a workshop candidate only, not horizon-allocated (TC-GAP-01).\n\n## Value propositions\n\nGAP - no horizon-allocated content in the package sources (TC-GAP-01). Source prompt: value. ArchiMate anchor: GAP (TC-GAP-02). Workshop candidate only: carry strategy to completed work package on positions, gates, baselines and evidence (BUSINESS-ARCHITECTURE.md §2).\n\n## Customer relationships\n\nGAP - no horizon-allocated content in the package sources (TC-GAP-01). Source prompt: relationships. ArchiMate anchor: GAP (TC-GAP-02).\n\n## Customer segments\n\nGAP - no horizon-allocated content in the package sources (TC-GAP-01). Source prompt: customer segments. ArchiMate anchor: GAP (TC-GAP-02). Workshop candidate only: tenants nonagentic, AHTAPol and w2v; product applications conveyor, merqi.nl, raisemytickets.com and the w2v media estate (BUSINESS-ARCHITECTURE.md §2).\n\n## Key resources\n\nGAP - no horizon-allocated content in the package sources (TC-GAP-01). Source prompt: resources. ArchiMate anchor: GAP (TC-GAP-02).\n\n## Channels\n\nGAP - no horizon-allocated content in the package sources (TC-GAP-01). Source prompt: channels. ArchiMate anchor: GAP (TC-GAP-02). Workshop candidate only: Leptos web UI (apps/web), Bevy game UI / Gemba Walk client (apps/walk), MCP (/mcp) (BUSINESS-ARCHITECTURE.md §2; SPEC V2 §0.3).\n\n## Cost structure\n\nGAP - no horizon-allocated content in the package sources (TC-GAP-01); the commercial model (price, revenue, unit cost) is not stated as a business model in the sources (BUSINESS-ARCHITECTURE.md §2). Source prompt: cost structure. ArchiMate anchor: GAP (TC-GAP-02).\n\n## Revenue streams\n\nGAP - no horizon-allocated content in the package sources (TC-GAP-01); the commercial model (price, revenue, unit cost) is not stated as a business model in the sources (BUSINESS-ARCHITECTURE.md §2). Source prompt: revenue streams. ArchiMate anchor: GAP (TC-GAP-02).\n\n## ArchiMate anchors\n\nOnly `key_activities` to `capability` is stated (articles §4); the mapping for the other eight blocks is GAP (TC-GAP-02).\n\n## Gaps\n\nTC-GAP-01 (horizon canvas cells and shared/department strategy cells), TC-GAP-02 (Canvas-block to ArchiMate mapping), TC-GAP-09 (live publication).\n\n## Links\n\nStrategy artefacts, strategic-workshop sequence and Enterprise Continuum.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "due": false,
      "spec": "§8.1",
      "document_category": "business-model-canvas",
      "sources": {
        "Planning horizons": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "business-model-canvas",
              "scope": "programme"
            }
          }
        ],
        "Key partners": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "business-model-canvas",
              "scope": "programme"
            }
          }
        ],
        "Key activities": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "business-model-canvas",
              "scope": "programme"
            }
          }
        ],
        "Value propositions": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "business-model-canvas",
              "scope": "programme"
            }
          }
        ],
        "Customer relationships": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "business-model-canvas",
              "scope": "programme"
            }
          }
        ],
        "Customer segments": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "business-model-canvas",
              "scope": "programme"
            }
          }
        ],
        "Key resources": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "business-model-canvas",
              "scope": "programme"
            }
          }
        ],
        "Channels": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "business-model-canvas",
              "scope": "programme"
            }
          }
        ],
        "Cost structure": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "business-model-canvas",
              "scope": "programme"
            }
          }
        ],
        "Revenue streams": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "business-model-canvas",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category business-model-canvas",
      "document_authored": true,
      "meta": {
        "grounded_in": "docs/conveyor-strategy-architecture-2026-12-19/05-model/STRATEGY-ARTEFACTS.md §1; BUSINESS-ARCHITECTURE.md §2",
        "authored": "2026-12-22",
        "evidence": "docs/evidence/architecture-buildout/arch-strategic-artefact-categories-2026-12-22/README.md"
      }
    },
    "target-operating-model": {
      "required": [
        "Operating model statement",
        "Operating structure",
        "Outcome chain",
        "Consumers, products and channels",
        "External boundaries",
        "Commercial model"
      ],
      "optional": [
        "Target-state gap",
        "Gaps",
        "Links"
      ],
      "skeleton": "# Target operating model\n\nThe operating model the strategic architecture targets, derived from the stated business and operating-model facts (BUSINESS-ARCHITECTURE.md §2) and the strategic-workshop sequence (Workshop 2 carries the Target operating model; slide 53). Unstated cells stay GAP.\n\n## Operating model statement\n\nConveyor is one multi-agent framework that carries a real outcome from strategy to a completed work package for its own estate and for the tenant product applications it serves (SPEC V2 §0.1, §0.4): one record and one gate set across four layers - Strategy, Tactical programme/architecture management, Operational project execution and Operational work-package completion - and a layer never invents a second store of the layer above (SPEC V2 §0.1). Stated operating model in one sentence (BUSINESS-ARCHITECTURE.md §2): strategy and scope are held in portfolio, programme, tranche, benefit-profile and architecture-artifact rows; projects and work packages execute through cards, runs, approvals and evidence; every gate is a typed approval; the CMMI-5 loop turns measured deviation into a versioned configuration change; and every layer reports to the same tenant-scoped record.\n\n## Operating structure\n\nOne position graph, two chains: the line chain (tenant to department to job, permanent) and the change chain (portfolio to programme to project to work package, temporary). RACI assignments name a position, never a user; a vacant seat keeps authority and loses its vote (SPEC V2 §4.7; BUSINESS-ARCHITECTURE.md §2).\n\n## Outcome chain\n\nStrategy rows to tactical architecture rows to project execution rows to work-package completion rows; top-down objectives, baselines and gates and bottom-up coach/kata improvement write one decision ledger (SPEC V2 §0.1; BUSINESS-ARCHITECTURE.md §2).\n\n## Consumers, products and channels\n\nTenants nonagentic (software), AHTAPol (health-technology-assessment) and w2v (media); product applications conveyor, merqi.nl, raisemytickets.com and the w2v media estate; value proposition candidate: carry strategy to completed work package on positions, gates, baselines and evidence, measure benefits against frozen baselines and run the CMMI-5 improvement loop standing; channels: exactly three surfaces - Leptos web UI (apps/web), Bevy game UI / Gemba Walk client (apps/walk) and MCP (/mcp) (BUSINESS-ARCHITECTURE.md §2; SPEC V2 §0.3).\n\n## External boundaries\n\nThe agent platform is a separate product and an MCP consumer with no shared runtime or decision store; shared website scaffolding/hosting harness (conveyor authors and publishes content, does not own it); product application runtimes are not absorbed; video/render is deferred; customer care and tenant provisioning sit outside conveyor (BUSINESS-ARCHITECTURE.md §2; SPEC V2 §0.6).\n\n## Commercial model\n\nGAP - price, revenue and unit cost are not stated as a business model in the sources; the only cost measures named are benefit-profile cost groups and metering/billing rows (BUSINESS-ARCHITECTURE.md §2; SPEC V2 §8.3).\n\n## Target-state gap\n\nGAP - no source states a current-to-target operating-model delta or assigns the Workshop 2 output; the operating model above is the stated model, not an invented target delta (STRATEGY-ARTEFACTS.md §3; TC-GAP-01).\n\n## Gaps\n\nOperating-model workshop output cell and target delta GAP; commercial model GAP; live publication GAP (TC-GAP-09).\n\n## Links\n\nBusiness model canvas, go-to-market, strategic-workshop sequence.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "due": false,
      "spec": "§8.1",
      "document_category": "target-operating-model",
      "sources": {
        "Operating model statement": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "target-operating-model",
              "scope": "programme"
            }
          }
        ],
        "Operating structure": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "target-operating-model",
              "scope": "programme"
            }
          }
        ],
        "Outcome chain": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "target-operating-model",
              "scope": "programme"
            }
          }
        ],
        "Consumers, products and channels": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "target-operating-model",
              "scope": "programme"
            }
          }
        ],
        "External boundaries": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "target-operating-model",
              "scope": "programme"
            }
          }
        ],
        "Commercial model": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "target-operating-model",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category target-operating-model",
      "document_authored": true,
      "meta": {
        "grounded_in": "docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md §2; 05-model/STRATEGY-ARTEFACTS.md §3",
        "authored": "2026-12-22",
        "evidence": "docs/evidence/architecture-buildout/arch-strategic-artefact-categories-2026-12-22/README.md"
      }
    },
    "go-to-market": {
      "required": [
        "Consumers and segments",
        "Value proposition",
        "Channels and surfaces",
        "Commercial model",
        "Go-to-market motion"
      ],
      "optional": [
        "External boundaries",
        "Gaps",
        "Links"
      ],
      "skeleton": "# Go-to-market\n\nThe go-to-market view of the strategic architecture, derived from the stated consumers, value proposition, channels and commercial-model facts (BUSINESS-ARCHITECTURE.md §2). Anything the sources do not state stays GAP.\n\n## Consumers and segments\n\nStated consumers (BUSINESS-ARCHITECTURE.md §2): tenants nonagentic (software), AHTAPol (health-technology-assessment) and w2v (media); product applications conveyor, merqi.nl, raisemytickets.com and the w2v media estate. Segmentation, prioritisation, pricing tiers and target revenue: GAP - no source assigns them.\n\n## Value proposition\n\nStated value proposition candidate (BUSINESS-ARCHITECTURE.md §2): carry strategy to completed work package on positions, gates, baselines and evidence; measure benefits against frozen baselines; run the CMMI-5 improvement loop standing. Per-segment messaging and proof: GAP.\n\n## Channels and surfaces\n\nStated channels (BUSINESS-ARCHITECTURE.md §2; SPEC V2 §0.3): exactly three surfaces - Leptos web UI (apps/web), Bevy game UI / Gemba Walk client (apps/walk) and MCP (/mcp); the agent platform is an MCP client, not a fourth surface. Channel strategy, funnel, ownership and metrics: GAP.\n\n## Commercial model\n\nGAP - price, revenue and unit cost are not stated as a business model in the sources; the only cost measures named are benefit-profile cost groups and metering/billing rows (BUSINESS-ARCHITECTURE.md §2; SPEC V2 §8.3).\n\n## Go-to-market motion\n\nGAP - no source states a launch plan, campaign, sales motion, partner model or go-to-market sequence.\n\n## External boundaries\n\nThe agent platform is a separate product and MCP consumer with no shared runtime or decision store; shared website scaffolding/hosting harness (conveyor authors and publishes content, does not own it); product application runtimes are not absorbed; customer care and tenant provisioning sit outside conveyor (BUSINESS-ARCHITECTURE.md §2).\n\n## Gaps\n\nCommercial model GAP; segmentation, pricing, motion and channel metrics GAP; live publication GAP (TC-GAP-09).\n\n## Links\n\nBusiness model canvas, target operating model, strategic-workshop sequence.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "due": false,
      "spec": "§8.1",
      "document_category": "go-to-market",
      "sources": {
        "Consumers and segments": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "go-to-market",
              "scope": "programme"
            }
          }
        ],
        "Value proposition": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "go-to-market",
              "scope": "programme"
            }
          }
        ],
        "Channels and surfaces": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "go-to-market",
              "scope": "programme"
            }
          }
        ],
        "Commercial model": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "go-to-market",
              "scope": "programme"
            }
          }
        ],
        "Go-to-market motion": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "go-to-market",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category go-to-market",
      "document_authored": true,
      "meta": {
        "grounded_in": "docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md §2; SPEC V2 §0.3",
        "authored": "2026-12-22",
        "evidence": "docs/evidence/architecture-buildout/arch-strategic-artefact-categories-2026-12-22/README.md"
      }
    },
    "three-horizon-planning": {
      "required": [
        "Horizon 1 — Improvements to the current situation",
        "Horizon 2 — Renewal and new business",
        "Horizon 3 — Innovation and future developments",
        "Sequencing boundary"
      ],
      "optional": [
        "Shared and department strategy",
        "Gaps",
        "Links"
      ],
      "skeleton": "# Three-horizon planning\n\nThe three-horizon planning table from deck slide 54 (both decks): three horizons and two strategy columns - Shared strategy and Department strategy. Every body cell is blank in the deck and stays GAP (TC-GAP-01).\n\n## Horizon 1 — Improvements to the current situation\n\nShared strategy: GAP - body cell blank in deck slide 54 (TC-GAP-01). Department strategy: GAP - body cell blank in deck slide 54 (TC-GAP-01).\n\n## Horizon 2 — Renewal and new business\n\nShared strategy: GAP - body cell blank in deck slide 54 (TC-GAP-01). Department strategy: GAP - body cell blank in deck slide 54 (TC-GAP-01).\n\n## Horizon 3 — Innovation and future developments\n\nShared strategy: GAP - body cell blank in deck slide 54 (TC-GAP-01). Department strategy: GAP - body cell blank in deck slide 54 (TC-GAP-01).\n\n## Sequencing boundary\n\nThe package's tranches and the canonical units' waves 1-4 are delivery sequencing, not three-horizon content; no source maps a tranche or wave to H1, H2 or H3 (TC-GAP-01). The horizon table is the same table the Business Model Canvas uses (STRATEGY-ARTEFACTS.md §1.1).\n\n## Shared and department strategy\n\nOne row per horizon with Shared strategy and Department strategy columns; each cell GAP until a workshop or the owner fills it (TC-GAP-01).\n\n## Gaps\n\nTC-GAP-01 (all horizon strategy cells), TC-GAP-09 (live publication).\n\n## Links\n\nBusiness model canvas, strategic-workshop sequence.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "due": false,
      "spec": "§8.1",
      "document_category": "three-horizon-planning",
      "sources": {
        "Horizon 1 — Improvements to the current situation": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "three-horizon-planning",
              "scope": "programme"
            }
          }
        ],
        "Horizon 2 — Renewal and new business": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "three-horizon-planning",
              "scope": "programme"
            }
          }
        ],
        "Horizon 3 — Innovation and future developments": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "three-horizon-planning",
              "scope": "programme"
            }
          }
        ],
        "Sequencing boundary": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "three-horizon-planning",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category three-horizon-planning",
      "document_authored": true,
      "meta": {
        "grounded_in": "docs/conveyor-strategy-architecture-2026-12-19/05-model/STRATEGY-ARTEFACTS.md §2.1 (deck slide 54)",
        "authored": "2026-12-22",
        "evidence": "docs/evidence/architecture-buildout/arch-strategic-artefact-categories-2026-12-22/README.md"
      }
    },
    "enterprise-continuum": {
      "required": [
        "Architecture Building Block (ABB)",
        "Solution Building Block (SBB)",
        "Deployed solutions",
        "ArchiMate approaches",
        "Plateaus are a separate abstraction",
        "Industry capability templates"
      ],
      "optional": [
        "Capability identification method",
        "Gaps",
        "Links"
      ],
      "skeleton": "# Enterprise Continuum and industry capability templates\n\nThe TOGAF Enterprise Continuum as three levels - Architecture Building Blocks (ABBs), Solution Building Blocks (SBBs) and deployed solutions - with the three ArchiMate modelling approaches and the industry capability template references (STRATEGY-ARTEFACTS.md §4; articles §7 and §5). No conveyor instance is authored; unanswered choices stay GAP.\n\n## Architecture Building Block (ABB)\n\nReference level: the logical/architecture level, compared to TOGAF's logical application distinction (articles §7). Status: DRAFT reference - modelled only through the approaches below; no conveyor ABB instance authored.\n\n## Solution Building Block (SBB)\n\nReference level: the physical/solution level, compared to TOGAF's physical application distinction (articles §7). Status: DRAFT reference - modelled only through the approaches below; no conveyor SBB instance authored.\n\n## Deployed solutions\n\nGAP (TC-GAP-06) - the third continuum level. The readable article focuses on ABB/SBB rather than deployed solutions and promises a final article connecting approach 1 to deployed solutions that is not in the sources; no modelling approach is stated.\n\n## ArchiMate approaches\n\nThree source-stated approaches (articles §7): (1) New architectures - a physical application_component representing the SBB is assigned to a logical application_component representing the ABB, modelled as an application_function; (2) An additional layer - the logical application_component is realized by physical application components modelled as artifact (Technology layer); (3) Separate models - logical and physical applications are both application_component, two specializations, as in the Open Group IT4IT reference model. No package decision selects one approach; the choice stays open (GAP).\n\n## Plateaus are a separate abstraction\n\nThe Enterprise Continuum levels are ABB, SBB and deployed solutions, not plateaus (articles §7). Plateaus are the Implementation & Migration construct adopted separately; the two abstractions are not merged.\n\n## Industry capability templates\n\nReference only (articles §5 step 2): BIAN - industry capability template for banking; Business Architecture Guild - generic and industry capability templates. No external content is copied, no external id is mapped to C-01…C-22, and the capability vocabulary does not change; no banking tenant exists (nonagentic software, AHTAPol health-technology-assessment, w2v media) (TC-GAP-08).\n\n## Capability identification method\n\nFive steps (articles §5): (1) Define the scope using the business motivation model and business leaders; (2) Identify capabilities, using generic and industry-specific templates, and establish a regular review process; (3) Organize into levels and connect applications to capabilities; (4) Validate with business owners and customer experience; (5) Link supporting applications, assess priority, complexity and efficiency, and place projects on a strategic roadmap.\n\n## Gaps\n\nTC-GAP-06 (deployed solutions approach), TC-GAP-07 (closed 2026-12-22 - application_function is a profile kind), TC-GAP-08 (industry template content and mapping), TC-GAP-09 (live publication).\n\n## Links\n\nBusiness model canvas, target operating model, three-horizon planning.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "due": false,
      "spec": "§8.1",
      "document_category": "enterprise-continuum",
      "sources": {
        "Architecture Building Block (ABB)": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "enterprise-continuum",
              "scope": "programme"
            }
          }
        ],
        "Solution Building Block (SBB)": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "enterprise-continuum",
              "scope": "programme"
            }
          }
        ],
        "Deployed solutions": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "enterprise-continuum",
              "scope": "programme"
            }
          }
        ],
        "ArchiMate approaches": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "enterprise-continuum",
              "scope": "programme"
            }
          }
        ],
        "Plateaus are a separate abstraction": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "enterprise-continuum",
              "scope": "programme"
            }
          }
        ],
        "Industry capability templates": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "enterprise-continuum",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category enterprise-continuum",
      "document_authored": true,
      "meta": {
        "grounded_in": "docs/conveyor-strategy-architecture-2026-12-19/05-model/STRATEGY-ARTEFACTS.md §4 (articles §7, §5)",
        "authored": "2026-12-22",
        "evidence": "docs/evidence/architecture-buildout/arch-strategic-artefact-categories-2026-12-22/README.md"
      }
    },
    "swot-balanced-scorecard": {
      "required": [
        "Strengths",
        "Weaknesses",
        "Opportunities",
        "Threats",
        "Financial",
        "Customer",
        "Internal business processes",
        "Learning and growth"
      ],
      "optional": [
        "Scenario analyses",
        "ArchiMate anchors",
        "Gaps",
        "Links"
      ],
      "skeleton": "# SWOT and Balanced Scorecard\n\nStandard SWOT fields and Balanced Scorecard perspectives as template slots [T]: the package sources name the assessments only and do not enumerate their detail; no conveyor content or target is invented (STRATEGY-ARTEFACTS.md §2.2-§2.3; articles §3).\n\n## Strengths\n\nGAP - no SWOT content is recorded in the package sources; AS-01…AS-08 contain no SWOT assessment (TC-GAP-03). Standard SWOT field [T]; ArchiMate anchor: assessment (Motivation), no element exists.\n\n## Weaknesses\n\nGAP - no SWOT content is recorded in the package sources; AS-01…AS-08 contain no SWOT assessment (TC-GAP-03). Standard SWOT field [T]; ArchiMate anchor: assessment (Motivation), no element exists.\n\n## Opportunities\n\nGAP - no SWOT content is recorded in the package sources; AS-01…AS-08 contain no SWOT assessment (TC-GAP-03). Standard SWOT field [T]; ArchiMate anchor: assessment (Motivation), no element exists.\n\n## Threats\n\nGAP - no SWOT content is recorded in the package sources; AS-01…AS-08 contain no SWOT assessment (TC-GAP-03). Standard SWOT field [T]; ArchiMate anchor: assessment (Motivation), no element exists.\n\n## Financial\n\nGAP - no target invented (TC-GAP-04). Standard Balanced Scorecard perspective [T]; articles §3 names Balanced Scorecards only and gives no perspectives, measures or targets.\n\n## Customer\n\nGAP - no target invented (TC-GAP-04). Standard Balanced Scorecard perspective [T]; articles §3 names Balanced Scorecards only and gives no perspectives, measures or targets.\n\n## Internal business processes\n\nGAP - no target invented (TC-GAP-04). Standard Balanced Scorecard perspective [T]; articles §3 names Balanced Scorecards only and gives no perspectives, measures or targets.\n\n## Learning and growth\n\nGAP - no target invented (TC-GAP-04). Standard Balanced Scorecard perspective [T]; articles §3 names Balanced Scorecards only and gives no perspectives, measures or targets.\n\n## Scenario analyses\n\nGAP - named alongside SWOT and the Balanced Scorecard by articles §3; no conveyor content and no template structure is stated in the package sources (TC-GAP-03).\n\n## ArchiMate anchors\n\nSWOT: assessment (Motivation) is the profile kind for assessments; no SWOT element exists in AS-01…AS-08. Balanced Scorecard: no ArchiMate kind is named by the sources; goals GO-01…GO-12 and outcomes are motivation-layer candidates for a future assignment, but no source states the mapping (GAP).\n\n## Gaps\n\nTC-GAP-03 (SWOT and scenario-analysis content/structure), TC-GAP-04 (Balanced Scorecard perspectives, measures and targets; the KPI/measure set is P-BA-05 #3121), TC-GAP-09 (live publication).\n\n## Links\n\nThree-horizon planning, strategic-workshop sequence.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "due": false,
      "spec": "§8.1",
      "document_category": "swot-balanced-scorecard",
      "sources": {
        "Strengths": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "swot-balanced-scorecard",
              "scope": "programme"
            }
          }
        ],
        "Weaknesses": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "swot-balanced-scorecard",
              "scope": "programme"
            }
          }
        ],
        "Opportunities": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "swot-balanced-scorecard",
              "scope": "programme"
            }
          }
        ],
        "Threats": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "swot-balanced-scorecard",
              "scope": "programme"
            }
          }
        ],
        "Financial": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "swot-balanced-scorecard",
              "scope": "programme"
            }
          }
        ],
        "Customer": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "swot-balanced-scorecard",
              "scope": "programme"
            }
          }
        ],
        "Internal business processes": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "swot-balanced-scorecard",
              "scope": "programme"
            }
          }
        ],
        "Learning and growth": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "swot-balanced-scorecard",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category swot-balanced-scorecard",
      "document_authored": true,
      "meta": {
        "grounded_in": "docs/conveyor-strategy-architecture-2026-12-19/05-model/STRATEGY-ARTEFACTS.md §2.2-§2.3 (articles §3)",
        "authored": "2026-12-22",
        "evidence": "docs/evidence/architecture-buildout/arch-strategic-artefact-categories-2026-12-22/README.md"
      }
    },
    "strategic-workshop-sequence": {
      "required": [
        "Inputs",
        "Workshop 1",
        "Workshop 2",
        "Workshop 3",
        "Cross-workshop rule",
        "Workshop notes"
      ],
      "optional": [
        "Facilitation fields",
        "Workshop artefacts",
        "Gaps",
        "Links"
      ],
      "skeleton": "# Strategic-workshop sequence\n\nThe facilitated workshop sequence from slides 52-56 (both decks and originals): four inputs, three workshops with three items each, the cross-workshop rule and the blank workshop notes (STRATEGY-ARTEFACTS.md §3).\n\n## Inputs\n\nAmbition; Vision; Public policy; Market (slide 53).\n\n## Workshop 1\n\nThree horizons; Business Model Canvas; Power grid (slide 53).\n\n## Workshop 2\n\nBusiness Model Canvas; Target operating model; Business blueprint (slide 53).\n\n## Workshop 3\n\nAdaptive architecture; Value stream map; Capability map (slide 53).\n\n## Cross-workshop rule\n\nThe Business Model Canvas spans Workshops 1 and 2 (slide 53).\n\n## Workshop notes\n\nBlank - slide 56 \"Workshop notes\" carries no content; the note text is the style reference only.\n\n## Facilitation fields\n\nGAP (TC-GAP-05) - workshop duration, facilitator role, attendees, entry/exit criteria and outputs are not in the sources; slide 56 is blank.\n\n## Workshop artefacts\n\nWorkshop 1 carries Three horizons and the Business Model Canvas (H1…H3); Workshop 2 carries the Business Model Canvas again; Workshop 1 carries the Power grid (no conveyor instance authored, GAP); Workshop 3 carries the Value stream map and Capability map, with no source assigning a specific workshop output to them (GAP).\n\n## Gaps\n\nTC-GAP-05 (facilitation fields), TC-GAP-09 (live publication).\n\n## Links\n\nBusiness model canvas, three-horizon planning, target operating model, enterprise continuum.\n",
      "standard": "TOGAF",
      "level": "programme",
      "subject_kind": "programme",
      "mandatory": true,
      "due": false,
      "spec": "§8.1",
      "document_category": "strategic-workshop-sequence",
      "sources": {
        "Inputs": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "strategic-workshop-sequence",
              "scope": "programme"
            }
          }
        ],
        "Workshop 1": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "strategic-workshop-sequence",
              "scope": "programme"
            }
          }
        ],
        "Workshop 2": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "strategic-workshop-sequence",
              "scope": "programme"
            }
          }
        ],
        "Workshop 3": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "strategic-workshop-sequence",
              "scope": "programme"
            }
          }
        ],
        "Cross-workshop rule": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "strategic-workshop-sequence",
              "scope": "programme"
            }
          }
        ],
        "Workshop notes": [
          {
            "kind": "documents",
            "file": "artefacts.json",
            "pointer": "/documents",
            "match": {
              "category": "strategic-workshop-sequence",
              "scope": "programme"
            }
          }
        ]
      },
      "verifier": "generate-standards.py --check-category strategic-workshop-sequence",
      "document_authored": true,
      "meta": {
        "grounded_in": "docs/conveyor-strategy-architecture-2026-12-19/05-model/STRATEGY-ARTEFACTS.md §3 (deck slides 52-56)",
        "authored": "2026-12-22",
        "evidence": "docs/evidence/architecture-buildout/arch-strategic-artefact-categories-2026-12-22/README.md"
      }
    }
  },
  "on_demand": [
    "architecture-artifact-instance",
    "decision",
    "programme-brief",
    "refined-vision",
    "programme-baselines",
    "programme-strategies",
    "benefit-transition",
    "programme-report",
    "requirements-catalog",
    "architecture-capability",
    "architecture-governance-log",
    "safe-portfolio",
    "safe-art",
    "safe-cadence",
    "phase-preliminary",
    "phase-a",
    "phase-b",
    "phase-c",
    "phase-d",
    "phase-e",
    "phase-f",
    "phase-g",
    "phase-h",
    "pi-plan",
    "pi-objectives",
    "system-demo",
    "inspect-adapt",
    "programme-risk-register",
    "adr-register",
    "benefits-registry",
    "benefit-evaluation",
    "mandate",
    "statement-of-intent",
    "request-for-architecture-work",
    "candidate-solutions",
    "project-context-diagram",
    "benefits-diagram",
    "gap-analysis",
    "epic",
    "project-dossier",
    "tranche-summary"
  ]
};
