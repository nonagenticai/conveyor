//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "agent_context.rs"]
mod agent_context;
#[path = "agent_provenance.rs"]
mod agent_provenance;
#[path = "b023_prompt_contract.rs"]
mod b023_prompt_contract;
#[path = "b023_review_batch.rs"]
mod b023_review_batch;
#[path = "blog_authoring_contract.rs"]
mod blog_authoring_contract;
#[path = "blog_divergent.rs"]
mod blog_divergent;
#[path = "blog_divergent_identity.rs"]
mod blog_divergent_identity;
#[path = "blog_fanout.rs"]
mod blog_fanout;
#[path = "blog_handoff.rs"]
mod blog_handoff;
#[path = "blog_integrity_prompts.rs"]
mod blog_integrity_prompts;
#[path = "blog_optional_slices.rs"]
mod blog_optional_slices;
#[path = "blog_pilot_prompts.rs"]
mod blog_pilot_prompts;
#[path = "blog_research.rs"]
mod blog_research;
#[path = "blog_research_mapping.rs"]
mod blog_research_mapping;
#[path = "blog_review.rs"]
mod blog_review;
#[path = "blog_review_ceiling.rs"]
mod blog_review_ceiling;
#[path = "definition_validate.rs"]
mod definition_validate;
#[path = "engine_advance.rs"]
mod engine_advance;
#[path = "foreach_binding.rs"]
mod foreach_binding;
#[path = "foreach_outputs.rs"]
mod foreach_outputs;
#[path = "foreach_replay.rs"]
mod foreach_replay;
#[path = "trace_diff.rs"]
mod trace_diff;
#[path = "trace_expect.rs"]
mod trace_expect;
#[path = "workflow_agent.rs"]
mod workflow_agent;
#[path = "workflow_nodes.rs"]
mod workflow_nodes;
#[path = "workflow_scheduler.rs"]
mod workflow_scheduler;
#[path = "workflow_trace.rs"]
mod workflow_trace;
