//! Distorted wave orb: concentric rings whose edge ripples with
//! interfering sine waves, like water distorted by a drop. Colors pulse
//! along the wave phase.

use std::time::Duration;

use crate::anim::{Anim, Easing};
use crate::grid::Grid;
use crate::layout::{Constraint, Rect};
use crate::style::{Color, Style};
use crate::widgets::Widget;
use crate::widgets::shading::shade;

/// Grid size of the wave orb (square).
const WAVE_SIZE: usize = 11;
/// Center of the orb grid.
const WAVE_CENTER: f32 = (WAVE_SIZE / 2) as f32;

/// A distorted wave orb: rings whose radius varies with sine waves,
/// creating interference patterns. The core pulses and colors cycle.
pub struct WaveOrb {
    /// Primary wave phase, 0.0 → 1.0.
    phase: Anim<f32>,
    /// Secondary wave phase, different frequency, 0.0 → 1.0.
    phase2: Anim<f32>,
    /// Color pulse phase, 0.0 → 1.0.
    pulse: Anim<f32>,
}

impl WaveOrb {
    /// Create a distorted wave orb, initially at rest phase.
    pub fn new() -> WaveOrb {
        WaveOrb {
            phase: Anim::new(0.0, 1.0, Duration::from_millis(2000)).easing(Easing::Linear),
            phase2: Anim::new(0.0, 1.0, Duration::from_millis(3700)).easing(Easing::SmoothStep),
            pulse: Anim::new(0.0, 1.0, Duration::from_millis(1500)).easing(Easing::SineInOut),
        }
    }
}

impl Default for WaveOrb {
    fn default() -> WaveOrb {
        WaveOrb::new()
    }
}

impl Widget for WaveOrb {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(WAVE_SIZE as u16)
    }

    fn on_tick(&mut self) {
        if self.phase.update() >= 1.0 {
            self.phase.restart();
        }
        if self.phase2.update() >= 1.0 {
            self.phase2.restart();
        }
        if self.pulse.update() >= 1.0 {
            self.pulse.restart();
        }
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        let phase = self.phase.value();
        let phase2 = self.phase2.value();
        let pulse = self.pulse.value();

        // Center the fixed-size orb inside whatever area it was given.
        let ox = area.x + area.width.saturating_sub(WAVE_SIZE as u16) / 2;
        let oy = area.y + area.height.saturating_sub(WAVE_SIZE as u16) / 2;

        for dy in 0..WAVE_SIZE {
            for dx in 0..WAVE_SIZE {
                let x = ox + dx as u16;
                let y = oy + dy as u16;
                if x >= area.right() || y >= area.bottom() {
                    continue;
                }

                let dx_f = dx as f32 - WAVE_CENTER;
                // Squash vertically: terminal cells are twice as tall.
                let dy_f = (dy as f32 - WAVE_CENTER) * 2.0;
                let dist = (dx_f * dx_f + dy_f * dy_f).sqrt();

                if dist == 0.0 {
                    // Pulsing core.
                    let ch = if *pulse > 0.5 { '●' } else { '○' };
                    grid.set(
                        x,
                        y,
                        ch,
                        Style::DEFAULT
                            .fg(Color::Ansi(15))
                            .mods(crate::style::Modifiers::BOLD),
                    );
                    continue;
                }

                let angle = dy_f.atan2(dx_f);

                // Interfering radial and angular waves make a smooth,
                // water-like field: concentric ripples distorted by drops.
                let falloff = (1.0 - dist / 5.5).clamp(0.0, 1.0);
                let wave = (dist * 2.2 - phase * std::f32::consts::TAU * 2.0 + angle * 4.0).sin()
                    + (dist * 3.1 + phase2 * std::f32::consts::TAU * 3.0 - angle * 6.0).cos() * 0.6;
                let level = ((wave * 0.45 + 0.5) * falloff).clamp(0.0, 1.0);
                if level > 0.12 {
                    // Color flows around the orb and breathes with the pulse.
                    let k = (angle / std::f32::consts::TAU + 0.5 + pulse * 0.3).rem_euclid(1.0);
                    let color = crate::theme::gradient(
                        &[
                            Color::Ansi(6),
                            Color::Ansi(12),
                            Color::Ansi(14),
                            Color::Ansi(15),
                        ],
                        k,
                    );
                    let style = Style::DEFAULT.fg(color).mods(if level > 0.55 {
                        crate::style::Modifiers::BOLD
                    } else {
                        crate::style::Modifiers::NONE
                    });
                    grid.set(x, y, shade(level), style);
                }
            }
        }
    }
}
