//! The discovery service's own OpenAPI document, and the check that the router
//! and the document still agree.
//!
//! Unlike the scraper's lock (a capture of a reference service), this document
//! is **authored with the service**: the discovery service is new, so there is
//! no reference to capture from. The check still has teeth — it refuses a route
//! that the document does not carry and a documented operation the router does
//! not serve.

use crate::contract::{LockError, check_with};

/// The authored OpenAPI 3.1 document (12 operations).
pub const LOCK_JSON: &str = include_str!("../../contract/discovery/openapi.lock.json");

pub fn lock() -> Result<serde_json::Value, LockError> {
    Ok(serde_json::from_str(LOCK_JSON)?)
}

/// Compare the served document with the declared route set.
pub fn check(served: &serde_json::Value, routes: &[(&str, &str)]) -> Result<(), LockError> {
    check_with(served, routes, &lock()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::operations;

    #[test]
    fn the_document_names_every_route_the_router_serves() {
        let document = lock().expect("the embedded document parses");
        let locked = operations(&document);
        assert_eq!(locked.len(), crate::discovery::router::ROUTES.len());
        check(&document, crate::discovery::router::ROUTES).expect("routes == document");
    }
}
