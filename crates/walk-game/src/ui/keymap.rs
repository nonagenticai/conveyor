//! The shell's keyboard map (F-UI4), as data.
//!
//! The HUD renders this table and the e2e spec asserts against it, so the help text and the
//! bindings cannot drift apart silently: every shortcut the shell implements is listed here,
//! and the native test below fails if a binding loses its description. The Bevy side reads the
//! codes; this module only names them.

/// One binding: the keys the player presses and what they do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shortcut {
    /// The key label as the HUD shows it.
    pub keys: &'static str,
    /// What the keys do.
    pub action: &'static str,
}

/// Every binding the shell implements, in help order.
pub const SHORTCUTS: &[Shortcut] = &[
    Shortcut {
        keys: "Ctrl/Cmd+Shift+P",
        action: "Palette: search every floor, room and command (Ctrl/Cmd+K is an alias)",
    },
    Shortcut {
        keys: "F3",
        action: "Floor directory: pick a floor, then a room",
    },
    Shortcut {
        keys: "F2",
        action: "UI lab: every widget family, live",
    },
    Shortcut {
        keys: "Tab / Shift+Tab",
        action: "Move focus between controls",
    },
    Shortcut {
        keys: "Up / Down",
        action: "Move within a list or the palette results",
    },
    Shortcut {
        keys: "Enter / Space",
        action: "Activate the focused control or row",
    },
    Shortcut {
        keys: "PageUp / PageDown",
        action: "Choose a floor in the lift or take the navigation shortcut",
    },
    Shortcut {
        keys: "WASD / drag / wheel",
        action: "Walk, look and zoom the world",
    },
    Shortcut {
        keys: "C",
        action: "Hide or show walking controls. Tap the view to restore them",
    },
    Shortcut {
        keys: "Hold Z / X",
        action: "Magnify the view or switch shoulders in third person",
    },
    Shortcut {
        keys: "E / V",
        action: "Use the current interaction or switch the camera view",
    },
    Shortcut {
        keys: "[ / ]",
        action: "Zoom the interface",
    },
    Shortcut {
        keys: "F4",
        action: "Toggle high contrast",
    },
    Shortcut {
        keys: "Esc",
        action: "Close the open sheet or dialog",
    },
];

/// The help lines the HUD shows, one per binding.
pub fn help() -> Vec<String> {
    SHORTCUTS
        .iter()
        .map(|shortcut| format!("{} · {}", shortcut.keys, shortcut.action))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_binding_is_described_and_unique() {
        let mut keys = BTreeSet::new();
        for shortcut in SHORTCUTS {
            assert!(!shortcut.keys.trim().is_empty());
            assert!(!shortcut.action.trim().is_empty());
            assert!(
                keys.insert(shortcut.keys),
                "duplicate binding {}",
                shortcut.keys
            );
        }
        assert!(SHORTCUTS.len() >= 8);
    }

    #[test]
    fn the_shell_entrances_are_bound() {
        let has = |keys: &str| SHORTCUTS.iter().any(|shortcut| shortcut.keys == keys);
        assert!(has("Ctrl/Cmd+Shift+P"), "the palette shortcut is missing");
        assert!(has("F3"), "the floor directory shortcut is missing");
        assert!(has("F2"), "the UI lab shortcut is missing");
        assert!(has("F4"), "the contrast shortcut is missing");
        assert!(has("[ / ]"), "the zoom shortcut is missing");
    }

    #[test]
    fn help_lists_every_binding() {
        let lines = help();
        assert_eq!(lines.len(), SHORTCUTS.len());
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with("Ctrl/Cmd+Shift+P · Palette"))
        );
    }
}
