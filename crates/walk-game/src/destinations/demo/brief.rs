//! Fictional Meridian examples for catalog routes without a read block.
//! Match catalog templates and the bundled names below only, never interpolate a visitor's
//! route or input.
use std::collections::BTreeMap;

/// The studio tools with a bundled example.
pub const TOOLS: [&str; 3] = ["storyboard", "voiceover", "captions"];
/// The cards with a bundled edit.
pub const EDITS: [&str; 2] = ["813", "814"];

/// The example for a route, or `None` when the samples hold no such tool or edit.
pub fn brief(
    path: &str,
    params: &BTreeMap<String, String>,
) -> Option<(&'static str, &'static str)> {
    let named = |key: &str| params.get(key).map(String::as_str);
    Some(match path {
        "/studio/:tool" if named("tool") == Some("voiceover") => (
            "Voiceover  /  Branch tour, take 02",
            "Take 02 runs 43 seconds against a 45-second cut. The line on account recovery is one beat late. Read it again from 00:21 and keep the pause before the support link.",
        ),
        "/studio/:tool" if named("tool") == Some("captions") => (
            "Captions  /  Branch tour, English",
            "Eighteen captions are timed. Caption 09 stays up for one second and needs two. Spell out the support desk's name instead of its abbreviation.",
        ),
        "/studio/edit/:card_id" if named("card_id") == Some("814") => (
            "Edit notes  /  Recovery guide, cut 01",
            "00:00  Open on the locked account notice.  00:06  Show the support desk card.  00:18  Hold on the recovery steps.  00:30  End on the first successful sign-in.",
        ),
        "/copilot" => (
            "Pilot briefing  /  What could delay launch?",
            "Meridian needs one more sign-in check before Quality can approve Contract #813. Ask Identity for the successful login trace. Enablement can finish the branch guide in parallel.",
        ),
        "/knowledge/memory" => (
            "Lesson 014  /  Check expiry at the project door",
            "A planner reopened a bookmarked project after a timeout. Quality added an expired-session example to Contract #813. The lesson awaits a second branch trial before promotion to the release checklist.",
        ),
        "/studio" => (
            "Production slate  /  First day at Meridian",
            "The 45-second branch tour has approved copy and six storyboard frames. Voiceover and captions are ready. The editor still needs the recovery shot before the final accessibility review.",
        ),
        "/studio/:tool" if named("tool") == Some("storyboard") => (
            "Storyboard  /  Frame 04 of 06",
            "At 00:22, cut from the locked account notice to the recovery link. Hold for four seconds. Caption the route to branch support and keep the sample planner's address outside the frame.",
        ),
        "/studio/edit/:card_id" if named("card_id") == Some("813") => (
            "Edit notes  /  Branch tour, cut 03",
            "00:00  Welcome at the branch.  00:08  Open the workspace.  00:22  Insert the missing recovery shot.  00:26  Review the private plan.  00:45  End on the support link.",
        ),
        "/risks" => (
            "R-17  /  Locked accounts could stall onboarding",
            "Operations owns this pilot risk. Likelihood 4 x impact 5 gives 20/25 exposure. A rehearsed recovery desk targets 2 x 3, or 6/25. Review the recovery evidence with Quality in week 8.",
        ),
        "/governance" => (
            "Control AC-04  /  Private project access",
            "The Meridian review board requires evidence for all four sign-in outcomes. Three examples have passed. Identity owns the remaining check before the week 8 review. No waiver is recorded.",
        ),
        "/content" => (
            "Page 06  /  Recover your account",
            "The branch help page passed link and heading checks. QA report 12 flags a missing text alternative on the recovery screenshot. Enablement must describe the support link before publication.",
        ),
        _ => return None,
    })
}
