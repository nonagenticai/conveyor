//! The design tokens the Bevy UI paints with (F-UI4, plan §7.1 `bevy/ui`).
//!
//! The standard set is the game's cinematic direction (#1379): near-black glass surfaces, warm
//! off-white ink, a hot accent, gold focus. It is data, not styling code, so the contrast ratios
//! are asserted natively — this module compiles without the renderer — and the same numbers feed
//! the Bevy painters and the `ui_json` status surface.
//!
//! Two complete token sets exist: the standard cinematic direction and a high-contrast set
//! (black surfaces, white ink, gold focus) selected by the shell's contrast control. Nothing
//! reads a raw hex outside this module.

/// A colour in sRGB with straight alpha, 0–1 per channel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    /// An opaque colour.
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// A colour with straight alpha.
    pub const fn with_alpha(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Parses `#rrggbb` (an optional leading `#`) into an opaque colour.
    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.strip_prefix('#').unwrap_or(hex);
        if hex.len() != 6 {
            return None;
        }
        let channel = |i: usize| {
            u8::from_str_radix(&hex[i..i + 2], 16)
                .ok()
                .map(|value| value as f32 / 255.0)
        };
        Some(Self::rgb(channel(0)?, channel(2)?, channel(4)?))
    }

    /// WCAG 2.x relative luminance of the colour (alpha ignored: every token is opaque or a
    /// known overlay, and the contrast tests only ever compare opaque pairs).
    pub fn relative_luminance(&self) -> f32 {
        let linear = |channel: f32| {
            if channel <= 0.039_28 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }

    /// The WCAG 2.x contrast ratio between two opaque colours (1.0–21.0).
    pub fn contrast_ratio(&self, other: &Self) -> f32 {
        let (a, b) = (self.relative_luminance(), other.relative_luminance());
        let (light, dark) = if a >= b { (a, b) } else { (b, a) };
        (light + 0.05) / (dark + 0.05)
    }
}

/// Which token set is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Contrast {
    /// The parchment/teal direction of the mock.
    #[default]
    Normal,
    /// Black surfaces, white ink, gold focus.
    High,
}

impl Contrast {
    /// The label the status surface publishes.
    pub fn code(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::High => "high",
        }
    }

    /// The other set, for the shell's toggle.
    pub fn toggled(self) -> Self {
        match self {
            Self::Normal => Self::High,
            Self::High => Self::Normal,
        }
    }
}

/// The design tokens: every colour, size and spacing value the UI paints with.
///
/// Sizes are logical pixels; the shell's zoom multiplies them through Bevy's `UiScale`, so the
/// tokens themselves never change with zoom.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    /// Body ink on a panel.
    pub ink: Rgba,
    /// Secondary ink (hints, captions).
    pub muted: Rgba,
    /// The accent used for eyebrows and the selected state (sunset pink).
    pub accent: Rgba,
    /// The secondary accent (sea-glass cyan): the location plate and live marks.
    pub accent_secondary: Rgba,
    /// The warm middle of the shell header gradient.
    pub sunset: Rgba,
    /// Refusal and destructive ink.
    pub danger: Rgba,
    /// Success ink.
    pub success: Rgba,
    /// The panel surface.
    pub panel: Rgba,
    /// A panel's border.
    pub panel_border: Rgba,
    /// The input surface.
    pub field: Rgba,
    /// An input's border.
    pub field_border: Rgba,
    /// A default button's surface.
    pub button: Rgba,
    /// A primary button's surface.
    pub button_primary: Rgba,
    /// A destructive button's surface.
    pub button_danger: Rgba,
    /// The HUD bar (the mock's wood).
    pub wood: Rgba,
    /// The HUD bar's dark end.
    pub wood_dark: Rgba,
    /// Text on the HUD bar.
    pub parchment: Rgba,
    /// The focus ring.
    pub focus: Rgba,
    /// The modal backdrop (alpha-blended over the world).
    pub backdrop: Rgba,
    /// The corner radius.
    pub radius: f32,
    /// The spacing scale, small to large: 4, 8, 12, 16, 24, 32.
    pub space: [f32; 6],
    /// Small caps eyebrow size.
    pub font_eyebrow: f32,
    /// Panel title size.
    pub font_title: f32,
    /// Subtitle size.
    pub font_subtitle: f32,
    /// Body size.
    pub font_body: f32,
    /// Hint and caption size.
    pub font_hint: f32,
    /// Button and label size.
    pub font_button: f32,
}

impl Tokens {
    /// The standard direction: the game's cinematic dark direction (#1379).
    pub fn standard() -> Self {
        Self {
            ink: Rgba::from_hex("#f6f1e7").expect("ink"),
            muted: Rgba::from_hex("#b9c7cd").expect("muted"),
            // Hot pink, lightened until it clears the 7:1 accent-on-panel floor the native
            // contrast test enforces (#ff2e88 reads deeper but measured 5.6:1).
            accent: Rgba::from_hex("#ff69b4").expect("accent"),
            accent_secondary: Rgba::from_hex("#80e4df").expect("secondary"),
            sunset: Rgba::from_hex("#ffb275").expect("sunset"),
            danger: Rgba::from_hex("#ff8f7a").expect("danger"),
            success: Rgba::from_hex("#86e6b4").expect("success"),
            panel: Rgba::with_alpha(0.048, 0.054, 0.083, 0.96),
            panel_border: Rgba::with_alpha(1.0, 1.0, 1.0, 0.12),
            field: Rgba::with_alpha(0.060, 0.075, 0.100, 0.96),
            field_border: Rgba::with_alpha(1.0, 1.0, 1.0, 0.22),
            button: Rgba::with_alpha(0.100, 0.120, 0.150, 0.96),
            // A deep rose that keeps the parchment label at 5.8:1.
            button_primary: Rgba::from_hex("#b3204d").expect("primary"),
            button_danger: Rgba::from_hex("#8c2f22").expect("danger surface"),
            wood: Rgba::from_hex("#141920").expect("bar"),
            wood_dark: Rgba::from_hex("#100e1a").expect("bar deep"),
            parchment: Rgba::from_hex("#f7f4ef").expect("bar ink"),
            focus: Rgba::from_hex("#ffd166").expect("focus"),
            backdrop: Rgba::with_alpha(0.008, 0.010, 0.014, 0.72),
            radius: 6.0,
            space: [4.0, 8.0, 12.0, 16.0, 24.0, 32.0],
            font_eyebrow: 11.0,
            font_title: 28.0,
            font_subtitle: 15.0,
            font_body: 15.0,
            font_hint: 12.0,
            font_button: 14.0,
        }
    }

    /// The high-contrast direction: black surfaces, white ink, gold focus.
    pub fn high_contrast() -> Self {
        Self {
            ink: Rgba::from_hex("#ffffff").expect("ink"),
            muted: Rgba::from_hex("#e8e8e8").expect("muted"),
            accent: Rgba::from_hex("#ffd166").expect("accent"),
            accent_secondary: Rgba::from_hex("#7fe9ff").expect("secondary"),
            sunset: Rgba::from_hex("#ffd166").expect("sunset"),
            danger: Rgba::from_hex("#ff9a8a").expect("danger"),
            success: Rgba::from_hex("#7dffb0").expect("success"),
            panel: Rgba::with_alpha(0.0, 0.0, 0.0, 0.97),
            panel_border: Rgba::with_alpha(1.0, 0.82, 0.4, 0.9),
            field: Rgba::with_alpha(0.0, 0.0, 0.0, 0.99),
            field_border: Rgba::with_alpha(1.0, 1.0, 1.0, 0.8),
            button: Rgba::with_alpha(0.1, 0.1, 0.1, 1.0),
            button_primary: Rgba::from_hex("#0a5c4c").expect("primary"),
            button_danger: Rgba::from_hex("#7a1f12").expect("danger surface"),
            wood: Rgba::from_hex("#1a1a1a").expect("wood"),
            wood_dark: Rgba::from_hex("#000000").expect("wood dark"),
            parchment: Rgba::from_hex("#ffffff").expect("parchment"),
            focus: Rgba::from_hex("#ffd166").expect("focus"),
            backdrop: Rgba::with_alpha(0.0, 0.0, 0.0, 0.82),
            radius: 8.0,
            space: [4.0, 8.0, 12.0, 16.0, 24.0, 32.0],
            font_eyebrow: 12.0,
            font_title: 22.0,
            font_subtitle: 15.0,
            font_body: 15.0,
            font_hint: 13.0,
            font_button: 15.0,
        }
    }

    /// The token set for a contrast mode.
    pub fn for_contrast(contrast: Contrast) -> Self {
        match contrast {
            Contrast::Normal => Self::standard(),
            Contrast::High => Self::high_contrast(),
        }
    }
}

impl Default for Tokens {
    fn default() -> Self {
        Self::standard()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_parse_their_hex_colours() {
        assert_eq!(
            Rgba::from_hex("#ff8000"),
            Some(Rgba::rgb(1.0, 128.0 / 255.0, 0.0))
        );
        assert_eq!(
            Rgba::from_hex("ff8000"),
            Some(Rgba::rgb(1.0, 128.0 / 255.0, 0.0))
        );
        assert_eq!(Rgba::from_hex("#ff80"), None);
        assert_eq!(Rgba::from_hex("#gg0000"), None);
    }

    #[test]
    fn contrast_ratio_brackets_black_and_white() {
        let black = Rgba::rgb(0.0, 0.0, 0.0);
        let white = Rgba::rgb(1.0, 1.0, 1.0);
        assert!((black.contrast_ratio(&white) - 21.0).abs() < 0.01);
        assert!((black.contrast_ratio(&black) - 1.0).abs() < 0.001);
    }

    #[test]
    fn the_standard_set_meets_the_text_contrast_floor() {
        let tokens = Tokens::standard();
        // AA large / AAA body: body ink on the panel, and every ink that carries meaning.
        for (name, ink) in [
            ("ink", tokens.ink),
            ("muted", tokens.muted),
            ("accent", tokens.accent),
            ("danger", tokens.danger),
            ("success", tokens.success),
        ] {
            let ratio = ink.contrast_ratio(&tokens.panel);
            let floor = if name == "muted" { 4.5 } else { 7.0 };
            assert!(
                ratio >= floor,
                "{name} on panel is {ratio:.2}, floor {floor}"
            );
        }
        // HUD text on the wood bar.
        assert!(tokens.parchment.contrast_ratio(&tokens.wood_dark) >= 7.0);
        // Button labels on their surfaces.
        assert!(tokens.parchment.contrast_ratio(&tokens.button_primary) >= 4.5);
        assert!(tokens.parchment.contrast_ratio(&tokens.button_danger) >= 4.5);
    }

    #[test]
    fn the_high_contrast_set_never_lowers_a_ratio() {
        let standard = Tokens::standard();
        let high = Tokens::high_contrast();
        for (name, normal_ink, high_ink) in [
            ("ink", standard.ink, high.ink),
            ("muted", standard.muted, high.muted),
            ("accent", standard.accent, high.accent),
            ("danger", standard.danger, high.danger),
        ] {
            let normal_ratio = normal_ink.contrast_ratio(&standard.panel);
            let high_ratio = high_ink.contrast_ratio(&high.panel);
            assert!(
                high_ratio >= normal_ratio,
                "{name}: high {high_ratio:.2} < normal {normal_ratio:.2}"
            );
            assert!(
                high_ratio >= 7.0,
                "{name}: high contrast is {high_ratio:.2}"
            );
        }
        // The HUD keeps its floor in the high set too.
        assert!(high.parchment.contrast_ratio(&high.wood_dark) >= 7.0);
    }

    #[test]
    fn contrast_round_trips_and_codes() {
        assert_eq!(Contrast::default(), Contrast::Normal);
        assert_eq!(Contrast::Normal.toggled(), Contrast::High);
        assert_eq!(Contrast::High.toggled(), Contrast::Normal);
        assert_eq!(Contrast::High.code(), "high");
        assert_eq!(
            Tokens::for_contrast(Contrast::High),
            Tokens::high_contrast()
        );
    }
}
