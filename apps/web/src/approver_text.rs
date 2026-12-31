//! What a gate's evidence says, in the words the approver reads.

use serde_json::Value;

/// One item of a gate's evidence, as the person who approves reads it.
///
/// A scenario's item says how the evidence was obtained, so a statement never reads like a run. A CI
/// result also names whose CI it was, the commit and its time, and what nobody checked.
pub fn approver_text(item: &Value) -> String {
    let text = |value: &Value, field: &str| {
        value
            .get(field)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| "unknown".to_owned())
    };
    let Some(scenario) = item.get("scenario").and_then(Value::as_str) else {
        let named = |field: &str, missing: &str| {
            item.get(field)
                .and_then(Value::as_str)
                .unwrap_or(missing)
                .to_owned()
        };
        return format!("{} {}", named("kind", "evidence"), named("id", "—"));
    };
    let basis = item
        .get("basis")
        .and_then(Value::as_str)
        .unwrap_or("not recorded whether it was run");
    let mut out = format!("{scenario}: {basis}");
    if let Some(issue) = item.get("issue").and_then(Value::as_str) {
        out.push_str(&format!("; scenario text: {issue}"));
    }
    let results = item.get("ci_results").and_then(Value::as_array);
    for result in results.into_iter().flatten() {
        out.push_str(&format!(
            " ({test} in {repository}, commit {commit}, {started}; review {review}, signed by {signed})",
            test = text(result, "test"),
            repository = text(result, "github_repository"),
            commit = text(result, "commit"),
            started = text(result, "ci_run_started_at"),
            review = text(result, "review"),
            signed = text(result, "reviewed_by_unchecked"),
        ));
        if let Some(failure) = result.get("failed_on_newer_commit") {
            out.push_str(&format!(
                " — THE SAME TEST FAILED on the newer commit {}",
                text(failure, "commit")
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::approver_text;
    use serde_json::json;

    #[test]
    fn the_approver_reads_how_the_evidence_was_obtained() {
        let stated =
            json!({"scenario": "one", "step_id": "s", "basis": "stated by an agent, not run"});
        assert_eq!(approver_text(&stated), "one: stated by an agent, not run");
        let differs = json!({
            "scenario": "one", "step_id": "s", "basis": "run by CI on the default branch",
            "issue": "differs from the issue (#7, last changed 2026-12-31T10:00:00Z)",
        });
        assert_eq!(
            approver_text(&differs),
            "one: run by CI on the default branch; scenario text: differs from the issue (#7, \
             last changed 2026-12-31T10:00:00Z)"
        );
        // A gate that was opened before the basis was stored.
        let old = json!({"scenario": "one", "step_id": "s"});
        assert_eq!(approver_text(&old), "one: not recorded whether it was run");
        let typed = json!({"kind": "governed_asset", "id": "an-asset"});
        assert_eq!(approver_text(&typed), "governed_asset an-asset");

        let mut ci = json!({
            "scenario": "one", "step_id": "s", "basis": "run by CI on the default branch",
            "ci_results": [{
                "test": "a.rs::b", "github_repository": "acme/widgets", "commit": "c0ffee",
                "ci_run_started_at": "2026-12-31T10:00:00Z", "review": "not checked",
                "reviewed_by_unchecked": "somebody",
            }],
        });
        let text = approver_text(&ci);
        for shown in [
            "acme/widgets",
            "c0ffee",
            "not checked",
            "somebody",
            "a.rs::b",
        ] {
            assert!(text.contains(shown), "{text}");
        }
        assert!(!text.contains("FAILED"), "{text}");
        ci["ci_results"][0]["failed_on_newer_commit"] = json!({"commit": "badc0de"});
        let text = approver_text(&ci);
        assert!(
            text.contains("FAILED on the newer commit badc0de"),
            "{text}"
        );
    }
}
