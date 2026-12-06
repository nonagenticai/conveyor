//! RFC 9457 problem documents (SPEC §5): the server's refusal is shown verbatim, and the
//! client never replaces it with a rule of its own.
//!
//! The live shapes this maps (measured on the dev server, 2026-12-03):
//! - a stale `If-Match` is `412` with `type: "precondition-failed"` and the current record;
//! - an invalid input is `422` with `type: "action-invalid-input"` and `errors: [{field,
//!   code, detail}]`;
//! - an unknown action is `404` with `type: "action-not-found"`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One field-level error inside a problem document.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldError {
    /// The input field the server refused.
    pub field: String,
    /// The server's reason, verbatim.
    pub detail: String,
    /// The machine code (`required`, `invalid_value`, …).
    #[serde(default)]
    pub code: String,
}

/// A problem document, or the best reading of a non-problem response.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Problem {
    /// The HTTP status.
    pub status: u16,
    /// The `type` URI or slug (`precondition-failed`).
    #[serde(rename = "type")]
    pub kind: String,
    /// The short title (`Precondition Failed`).
    pub title: String,
    /// The human detail.
    pub detail: String,
    /// The request id the server logged.
    #[serde(default)]
    pub request_id: String,
    /// The path the problem answers for.
    #[serde(default)]
    pub instance: String,
    /// The field errors (`422`).
    #[serde(default)]
    pub errors: Vec<FieldError>,
    /// The current record a `412` carries.
    #[serde(default)]
    pub current: Option<Value>,
}

impl Problem {
    /// Reads a response body as a problem. A body that is not a problem document is not an
    /// error in the mapping: the status is the fact, and the body is kept out of the text
    /// (a proxy's HTML page must not become the refusal the player reads).
    pub fn from_body(status: u16, body: &str) -> Self {
        match serde_json::from_str::<Problem>(body) {
            Ok(mut problem) => {
                if problem.status == 0 {
                    problem.status = status;
                }
                problem
            }
            Err(_) => Problem {
                status,
                title: String::new(),
                detail: String::new(),
                ..Default::default()
            },
        }
    }

    /// The human line: type, detail (or title), request id.
    pub fn line(&self) -> String {
        let mut parts = Vec::new();
        if !self.kind.is_empty() {
            parts.push(self.kind.clone());
        }
        if !self.detail.is_empty() {
            parts.push(self.detail.clone());
        } else if !self.title.is_empty() {
            parts.push(self.title.clone());
        } else {
            parts.push(format!("request refused ({})", self.status));
        }
        if !self.request_id.is_empty() {
            parts.push(format!("request {}", self.request_id));
        }
        parts.join(" — ")
    }

    /// The full line: [`line`](Self::line), then each field error as `field: detail`.
    pub fn text(&self) -> String {
        let mut parts = vec![self.line()];
        for item in &self.errors {
            parts.push(format!("{}: {}", item.field, item.detail));
        }
        parts.join(" · ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_the_live_precondition_failed_body() {
        let body = r#"{"current":{"id":"x","version":2},
            "detail":"decisions.update: the asset is at version 2, not the version the caller supplied",
            "instance":"/api/actions/decisions.update/invocations",
            "request_id":"01a23ad0-e8d7","status":412,"title":"Precondition Failed",
            "type":"precondition-failed"}"#;
        let problem = Problem::from_body(412, body);
        assert_eq!(problem.status, 412);
        assert_eq!(problem.kind, "precondition-failed");
        assert_eq!(problem.request_id, "01a23ad0-e8d7");
        assert!(problem.current.is_some());
        assert_eq!(
            problem.line(),
            "precondition-failed — decisions.update: the asset is at version 2, not the version \
             the caller supplied — request 01a23ad0-e8d7"
        );
    }

    #[test]
    fn maps_the_live_invalid_input_body_with_its_field_errors() {
        let body = r#"{"detail":"the input does not match the action schema",
            "errors":[{"code":"required","detail":"must not be empty","field":"title"}],
            "instance":"/api/actions/decisions.create/invocations","request_id":"r1",
            "status":422,"title":"Unprocessable Entity","type":"action-invalid-input"}"#;
        let problem = Problem::from_body(422, body);
        assert_eq!(problem.errors.len(), 1);
        assert_eq!(problem.errors[0].field, "title");
        assert_eq!(
            problem.text(),
            "action-invalid-input — the input does not match the action schema — request r1 · title: must not be empty"
        );
    }

    #[test]
    fn a_non_problem_body_keeps_the_status_and_never_the_markup() {
        let problem = Problem::from_body(502, "<html><body>bad gateway</body></html>");
        assert_eq!(problem.status, 502);
        assert_eq!(problem.line(), "request refused (502)");
        assert!(!problem.text().contains("gateway"));
    }

    #[test]
    fn an_empty_body_is_still_a_problem() {
        let problem = Problem::from_body(500, "");
        assert_eq!(problem.status, 500);
        assert_eq!(problem.line(), "request refused (500)");
    }
}
