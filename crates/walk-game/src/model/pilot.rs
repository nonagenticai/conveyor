//! Contract 813 and the Meridian pilot. All evidence belongs to this fictional exercise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Workspace,
    Retry,
    ContactSupport,
    SignIn,
}

impl Outcome {
    pub fn trace(self) -> &'static str {
        match self {
            Self::Workspace => "Workspace visible. One demo session opened.",
            Self::Retry => "Sign-in form visible. No session opened.",
            Self::ContactSupport => "Account recovery offered. No session opened.",
            Self::SignIn => "Back at sign-in. No private records shown.",
        }
    }
}

enum Example {
    Login { locked: bool, matches: bool },
    Expired,
}

impl Example {
    fn simulate(&self) -> Outcome {
        match *self {
            Self::Login { locked: true, .. } => Outcome::ContactSupport,
            Self::Login { matches: true, .. } => Outcome::Workspace,
            Self::Login { .. } => Outcome::Retry,
            Self::Expired => Outcome::SignIn,
        }
    }
}

pub struct Scenario {
    pub title: &'static str,
    pub clauses: [&'static str; 3],
    pub evidence: [&'static str; 3],
    example: Example,
    pub expected: Outcome,
}

pub const CASES: [Scenario; 4] = [
    Scenario {
        title: "Sign in",
        clauses: [
            "I am on the sign-in page",
            "I enter valid credentials",
            "I can open my workspace",
        ],
        evidence: [
            "Mira has an active Meridian account and no open session.",
            "The example submits a matching sign-in pair for Mira.",
            "The workspace should open once and show Mira's projects.",
        ],
        example: Example::Login {
            locked: false,
            matches: true,
        },
        expected: Outcome::Workspace,
    },
    Scenario {
        title: "Wrong password",
        clauses: [
            "My account is active",
            "I enter a wrong password",
            "I can try again",
        ],
        evidence: [
            "Mira is signed out and her account is available.",
            "The example submits a mismatched sign-in pair.",
            "The form should remain available without opening a session.",
        ],
        example: Example::Login {
            locked: false,
            matches: false,
        },
        expected: Outcome::Retry,
    },
    Scenario {
        title: "Locked account",
        clauses: [
            "My account is locked",
            "I enter valid credentials",
            "I see a recovery option",
        ],
        evidence: [
            "The sample account has a lock on file.",
            "The sign-in pair matches, but the account is still locked.",
            "Mira should see a path to recovery without gaining access.",
        ],
        example: Example::Login {
            locked: true,
            matches: true,
        },
        expected: Outcome::ContactSupport,
    },
    Scenario {
        title: "Expired session",
        clauses: [
            "My session has expired",
            "I open a private project",
            "I must sign in again",
        ],
        evidence: [
            "Mira's previous workspace session has timed out.",
            "The example requests a project that requires a current session.",
            "The sign-in page should appear before any project details.",
        ],
        example: Example::Expired,
        expected: Outcome::SignIn,
    },
];

pub struct Task {
    pub name: &'static str,
    pub team: &'static str,
    pub weeks: u8,
    pub done: u8,
    pub after: &'static [usize],
}

pub const TASKS: [Task; 6] = [
    Task {
        name: "Access policy",
        team: "Security",
        weeks: 2,
        done: 100,
        after: &[],
    },
    Task {
        name: "Contract 813",
        team: "Identity",
        weeks: 4,
        done: 100,
        after: &[0],
    },
    Task {
        name: "User guide",
        team: "Enablement",
        weeks: 3,
        done: 70,
        after: &[0],
    },
    Task {
        name: "Verification",
        team: "Quality",
        weeks: 2,
        done: 0,
        after: &[1],
    },
    Task {
        name: "Branch pilot",
        team: "Operations",
        weeks: 2,
        done: 0,
        after: &[2, 3],
    },
    Task {
        name: "Launch",
        team: "Release",
        weeks: 0,
        done: 0,
        after: &[4],
    },
];

#[derive(Default, Clone, Copy)]
pub struct Slot {
    pub start: u8,
    pub end: u8,
    pub slack: u8,
}

pub fn schedule(delay: bool) -> [Slot; TASKS.len()] {
    let mut slots = [Slot::default(); TASKS.len()];
    for (i, task) in TASKS.iter().enumerate() {
        let start = task.after.iter().map(|&j| slots[j].end).max().unwrap_or(0);
        let extension = if delay && i == 1 { 2 } else { 0 };
        slots[i].start = start;
        slots[i].end = start + task.weeks + extension;
    }
    // A task can slip only as far as the tightest downstream constraint.
    let finish = slots[TASKS.len() - 1].end;
    for i in (0..TASKS.len()).rev() {
        let latest_end = TASKS
            .iter()
            .enumerate()
            .filter(|(_, successor)| successor.after.contains(&i))
            .map(|(j, _)| slots[j].start + slots[j].slack)
            .min()
            .unwrap_or(finish);
        slots[i].slack = latest_end - slots[i].end;
    }
    slots
}

/// Three denial cases have recorded evidence. Simulating the full suite adds
/// the positive sign-in. Schedule changes are independent of verification.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Pilot {
    simulated: bool,
    pub delay: bool,
}

impl Pilot {
    pub fn toggle_suite(&mut self) {
        self.simulated = !self.simulated;
    }

    pub fn simulated(self) -> bool {
        self.simulated
    }

    pub fn outcome(self, index: usize) -> Option<Outcome> {
        let case = CASES.get(index)?;
        (self.simulated || index != 0).then(|| case.example.simulate())
    }

    pub fn passed(self) -> usize {
        CASES
            .iter()
            .enumerate()
            .filter(|(i, case)| self.outcome(*i) == Some(case.expected))
            .count()
    }

    pub fn verified(self) -> bool {
        self.passed() == CASES.len()
    }

    pub fn progress(self, task: usize) -> u8 {
        if task == 3 {
            (100 * self.passed() / CASES.len()) as u8
        } else {
            TASKS[task].done
        }
    }

    pub fn status(self) -> String {
        let week = schedule(self.delay)[4].start + 1;
        let action = if self.verified() {
            "Quality cleared   /   Finish the branch guide"
        } else {
            "Quality pending   /   Run all cases in Gherkin"
        };
        format!("PILOT W{week}   /   {action}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denying_access_is_a_passing_outcome() {
        let mut pilot = Pilot::default();
        assert_eq!(pilot.outcome(0), None);
        assert_eq!(pilot.outcome(1), Some(Outcome::Retry));
        assert_eq!(pilot.outcome(2), Some(Outcome::ContactSupport));
        assert_eq!(pilot.outcome(3), Some(Outcome::SignIn));
        assert_eq!(pilot.progress(3), 75);
        pilot.toggle_suite();
        assert_eq!(pilot.outcome(0), Some(Outcome::Workspace));
        assert!(pilot.verified());
        assert_eq!(pilot.progress(3), 100);
        assert_eq!(pilot.progress(2), 70);
    }

    #[test]
    fn quality_reset_keeps_the_schedule_change() {
        let mut pilot = Pilot::default();
        assert!(pilot.status().contains("PILOT W9"));
        pilot.toggle_suite();
        pilot.delay = true;
        assert!(pilot.status().contains("PILOT W11   /   Quality cleared"));
        pilot.toggle_suite();
        assert!(!pilot.verified());
        assert!(pilot.status().contains("PILOT W11   /   Quality pending"));
    }

    #[test]
    fn dependencies_point_backwards_and_launch_follows_the_pilot() {
        for delay in [false, true] {
            for (i, task) in TASKS.iter().enumerate() {
                assert!(task.after.iter().all(|&j| j < i));
            }
            let slots = schedule(delay);
            for (i, task) in TASKS.iter().enumerate() {
                for &j in task.after {
                    assert!(slots[j].end <= slots[i].start);
                }
            }
            assert_eq!(slots[2].slack, if delay { 5 } else { 3 });
            assert_eq!(slots[4].end, slots[5].start);
            assert_eq!(slots[5].start, slots[5].end);
            assert_eq!(slots[5].end, if delay { 12 } else { 10 });
        }
    }
}
