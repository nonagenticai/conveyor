//! @verify=TURNCEIL.1 — 32 turns is accepted and 33 is refused with the typed error.

use conveyor_domain::capability::{
    AgentConfig, CapabilityError, MAX_ITERATIONS, validate_agent_config,
};

#[test]
fn thirty_two_is_accepted_and_thirty_three_is_refused() {
    let actions: Vec<String> = vec!["documents.list".to_owned()];
    let ok = AgentConfig {
        model_ref: "model:primary",
        prompt_ref: None,
        active: false,
        allowed_actions: &actions,
        max_iterations: MAX_ITERATIONS,
        timeout_secs: 300,
    };
    assert_eq!(MAX_ITERATIONS, 32, "the estate ceiling is the owner's 32");
    assert_eq!(validate_agent_config(&ok), Ok(()));

    let too_many = AgentConfig {
        max_iterations: MAX_ITERATIONS + 1,
        ..ok
    };
    assert_eq!(
        validate_agent_config(&too_many),
        Err(CapabilityError::IterationsOutOfRange(33))
    );
}
