//! A position queue is already scoped and ordered by the server. In particular,
//! a job can serve several seats, so joining a separate run list by job would
//! put unrelated work beside a card.
use super::observations::uuid;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct Card {
    root_position_id: String,
    position_id: String,
    depth: i32,
    pub card_id: String,
    pub card_name: String,
    pub board_id: String,
    pub list_kind: String,
    assignee_id: Option<String>,
    job_binding_id: Option<String>,
    pub leased: bool,
    pub run_id: Option<String>,
    run_status: Option<String>,
    due_at: Option<String>,
}

impl Card {
    /// Assignment is distinct from execution or authorship. Never infer that
    /// the person sitting at a desk holds a lease or performed the work.
    pub fn assignment(&self, holder: Option<&str>, binding: Option<&str>) -> String {
        let mut parts = Vec::new();
        if let Some(user) = self.assignee_id.as_deref() {
            parts.push(if Some(user) == holder {
                "Seat holder"
            } else {
                "User"
            });
        }
        if let Some(job) = self.job_binding_id.as_deref() {
            parts.push(if Some(job) == binding {
                "Seat job"
            } else {
                "Job"
            });
        }
        if parts.is_empty() {
            return "No assignee reported".into();
        }
        parts.join(" + ")
    }

    pub fn status(&self) -> String {
        let mut labels = vec![self.list_kind.clone()];
        if self.leased {
            labels.push("Leased".into());
        }
        if let Some(status) = &self.run_status {
            labels.push(format!("Run {}", status.replace('_', " ")));
        }
        if let Some(due) = &self.due_at {
            labels.push(format!("Due {}", due.split('T').next().unwrap_or(due)));
        }
        labels.join(" · ")
    }

    pub fn in_progress(&self) -> bool {
        self.leased || self.run_id.is_some()
    }
}

/// Reject a mixed queue instead of presenting it as a valid empty seat.
/// Only validated record IDs can enter a route or a handoff.
pub fn read(position: &str, value: Value) -> Result<Vec<Card>, String> {
    let cards: Vec<Card> = serde_json::from_value(value)
        .map_err(|_| "The work queue response could not be read.".to_owned())?;
    for card in &cards {
        if card.position_id != position || card.root_position_id != position || card.depth != 0 {
            return Err("The queue contains work for a different position.".into());
        }
        if !uuid(&card.card_id)
            || !uuid(&card.board_id)
            || card.run_id.as_deref().is_some_and(|id| !uuid(id))
        {
            return Err("The work queue contains an invalid record link.".into());
        }
    }
    Ok(cards)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    #[default]
    All,
    Running,
    Waiting,
    AssignedToMe,
}

impl Filter {
    pub fn matches(self, card: &Card, user: &str) -> bool {
        match self {
            Self::All => true,
            Self::Running => card.in_progress(),
            Self::Waiting => {
                card.list_kind == "waiting"
                    || card.run_status.as_deref() == Some("waiting_approval")
            }
            Self::AssignedToMe => !user.is_empty() && card.assignee_id.as_deref() == Some(user),
        }
    }
}

impl Card {
    pub fn steerable(&self) -> Option<&str> {
        matches!(
            self.run_status.as_deref(),
            Some("queued" | "running" | "waiting_approval")
        )
        .then_some(self.run_id.as_deref())
        .flatten()
    }
}

pub fn instruction(raw: &str) -> Result<&str, &'static str> {
    let message = raw.trim();
    if message.is_empty() {
        return Err("Enter guidance for this run.");
    }
    if message.chars().count() > 2_000 {
        return Err("Shorten the message to 2,000 characters.");
    }
    Ok(message)
}

pub fn receipt(output: &Value, run: &str, message: &str) -> Result<String, String> {
    if output["run_id"] == run
        && output["message"] == message
        && output["id"].as_str().is_some_and(uuid)
    {
        match output["status"].as_str() {
            Some("pending") => return Ok("Queued for the next step. Delivery is pending.".into()),
            Some("injected") => return Ok("Delivered to the executor.".into()),
            _ => {}
        }
    }
    Err("No matching receipt. Check the run before sending again.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    const POSITION: &str = "10000000-0000-4000-8000-000000000001";
    const RUN: &str = "20000000-0000-4000-8000-000000000002";
    const USER: &str = "30000000-0000-4000-8000-000000000003";
    fn row() -> Value {
        json!({"root_position_id":POSITION,"position_id":POSITION,"depth":0,"card_id":USER,
            "card_name":"Delivery brief","board_id":POSITION,"list_kind":"waiting","assignee_id":USER,
            "leased":false,"run_id":RUN,"run_status":"running"})
    }
    #[test]
    fn refuses_mixed_queues_or_unsafe_links() {
        for (field, value) in [
            ("root_position_id", json!(RUN)),
            ("position_id", json!(RUN)),
            ("run_id", json!("../../")),
            ("board_id", json!("not a board")),
            ("depth", json!(1)),
        ] {
            let mut other = row();
            other[field] = value;
            assert!(read(POSITION, json!([row(), other])).is_err());
        }
    }
    #[test]
    fn assignment_is_distinct_from_the_running_job() {
        let mut card = read(POSITION, json!([row()])).unwrap().pop().unwrap();
        assert_eq!(card.steerable(), Some(RUN));
        assert!(Filter::Running.matches(&card, USER));
        assert!(Filter::Waiting.matches(&card, USER));
        assert!(Filter::AssignedToMe.matches(&card, USER));
        assert!(!Filter::AssignedToMe.matches(&card, POSITION));
        card.run_status = Some("succeeded".into());
        assert_eq!(card.steerable(), None);
    }
    #[test]
    fn a_nudge_needs_an_exact_receipt_and_respects_the_character_limit() {
        assert_eq!(instruction("  Please review.  ").unwrap(), "Please review.");
        assert!(instruction("  ").is_err());
        assert!(instruction(&"é".repeat(2000)).is_ok());
        assert!(instruction(&"é".repeat(2001)).is_err());
        let reply = json!({"id":USER,"message":"Review","run_id":RUN,"status":"pending"});
        assert!(receipt(&reply, RUN, "Review").unwrap().contains("pending"));
        assert!(receipt(&reply, POSITION, "Review").is_err());
        assert!(receipt(&reply, RUN, "Retry").is_err());
    }
}
