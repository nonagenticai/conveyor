//! The session's request headers (SPEC §5, §9).
//!
//! Every call carries the same three facts, composed in one place so the native tests can hold
//! the rule: the bearer token while one is in memory, the active tenant, and JSON acceptance.
//! Nothing here persists: the token is a field of the in-memory session and is never serialised
//! to storage or a URL.

/// The header pairs the bridge adds to every request.
pub fn headers(token: Option<&str>, tenant: Option<&str>) -> Vec<(String, String)> {
    let mut out = vec![("accept".to_string(), "application/json".to_string())];
    if let Some(token) = token.filter(|value| !value.is_empty()) {
        out.push(("authorization".to_string(), format!("Bearer {token}")));
    }
    if let Some(tenant) = tenant.filter(|value| !value.is_empty()) {
        out.push(("x-active-tenant".to_string(), tenant.to_string()));
    }
    out
}

/// Adds an `if-match` pair when the caller holds a version (the optimistic-concurrency write).
pub fn with_if_match(
    mut headers: Vec<(String, String)>,
    version: Option<i64>,
) -> Vec<(String, String)> {
    if let Some(version) = version {
        headers.push(("if-match".to_string(), version.to_string()));
    }
    headers
}

/// Adds an `idempotency-key` pair when the manifest's rule asked for one.
pub fn with_idempotency_key(
    mut headers: Vec<(String, String)>,
    key: Option<&str>,
) -> Vec<(String, String)> {
    if let Some(key) = key.filter(|value| !value.is_empty()) {
        headers.push(("idempotency-key".to_string(), key.to_string()));
    }
    headers
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
        headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    #[test]
    fn a_signed_out_request_carries_only_acceptance() {
        let headers = headers(None, None);
        assert_eq!(
            headers,
            vec![("accept".to_string(), "application/json".to_string())]
        );
    }

    #[test]
    fn a_signed_in_request_carries_the_bearer_and_the_tenant() {
        let pairs = headers(Some("tok-1"), Some("01a2"));
        assert_eq!(get(&pairs, "authorization"), Some("Bearer tok-1"));
        assert_eq!(get(&pairs, "x-active-tenant"), Some("01a2"));
        // An empty value is absence, never a blank header.
        let blank = headers(Some(""), Some(""));
        assert_eq!(get(&blank, "authorization"), None);
        assert_eq!(get(&blank, "x-active-tenant"), None);
    }

    #[test]
    fn the_write_headers_are_added_only_when_held() {
        let base = headers(Some("tok-1"), Some("t"));
        let write = with_idempotency_key(with_if_match(base.clone(), Some(2)), Some("key-1"));
        assert_eq!(get(&write, "if-match"), Some("2"));
        assert_eq!(get(&write, "idempotency-key"), Some("key-1"));
        let read = with_idempotency_key(with_if_match(base.clone(), None), None);
        assert_eq!(get(&read, "if-match"), None);
        assert_eq!(get(&read, "idempotency-key"), None);
        // The base pairs survive in order.
        assert_eq!(get(&write, "authorization"), Some("Bearer tok-1"));
    }
}
