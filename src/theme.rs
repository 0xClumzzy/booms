//! Curated color themes and gradient helpers.
//!
//! A [`Theme`] is a semantic palette (background, foreground, surfaces,
//! muted text, and a full accent set) so widgets can be styled by role
//! instead of by hard-coded color. Ready-made palettes cover the cozy
//! classics: Catppuccin, Gruvbox, Nord, Rosé Pine, Tokyo Night and
//! Solarized.
//!
//! ```
//! use booms::theme::Theme;
//!
//! let theme = Theme::CATPPUCCIN_MOCHA;
//! let (fg, bg) = theme.canvas(); // pass to App::set_canvas_colors
//! let accent = theme.paint(theme.purple);
//! # let _ = (fg, bg, accent);
//! ```

use crate::anim::Interpolate;
use crate::style::{Color, Style};

/// A named, semantic color palette for a TUI.
///
/// Colors are stored by role: [`bg`](Theme::bg) / [`fg`](Theme::fg) for the
/// canvas, `surface` / `overlay` for layered panels, `muted` / `subtle` for
/// secondary text, and the accent hues (`red` … `pink`) for highlights.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Theme {
    /// Human-readable palette name.
    pub name: &'static str,
    /// Canvas background.
    pub bg: Color,
    /// Primary text.
    pub fg: Color,
    /// A raised surface (panel background).
    pub surface: Color,
    /// A floating surface (popup background).
    pub overlay: Color,
    /// Secondary text.
    pub muted: Color,
    /// Tertiary text / disabled.
    pub subtle: Color,
    /// The signature accent of the theme.
    pub accent: Color,
    pub red: Color,
    pub orange: Color,
    pub yellow: Color,
    pub green: Color,
    pub cyan: Color,
    pub blue: Color,
    pub purple: Color,
    pub pink: Color,
}

impl Theme {
    /// Catppuccin Mocha: the warm dark "noctalia" palette booms' examples use.
    pub const CATPPUCCIN_MOCHA: Theme = Theme {
        name: "catppuccin-mocha",
        bg: Color::Rgb(30, 30, 46),
        fg: Color::Rgb(205, 214, 244),
        surface: Color::Rgb(49, 50, 68),
        overlay: Color::Rgb(69, 71, 90),
        muted: Color::Rgb(166, 173, 200),
        subtle: Color::Rgb(108, 112, 134),
        accent: Color::Rgb(203, 166, 247),
        red: Color::Rgb(243, 139, 168),
        orange: Color::Rgb(250, 179, 135),
        yellow: Color::Rgb(249, 226, 175),
        green: Color::Rgb(166, 227, 161),
        cyan: Color::Rgb(148, 226, 213),
        blue: Color::Rgb(137, 180, 250),
        purple: Color::Rgb(203, 166, 247),
        pink: Color::Rgb(245, 194, 231),
    };

    /// Catppuccin Latte: the soft light counterpart to Mocha.
    pub const CATPPUCCIN_LATTE: Theme = Theme {
        name: "catppuccin-latte",
        bg: Color::Rgb(239, 241, 245),
        fg: Color::Rgb(76, 79, 105),
        surface: Color::Rgb(220, 224, 232),
        overlay: Color::Rgb(188, 192, 204),
        muted: Color::Rgb(140, 143, 161),
        subtle: Color::Rgb(156, 160, 176),
        accent: Color::Rgb(136, 57, 239),
        red: Color::Rgb(210, 15, 57),
        orange: Color::Rgb(254, 100, 11),
        yellow: Color::Rgb(223, 142, 29),
        green: Color::Rgb(64, 160, 43),
        cyan: Color::Rgb(23, 146, 153),
        blue: Color::Rgb(30, 102, 245),
        purple: Color::Rgb(136, 57, 239),
        pink: Color::Rgb(234, 118, 203),
    };

    /// Gruvbox Dark: retro warm amber and moss.
    pub const GRUVBOX_DARK: Theme = Theme {
        name: "gruvbox-dark",
        bg: Color::Rgb(40, 40, 40),
        fg: Color::Rgb(235, 219, 178),
        surface: Color::Rgb(60, 56, 54),
        overlay: Color::Rgb(80, 73, 69),
        muted: Color::Rgb(146, 131, 116),
        subtle: Color::Rgb(102, 92, 84),
        accent: Color::Rgb(250, 189, 47),
        red: Color::Rgb(251, 73, 52),
        orange: Color::Rgb(254, 128, 25),
        yellow: Color::Rgb(250, 189, 47),
        green: Color::Rgb(184, 187, 38),
        cyan: Color::Rgb(142, 192, 124),
        blue: Color::Rgb(131, 165, 152),
        purple: Color::Rgb(211, 134, 155),
        pink: Color::Rgb(211, 134, 155),
    };

    /// Nord: cool arctic blues and muted frost.
    pub const NORD: Theme = Theme {
        name: "nord",
        bg: Color::Rgb(46, 52, 64),
        fg: Color::Rgb(236, 239, 244),
        surface: Color::Rgb(59, 66, 82),
        overlay: Color::Rgb(67, 76, 94),
        muted: Color::Rgb(76, 86, 106),
        subtle: Color::Rgb(97, 110, 136),
        accent: Color::Rgb(136, 192, 208),
        red: Color::Rgb(191, 97, 106),
        orange: Color::Rgb(208, 135, 112),
        yellow: Color::Rgb(235, 203, 139),
        green: Color::Rgb(163, 190, 140),
        cyan: Color::Rgb(136, 192, 208),
        blue: Color::Rgb(129, 161, 193),
        purple: Color::Rgb(180, 142, 173),
        pink: Color::Rgb(180, 142, 173),
    };

    /// Rosé Pine: dusky rose, gold and iris on deep plum.
    pub const ROSE_PINE: Theme = Theme {
        name: "rose-pine",
        bg: Color::Rgb(25, 23, 36),
        fg: Color::Rgb(224, 222, 244),
        surface: Color::Rgb(31, 29, 46),
        overlay: Color::Rgb(38, 35, 58),
        muted: Color::Rgb(110, 106, 134),
        subtle: Color::Rgb(144, 140, 170),
        accent: Color::Rgb(196, 167, 231),
        red: Color::Rgb(235, 111, 146),
        orange: Color::Rgb(246, 193, 119),
        yellow: Color::Rgb(246, 193, 119),
        green: Color::Rgb(49, 116, 143),
        cyan: Color::Rgb(156, 207, 216),
        blue: Color::Rgb(49, 116, 143),
        purple: Color::Rgb(196, 167, 231),
        pink: Color::Rgb(235, 188, 186),
    };

    /// Tokyo Night: neon afterglow on midnight blue.
    pub const TOKYO_NIGHT: Theme = Theme {
        name: "tokyo-night",
        bg: Color::Rgb(26, 27, 38),
        fg: Color::Rgb(192, 202, 245),
        surface: Color::Rgb(36, 40, 59),
        overlay: Color::Rgb(41, 46, 66),
        muted: Color::Rgb(86, 95, 137),
        subtle: Color::Rgb(115, 122, 162),
        accent: Color::Rgb(122, 162, 247),
        red: Color::Rgb(247, 118, 142),
        orange: Color::Rgb(255, 158, 100),
        yellow: Color::Rgb(224, 175, 104),
        green: Color::Rgb(158, 206, 106),
        cyan: Color::Rgb(125, 207, 255),
        blue: Color::Rgb(122, 162, 247),
        purple: Color::Rgb(187, 154, 247),
        pink: Color::Rgb(255, 0, 124),
    };

    /// Solarized Light: the classic warm paper palette.
    pub const SOLARIZED_LIGHT: Theme = Theme {
        name: "solarized-light",
        bg: Color::Rgb(253, 246, 227),
        fg: Color::Rgb(101, 123, 131),
        surface: Color::Rgb(238, 232, 213),
        overlay: Color::Rgb(228, 221, 200),
        muted: Color::Rgb(147, 161, 161),
        subtle: Color::Rgb(131, 148, 150),
        accent: Color::Rgb(38, 139, 210),
        red: Color::Rgb(220, 50, 47),
        orange: Color::Rgb(203, 75, 22),
        yellow: Color::Rgb(181, 137, 0),
        green: Color::Rgb(133, 153, 0),
        cyan: Color::Rgb(42, 161, 152),
        blue: Color::Rgb(38, 139, 210),
        purple: Color::Rgb(108, 113, 196),
        pink: Color::Rgb(211, 54, 130),
    };

    /// Every built-in theme, for pickers and galleries.
    pub const ALL: [Theme; 7] = [
        Theme::CATPPUCCIN_MOCHA,
        Theme::CATPPUCCIN_LATTE,
        Theme::GRUVBOX_DARK,
        Theme::NORD,
        Theme::ROSE_PINE,
        Theme::TOKYO_NIGHT,
        Theme::SOLARIZED_LIGHT,
    ];

    /// The `(foreground, background)` pair to pass to
    /// [`App::set_canvas_colors`](crate::app::App::set_canvas_colors) so
    /// transparency blends against this theme.
    pub const fn canvas(&self) -> (Color, Color) {
        (self.fg, self.bg)
    }

    /// A style in this theme's foreground color.
    pub const fn text(&self) -> Style {
        Style::DEFAULT.fg(self.fg)
    }

    /// Secondary text style.
    pub const fn muted_text(&self) -> Style {
        Style::DEFAULT.fg(self.muted)
    }

    /// A style using `color` as foreground.
    pub const fn paint(&self, color: Color) -> Style {
        Style::DEFAULT.fg(color)
    }

    /// A panel background style: `surface` fill with `fg` text.
    pub const fn surface_style(&self) -> Style {
        Style::DEFAULT.fg(self.fg).bg(self.surface)
    }

    /// Look a theme up by its [`name`](Theme::name), case-insensitively.
    pub fn by_name(name: &str) -> Option<Theme> {
        Theme::ALL
            .iter()
            .copied()
            .find(|theme| theme.name.eq_ignore_ascii_case(name))
    }

    /// Sample this theme's aurora gradient (blue → purple → pink → orange)
    /// at `t` in `0..=1`: a cozy accent sweep for orbs and headers.
    pub fn aurora(&self, t: f32) -> Color {
        gradient(&[self.blue, self.purple, self.pink, self.orange], t)
    }
}

/// Sample a multi-stop gradient at `t` in `0..=1`.
///
/// Stops are blended as 24-bit RGB (ANSI colors are expanded to their RGB
/// values first), so the result is smooth even between named colors. With one
/// stop the color is returned unchanged; with none, [`Color::Default`] is
/// returned. The last stop is reached exactly at `t == 1.0`.
pub fn gradient(stops: &[Color], t: f32) -> Color {
    match stops {
        [] => Color::Default,
        [only] => *only,
        _ => {
            let t = t.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
            let i = (t.floor() as usize).min(stops.len() - 2);
            let f = t - i as f32;
            let (r1, g1, b1) = stops[i].to_rgb();
            let (r2, g2, b2) = stops[i + 1].to_rgb();
            Color::Rgb(r1, g1, b1).lerp(&Color::Rgb(r2, g2, b2), f)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradient_hits_its_stops() {
        let stops = [Color::Rgb(0, 0, 0), Color::Rgb(255, 255, 255)];
        assert_eq!(gradient(&stops, 0.0), Color::Rgb(0, 0, 0));
        assert_eq!(gradient(&stops, 1.0), Color::Rgb(255, 255, 255));
        assert_eq!(gradient(&stops, 0.5), Color::Rgb(128, 128, 128));
        assert_eq!(gradient(&[], 0.5), Color::Default);
        assert_eq!(gradient(&[Color::Ansi(3)], 0.5), Color::Ansi(3));
    }

    #[test]
    fn gradient_blends_named_colors_as_rgb() {
        // ANSI black → ANSI white should pass through mid-grey, not snap.
        assert_eq!(
            gradient(&[Color::Ansi(0), Color::Ansi(15)], 0.5),
            Color::Rgb(128, 128, 128)
        );
    }

    #[test]
    fn themes_are_named_and_lookupable() {
        for theme in Theme::ALL {
            assert_eq!(Theme::by_name(theme.name), Some(theme));
        }
        assert_eq!(Theme::by_name("NORD"), Some(Theme::NORD));
        assert_eq!(Theme::by_name("nope"), None);
    }

    #[test]
    fn canvas_pairs_fg_with_bg() {
        let (fg, bg) = Theme::CATPPUCCIN_MOCHA.canvas();
        assert_eq!(fg, Theme::CATPPUCCIN_MOCHA.fg);
        assert_eq!(bg, Theme::CATPPUCCIN_MOCHA.bg);
    }
}
