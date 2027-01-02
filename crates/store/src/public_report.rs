//! What the public projection left out, in numbers.
//!
//! The report of a build names tables, places of fields and kinds of rows, and counts rows. It
//! never holds a value, a title or a name, and it is not part of the published data.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The numbers of one build of the projection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PublicReport {
    /// Fields that no list names: `(table, place of the field)` and the rows that have it.
    unknown_fields: BTreeMap<(&'static str, String), BTreeSet<String>>,
    /// Tables that refer to a card and that nobody classified, with the number of their rows, or
    /// nothing when the reader of the projection may not read the table.
    pub unclassified_tables: BTreeMap<String, Option<u64>>,
    /// Rows that are published without their text, per kind.
    pub without_text: BTreeMap<&'static str, usize>,
}

impl PublicReport {
    /// Record that `row` of `table` has a field at `place` that no list names.
    pub(crate) fn unknown_field(&mut self, table: &'static str, place: &str, row: &str) {
        self.unknown_fields
            .entry((table, printable(place)))
            .or_default()
            .insert(row.to_owned());
    }

    /// The unknown fields as `(table, place, number of rows)`.
    pub fn unknown_fields(&self) -> Vec<(&str, &str, usize)> {
        self.unknown_fields
            .iter()
            .map(|((table, place), rows)| (*table, place.as_str(), rows.len()))
            .collect()
    }
}

/// A place whose every part looks like the name of a field. A key that is a sentence or an
/// address is a value, so it is not repeated.
fn printable(place: &str) -> String {
    place
        .split('.')
        .map(|part| {
            let name = part.trim_end_matches("[]");
            let is_name = name == "<key>"
                || (name.len() <= 40
                    && name.bytes().all(|byte| {
                        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_'
                    }));
            if is_name {
                part.to_owned()
            } else {
                "<another key>".to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(".")
}

impl fmt::Display for PublicReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "public projection: rows without text")?;
        for (kind, rows) in &self.without_text {
            writeln!(f, "  {kind}: {rows}")?;
        }
        writeln!(
            f,
            "public projection: unknown fields {}",
            self.unknown_fields.len()
        )?;
        for (table, place, rows) in self.unknown_fields() {
            writeln!(f, "  {table} {place}: {rows} row(s)")?;
        }
        writeln!(
            f,
            "public projection: unclassified tables {}",
            self.unclassified_tables.len()
        )?;
        for (table, rows) in &self.unclassified_tables {
            match rows {
                Some(rows) => writeln!(f, "  {table}: {rows} row(s)")?,
                None => writeln!(f, "  {table}: not readable")?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::PublicReport;

    #[test]
    fn a_report_counts_rows_and_repeats_no_value() {
        let mut report = PublicReport::default();
        for row in ["r1", "r2", "r2"] {
            report.unknown_field("approval.meta", ".evidence[].brand_new", row);
        }
        report.unknown_field("approval.meta", ".A Made-Up Name", "r1");
        report
            .unclassified_tables
            .insert("a_table".to_owned(), Some(3));
        assert_eq!(
            report.unknown_fields(),
            [
                ("approval.meta", ".<another key>", 1),
                ("approval.meta", ".evidence[].brand_new", 2),
            ]
        );
        let text = report.to_string();
        assert!(
            text.contains("  approval.meta .evidence[].brand_new: 2 row(s)\n"),
            "{text}"
        );
        assert!(text.contains("  a_table: 3 row(s)\n"), "{text}");
        assert!(!text.contains("Made-Up"), "{text}");
    }
}
