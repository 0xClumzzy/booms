//! Shared terminal-shading helpers for orbs: aspect-corrected distances,
//! density ramps, and cozy color gradients.
//!
//! Terminal cells are roughly twice as tall as they are wide, so every orb
//! squashes its vertical axis to stay round on screen. Keeping that math in
//! one place makes the orbs look consistent with each other.

use crate::anim::Interpolate;
use crate::grid::Grid;
use crate::layout::Rect;
use crate::style::{Color, Style};

/// Density ramp from empty to solid.
pub(crate) const SHADES: [char; 6] = [' ', '·', '░', '▒', '▓', '█'];

/// A soft, dithered shade character for coverage `level` in `0..=1`.
pub(crate) fn shade(level: f32) -> char {
    let idx = (level.clamp(0.0, 1.0) * (SHADES.len() - 1) as f32).round() as usize;
    SHADES[idx]
}

/// The aspect-corrected offset of cell `(x, y)` from the center of `area`.
/// `y` is doubled so a circle in these coordinates renders round on screen.
pub(crate) fn center_delta(area: Rect, x: u16, y: u16) -> (f32, f32) {
    let cx = area.x as f32 + area.width as f32 / 2.0;
    let cy = area.y as f32 + area.height as f32 / 2.0;
    (x as f32 + 0.5 - cx, (y as f32 + 0.5 - cy) * 2.0)
}

/// Normalized distance from the center of `area` to cell `(x, y)`: `0` at
/// the center, about `1` at the horizontal edge.
pub(crate) fn radius_at(area: Rect, x: u16, y: u16) -> f32 {
    let (dx, dy) = center_delta(area, x, y);
    let max_r = (area.width as f32 / 2.0).max(1.0);
    (dx * dx + dy * dy).sqrt() / max_r
}

/// The classic smoothstep between two edges.
pub(crate) fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if edge0 == edge1 {
        return if x < edge0 { 0.0 } else { 1.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Soft disc coverage for normalized radius `r`: solid in the middle, fading
/// out toward the rim instead of a hard edge.
pub(crate) fn coverage(r: f32) -> f32 {
    1.0 - smoothstep(0.72, 1.0, r)
}

/// Blend two colors by `t` in `0..=1`.
pub(crate) fn mix(a: Color, b: Color, t: f32) -> Color {
    a.lerp(&b, t.clamp(0.0, 1.0))
}

/// Brighten `base` toward white by `intensity`: a warm glow.
pub(crate) fn glow(base: Color, intensity: f32) -> Color {
    mix(base, Color::Ansi(15), intensity)
}

/// A foreground style with a simulated alpha.
pub(crate) fn faded(color: Color, alpha: f32) -> Style {
    Style::DEFAULT
        .fg(color)
        .opacity((alpha.clamp(0.0, 1.0) * 255.0) as u8)
}

/// Write a cell only when it falls inside `area` (and therefore the grid
/// clip the widget was given).
pub(crate) fn put(grid: &mut Grid, area: Rect, x: u16, y: u16, ch: char, style: Style) {
    if x >= area.x && x < area.right() && y >= area.y && y < area.bottom() {
        grid.set(x, y, ch, style);
    }
}

/// Convert a fractional position inside `area` to an integer cell, if it is
/// inside the area.
pub(crate) fn cell_at(area: Rect, fx: f32, fy: f32) -> Option<(u16, u16)> {
    let x = area.x as f32 + fx;
    let y = area.y as f32 + fy;
    if x < area.x as f32
        || y < area.y as f32
        || x >= area.right() as f32
        || y >= area.bottom() as f32
    {
        return None;
    }
    Some((x.round() as u16, y.round() as u16))
}
