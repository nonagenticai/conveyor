//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "all_cases_mcnemar.rs"]
mod all_cases_mcnemar;
#[path = "benchmark_specgen.rs"]
mod benchmark_specgen;
#[path = "capability_ceiling.rs"]
mod capability_ceiling;
#[path = "eval_climb_rules.rs"]
mod eval_climb_rules;
#[path = "eval_grade.rs"]
mod eval_grade;
#[path = "eval_isolation.rs"]
mod eval_isolation;
#[path = "generated_draft_boundary.rs"]
mod generated_draft_boundary;
#[path = "inference_report.rs"]
mod inference_report;
#[path = "profile_bpmn.rs"]
mod profile_bpmn;
#[path = "profile_uml.rs"]
mod profile_uml;
#[path = "profile_viewpoints.rs"]
mod profile_viewpoints;
#[path = "prompt_apply_sections.rs"]
mod prompt_apply_sections;
#[path = "prompt_layout.rs"]
mod prompt_layout;
#[path = "prompt_memory.rs"]
mod prompt_memory;
#[path = "prompt_prepare.rs"]
mod prompt_prepare;
#[path = "prompt_request.rs"]
mod prompt_request;
#[path = "proof_core_reexports.rs"]
mod proof_core_reexports;
#[path = "runner_contract.rs"]
mod runner_contract;
#[path = "validate_bpmn.rs"]
mod validate_bpmn;
#[path = "work_package_spec.rs"]
mod work_package_spec;
