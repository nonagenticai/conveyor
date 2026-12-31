//! Fictional Meridian examples for catalog routes without a read block.
//! Match catalog templates only, never interpolate a visitor's route or input.
pub fn brief(path: &str) -> Option<(&'static str, &'static str)> {
    Some(match path {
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
        "/studio/:tool" => (
            "Storyboard  /  Frame 04 of 06",
            "At 00:22, cut from the locked account notice to the recovery link. Hold for four seconds. Caption the route to branch support and keep the sample planner's address outside the frame.",
        ),
        "/studio/edit/:card_id" => (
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
