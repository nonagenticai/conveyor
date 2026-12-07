//! Cross-source deduplication.
//!
//! The archived service compared raw identifiers, so the same paper from two
//! sources stayed two rows. Here every work is already normalised
//! ([`crate::discovery::models::Work::new`]), and two works are one work when
//! they share any normalised identifier. Fields merge first-non-empty; every
//! contributing source is named.

use crate::discovery::models::Work;

/// Merge per-source batches into one deduplicated list, in first-seen order.
///
/// The union is transitive: if A shares a DOI with C and B shares an arXiv id
/// with C, A, B and C are one work. A pairwise first-match merge would leave
/// that as two rows, which is exactly the archived defect in a new shape.
pub fn merge(batches: impl IntoIterator<Item = (String, Vec<Work>)>) -> Vec<Work> {
    let mut merged: Vec<Work> = Vec::new();
    for (_source, works) in batches {
        for work in works {
            let matches: Vec<usize> = merged
                .iter()
                .enumerate()
                .filter(|(_, existing)| existing.external_ids.intersects(&work.external_ids))
                .map(|(index, _)| index)
                .collect();
            if matches.is_empty() {
                merged.push(work);
                continue;
            }
            let mut base = matches[0];
            // Remove every other matching row (highest index first so the
            // remaining indices stay valid), absorbing it into the base.
            for index in matches.iter().skip(1).rev().copied() {
                let other = merged.remove(index);
                if index < base {
                    base -= 1;
                }
                absorb(&mut merged[base], other);
            }
            absorb(&mut merged[base], work);
            // The absorbed identifiers may now join rows the first scan did not
            // match; close over that until nothing more joins.
            while let Some(index) = merged.iter().enumerate().position(|(index, other)| {
                index != base && other.external_ids.intersects(&merged[base].external_ids)
            }) {
                let other = merged.remove(index);
                let base_now = if index < base { base - 1 } else { base };
                base = base_now;
                absorb(&mut merged[base], other);
            }
        }
    }
    merged
}

/// Fold `incoming` into `existing`: identifiers and scalar fields only where
/// the existing work is missing them, and every source is named once.
fn absorb(existing: &mut Work, incoming: Work) {
    existing.external_ids.fill_from(&incoming.external_ids);
    if existing.title.trim().is_empty() {
        existing.title = incoming.title;
    }
    if existing.authors.is_empty() {
        existing.authors = incoming.authors;
    }
    if existing.year.is_none() {
        existing.year = incoming.year;
    }
    if existing.abstract_text.is_none() {
        existing.abstract_text = incoming.abstract_text;
    }
    if existing.venue.is_none() {
        existing.venue = incoming.venue;
    }
    if existing.citation_count.is_none() {
        existing.citation_count = incoming.citation_count;
    }
    if existing.url.is_none() {
        existing.url = incoming.url;
    }
    for source in incoming.sources {
        if !existing.sources.contains(&source) {
            existing.sources.push(source);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::models::{ExternalIds, Work};

    fn work(source: &str, doi: Option<&str>, arxiv: Option<&str>, title: &str) -> Work {
        Work::new(
            source,
            ExternalIds {
                doi: doi.map(str::to_string),
                arxiv: arxiv.map(str::to_string),
                ..ExternalIds::default()
            },
            title.to_string(),
        )
    }

    #[test]
    fn one_doi_from_two_sources_is_one_work_naming_both() {
        let merged = merge([
            (
                "semantic_scholar".to_string(),
                vec![work(
                    "semantic_scholar",
                    Some("10.1000/ABC"),
                    None,
                    "The Goal",
                )],
            ),
            (
                "crossref".to_string(),
                vec![work(
                    "crossref",
                    Some("https://doi.org/10.1000/abc"),
                    None,
                    "",
                )],
            ),
        ]);
        assert_eq!(merged.len(), 1);
        assert_eq!(
            merged[0].sources,
            vec!["semantic_scholar".to_string(), "crossref".to_string()]
        );
        assert_eq!(merged[0].id, "doi:10.1000/abc");
    }

    #[test]
    fn a_doi_and_an_arxiv_id_for_one_work_merge_through_a_third_source() {
        // Source A knows the DOI, source B knows the arXiv id, and source C
        // knows both: the first two are not the same work until C joins them.
        let merged = merge([
            (
                "a".to_string(),
                vec![work("a", Some("10.1/x"), None, "Paper")],
            ),
            (
                "b".to_string(),
                vec![work("b", None, Some("2101.00001v2"), "Paper")],
            ),
            (
                "c".to_string(),
                vec![work("c", Some("10.1/X"), Some("2101.00001"), "Paper")],
            ),
        ]);
        assert_eq!(merged.len(), 1, "the shared source joins them");
        assert_eq!(merged[0].sources.len(), 3);
    }

    #[test]
    fn merging_never_overwrites_a_value() {
        let mut first = work("a", Some("10.1/x"), None, "First title");
        first.year = Some(2000);
        let second = work("b", Some("10.1/x"), None, "Second title");
        let merged = merge([
            ("a".to_string(), vec![first]),
            ("b".to_string(), vec![second]),
        ]);
        assert_eq!(merged[0].title, "First title");
        assert_eq!(merged[0].year, Some(2000));
    }
}
