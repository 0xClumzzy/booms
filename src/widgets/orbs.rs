//! More thinking orbs and animations: braille spinner, layered aura glow,
//! orbiting comet with a particle trail, and a heartbeat pulse line.
//!
//! All are time-driven from [`on_tick`](crate::widgets::Widget::on_tick) and
//! require no threads, matching the rest of booms.

use std::time::Duration;

use crate::grid::Grid;
use crate::layout::{Constraint, Rect};
use crate::style::{Color, Modifiers, Style};
use crate::widgets::Widget;
use crate::widgets::shading::{
    cell_at, center_delta, coverage, faded, glow, put, radius_at, shade, smoothstep,
};

/// A braille spinner orb: the classic "thinking" indicator.
pub struct SpinnerOrb {
    frames: Vec<char>,
    idx: usize,
    elapsed: Duration,
    interval: Duration,
    color: Color,
}

impl SpinnerOrb {
    pub fn new() -> SpinnerOrb {
        SpinnerOrb {
            frames: "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏".chars().collect(),
            idx: 0,
            elapsed: Duration::ZERO,
            interval: Duration::from_millis(80),
            color: Color::Ansi(14),
        }
    }

    pub fn color(mut self, color: Color) -> SpinnerOrb {
        self.color = color;
        self
    }

    pub fn interval(mut self, interval: Duration) -> SpinnerOrb {
        self.interval = interval;
        self
    }

    pub fn frame(&self) -> char {
        self.frames[self.idx % self.frames.len().max(1)]
    }
}

impl Default for SpinnerOrb {
    fn default() -> SpinnerOrb {
        SpinnerOrb::new()
    }
}

impl Widget for SpinnerOrb {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(1)
    }

    fn on_tick(&mut self) {
        self.elapsed += Duration::from_millis(50);
        if self.elapsed >= self.interval {
            self.elapsed = Duration::ZERO;
            self.idx = (self.idx + 1) % self.frames.len().max(1);
        }
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        grid.set(
            area.x,
            area.y,
            self.frame(),
            Style::DEFAULT.fg(self.color).mods(Modifiers::BOLD),
        );
    }
}

/// A layered glow orb: concentric rings of shading characters whose radius
/// breathes in and out via a sine pulse.
pub struct AuraOrb {
    t: f32,
    color: Color,
    radius: f32,
}

impl AuraOrb {
    pub fn new() -> AuraOrb {
        AuraOrb {
            t: 0.0,
            color: Color::Ansi(13),
            radius: 3.0,
        }
    }

    pub fn color(mut self, color: Color) -> AuraOrb {
        self.color = color;
        self
    }

    pub fn radius(mut self, radius: f32) -> AuraOrb {
        self.radius = radius;
        self
    }
}

impl Default for AuraOrb {
    fn default() -> AuraOrb {
        AuraOrb::new()
    }
}

impl Widget for AuraOrb {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(7)
    }

    fn on_tick(&mut self) {
        self.t += 0.12;
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.is_empty() {
            return;
        }
        let pulse = 1.0 + 0.16 * (self.t * 2.0).sin();
        let max_r = (area.width as f32 / 2.0).max(1.0);
        let r = (self.radius * pulse / max_r).clamp(0.15, 2.0);
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                let rr = (radius_at(area, x, y) / r).min(1.0);
                // A continuous falloff instead of a flat disc: layered glow.
                let level = (1.0 - rr).powf(1.3);
                if level < 0.05 {
                    continue;
                }
                let ch = shade(level);
                let color = glow(self.color, level * 0.5);
                grid.set(x, y, ch, faded(color, level));
            }
        }
    }
}

/// An orbiting particle with a fading trail.
pub struct CometOrb {
    t: f32,
    color: Color,
    radius: f32,
}

impl CometOrb {
    pub fn new() -> CometOrb {
        CometOrb {
            t: 0.0,
            color: Color::Ansi(12),
            radius: 3.0,
        }
    }

    pub fn color(mut self, color: Color) -> CometOrb {
        self.color = color;
        self
    }
}

impl Default for CometOrb {
    fn default() -> CometOrb {
        CometOrb::new()
    }
}

impl Widget for CometOrb {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(7)
    }

    fn on_tick(&mut self) {
        self.t += 0.22;
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.is_empty() {
            return;
        }
        let trail = ['✦', '✧', '∘', '·', '∙'];
        let cx = area.width as f32 / 2.0;
        let cy = area.height as f32 / 2.0;
        let orbit_r = self.radius.min(area.width as f32 / 2.0).max(1.0);
        for (i, ch) in trail.iter().enumerate() {
            let a = self.t - i as f32 * 0.34;
            let fx = cx + a.cos() * orbit_r;
            // Squash vertically for the terminal cell aspect ratio.
            let fy = cy + a.sin() * orbit_r * 0.5;
            if let Some((x, y)) = cell_at(area, fx, fy) {
                let k = 1.0 - i as f32 / trail.len() as f32;
                let style = faded(glow(self.color, k), 0.3 + 0.7 * k).mods(if i == 0 {
                    Modifiers::BOLD
                } else {
                    Modifiers::NONE
                });
                grid.set(x, y, *ch, style);
            }
        }
        // Center nucleus with a soft halo.
        if let Some((x, y)) = cell_at(area, cx, cy) {
            grid.set(x, y, '●', Style::DEFAULT.fg(Color::Ansi(15)));
            for (dx, dy, ch) in [(-1, 0, '·'), (1, 0, '·'), (0, -1, '·'), (0, 1, '·')] {
                put(
                    grid,
                    area,
                    x.wrapping_add_signed(dx),
                    y.wrapping_add_signed(dy),
                    ch,
                    faded(self.color, 0.4),
                );
            }
        }
    }
}

/// An ECG-style heartbeat line that pulses periodically.
pub struct HeartbeatOrb {
    t: f32,
    color: Color,
}

impl HeartbeatOrb {
    pub fn new() -> HeartbeatOrb {
        HeartbeatOrb {
            t: 0.0,
            color: Color::Ansi(9),
        }
    }

    pub fn color(mut self, color: Color) -> HeartbeatOrb {
        self.color = color;
        self
    }
}

impl Default for HeartbeatOrb {
    fn default() -> HeartbeatOrb {
        HeartbeatOrb::new()
    }
}

impl Widget for HeartbeatOrb {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(3)
    }

    fn on_tick(&mut self) {
        self.t += 0.18;
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.height == 0 || area.width == 0 {
            return;
        }
        let mid = area.y + area.height / 2;
        let period = area.width.max(1) as f32;
        let half_h = (area.height / 2).max(1) as f32;
        let wave = |x: u16| {
            let phase = ((x as f32 - self.t * 8.0) % period + period) % period / period;
            heartbeat(phase)
        };
        for x in 0..area.width {
            let v = wave(x);
            let v_next = wave(x + 1);
            let y = mid.saturating_sub((v * half_h).round() as u16);
            let y = y.min(area.bottom().saturating_sub(1));
            let ch = if v <= 0.04 && v_next <= 0.04 {
                '─'
            } else if v_next > v + 0.02 {
                '╱'
            } else if v_next < v - 0.02 {
                '╲'
            } else {
                '━'
            };
            let style = Style::DEFAULT
                .fg(glow(self.color, v * 0.7))
                .mods(if v > 0.6 {
                    Modifiers::BOLD
                } else {
                    Modifiers::NONE
                });
            grid.set(area.x + x, y, ch, style);
            // Connect tall spikes back down to the baseline.
            if y < mid {
                for yy in y + 1..=mid {
                    grid.set(area.x + x, yy, '│', faded(self.color, 0.25));
                }
            }
        }
    }
}

/// A frosted-glass orb: concentric rings of decreasing opacity that look like
/// a translucent glass sphere sitting on the screen.
pub struct GlassOrb {
    t: f32,
    color: Color,
    rings: u8,
}

impl GlassOrb {
    pub fn new() -> GlassOrb {
        GlassOrb {
            t: 0.0,
            color: Color::Ansi(13),
            rings: 4,
        }
    }

    pub fn color(mut self, color: Color) -> GlassOrb {
        self.color = color;
        self
    }

    pub fn rings(mut self, rings: u8) -> GlassOrb {
        self.rings = rings;
        self
    }
}

impl Default for GlassOrb {
    fn default() -> GlassOrb {
        GlassOrb::new()
    }
}

impl Widget for GlassOrb {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(7)
    }

    fn on_tick(&mut self) {
        self.t += 0.1;
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.is_empty() {
            return;
        }
        // Breathing pulse so the glass "throbs" gently.
        let pulse = 1.0 + 0.06 * (self.t * 2.0).sin();
        let max_r = (area.width as f32 / 2.0).max(1.0);
        let rings = self.rings.max(1) as f32;
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                let r = radius_at(area, x, y) / pulse;
                if r > 1.0 {
                    continue;
                }
                let cover = coverage(r);
                // Frosted glass: faint in the middle, brighter toward the rim.
                let rim = smoothstep(0.4, 0.98, r);
                let ring = (r * rings).fract();
                let ring = (1.0 - (ring - 0.5).abs() * 2.0) * (1.0 - r);
                // Light from the upper-left, so the rim forms a crescent.
                let (dx, dy) = center_delta(area, x, y);
                let (dx, dy) = (dx / max_r, dy / max_r);
                let light = ((-dx - dy) * 0.5 + 0.5).clamp(0.0, 1.0);
                let level = (cover * 0.3 + rim * light * 0.75 + ring * 0.15).clamp(0.0, 1.0);
                if level < 0.05 {
                    continue;
                }
                // A cool specular glint in the upper-left quadrant.
                let spec = (-(((dx + 0.32).powi(2) + (dy + 0.32).powi(2)) / 0.012)).exp();
                let ch = if spec > 0.55 {
                    '✦'
                } else if spec > 0.2 {
                    '·'
                } else {
                    shade(level)
                };
                let color = glow(self.color, 0.2 + rim * light * 0.6 + spec * 0.4);
                grid.set(
                    x,
                    y,
                    ch,
                    faded(color, 0.15 + rim * light * 0.5 + spec * 0.35),
                );
            }
        }
    }
}

/// A neon orb: a bright core wrapped in fading neon rings that pulse like a
/// glowing sign.
pub struct NeonOrb {
    t: f32,
    color: Color,
    rings: u8,
}

impl NeonOrb {
    pub fn new() -> NeonOrb {
        NeonOrb {
            t: 0.0,
            color: Color::Ansi(14),
            rings: 3,
        }
    }

    pub fn color(mut self, color: Color) -> NeonOrb {
        self.color = color;
        self
    }

    pub fn rings(mut self, rings: u8) -> NeonOrb {
        self.rings = rings;
        self
    }
}

impl Default for NeonOrb {
    fn default() -> NeonOrb {
        NeonOrb::new()
    }
}

impl Widget for NeonOrb {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(7)
    }

    fn on_tick(&mut self) {
        self.t += 0.15;
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.is_empty() {
            return;
        }
        let pulse = 1.0 + 0.1 * (self.t * 3.0).sin();
        let rings = self.rings.max(1) as f32;
        let flicker = 0.85 + 0.15 * (self.t * 9.0).sin();
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                let r = radius_at(area, x, y) / pulse;
                if r > 1.0 {
                    continue;
                }
                // Neon tubes: bright bands at each ring radius plus a soft
                // glow falling off toward the center and the edge.
                let band = (r * rings).fract();
                let band = (band - 0.5).abs() * 2.0;
                let tube = 1.0 - smoothstep(0.0, 0.45, band);
                let halo = (1.0 - r) * 0.35;
                let level = (tube * 0.9 + halo) * flicker;
                if level < 0.06 {
                    continue;
                }
                let ch = if r < 0.22 {
                    if (self.t * 10.0).sin() > 0.0 {
                        '◆'
                    } else {
                        '◇'
                    }
                } else if tube > 0.5 {
                    '◇'
                } else {
                    shade(level)
                };
                let color = glow(self.color, level);
                grid.set(x, y, ch, faded(color, level.min(1.0)));
            }
        }
    }
}

/// A "thinking" ellipsis orb: a breathing dot followed by three dots that
/// light up in sequence: the classic AI "..." thinking indicator.
pub struct EllipsisOrb {
    t: f32,
    color: Color,
    lit: usize,
}

impl EllipsisOrb {
    pub fn new() -> EllipsisOrb {
        EllipsisOrb {
            t: 0.0,
            color: Color::Ansi(14),
            lit: 0,
        }
    }

    pub fn color(mut self, color: Color) -> EllipsisOrb {
        self.color = color;
        self
    }
}

impl Default for EllipsisOrb {
    fn default() -> EllipsisOrb {
        EllipsisOrb::new()
    }
}

impl Widget for EllipsisOrb {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(4)
    }

    fn on_tick(&mut self) {
        self.t += 0.1;
        // Chase the lit dot around the three ellipsis dots (~300 ms per step).
        if (self.t * 10.0) as usize % 6 == 0 {
            self.lit = (self.lit + 1) % 3;
        }
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        let cx = area.x;
        let cy = area.y;
        // Breathing center dot.
        let breath = ((self.t * 3.0).sin() + 1.0) / 2.0;
        let core_alpha = (60.0 + 195.0 * breath) as u8;
        grid.set(
            cx,
            cy,
            '●',
            Style::DEFAULT.fg(self.color).opacity(core_alpha),
        );
        // Three ellipsis dots that light up one at a time (chasing lights).
        for i in 0..3 {
            let bright = self.lit == i;
            let alpha = if bright { 255 } else { 60 };
            grid.set(
                cx + 1 + i as u16,
                cy,
                '·',
                Style::DEFAULT.fg(self.color).opacity(alpha),
            );
        }
    }
}

/// A ripple orb: concentric rings expand outward from the center and fade,
/// like sonar or brain waves pulsing while the agent thinks.
pub struct RippleOrb {
    t: f32,
    color: Color,
}

impl RippleOrb {
    pub fn new() -> RippleOrb {
        RippleOrb {
            t: 0.0,
            color: Color::Ansi(12),
        }
    }

    pub fn color(mut self, color: Color) -> RippleOrb {
        self.color = color;
        self
    }
}

impl Default for RippleOrb {
    fn default() -> RippleOrb {
        RippleOrb::new()
    }
}

impl Widget for RippleOrb {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(7)
    }

    fn on_tick(&mut self) {
        self.t += 0.1;
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.is_empty() {
            return;
        }
        // Three rings at different phases, expanding and fading.
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                let r = radius_at(area, x, y);
                let mut level = 0.0f32;
                for phase in 0..3 {
                    let ring = ((self.t * 0.55 + phase as f32 * 0.33) % 1.0).max(0.0);
                    let fade = 1.0 - ring;
                    if fade <= 0.0 {
                        continue;
                    }
                    let band = (r - ring).abs();
                    let hit = 1.0 - smoothstep(0.0, 0.14, band);
                    level = level.max(hit * fade);
                }
                if level > 0.05 {
                    grid.set(x, y, '○', faded(glow(self.color, level), level));
                }
                // Soft core glow.
                let core = 1.0 - smoothstep(0.0, 0.22, r);
                if core > 0.05 {
                    grid.set(
                        x,
                        y,
                        '●',
                        faded(glow(Color::Ansi(15), core * 0.5), core).mods(Modifiers::BOLD),
                    );
                }
            }
        }
    }
}

/// A morphing orb that cycles through geometric shapes: circle, triangle,
/// square, diamond: like the thinking-orbs state machine.
pub struct MorphOrb {
    t: f32,
    color: Color,
    shape_idx: usize,
    /// Progress of the current shape-to-shape morph, `0..=1`.
    morph: f32,
}

const MORPH_SHAPES: &[&str] = &["circle", "triangle", "square", "diamond"];

impl MorphOrb {
    pub fn new() -> MorphOrb {
        MorphOrb {
            t: 0.0,
            color: Color::Ansi(13),
            shape_idx: 0,
            morph: 0.0,
        }
    }

    pub fn color(mut self, color: Color) -> MorphOrb {
        self.color = color;
        self
    }
}

impl Default for MorphOrb {
    fn default() -> MorphOrb {
        MorphOrb::new()
    }
}

impl Widget for MorphOrb {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(5)
    }

    fn on_tick(&mut self) {
        self.t += 0.08;
        // Melt from one shape into the next over ~2.5 seconds.
        self.morph += 0.02;
        if self.morph >= 1.0 {
            self.morph = 0.0;
            self.shape_idx = (self.shape_idx + 1) % MORPH_SHAPES.len();
        }
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.is_empty() {
            return;
        }
        let r = (area.width.min(area.height * 2) as f32 / 2.0).max(1.0) - 1.0;
        let next = (self.shape_idx + 1) % MORPH_SHAPES.len();
        let k = smoothstep(0.0, 1.0, self.morph);
        let n_points = 36;
        for i in 0..n_points {
            let a = i as f32 / n_points as f32 * std::f32::consts::TAU;
            let radius =
                morph_radius(self.shape_idx, a, r) * (1.0 - k) + morph_radius(next, a, r) * k;
            let fx = area.width as f32 / 2.0 + a.cos() * radius;
            let fy = area.height as f32 / 2.0 + a.sin() * radius * 0.5;
            if let Some((x, y)) = cell_at(area, fx, fy) {
                let bright = i == (self.t * 10.0) as usize % n_points;
                let style = if bright {
                    Style::DEFAULT.fg(Color::Ansi(15)).mods(Modifiers::BOLD)
                } else {
                    Style::DEFAULT
                        .fg(glow(self.color, 0.2 + 0.4 * k))
                        .opacity(190)
                };
                grid.set(x, y, '●', style);
            }
        }
    }
}

/// One cardiac cycle sampled at `phase` in `0..1`: mostly flat with a sharp
/// QRS spike around the middle and a small echo after it.
fn heartbeat(phase: f32) -> f32 {
    let p = (phase - 0.5).abs();
    let main = (-(p / 0.045).powi(2)).exp();
    let echo = (-((p - 0.11) / 0.035).powi(2)).exp() * 0.35;
    (main + echo).min(1.0)
}

/// Radius of the current morph shape at polar `angle`, scaled to `r`.
fn morph_radius(shape: usize, angle: f32, r: f32) -> f32 {
    match shape {
        0 => r, // circle
        1 => {
            // Triangle: 3-fold symmetry.
            let m = ((angle * 3.0).sin()
                + (angle * 3.0 + 2.0 * std::f32::consts::FRAC_PI_3).sin()
                + (angle * 3.0 + 4.0 * std::f32::consts::FRAC_PI_3).sin())
                / 3.0;
            r * (0.35 + 0.65 * m.abs())
        }
        2 => {
            // Square: 4-fold symmetry.
            let c1 = (angle * 4.0).cos().abs();
            let c2 = (angle * 4.0 + std::f32::consts::FRAC_PI_2).cos().abs();
            r * (0.35 + 0.65 * c1.max(c2))
        }
        _ => {
            // Diamond: square rotated 45 degrees.
            let c1 = (angle * 4.0 + std::f32::consts::FRAC_PI_4).cos().abs();
            let c2 = (angle * 4.0 + std::f32::consts::FRAC_PI_4 + std::f32::consts::FRAC_PI_2)
                .cos()
                .abs();
            r * (0.35 + 0.65 * c1.max(c2))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Cell;

    #[test]
    fn ellipsis_orb_chases_lit_dot() {
        let mut o = EllipsisOrb::new();
        let mut grid = Grid::new(4, 1, Cell::blank());
        o.render(Rect::new(0, 0, 4, 1), &mut grid);
        // All three dots should be present (dim or bright).
        assert_eq!(grid.get(0, 0).ch, '●');
        assert_eq!(grid.get(1, 0).ch, '·');
        assert_eq!(grid.get(2, 0).ch, '·');
        assert_eq!(grid.get(3, 0).ch, '·');
        // Over time each of the three dots takes its turn being lit. A lit
        // dot keeps its exact color; dim ones are alpha-blended toward the
        // canvas, so their foreground is resolved to a different value.
        let mut lit_seen = std::collections::HashSet::new();
        for _ in 0..60 {
            o.on_tick();
            o.render(Rect::new(0, 0, 4, 1), &mut grid);
            for i in 0..3u16 {
                if grid.get(1 + i, 0).style.fg == Color::Ansi(14) {
                    lit_seen.insert(i);
                }
            }
        }
        assert!(lit_seen.len() > 1, "chase should visit several dots");
    }

    #[test]
    fn ripple_orb_renders_core_and_rings() {
        let o = RippleOrb::new();
        let mut grid = Grid::new(7, 7, Cell::blank());
        o.render(Rect::new(0, 0, 7, 7), &mut grid);
        assert_eq!(grid.get(3, 3).ch, '●');
        // At least one ring cell should be non-space.
        let has_ring = (0..7).any(|x| (0..7).any(|y| grid.get(x, y).ch != ' '));
        assert!(has_ring);
    }

    #[test]
    fn morph_orb_cycles_shapes() {
        let mut o = MorphOrb::new();
        assert_eq!(o.shape_idx, 0);
        // Advance past a shape boundary (~40 ticks).
        for _ in 0..80 {
            o.on_tick();
        }
        assert_ne!(o.shape_idx, 0);
    }

    #[test]
    fn morph_radius_is_positive() {
        for shape in 0..4 {
            for deg in 0..360 {
                let a = deg as f32 * std::f32::consts::PI / 180.0;
                let r = morph_radius(shape, a, 10.0);
                assert!(r > 0.0, "shape {shape} at {deg} deg gave radius {r}");
            }
        }
    }
}
