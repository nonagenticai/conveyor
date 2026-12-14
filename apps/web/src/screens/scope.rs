//! The shared scope header: the portfolio → programme → project path a reader stands on, the
//! measured counts the surface carries, and the links that keep the scope when moving to another
//! destination (SPEC_V2 §10.5.1: one route, one URL state).
//!
//! Nothing here is coloured or derived: a chip is a count the caller measured, a link is a route
//! the destination already serves, and a path entry is a scope the caller has a name for.

use leptos::prelude::*;
use leptos_router::components::A;

/// The page-wide scope header.
///
/// `path` is the breadcrumb from the widest scope to this one, each entry a `(label, href)`.
/// `chips` are measured `(label, value)` counts; an empty vector renders no chip row. `links`
/// are the scope-preserving `(label, href)` controls (for example Outputs carrying
/// `programme=<id>`); an empty vector renders no control row.
#[component]
pub fn ScopeHeader(
    path: Vec<(String, String)>,
    title: String,
    subtitle: String,
    #[prop(default = Vec::new())] chips: Vec<(String, String)>,
    #[prop(default = Vec::new())] links: Vec<(String, String)>,
) -> impl IntoView {
    let has_chips = !chips.is_empty();
    let has_links = !links.is_empty();
    let crumb_count = path.len();
    view! {
        <header class="scope-head" data-testid="scope-header">
            <nav class="crumbs" aria-label="Scope path">
                {path
                    .into_iter()
                    .enumerate()
                    .map(|(index, (label, href))| {
                        let last = index + 1 == crumb_count;
                        view! {
                            <A href=href>{label}</A>
                            {(!last).then(|| view! { <span class="slash">"/"</span> })}
                        }
                    })
                    .collect_view()}
            </nav>
            <div class="page-head">
                <div>
                    <h2>{title}</h2>
                    <p class="muted">{subtitle}</p>
                </div>
                {has_links
                    .then(|| {
                        view! {
                            <div class="row">
                                {links
                                    .into_iter()
                                    .map(|(label, href)| view! {
                                        <A href=href attr:class="btn small">{label}</A>
                                    })
                                    .collect_view()}
                            </div>
                        }
                    })}
            </div>
            {has_chips
                .then(|| {
                    view! {
                        <div class="scope-chips" data-testid="scope-chips">
                            {chips
                                .into_iter()
                                .map(|(label, value)| view! {
                                    <span class="chip" data-testid="scope-chip">
                                        <span class="ck">{label}</span>
                                        <strong class="cv">{value}</strong>
                                    </span>
                                })
                                .collect_view()}
                        </div>
                    }
                })}
        </header>
    }
}
