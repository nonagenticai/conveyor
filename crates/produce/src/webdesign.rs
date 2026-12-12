//! Pure webdesign logic: the prompt, the answer shape and its validation (#2347).
//!
//! `webdesign.redesign` and `webdesign.refine` ask the inference router to produce **one complete,
//! self-contained HTML document**. The model writes the page; the conveyor owns its floor: the
//! answer must carry an `<html` element and must not smuggle a `<script>`. Nothing here touches the
//! network, so the refusal rules are testable without a model.
//!
//! The answer is JSON (`{"title", "summary", "html"}`) so a test stub can answer without parsing
//! prose, and the model is told to put the whole document in the `html` string. The action in
//! `conveyor-actions` owns the transport and the stored document; this crate owns the shape.
//!
//! The action mirrors [`Answer`] for its wire schema rather than deriving `JsonSchema` here, so
//! this crate keeps its dependency set (no `schemars`).

use serde::{Deserialize, Serialize};

/// What the model answered.
///
/// Every field defaults, because a model that omits a key must reach [`validate`] as an empty
/// value — a deserialisation error would hide which part of the answer is missing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    /// A short page title.
    #[serde(default)]
    pub title: String,
    /// One sentence on what the page does.
    #[serde(default)]
    pub summary: String,
    /// One complete, self-contained HTML document.
    #[serde(default)]
    pub html: String,
}

/// Why a model answer is not usable as a page.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WebdesignError {
    /// The model returned no HTML.
    #[error("the answer has no html")]
    EmptyHtml,
    /// The HTML is not a whole document: it has no `<html` element.
    #[error("the html is not a complete document (no <html> element)")]
    NotDocument,
    /// The HTML carries a script the page must never run.
    #[error("the html must not contain a <script> element")]
    Script,
}

/// The system turn: the role, the exact JSON shape, and the rules the document must keep.
pub fn system_prompt() -> &'static str {
    "You write complete web pages. Answer with a single JSON object and nothing else: \
     {\"title\": \"<a short page title>\", \"summary\": \"<one sentence on what the page does>\", \
     \"html\": \"<one complete HTML document>\"}. Produce exactly one self-contained HTML document \
     in US English. Start it with a doctype and a <html> element and include the document's \
     <head> and <body>. Put all CSS in a single inline <style> element in the head; do not link \
     or load any external stylesheet, font, image or other asset. Use semantic HTML elements — \
     <header>, <nav>, <main>, <section>, <article> and <footer> — and make the layout responsive \
     with a viewport meta tag and fluid CSS. Do not include any <script> element or inline event \
     handler: the page must render with JavaScript disabled. Do not add, drop or rename a key."
}

/// The user turn. Sent as JSON so a test stub can read the source document and the brief (or, for
/// a refine, the feedback) without guessing at prose.
pub fn user_prompt(source_html: &str, brief: &str, constraints: &[String]) -> String {
    serde_json::json!({
        "document": source_html,
        "brief": brief,
        "constraints": constraints,
    })
    .to_string()
}

/// Parse the model's content string into the answer shape.
///
/// The action maps a parse failure to a `422 html-invalid` (a re-buy of the same malformed answer
/// would never succeed), so this returns the raw `serde_json` error for the caller to shape.
pub fn parse(content: &str) -> Result<Answer, serde_json::Error> {
    serde_json::from_str(content)
}

/// Bind a model answer to the page's floor, or name what makes it unusable.
///
/// The title and the summary are trimmed. The `html` is left byte-for-byte as the model wrote it,
/// but it must be non-empty, carry an `<html` element (case-insensitive) and carry no `<script>`
/// element (case-insensitive). The returned answer keeps the title and summary trimmed.
pub fn validate(answer: Answer) -> Result<Answer, WebdesignError> {
    let html = answer.html;
    if html.trim().is_empty() {
        return Err(WebdesignError::EmptyHtml);
    }
    // Case-fold only for the two structural checks; the stored html keeps its own casing.
    let lower = html.to_ascii_lowercase();
    if !lower.contains("<html") {
        return Err(WebdesignError::NotDocument);
    }
    if lower.contains("<script") {
        return Err(WebdesignError::Script);
    }
    Ok(Answer {
        title: answer.title.trim().to_string(),
        summary: answer.summary.trim().to_string(),
        html,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(html: &str) -> Answer {
        Answer {
            title: "A page".to_owned(),
            summary: "Does something.".to_owned(),
            html: html.to_owned(),
        }
    }

    #[test]
    fn a_complete_document_is_accepted() {
        let validated = validate(answer("<!doctype html><html><body>hi</body></html>"))
            .expect("a complete document is usable");
        assert_eq!(
            validated.html,
            "<!doctype html><html><body>hi</body></html>"
        );
    }

    #[test]
    fn an_html_element_in_any_case_is_accepted() {
        validate(answer("<HTML><BODY>hi</BODY></HTML>")).expect("the check is case-insensitive");
    }

    #[test]
    fn an_answer_without_html_is_refused() {
        let error = validate(answer("<body>no document</body>")).expect_err("no <html> element");
        assert_eq!(error, WebdesignError::NotDocument);
    }

    #[test]
    fn an_answer_with_a_script_is_refused() {
        let error = validate(answer(
            "<html><body><script>alert(1)</script></body></html>",
        ))
        .expect_err("a script is not allowed");
        assert_eq!(error, WebdesignError::Script);

        let error = validate(answer("<html><body><SCRIPT src=x></SCRIPT></body></html>"))
            .expect_err("the check is case-insensitive");
        assert_eq!(error, WebdesignError::Script);
    }

    #[test]
    fn an_empty_html_is_refused() {
        let error = validate(answer("   ")).expect_err("whitespace is not a document");
        assert_eq!(error, WebdesignError::EmptyHtml);
    }

    #[test]
    fn the_prompts_carry_the_shape_and_the_source() {
        let system = system_prompt();
        assert!(system.contains("\"html\""));
        assert!(system.contains("<script>"));

        let user = user_prompt(
            "<html><body>a captured page</body></html>",
            "make it modern",
            &["no new fonts".to_owned()],
        );
        let parsed: serde_json::Value = serde_json::from_str(&user).expect("the user turn is JSON");
        assert_eq!(
            parsed["document"],
            "<html><body>a captured page</body></html>"
        );
        assert_eq!(parsed["brief"], "make it modern");
        assert_eq!(parsed["constraints"][0], "no new fonts");
    }

    #[test]
    fn a_valid_answer_round_trips_through_parse() {
        let original = answer("<html><body>hi</body></html>");
        let json = serde_json::to_string(&original).expect("the answer serialises");
        let parsed = parse(&json).expect("the answer deserialises");
        assert_eq!(parsed, original);
    }
}
