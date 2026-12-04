//! The command palette's model (F-UI4): entries and their ranking (P4.2).
//!
//! The palette is the shell's keyboard path to every floor, room and record without moving the
//! avatar. The entries are data — floors and rooms from the building, plus the shell's own
//! commands — and the ranking is pure, so it is asserted natively. The Bevy side owns only the
//! input box and the result list.

/// What activating an entry does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteKind {
    /// Change the active floor.
    Floor,
    /// Open the room's record (its work sheet), changing floor first when needed.
    Room,
    /// Run a shell command.
    Command,
}

impl PaletteKind {
    /// The label the result row shows.
    pub fn label(self) -> &'static str {
        match self {
            Self::Floor => "floor",
            Self::Room => "room",
            Self::Command => "command",
        }
    }
}

/// One palette result.
#[derive(Debug, Clone, PartialEq)]
pub struct PaletteEntry {
    /// The stable key: `floor:<index>`, `room:<id>` or `command:<slug>`.
    pub key: String,
    /// What activation does.
    pub kind: PaletteKind,
    /// The primary line.
    pub title: String,
    /// The secondary line (empty when there is none).
    pub subtitle: String,
}

impl PaletteEntry {
    /// Builds an entry from its parts.
    pub fn new(
        key: impl Into<String>,
        kind: PaletteKind,
        title: impl Into<String>,
        subtitle: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            kind,
            title: title.into(),
            subtitle: subtitle.into(),
        }
    }
}

/// How well an entry matches a query; lower is better, `None` is no match.
///
/// 0 — the title starts with the query; 1 — a word in the title starts with it; 2 — the title
/// contains it; 3 — the subtitle contains it. Matching is ASCII-case-insensitive, like the JS
/// palette's `toLowerCase().includes()`.
pub fn rank(entry: &PaletteEntry, query: &str) -> Option<u8> {
    let query = query.trim().to_ascii_lowercase();
    if query.is_empty() {
        return Some(9);
    }
    let title = entry.title.to_ascii_lowercase();
    if title.starts_with(&query) {
        return Some(0);
    }
    if title
        .split(|ch: char| !ch.is_alphanumeric())
        .any(|word| !word.is_empty() && word.starts_with(&query))
    {
        return Some(1);
    }
    if title.contains(&query) {
        return Some(2);
    }
    if entry.subtitle.to_ascii_lowercase().contains(&query) {
        return Some(3);
    }
    None
}

/// The entries matching the query, best first, ties in entry order.
pub fn filter(entries: &[PaletteEntry], query: &str) -> Vec<usize> {
    let mut ranked: Vec<(u8, usize)> = entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| rank(entry, query).map(|rank| (rank, index)))
        .collect();
    ranked.sort_by_key(|(rank, index)| (*rank, *index));
    ranked.into_iter().map(|(_, index)| index).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries() -> Vec<PaletteEntry> {
        vec![
            PaletteEntry::new(
                "command:palette",
                PaletteKind::Command,
                "Open the palette",
                "Shell",
            ),
            PaletteEntry::new(
                "floor:8",
                PaletteKind::Floor,
                "B3 — Basement 3",
                "Hardware intelligence",
            ),
            PaletteEntry::new(
                "floor:0",
                PaletteKind::Floor,
                "S2 — Strategic 2",
                "Executive strategy",
            ),
            PaletteEntry::new(
                "room:b3-rack",
                PaletteKind::Room,
                "Hardware rack",
                "B3 · server",
            ),
            PaletteEntry::new(
                "room:ceo",
                PaletteKind::Room,
                "Executive council",
                "S2 · council",
            ),
        ]
    }

    #[test]
    fn an_empty_query_returns_every_entry_in_order() {
        let entries = entries();
        assert_eq!(filter(&entries, ""), vec![0, 1, 2, 3, 4]);
        assert_eq!(filter(&entries, "   "), vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn a_title_prefix_outranks_a_substring() {
        let entries = entries();
        // "B3" is the title prefix of floor:8 and only a subtitle substring of the rack.
        assert_eq!(filter(&entries, "b3"), vec![1, 3]);
        // "hard", "basement" and "executive" all live in subtitles of different entries.
        let found = filter(&entries, "basement");
        assert_eq!(found, vec![1]);
        assert_eq!(filter(&entries, "hardware"), vec![3, 1]);
    }

    #[test]
    fn matching_is_case_insensitive() {
        let entries = entries();
        assert_eq!(filter(&entries, "OPEN"), vec![0]);
        // The council's title starts with "executive"; S2's subtitle only contains it.
        assert_eq!(filter(&entries, "executive"), vec![4, 2]);
    }

    #[test]
    fn a_word_prefix_outranks_a_mid_word_substring() {
        let entries = vec![
            PaletteEntry::new("a", PaletteKind::Room, "Board room", ""),
            PaletteEntry::new("b", PaletteKind::Room, "Second board", ""),
            PaletteEntry::new("c", PaletteKind::Room, "Cable run", ""),
            PaletteEntry::new("d", PaletteKind::Room, "Scoreboard", ""),
        ];
        // "board": a starts with it (0), b has the word "board" (1), d contains it mid-word (2).
        assert_eq!(filter(&entries, "board"), vec![0, 1, 3]);
        // "cable": c starts with it; none of the others match.
        assert_eq!(filter(&entries, "cable"), vec![2]);
    }

    #[test]
    fn no_match_is_empty() {
        assert!(filter(&entries(), "zzz").is_empty());
    }
}
