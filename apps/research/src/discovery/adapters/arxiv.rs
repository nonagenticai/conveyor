//! arXiv's export API (`https://export.arxiv.org/api`).
//!
//! `GET /query` answers Atom XML. Search is `search_query=all:{query}` with
//! `start`/`max_results`; a by-id lookup is `id_list=`. arXiv has no citation
//! graph, so references and citations declare `false` and are refused by the
//! router rather than answered `[]`.
//!
//! Year bounds are applied here, not sent: the API has no year parameter (the
//! archived adapter also filtered after the fact).

use quick_xml::Reader;
use quick_xml::events::Event;

use crate::discovery::adapters::{AdapterContext, collapse};
use crate::discovery::ids::{IdScheme, Identifier};
use crate::discovery::models::{Author, ExternalIds, Work};
use crate::discovery::resilience::AdapterError;

pub struct Arxiv {
    pub context: AdapterContext,
}

impl Arxiv {
    pub async fn search(
        &self,
        query: &str,
        limit: usize,
        offset: usize,
        year_min: Option<i32>,
        year_max: Option<i32>,
    ) -> Result<Vec<Work>, AdapterError> {
        let request = self.context.request("/query").query(&[
            ("search_query", format!("all:{query}")),
            ("start", offset.to_string()),
            ("max_results", limit.to_string()),
            ("sortBy", "relevance".to_string()),
            ("sortOrder", "descending".to_string()),
        ]);
        let xml = self.context.send_text(request).await?;
        let works = parse_feed(&xml).map_err(|message| AdapterError::upstream("arxiv", message))?;
        Ok(works
            .into_iter()
            .filter(|work| {
                year_min.is_none_or(|min| work.year.is_none_or(|year| year >= min))
                    && year_max.is_none_or(|max| work.year.is_none_or(|year| year <= max))
            })
            .collect())
    }

    pub async fn get(&self, id: &Identifier) -> Result<Option<Work>, AdapterError> {
        let value = match id.scheme {
            IdScheme::Arxiv => id.value.clone(),
            IdScheme::Doi => {
                // arXiv accepts no DOI lookups; a title-level match would be a
                // guess, and a guess is worse than a miss.
                return Ok(None);
            }
            _ => return Ok(None),
        };
        let request = self
            .context
            .request("/query")
            .query(&[("id_list", value), ("max_results", "1".to_string())]);
        let xml = self.context.send_text(request).await?;
        let works = parse_feed(&xml).map_err(|message| AdapterError::upstream("arxiv", message))?;
        Ok(works.into_iter().next())
    }
}

/// The fields accumulated for one `<entry>`.
#[derive(Default)]
struct Entry {
    id: String,
    title: String,
    summary: String,
    published: String,
    journal_ref: String,
    doi: String,
    authors: Vec<String>,
    pdf: Option<String>,
}

/// Append a text fragment to whichever `Entry` field the current element path
/// names.
fn push_text(entry: &mut Entry, path: &[String], value: &str) {
    match path.last().map(String::as_str) {
        Some("id") => entry.id.push_str(value),
        Some("title") => entry.title.push_str(value),
        Some("summary") => entry.summary.push_str(value),
        Some("published") => entry.published.push_str(value),
        Some("journal_ref") => entry.journal_ref.push_str(value),
        Some("doi") => entry.doi.push_str(value),
        Some("name") if path.len() >= 2 && path[path.len() - 2] == "author" => {
            entry.authors.push(value.trim().to_string());
        }
        _ => {}
    }
}

/// Parse an Atom feed into works. An `<entry>` whose title is "Error" is the
/// API's not-found marker and is dropped.
fn parse_feed(xml: &str) -> Result<Vec<Work>, String> {
    let mut reader = Reader::from_str(xml);
    let mut entries: Vec<Entry> = Vec::new();
    let mut current: Option<Entry> = None;
    let mut path: Vec<String> = Vec::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(element)) => {
                let name = element.local_name().as_ref().to_string();
                if name == "entry" {
                    current = Some(Entry::default());
                }
                path.push(name);
            }
            Ok(Event::Empty(element)) => {
                let name = element.local_name().as_ref().to_string();
                if name == "link"
                    && let Some(entry) = current.as_mut()
                    && let Ok(Some(href)) = element.try_get_attribute("href")
                    && let Ok(Some(kind)) = element.try_get_attribute("type")
                    && kind.value.as_ref().contains("pdf")
                {
                    entry.pdf = Some(href.value.as_ref().to_string());
                }
            }
            Ok(Event::Text(text)) => {
                if let Some(entry) = current.as_mut() {
                    push_text(entry, &path, &text.xml10_content());
                }
            }
            // `&amp;` and friends arrive as references, not text. Ignoring them
            // silently turns "The Goal & the Theory" into "The Goal the Theory".
            Ok(Event::GeneralRef(reference)) => {
                let Some(entry) = current.as_mut() else {
                    continue;
                };
                let value = if reference.is_char_ref() {
                    match reference.resolve_char_ref() {
                        Ok(Some(character)) => character.to_string(),
                        _ => return Err("an invalid character reference in the feed".to_string()),
                    }
                } else {
                    match reference.as_ref() {
                        "amp" => "&".to_string(),
                        "lt" => "<".to_string(),
                        "gt" => ">".to_string(),
                        "quot" => "\"".to_string(),
                        "apos" => "'".to_string(),
                        other => return Err(format!("an unknown entity '&{other};' in the feed")),
                    }
                };
                push_text(entry, &path, &value);
            }
            Ok(Event::End(element)) => {
                let name = element.local_name().as_ref().to_string();
                if name == "entry"
                    && let Some(entry) = current.take()
                {
                    entries.push(entry);
                }
                path.pop();
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(format!("not well-formed XML: {error}")),
        }
    }

    Ok(entries
        .into_iter()
        .filter(|entry| !entry.title.trim().eq_ignore_ascii_case("error"))
        .filter_map(|entry| {
            let title = collapse(&entry.title);
            if title.is_empty() {
                return None;
            }
            let arxiv_id = entry
                .id
                .rsplit('/')
                .next()
                .map(str::to_string)
                .filter(|id| !id.is_empty());
            let ids = ExternalIds {
                doi: (!entry.doi.trim().is_empty()).then(|| entry.doi.clone()),
                arxiv: arxiv_id,
                ..ExternalIds::default()
            };
            let mut work = Work::new("arxiv", ids, title);
            work.abstract_text = Some(collapse(&entry.summary)).filter(|text| !text.is_empty());
            work.year = entry
                .published
                .get(0..4)
                .and_then(|year| year.parse::<i32>().ok());
            work.venue = Some(collapse(&entry.journal_ref)).filter(|venue| !venue.is_empty());
            work.authors = entry.authors.iter().map(Author::new).collect();
            work.url = entry.pdf;
            Some(work)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom" xmlns:arxiv="http://arxiv.org/schemas/atom">
  <entry>
    <id>http://arxiv.org/abs/2101.00001v3</id>
    <published>2021-01-01T00:00:00Z</published>
    <title>The Goal &amp; the Theory</title>
    <summary>  A short abstract.  </summary>
    <author><name>Eliyahu Goldratt</name></author>
    <arxiv:doi>10.1000/ABC</arxiv:doi>
    <link href="http://arxiv.org/pdf/2101.00001v3" type="application/pdf"/>
  </entry>
</feed>"#;

    #[test]
    fn the_feed_parses_with_its_namespaced_fields() {
        let works = parse_feed(FEED).expect("feed");
        assert_eq!(works.len(), 1);
        let work = &works[0];
        assert_eq!(work.title, "The Goal & the Theory");
        assert_eq!(work.year, Some(2021));
        assert_eq!(work.authors[0].name, "Eliyahu Goldratt");
        // Normalised at construction: the version suffix is dropped.
        assert_eq!(work.external_ids.arxiv.as_deref(), Some("2101.00001"));
        assert_eq!(work.external_ids.doi.as_deref(), Some("10.1000/abc"));
        assert_eq!(
            work.url.as_deref(),
            Some("http://arxiv.org/pdf/2101.00001v3")
        );
    }

    #[test]
    fn an_error_entry_is_not_a_work() {
        let feed = r#"<feed><entry><title>Error</title><id>x</id></entry></feed>"#;
        assert!(parse_feed(feed).expect("feed").is_empty());
    }
}
