//! Why the coding service's GitHub gateway refused a call, in words safe to show.
//!
//! An external service's error body is untrusted: it may echo a credential, a prompt or an
//! internal address, so the engine never shows it. For the gateway that leaves a person or an
//! agent with a bare status and no idea why a push was refused. This module lets two things
//! through: the service's error code, when it has the shape of one, and one short line of its
//! message made only of plain words.

use serde_json::Value;

/// The longest code and the longest reason shown.
const MAX_CODE: usize = 64;
const MAX_REASON: usize = 160;
/// A longer word is not prose.
const MAX_WORD: usize = 24;
/// A message that speaks of these is not shown at all: what follows may be the thing itself.
const PRIVATE: [&str; 11] = [
    "token",
    "secret",
    "password",
    "passphrase",
    "credential",
    "authorization",
    "bearer",
    "cookie",
    "private key",
    "api key",
    "apikey",
];

/// The words with a hyphen that a reason uses. Another one is as likely the name of a machine.
const HYPHENATED: [&str; 12] = [
    "fast-forward",
    "non-fast-forward",
    "read-only",
    "up-to-date",
    "pre-receive",
    "sign-off",
    "signed-off",
    "non-empty",
    "rate-limited",
    "two-factor",
    "re-run",
    "force-push",
];
/// After one of these a machine is named.
const NAMES_NEXT: [&str; 15] = [
    "host", "hostname", "server", "node", "machine", "proxy", "upstream", "peer", "reach",
    "resolve", "contact", "lookup", "dial", "endpoint", "domain",
];
/// After one of these, "to", "with", "from" or "by" names a machine.
const JOINS: [&str; 8] = [
    "connect",
    "connected",
    "connecting",
    "connection",
    "tunnel",
    "route",
    "request",
    "refused",
];
/// The words that may follow without being a name.
const NO_NAME: [&str; 26] = [
    "the", "a", "an", "is", "was", "are", "has", "had", "did", "does", "to", "not", "in", "on",
    "of", "for", "and", "or", "error", "github", "cannot", "could", "returned", "answered",
    "closed", "timed",
];

/// The refusal's code: lower-case words joined by `_`, or nothing.
pub(crate) fn code(body: &[u8]) -> Option<String> {
    let body: Value = serde_json::from_slice(body).ok()?;
    let code = body
        .pointer("/error/code")
        .or_else(|| body.get("code"))?
        .as_str()?;
    let plain = code.len() <= MAX_CODE
        && code.starts_with(|c: char| c.is_ascii_lowercase())
        && code.chars().all(|c| c.is_ascii_lowercase() || c == '_');
    plain.then(|| code.to_owned())
}

/// The refusal's code and one cleaned line of its message, as `code: reason`.
pub(crate) fn describe(body: &[u8]) -> Option<String> {
    let code = code(body)?;
    let reason = serde_json::from_slice::<Value>(body).ok().and_then(|body| {
        let message = body
            .pointer("/error/message")
            .or_else(|| body.get("detail"))?;
        clean(message.as_str()?)
    });
    Some(match reason {
        Some(reason) => format!("{code}: {reason}"),
        None => code,
    })
}

/// The first line of `message` with everything that is not a plain word left out.
fn clean(message: &str) -> Option<String> {
    let lower = message.to_lowercase();
    if PRIVATE.iter().any(|word| lower.contains(word)) {
        return None;
    }
    let mut reason = String::new();
    // The two words before, to see whether the next one names a machine.
    let (mut last, mut before) = (String::new(), String::new());
    for word in message.lines().next()?.split_whitespace() {
        let bare = core(word).to_lowercase();
        let joined = matches!(last.as_str(), "to" | "with" | "from" | "by");
        let named = NAMES_NEXT.contains(&last.as_str())
            || (joined
                && (JOINS.contains(&before.as_str()) || NAMES_NEXT.contains(&before.as_str())));
        let hidden = named && !NO_NAME.contains(&bare.as_str());
        // An article keeps the place: "reach the runner" names a machine as "reach runner" does.
        if !matches!(bare.as_str(), "the" | "a" | "an") {
            before = std::mem::replace(&mut last, bare);
        }
        let word = if is_prose(word) && !hidden {
            word
        } else {
            "[…]"
        };
        if reason.chars().count() + word.chars().count() + 1 > MAX_REASON {
            break;
        }
        if word == "[…]" && reason.ends_with("[…]") {
            continue;
        }
        if !reason.is_empty() {
            reason.push(' ');
        }
        reason.push_str(word);
    }
    // Nothing but gaps explains nothing.
    reason.chars().any(char::is_alphabetic).then_some(reason)
}

fn core(word: &str) -> &str {
    word.trim_matches(['.', ',', ';', ':', '(', ')', '"', '\'', '`', '!', '?'])
}

/// A word of letters, or a short number, with the punctuation of a sentence around it. Addresses,
/// paths, identifiers and keys mix letters with digits or signs and are none of these.
fn is_prose(word: &str) -> bool {
    let core = core(word);
    let letters = core
        .chars()
        .all(|c| c.is_ascii_alphabetic() || matches!(c, '-' | '\''));
    let hyphens = !core.contains('-') || HYPHENATED.contains(&core.to_lowercase().as_str());
    let number = core.len() <= 4 && core.chars().all(|c| c.is_ascii_digit());
    core.len() <= MAX_WORD && ((letters && hyphens) || number)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(code: &str, message: &str) -> Option<String> {
        let body = serde_json::json!({"error": {"code": code, "message": message}});
        describe(body.to_string().as_bytes())
    }

    #[test]
    fn a_plain_reason_is_shown() {
        assert_eq!(
            said(
                "github_api_error",
                "GitHub answered 422: Update is not a fast-forward."
            )
            .as_deref(),
            Some("github_api_error: GitHub answered 422: Update is not a fast-forward.")
        );
        let problem = br#"{"code": "branch_exists", "detail": "The branch exists"}"#;
        assert_eq!(
            describe(problem).as_deref(),
            Some("branch_exists: The branch exists")
        );
    }

    #[test]
    fn addresses_identifiers_and_keys_are_left_out() {
        for (hidden, message) in [
            ("example", "cannot reach http://git.example:3000/x now"),
            ("10.0.0.7", "refused by 10.0.0.7 today"),
            ("ghs_16C7e42F292c", "sent ghs_16C7e42F292c69 there"),
            ("who@example.com", "owned by who@example.com"),
            ("owner/repo", "owner/repo is not allowed"),
            ("OUTPUT_REPOS", "not on CODING_OUTPUT_REPOS"),
            ("second line", "first line\nsecond line"),
        ] {
            let shown = said("refused", message).expect("a code");
            assert!(!shown.contains(hidden), "{shown}");
        }
        assert_eq!(
            said("refused", "a/b c/d is not allowed").as_deref(),
            Some("refused: […] is not allowed")
        );
    }

    #[test]
    fn the_names_of_machines_are_left_out() {
        for (hidden, message) in [
            ("build-runner", "the job on build-runner failed"),
            ("alpha", "cannot reach alpha now"),
            ("alpha", "could not resolve host alpha"),
            ("alpha", "failed to connect to alpha today"),
            ("alpha", "connection refused by alpha"),
            ("alpha", "cannot reach the alpha now"),
            ("alpha", "upstream: alpha answered nothing"),
        ] {
            let shown = said("refused", message).expect("a code");
            assert!(!shown.contains(hidden), "{shown}");
        }
        for message in [
            "the server returned an error",
            "the request from GitHub is not signed",
            "a non-fast-forward push to the branch",
        ] {
            let shown = said("refused", message);
            assert_eq!(
                shown.as_deref(),
                Some(format!("refused: {message}").as_str())
            );
        }
    }

    #[test]
    fn a_message_about_a_secret_is_not_shown() {
        for message in [
            "the password hunter is wrong",
            "Bearer abcdef",
            "bad Token xyz",
        ] {
            assert_eq!(said("refused", message).as_deref(), Some("refused"));
        }
    }

    #[test]
    fn only_a_code_shaped_code_is_shown() {
        for code in ["", "Has Spaces", "ghs_16C7", "a/b", "UPPER"] {
            assert_eq!(said(code, "plain words"), None, "{code}");
        }
        assert_eq!(describe(b"<html>not json</html>"), None);
        let long = said("refused", &"word ".repeat(200)).expect("a code");
        assert!(long.chars().count() <= "refused: ".len() + MAX_REASON);
    }
}
