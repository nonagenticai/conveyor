//! Station notebooks use the document service's exact unit filter. No local
//! copy of tenant notes, and no inferred ownership from the name on the desk.
use super::activity::CallReference;
use serde_json::{Value, json};

fn unit(room: &str) -> String {
    format!("gemba-station-{room}")
}

pub fn compose(room: &str, station: &str, text: &str) -> Result<Value, &'static str> {
    let text = text.trim();
    if text.is_empty() {
        return Err("Enter an observation first.");
    }
    if text.chars().count() > 500 {
        return Err("Shorten the observation to 500 characters.");
    }
    Ok(json!({
        "title":format!("Gemba observation · {station}"),
        "unit":unit(room), "body":text, "publishable":false,
        "meta":{"gemba_station":room}
    }))
}

/// Only persist the server ledger's canonical UUIDs. Metadata is editable
/// in Documents, so a saved reference is a navigation hint, never a grant.
pub fn linkable(link: &CallReference) -> bool {
    uuid(&link.run_id) && uuid(&link.call_id) && link.valid() && link.toolkit_version > 0
}

pub fn uuid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}

/// Keep the observation text separate from the machine-readable source.
/// Documents can be edited outside the game, so validate again on every read.
pub fn reference(doc: &Value) -> Option<CallReference> {
    serde_json::from_value::<CallReference>(doc["meta"]["gemba_call"].clone())
        .ok()
        .filter(linkable)
}

pub fn linked(
    room: &str,
    station: &str,
    text: &str,
    link: &CallReference,
) -> Result<Value, &'static str> {
    if !linkable(link) {
        return Err("Invalid call reference.");
    }
    let mut doc = compose(room, station, text)?;
    doc["meta"]["gemba_call"] = json!(link);
    Ok(doc)
}

/// The edited payload for one saved observation: the document must still belong to the
/// station's unpublished unit, and the 500-character rule matches `compose`. Only the body
/// changes; the title, station metadata and unpublished state stay as they are (#3527 BGG.3).
pub fn edit(room: &str, doc: &Value, text: &str) -> Result<Value, &'static str> {
    if document_id(room, doc).is_none() {
        return Err("This entry is unavailable.");
    }
    if doc["publishable"].as_bool() != Some(false) {
        return Err("Published observations can only be edited by an admin.");
    }
    let id = doc["id"]
        .as_str()
        .filter(|id| uuid(id))
        .ok_or("Reopen the original observation.")?;
    let version = doc["version"]
        .as_i64()
        .ok_or("Reopen the original observation.")?;
    edit_payload(id, version, text)
}

/// The `documents.update` input for one observation body, with the optimistic-concurrency
/// version the caller loaded. Keeps only the id, body and nothing else (#3527 BGG.3).
pub fn edit_payload(id: &str, version: i64, text: &str) -> Result<Value, &'static str> {
    if !uuid(id) || version < 1 {
        return Err("Reopen the original observation.");
    }
    let text = text.trim();
    if text.is_empty() {
        return Err("Enter an observation first.");
    }
    if text.chars().count() > 500 {
        return Err("Shorten the observation to 500 characters.");
    }
    Ok(json!({ "id": id, "version": version, "body": text }))
}

/// The follow-up chain, newest first: the starting document and every valid ancestor in
/// `ancestors` (id -> document), all at the same station. A missing or foreign parent ends the
/// chain, and a repeated id stops a cycle (#3527 BGG.3).
pub fn thread(
    room: &str,
    start: &Value,
    ancestors: &std::collections::BTreeMap<String, Value>,
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Some(first) = document_id(room, start) else {
        return out;
    };
    let mut id = first.to_owned();
    let mut seen = vec![id.clone()];
    let mut current = start.clone();
    loop {
        if let Some(text) = entry(room, &id, &current) {
            out.push((id.clone(), text));
        }
        let Some(parent) = parent_id(&current) else {
            break;
        };
        if seen.iter().any(|seen| seen == parent) {
            break;
        }
        let Some(doc) = ancestors.get(parent) else {
            break;
        };
        let Some(valid) = document_id(room, doc) else {
            break;
        };
        if valid != parent {
            break;
        }
        seen.push(valid.to_owned());
        id = valid.to_owned();
        current = doc.clone();
    }
    out
}

/// One round summary draft naming the stops the round visited. It is a normal unpublished
/// station observation with the round's stops in its metadata; nothing is saved automatically
/// (#3527 BGG.3).
pub fn round_summary(room: &str, station: &str, stops: &[String]) -> Result<Value, &'static str> {
    let names: Vec<&str> = stops
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if names.is_empty() {
        return Err("Visit a station before writing a round summary.");
    }
    let text = format!("Round summary · visited {}", names.join(", "));
    let mut doc = compose(room, station, &text)?;
    doc["title"] = json!(format!("Gemba round summary · {station}"));
    doc["meta"]["gemba_round"] = json!(names);
    Ok(doc)
}

/// Follow-ups are separate documents. The parent is loaded independently,
/// with the same station and workspace checks as the latest observation.
pub fn follow_up(
    room: &str,
    station: &str,
    text: &str,
    parent: &str,
) -> Result<Value, &'static str> {
    if !uuid(parent) {
        return Err("Reopen the original observation.");
    }
    let mut doc = compose(room, station, text)?;
    doc["title"] = json!(format!("Gemba follow-up · {station}"));
    doc["meta"]["gemba_parent"] = json!(parent);
    Ok(doc)
}

pub fn parent_id(doc: &Value) -> Option<&str> {
    doc["meta"]["gemba_parent"]
        .as_str()
        .filter(|id| uuid(id) && doc["id"] != *id)
}

pub fn page(room: &str, cursor: Option<&str>) -> Value {
    let mut input = json!({"unit":unit(room), "kind":"document", "limit":1});
    if let Some(cursor) = cursor {
        input["cursor"] = json!(cursor);
    }
    input
}

pub fn document_id<'a>(room: &str, doc: &'a Value) -> Option<&'a str> {
    (doc["unit"] == unit(room)
        && doc["meta"]["gemba_station"] == room
        && doc["kind"] == "document"
        && doc["status"] == "active")
        .then(|| doc["id"].as_str())
        .flatten()
        .filter(|id| !id.is_empty())
}

pub fn entry(room: &str, id: &str, doc: &Value) -> Option<String> {
    if document_id(room, doc)? != id {
        return None;
    }
    let body = doc["body"].as_str()?;
    let author = doc["created_by_name"]
        .as_str()
        .unwrap_or("Workspace member");
    let day = doc["created_at"]
        .as_str()
        .and_then(|s| s.get(..10))
        .unwrap_or("");
    Some(format!(
        "{}  ·  {day}\n{}",
        super::activity::excerpt(author, 48),
        super::activity::excerpt(body, 500)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follow_up_points_back_without_copying_or_replacing_the_original() {
        let id = "3d68b146-375f-4d40-8ae6-40ff54465428";
        let mut doc = follow_up("op9", "Desk", "Verified the fix", id).unwrap();
        assert_eq!(doc["body"], "Verified the fix");
        assert_eq!(parent_id(&doc), Some(id));
        assert_eq!(doc["publishable"], false);
        doc["id"] = json!(id);
        assert!(parent_id(&doc).is_none());
        assert!(follow_up("op9", "Desk", "bad", "../not-a-note").is_err());
    }

    #[test]
    fn ledger_links_include_ids_but_never_inputs_or_evidence() {
        use super::super::activity::{Call, Run};
        let run: Run = serde_json::from_value(
            json!({"id":"3d68b146-375f-4d40-8ae6-40ff54465428","status":"failed","attempt":1,"created_at":"today"}),
        )
        .unwrap();
        let call:Call=serde_json::from_value(json!({"run_id":"3d68b146-375f-4d40-8ae6-40ff54465428","id":"f1c0c402-620c-4ded-a478-ef4355fd244d","tool":"a.check","toolkit_version":4,"status":"failed","latency_ms":20,"input":"secret","evidence":"private"})).unwrap();
        let source = call.reference(&run).unwrap();
        let mut doc = linked("op9", "Desk", "Follow up", &source).unwrap();
        assert_eq!(doc["body"], "Follow up");
        assert_eq!(
            doc["meta"]["gemba_call"],
            json!({"run_id":"3d68b146-375f-4d40-8ae6-40ff54465428","call_id":"f1c0c402-620c-4ded-a478-ef4355fd244d","tool":"a.check","toolkit_version":4})
        );
        assert_eq!(reference(&doc), Some(source));
        doc["meta"]["gemba_call"]["run_id"] = json!("../another-route");
        assert_eq!(reference(&doc), None);
    }

    #[test]
    fn observations_are_unpublished_and_scoped_to_the_same_station() {
        assert!(compose("op9", "Desk", "  ").is_err());
        assert!(compose("op9", "Desk", &"é".repeat(501)).is_err());
        let note = compose("op9", "Desk", "  Check fixture  ").unwrap();
        assert_eq!(note["body"], "Check fixture");
        assert_eq!(note["publishable"], false);
        assert_eq!(note["unit"], page("op9", None)["unit"]);
        assert!(page("op9", None).get("cursor").is_none());
        assert_eq!(page("op9", Some("next"))["cursor"], "next");
    }
    #[test]
    fn mismatched_or_inactive_documents_do_not_appear() {
        let mut doc = compose("op9", "Desk", "Check fixture").unwrap();
        doc["id"] = json!("d1");
        doc["kind"] = json!("document");
        doc["status"] = json!("active");
        assert!(entry("op9", "d1", &doc).unwrap().contains("Check fixture"));
        assert!(entry("op8", "d1", &doc).is_none());
        assert!(entry("op9", "d2", &doc).is_none());
        doc["status"] = json!("deleted");
        assert!(document_id("op9", &doc).is_none());
        doc["status"] = json!("active");
        doc["meta"]["gemba_station"] = json!("op8");
        assert!(document_id("op9", &doc).is_none());
    }

    #[test]
    fn edit_keeps_station_ownership_and_unpublished_state() {
        let id = "3d68b146-375f-4d40-8ae6-40ff54465428";
        let mut doc = compose("op9", "Desk", "Check fixture").unwrap();
        doc["id"] = json!(id);
        doc["kind"] = json!("document");
        doc["status"] = json!("active");
        doc["version"] = json!(4);
        let payload = edit("op9", &doc, "  Edited body  ").unwrap();
        assert_eq!(payload["id"], json!(id));
        assert_eq!(payload["version"], json!(4));
        assert_eq!(payload["body"], "Edited body");
        assert!(payload.get("publishable").is_none());
        assert!(edit("op8", &doc, "Wrong station").is_err());
        assert!(edit("op9", &doc, "   ").is_err());
        assert!(edit("op9", &doc, &"é".repeat(501)).is_err());
        doc["publishable"] = json!(true);
        assert!(edit("op9", &doc, "Published").is_err());
    }

    #[test]
    fn thread_walks_multiple_generations_and_rejects_cycles_and_foreign_parents() {
        let ids = [
            "11111111-1111-4111-8111-111111111111",
            "22222222-2222-4222-8222-222222222222",
            "33333333-3333-4333-8333-333333333333",
        ];
        let base = |id: &str, parent: Option<&str>, body: &str| {
            let mut doc = compose("op9", "Desk", body).unwrap();
            doc["id"] = json!(id);
            doc["kind"] = json!("document");
            doc["status"] = json!("active");
            if let Some(parent) = parent {
                doc["meta"]["gemba_parent"] = json!(parent);
            }
            doc
        };
        let newest = base(ids[0], Some(ids[1]), "Newest");
        let middle = base(ids[1], Some(ids[2]), "Middle");
        let oldest = base(ids[2], None, "Oldest");
        let mut ancestors = std::collections::BTreeMap::new();
        ancestors.insert(ids[1].to_owned(), middle);
        ancestors.insert(ids[2].to_owned(), oldest);
        let chain = thread("op9", &newest, &ancestors);
        assert_eq!(chain.len(), 3);
        assert!(chain[0].1.contains("Newest"));
        assert!(chain[2].1.contains("Oldest"));
        // A foreign-station ancestor ends the chain at the valid prefix.
        let mut foreign = ancestors.clone();
        let mut wrong = base(ids[2], None, "Wrong");
        wrong["meta"]["gemba_station"] = json!("op8");
        foreign.insert(ids[2].to_owned(), wrong);
        assert_eq!(thread("op9", &newest, &foreign).len(), 2);
        // A cycle stops instead of looping forever.
        let mut looped = ancestors.clone();
        let cyclic = base(ids[2], Some(ids[0]), "Oldest");
        looped.insert(ids[2].to_owned(), cyclic);
        assert_eq!(thread("op9", &newest, &looped).len(), 3);
    }

    #[test]
    fn round_summary_names_the_visited_stops_without_saving() {
        let draft = round_summary("op9", "Desk", &["op1".into(), "op4".into()]).unwrap();
        assert!(draft["body"].as_str().unwrap().contains("op1, op4"));
        assert_eq!(draft["publishable"], json!(false));
        assert_eq!(draft["meta"]["gemba_round"], json!(["op1", "op4"]));
        assert!(round_summary("op9", "Desk", &[]).is_err());
    }
}
