//! A cozy corner: a breathing aurora, a glass panel, warm orbs and a bar
//! that swells with a smooth oscillator.
//!
//! Run with: `cargo run --example cozy`
//! Press Escape or Ctrl+C to quit.

use std::time::Duration;

use booms::anim::{Oscillator, Wave};
use booms::app::App;
use booms::grid::Grid;
use booms::layout::{Constraint, Rect};
use booms::style::{Modifiers, Style};
use booms::theme::Theme;
use booms::widgets::{BorderType, GlassOrb, Panel, PulseOrb, SpinnerOrb, Widget};

/// A soft aurora wash that breathes behind everything: a gradient sampled
/// from the theme palette, dithered into a sparse shimmer.
struct Aurora {
    theme: Theme,
    breath: Oscillator,
}

impl Aurora {
    fn new(theme: Theme) -> Aurora {
        Aurora {
            theme,
            breath: Oscillator::new(Duration::from_secs(6)).wave(Wave::Smooth),
        }
    }
}

impl Widget for Aurora {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(5)
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.is_empty() {
            return;
        }
        let t = self.breath.value();
        let h = area.height.max(1) as f32;
        for y in area.y..area.bottom() {
            let row = (y - area.y) as f32 / h;
            let fade = (1.0 - row).powf(1.5);
            for x in area.x..area.right() {
                let k = (x as f32 / area.width.max(1) as f32 * 0.7 + t * 0.35).rem_euclid(1.0);
                let color = self.theme.aurora(k);
                let wave = ((x as f32 * 0.22 + y as f32 * 0.5 + t * std::f32::consts::TAU).sin()
                    * 0.5
                    + 0.5)
                    * fade;
                let (ch, alpha) = if wave > 0.66 {
                    ('░', 130)
                } else if wave > 0.33 {
                    ('·', 95)
                } else {
                    (' ', 0)
                };
                if ch != ' ' {
                    grid.set(x, y, ch, Style::DEFAULT.fg(color).opacity(alpha));
                }
            }
        }
    }
}

/// One row that swells and settles with a smooth breathing curve, painted
/// with the theme's aurora gradient.
struct BreathBar {
    theme: Theme,
    breath: Oscillator,
}

impl BreathBar {
    fn new(theme: Theme) -> BreathBar {
        BreathBar {
            theme,
            breath: Oscillator::new(Duration::from_secs(3)).wave(Wave::Sine),
        }
    }
}

impl Widget for BreathBar {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(1)
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.is_empty() {
            return;
        }
        let v = self.breath.value();
        let n = (area.width as f32 * (0.15 + 0.85 * v)).round() as u16;
        for x in 0..n.min(area.width) {
            let k = x as f32 / area.width.max(1) as f32;
            let color = self.theme.aurora(k);
            grid.set(
                area.x + x,
                area.y,
                '━',
                Style::DEFAULT.fg(color).mods(Modifiers::BOLD),
            );
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let theme = Theme::CATPPUCCIN_MOCHA;
    let mut app = App::new()?;
    app.set_canvas_colors(theme.fg, theme.bg);

    app.add(Aurora::new(theme));
    app.add(
        Panel::new()
            .title(" a cozy corner ")
            .borders(BorderType::Rounded)
            .border_style(theme.paint(theme.purple).opacity(220))
            .title_style(theme.paint(theme.pink).mods(Modifiers::BOLD))
            .content_style(theme.paint(theme.fg).opacity(220))
            .opacity(190)
            .padding(1)
            .content([
                "take a breath. the terminal can be soft.",
                "",
                "aurora: a breathing gradient from the theme palette.",
                "orbs: a glass sphere, a warm pulse, a spinner.",
                "the bar below swells with a smooth oscillator.",
                "",
                "press escape when you are ready to go.",
            ]),
    );
    app.add(BreathBar::new(theme));
    app.add(GlassOrb::new().color(theme.cyan));
    app.add(PulseOrb::new(theme.green));
    app.add(SpinnerOrb::new().color(theme.yellow));

    app.run()?;
    Ok(())
}
