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

    /// What this outcome does to the ArchiMate, BPMN or UML view of the contract.
    pub fn link(self, diagram: usize) -> &'static str {
        match (diagram, self) {
            (0, Self::Workspace) => "All services active. Token signing serves Verify identity.",
            (0, _) => "Affected: Account access and Authentication. Token signing is idle.",
            (1, Self::Workspace) => "Yes branch taken. Issue session.",
            (1, Self::SignIn) => "No branch taken. Sign in again.",
            (1, _) => "No branch taken. Deny access.",
            (_, Self::Workspace) => "The signer returns one session token.",
            _ => "Token signing suppressed. The signer receives no request.",
        }
    }

    /// The symbol a diagram opens on: the service or branch this outcome reaches.
    pub fn focus(self, diagram: usize) -> usize {
        match (diagram, self) {
            (0, Self::Workspace) => 5,
            (1, Self::Workspace) => 2,
            (0 | 1, _) => 3,
            _ => 1,
        }
    }

    /// How a layered-view element takes part. Rows run business, application,
    /// technology, with the realized service on the right.
    pub fn role(self, element: usize) -> Role {
        match (self, element) {
            (Self::Workspace, _) => Role::Active,
            (_, 1 | 3) => Role::Affected,
            (_, 4 | 5) => Role::Idle,
            _ => Role::Active,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Active,
    Affected,
    Idle,
}

/// The mark on a scenario's evidence card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stamp {
    Pending,
    Evidence,
    Verified,
    Failed,
}

impl Stamp {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Evidence => "EVIDENCE",
            Self::Verified => "VERIFIED",
            Self::Failed => "FAILED",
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

/// The staged run lights three clauses, then lands one stamp per scenario.
const CLAUSES: u8 = 3;
const BEATS: u8 = CLAUSES + CASES.len() as u8;

/// Three denial cases have recorded evidence. Simulating the full suite adds
/// the positive sign-in. Schedule changes are independent of verification.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Pilot {
    simulated: bool,
    /// The current beat of a staged run, or zero at rest.
    beat: u8,
    pub delay: bool,
}

impl Pilot {
    /// Start a staged run. An instant run, or a second press, goes to the result.
    pub fn run(&mut self, instant: bool) {
        self.simulated = instant || self.running();
        self.beat = u8::from(!self.simulated);
    }

    pub fn reset(&mut self) {
        self.simulated = false;
        self.beat = 0;
    }

    pub fn advance(&mut self) {
        if self.beat == BEATS {
            self.beat = 0;
            self.simulated = true;
        } else if self.running() {
            self.beat += 1;
        }
    }

    pub fn simulated(self) -> bool {
        self.simulated
    }

    pub fn running(self) -> bool {
        self.beat > 0
    }

    /// The clause being read on this beat.
    pub fn reading(self) -> Option<usize> {
        (1..=CLAUSES)
            .contains(&self.beat)
            .then(|| usize::from(self.beat - 1))
    }

    /// The scenario whose stamp lands on this beat.
    pub fn landing(self) -> Option<usize> {
        self.beat.checked_sub(CLAUSES + 1).map(usize::from)
    }

    pub fn lit(self, step: usize) -> bool {
        !self.running() || step < usize::from(self.beat)
    }

    pub fn outcome(self, index: usize) -> Option<Outcome> {
        let case = CASES.get(index)?;
        let observed = if self.running() {
            self.landing().is_some_and(|last| index <= last)
        } else {
            self.simulated || index != 0
        };
        observed.then(|| case.example.simulate())
    }

    pub fn stamp(self, index: usize) -> Stamp {
        match self.outcome(index) {
            None => Stamp::Pending,
            Some(seen) if seen != CASES[index].expected => Stamp::Failed,
            Some(_) if self.simulated || self.running() => Stamp::Verified,
            Some(_) => Stamp::Evidence,
        }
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
        } else if self.running() {
            "Quality checking   /   Contract suite running"
        } else {
            "Quality pending   /   Run all cases in Gherkin"
        };
        format!("PILOT W{week}   /   {action}")
    }

    /// The release decision shared by the schedule and strategy views.
    pub fn gate(self) -> String {
        format!(
            "QUALITY GATE   {}   /   {} OF {} PASSED",
            if self.verified() { "RELEASED" } else { "HELD" },
            self.passed(),
            CASES.len()
        )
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
        pilot.run(true);
        assert_eq!(pilot.outcome(0), Some(Outcome::Workspace));
        assert!(pilot.verified());
        assert_eq!(pilot.progress(3), 100);
        assert_eq!(pilot.progress(2), 70);
    }

    #[test]
    fn quality_reset_keeps_the_schedule_change() {
        let mut pilot = Pilot::default();
        assert!(pilot.status().contains("PILOT W9"));
        pilot.run(true);
        pilot.delay = true;
        assert!(pilot.status().contains("PILOT W11   /   Quality cleared"));
        pilot.reset();
        assert!(!pilot.verified());
        assert!(pilot.status().contains("PILOT W11   /   Quality pending"));
    }

    #[test]
    fn a_staged_run_lights_clauses_then_lands_each_stamp() {
        let mut pilot = Pilot::default();
        assert_eq!(pilot.stamp(0), Stamp::Pending);
        assert_eq!(pilot.stamp(2), Stamp::Evidence);
        pilot.run(false);
        for step in 0..3 {
            assert_eq!(pilot.reading(), Some(step));
            assert!(pilot.lit(step) && !pilot.lit(step + 1));
            assert_eq!(pilot.passed(), 0);
            pilot.advance();
        }
        for case in 0..CASES.len() {
            assert_eq!(pilot.landing(), Some(case));
            assert_eq!(pilot.passed(), case + 1);
            assert_eq!(pilot.stamp(case), Stamp::Verified);
            pilot.advance();
        }
        assert!(pilot.simulated() && !pilot.running() && pilot.verified());
        let settled = pilot;
        pilot.advance();
        assert!(pilot == settled);
        pilot.reset();
        assert!(pilot == Pilot::default());
    }

    #[test]
    fn a_second_press_skips_to_the_result() {
        let mut staged = Pilot::default();
        staged.run(false);
        staged.advance();
        staged.run(false);
        let mut instant = Pilot::default();
        instant.run(true);
        assert!(staged == instant && staged.verified());
    }

    #[test]
    fn the_quality_gate_follows_the_suite_and_ignores_the_delay() {
        let mut pilot = Pilot::default();
        assert_eq!(pilot.gate(), "QUALITY GATE   HELD   /   3 OF 4 PASSED");
        pilot.delay = true;
        assert!(pilot.gate().contains("HELD"));
        pilot.run(true);
        assert_eq!(pilot.gate(), "QUALITY GATE   RELEASED   /   4 OF 4 PASSED");
        pilot.reset();
        assert!(pilot.gate().contains("HELD") && pilot.delay);
    }

    #[test]
    fn a_locked_account_reaches_every_diagram() {
        let locked = CASES[2].expected;
        assert_eq!(locked.focus(1), 3);
        assert!(locked.link(1).contains("Deny access"));
        assert!(locked.link(2).contains("suppressed"));
        let roles = [0, 1, 2, 3, 4, 5].map(|i| locked.role(i));
        assert_eq!(
            roles,
            [
                Role::Active,
                Role::Affected,
                Role::Active,
                Role::Affected,
                Role::Idle,
                Role::Idle
            ]
        );
        assert!((0..6).all(|i| Outcome::Workspace.role(i) == Role::Active));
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
