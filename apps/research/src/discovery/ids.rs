//! Identifier normalisation.
//!
//! The archived service deduplicated on raw identifiers, so `10.1000/ABC` and
//! `https://doi.org/10.1000/abc` were two works and an arXiv version was a third.
//! Every identifier is normalised **when it is written**, never at query time,
//! so one work has one identity across all nine sources.

use crate::discovery::models::ExternalIds;

/// A recognised identifier scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdScheme {
    Doi,
    Arxiv,
    Pmid,
    S2,
    OpenAlex,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identifier {
    pub scheme: IdScheme,
    pub value: String,
}

/// Strip the transport prefixes a DOI may arrive with.
pub fn normalise_doi(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let lowered = trimmed.to_ascii_lowercase();
    let stripped = lowered
        .strip_prefix("https://doi.org/")
        .or_else(|| lowered.strip_prefix("http://doi.org/"))
        .or_else(|| lowered.strip_prefix("https://dx.doi.org/"))
        .or_else(|| lowered.strip_prefix("http://dx.doi.org/"))
        .or_else(|| lowered.strip_prefix("doi:"))
        .unwrap_or(&lowered)
        .trim();
    if stripped.is_empty() || stripped.contains(' ') {
        return None;
    }
    Some(stripped.to_string())
}

/// An arXiv id without its version suffix (`2101.00001v3` → `2101.00001`).
pub fn normalise_arxiv(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let lowered = trimmed.to_ascii_lowercase();
    let stripped = lowered
        .strip_prefix("https://arxiv.org/abs/")
        .or_else(|| lowered.strip_prefix("http://arxiv.org/abs/"))
        .or_else(|| lowered.strip_prefix("arxiv:"))
        .unwrap_or(&lowered)
        .trim();
    if stripped.is_empty() {
        return None;
    }
    let without_version = match stripped.rfind('v') {
        Some(index)
            if stripped[index + 1..]
                .chars()
                .all(|character| character.is_ascii_digit())
                && index + 1 < stripped.len() =>
        {
            &stripped[..index]
        }
        _ => stripped,
    };
    Some(without_version.to_string())
}

/// A short OpenAlex id (`https://openalex.org/W123` → `W123`).
pub fn normalise_openalex(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let lowered = trimmed.to_ascii_lowercase();
    let stripped = lowered
        .strip_prefix("https://openalex.org/")
        .or_else(|| lowered.strip_prefix("http://openalex.org/"))
        .or_else(|| lowered.strip_prefix("openalex:"))
        .unwrap_or(&lowered)
        .trim();
    if stripped.is_empty() {
        return None;
    }
    Some(stripped.to_ascii_uppercase())
}

/// `pmid:123` / `123` → `123`.
pub fn normalise_pmid(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let stripped = trimmed
        .to_ascii_lowercase()
        .strip_prefix("pmid:")
        .map(str::to_string)
        .unwrap_or_else(|| trimmed.to_string());
    if stripped.is_empty() || !stripped.chars().all(|character| character.is_ascii_digit()) {
        return None;
    }
    Some(stripped)
}

/// A Semantic Scholar paper id is an opaque 40-character hex digest.
pub fn normalise_s2(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lowered = trimmed.to_ascii_lowercase();
    let stripped = lowered.strip_prefix("s2:").unwrap_or(&lowered);
    Some(stripped.to_string())
}

/// Parse any identifier the routes accept: a scheme prefix, a bare DOI, a bare
/// arXiv id, a DOI URL or a short OpenAlex id.
pub fn parse(raw: &str) -> Option<Identifier> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lowered = trimmed.to_ascii_lowercase();
    if let Some(rest) = lowered.strip_prefix("doi:") {
        return normalise_doi(rest).map(|value| Identifier {
            scheme: IdScheme::Doi,
            value,
        });
    }
    if let Some(rest) = lowered.strip_prefix("arxiv:") {
        return normalise_arxiv(rest).map(|value| Identifier {
            scheme: IdScheme::Arxiv,
            value,
        });
    }
    if let Some(rest) = lowered.strip_prefix("pmid:") {
        return normalise_pmid(rest).map(|value| Identifier {
            scheme: IdScheme::Pmid,
            value,
        });
    }
    if let Some(rest) = lowered.strip_prefix("openalex:") {
        return normalise_openalex(rest).map(|value| Identifier {
            scheme: IdScheme::OpenAlex,
            value,
        });
    }
    if let Some(rest) = lowered.strip_prefix("s2:") {
        return normalise_s2(rest).map(|value| Identifier {
            scheme: IdScheme::S2,
            value,
        });
    }
    if lowered.starts_with("10.") || lowered.contains("doi.org/") {
        return normalise_doi(trimmed).map(|value| Identifier {
            scheme: IdScheme::Doi,
            value,
        });
    }
    if lowered.len() > 1
        && lowered.starts_with('w')
        && lowered[1..].chars().all(|c| c.is_ascii_digit())
    {
        return normalise_openalex(trimmed).map(|value| Identifier {
            scheme: IdScheme::OpenAlex,
            value,
        });
    }
    if lowered.starts_with("arxiv.org/") || lowered.contains('.') && !lowered.contains('/') {
        return normalise_arxiv(trimmed).map(|value| Identifier {
            scheme: IdScheme::Arxiv,
            value,
        });
    }
    normalise_pmid(trimmed).map(|value| Identifier {
        scheme: IdScheme::Pmid,
        value,
    })
}

/// The normalised identifier set for a work, from whatever the source returned.
pub fn normalise_ids(ids: &ExternalIds) -> ExternalIds {
    ExternalIds {
        doi: ids.doi.as_deref().and_then(normalise_doi),
        arxiv: ids.arxiv.as_deref().and_then(normalise_arxiv),
        pmid: ids.pmid.as_deref().and_then(normalise_pmid),
        s2: ids.s2.as_deref().and_then(normalise_s2),
        openalex: ids.openalex.as_deref().and_then(normalise_openalex),
        source_ids: ids.source_ids.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_doi_is_one_work_in_every_spelling() {
        for raw in [
            "10.1038/NATURE12373",
            "https://doi.org/10.1038/nature12373",
            "doi:10.1038/nature12373",
            " http://dx.doi.org/10.1038/NATURE12373 ",
        ] {
            assert_eq!(
                normalise_doi(raw).as_deref(),
                Some("10.1038/nature12373"),
                "{raw}"
            );
        }
    }

    #[test]
    fn an_arxiv_version_is_the_same_work() {
        for raw in [
            "2101.00001v3",
            "arXiv:2101.00001v2",
            "https://arxiv.org/abs/2101.00001v1",
        ] {
            assert_eq!(normalise_arxiv(raw).as_deref(), Some("2101.00001"), "{raw}");
        }
        // A title-ish id with a v that is not a version is left alone.
        assert_eq!(
            normalise_arxiv("solv-int/9901001v2").as_deref(),
            Some("solv-int/9901001")
        );
    }

    #[test]
    fn the_routes_accept_every_spelling_of_an_id() {
        assert_eq!(
            parse("doi:10.1000/XYZ").map(|id| id.value),
            Some("10.1000/xyz".to_string())
        );
        assert_eq!(
            parse("10.1000/XYZ").map(|id| (id.scheme, id.value)),
            Some((IdScheme::Doi, "10.1000/xyz".to_string()))
        );
        assert_eq!(
            parse("W2741809807").map(|id| (id.scheme, id.value)),
            Some((IdScheme::OpenAlex, "W2741809807".to_string()))
        );
        assert_eq!(
            parse("12345678").map(|id| (id.scheme, id.value)),
            Some((IdScheme::Pmid, "12345678".to_string()))
        );
        assert_eq!(
            parse("2101.00001v2").map(|id| (id.scheme, id.value)),
            Some((IdScheme::Arxiv, "2101.00001".to_string()))
        );
    }

    #[test]
    fn a_pmid_is_digits_only() {
        assert_eq!(normalise_pmid("pmid:42").as_deref(), Some("42"));
        assert!(normalise_pmid("W42").is_none());
    }

    #[test]
    fn two_sources_spelling_one_doi_intersect_after_normalisation() {
        let left = normalise_ids(&ExternalIds {
            doi: Some("https://doi.org/10.1000/ABC".to_string()),
            ..ExternalIds::default()
        });
        let right = normalise_ids(&ExternalIds {
            doi: Some("10.1000/abc".to_string()),
            ..ExternalIds::default()
        });
        assert!(left.intersects(&right));
    }
}
