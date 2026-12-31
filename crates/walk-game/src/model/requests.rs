//! Structured collaboration is anchored to the queue's card. A reply
//! records a verdict only. It never advances a card or approves a gate.
use super::observations::uuid;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Clone, Debug, Deserialize)]
pub struct Request {
    pub id: String,
    pub kind: String,
    pub from_position_id: String,
    pub to_position_id: String,
    pub subject_kind: String,
    pub subject_id: String,
    pub verdict: Option<String>,
    pub created_at: String,
}

impl Request {
    pub fn scoped(&self, seat: &str, incoming: bool) -> bool {
        uuid(&self.id)
            && uuid(&self.subject_id)
            && uuid(&self.from_position_id)
            && uuid(&self.to_position_id)
            && if incoming {
                self.to_position_id == seat
            } else {
                self.from_position_id == seat
            }
    }
    pub fn answer(&self, seat: &str, verdict: &str) -> Option<Value> {
        (self.scoped(seat, true)
            && self.verdict.is_none()
            && matches!(verdict, "accepted" | "declined"))
        .then(|| json!({"id":self.id,"verdict":verdict}))
    }
}

pub fn request(from: &str, to: &str, card: &str, kind: &str) -> Option<Value> {
    if from == to
        || ![from, to, card].into_iter().all(uuid)
        || !matches!(kind, "review" | "handoff" | "co_assignment")
    {
        return None;
    }
    let mut body = json!({"kind":kind,"from_position_id":from,"to_position_id":to,"subject_kind":"card","subject_id":card});
    if kind == "handoff" {
        body["card_id"] = json!(card);
    }
    Some(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: &str = "00000000-0000-4000-8000-000000000001";
    const B: &str = "00000000-0000-4000-8000-000000000002";
    const C: &str = "00000000-0000-4000-8000-000000000003";
    #[test]
    fn only_a_handoff_carries_the_card() {
        assert_eq!(request(A, B, C, "handoff").unwrap()["card_id"], C);
        assert!(request(A, B, C, "review").unwrap().get("card_id").is_none());
        assert!(request(A, A, C, "review").is_none());
        assert!(request(A, B, "", "review").is_none());
        assert!(request(A, B, C, "consultation").is_none());
    }
    #[test]
    fn only_the_recipient_can_reply_once() {
        let mut row = Request {
            id: C.into(),
            from_position_id: A.into(),
            to_position_id: B.into(),
            subject_id: C.into(),
            kind: "review".into(),
            subject_kind: "card".into(),
            verdict: None,
            created_at: String::new(),
        };
        assert!(row.answer(A, "accepted").is_none());
        assert!(row.answer(B, "approved").is_none());
        assert!(row.answer(B, "declined").is_some());
        row.verdict = Some("declined".into());
        assert!(row.answer(B, "accepted").is_none());
    }
}
