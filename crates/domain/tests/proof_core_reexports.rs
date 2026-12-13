//! Compile- and run-level assertions that the types moved into `conveyor-proof-core` still
//! resolve at their `conveyor-domain` public paths (#2422).
//!
//! The modules that hold them (`run`, `approval`) are private, so this external-crate test is the
//! strongest check: it imports the paths through `conveyor_domain::…`, exactly as a consumer does.

use std::str::FromStr;

use conveyor_domain::{ApprovalStatus, ApprovalStatusError, RunStatus, RunStatusError};

#[test]
fn the_status_error_types_keep_their_public_paths() {
    let run_err: RunStatusError = RunStatus::from_str("not-a-status").expect_err("unknown status");
    assert_eq!(run_err, RunStatusError("not-a-status".to_owned()));

    let approval_err: ApprovalStatusError =
        ApprovalStatus::from_str("not-a-status").expect_err("unknown status");
    assert_eq!(approval_err, ApprovalStatusError("not-a-status".to_owned()));
}
