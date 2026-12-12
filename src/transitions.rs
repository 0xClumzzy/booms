//! View transitions: fade, slide, and cube wipes between full-screen
//! views, driven by eased [`Anim`](crate::anim::Anim) progress.
//!
//! A transition composites two grids: the outgoing view and the incoming
//! view, based on the current progress, producing cross-fades, directional
//! slides, and cube-style wipes in the terminal.

use std::time::Duration;

use crate::anim::{Anim, Easing};
use crate::grid::Grid;

/// Direction for slide transitions.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SlideDirection {
    /// The incoming view slides in from the left.
    #[default]
    Left,
    /// The incoming view slides in from the right.
    Right,
    /// The incoming view slides in from the top.
    Up,
    /// The incoming view slides in from the bottom.
    Down,
}

/// A transition between two views.
#[derive(Clone, Debug)]
pub enum Transition {
    /// Cross-fade: outgoing fades out as incoming fades in, with a
    /// speckled dissolve pattern.
    Fade { progress: Anim<f32> },
    /// Slide: incoming view slides in from a direction, revealing over
    /// the outgoing view.
    Slide {
        progress: Anim<f32>,
        direction: SlideDirection,
    },
    /// Cube: vertical curtain strips reveal the incoming view
    /// sequentially, like a rotating cube face.
    Cube { progress: Anim<f32> },
    /// Bloom: the incoming view opens outward from the center in a soft
    /// radial wave with a dithered edge: cozy and gentle.
    Bloom { progress: Anim<f32> },
}

impl Transition {
    /// Create a fade transition over `duration`.
    pub fn fade(duration: Duration) -> Transition {
        Transition::Fade {
            progress: Anim::new(0.0, 1.0, duration).easing(Easing::SineInOut),
        }
    }

    /// Create a slide transition over `duration`.
    pub fn slide(duration: Duration, direction: SlideDirection) -> Transition {
        Transition::Slide {
            progress: Anim::new(0.0, 1.0, duration).easing(Easing::SmoothStep),
            direction,
        }
    }

    /// Create a cube-wipe transition over `duration`.
    pub fn cube(duration: Duration) -> Transition {
        Transition::Cube {
            progress: Anim::new(0.0, 1.0, duration).easing(Easing::SineInOut),
        }
    }

    /// Create a bloom transition over `duration`: a soft radial reveal
    /// from the center of the screen.
    pub fn bloom(duration: Duration) -> Transition {
        Transition::Bloom {
            progress: Anim::new(0.0, 1.0, duration).easing(Easing::CubicInOut),
        }
    }

    /// Advance the transition by one tick. Returns `true` when the
    /// transition has completed.
    pub fn tick(&mut self) -> bool {
        let progress = match self {
            Transition::Fade { progress }
            | Transition::Slide { progress, .. }
            | Transition::Cube { progress }
            | Transition::Bloom { progress } => progress,
        };
        let finished = progress.update() >= 1.0;
        if finished {
            progress.restart();
        }
        finished
    }

    /// The current eased progress (`0.0` = start, `1.0` = end).
    pub fn progress(&self) -> f32 {
        match self {
            Transition::Fade { progress }
            | Transition::Slide { progress, .. }
            | Transition::Cube { progress }
            | Transition::Bloom { progress } => *progress.value(),
        }
    }

    /// Whether the transition has reached its end.
    pub fn is_finished(&self) -> bool {
        match self {
            Transition::Fade { progress }
            | Transition::Slide { progress, .. }
            | Transition::Cube { progress }
            | Transition::Bloom { progress } => progress.is_finished(),
        }
    }
}

/// A 4×4 ordered Bayer matrix, for smooth dithered dissolves.
const BAYER4: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// Ordered-dither threshold for cell `(x, y)` in `0..1`.
fn bayer4(x: u16, y: u16) -> f32 {
    BAYER4[(y % 4) as usize][(x % 4) as usize] as f32 / 16.0
}

/// Composite `from` (outgoing) and `to` (incoming) grids into `out` using
/// a cross-fade dissolve. At each cell, `to` is shown when progress
/// exceeds a per-cell Bayer threshold: producing a smooth speckled fade
/// instead of a hard wipe.
pub fn composite_fade(from: &Grid, to: &Grid, progress: f32, out: &mut Grid) {
    let w = from.width().min(to.width()).min(out.width());
    let h = from.height().min(to.height()).min(out.height());
    for y in 0..h {
        for x in 0..w {
            let threshold = 0.1 + bayer4(x, y) * 0.8;
            let cell = if progress >= threshold {
                to.get(x, y)
            } else {
                from.get(x, y)
            };
            out.set(x, y, cell.ch, cell.style);
        }
    }
}

/// Composite `from` and `to` grids into `out` using a directional slide:
/// `to` is revealed from `direction` over `out` while `from` remains in
/// the unrevealed area.
pub fn composite_slide(
    from: &Grid,
    to: &Grid,
    progress: f32,
    direction: SlideDirection,
    out: &mut Grid,
) {
    let w = from.width().min(to.width()).min(out.width());
    let h = from.height().min(to.height()).min(out.height());
    for y in 0..h {
        for x in 0..w {
            let (show_to, tx, ty) = match direction {
                SlideDirection::Left => {
                    // Incoming view travels rightward in from the left edge.
                    let shift = (w as f32 * progress) as u16;
                    let show = x < shift;
                    (show, x + w.saturating_sub(shift), y)
                }
                SlideDirection::Right => {
                    // Incoming view travels leftward in from the right edge.
                    let shift = (w as f32 * progress) as u16;
                    let show = x >= w.saturating_sub(shift);
                    (show, x.saturating_sub(w.saturating_sub(shift)), y)
                }
                SlideDirection::Up => {
                    // Incoming view travels downward in from the top edge.
                    let shift = (h as f32 * progress) as u16;
                    let show = y < shift;
                    (show, x, y + h.saturating_sub(shift))
                }
                SlideDirection::Down => {
                    // Incoming view travels upward in from the bottom edge.
                    let shift = (h as f32 * progress) as u16;
                    let show = y >= h.saturating_sub(shift);
                    (show, x, y.saturating_sub(h.saturating_sub(shift)))
                }
            };
            let cell = if show_to {
                to.get(tx, ty)
            } else {
                from.get(x, y)
            };
            out.set(x, y, cell.ch, cell.style);
        }
    }
}

/// Composite `from` and `to` grids into `out` using a cube-wipe:
/// vertical strips reveal `to` sequentially from left to right based on
/// progress.
pub fn composite_cube(from: &Grid, to: &Grid, progress: f32, out: &mut Grid) {
    let w = from.width().min(to.width()).min(out.width());
    let h = from.height().min(to.height()).min(out.height());
    let strips = w.max(1);
    let reveal_col = (progress * strips as f32) as u16;
    for y in 0..h {
        for x in 0..w {
            let cell = if x < reveal_col {
                to.get(x, y)
            } else {
                from.get(x, y)
            };
            out.set(x, y, cell.ch, cell.style);
        }
    }
}

/// Composite `from` and `to` grids into `out` using a soft radial bloom:
/// `to` opens outward from the center behind a dithered edge.
pub fn composite_bloom(from: &Grid, to: &Grid, progress: f32, out: &mut Grid) {
    let w = from.width().min(to.width()).min(out.width());
    let h = from.height().min(to.height()).min(out.height());
    let cx = w as f32 / 2.0;
    let cy = h as f32 / 2.0;
    // y is doubled below, so the farthest corner is (w/2, h) away.
    let max_d = (cx * cx + h as f32 * h as f32).sqrt().max(1.0);
    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 + 0.5 - cx;
            // Terminal cells are about twice as tall as they are wide, so
            // squash y to keep the bloom round on screen.
            let dy = (y as f32 + 0.5 - cy) * 2.0;
            let d = (dx * dx + dy * dy).sqrt() / max_d;
            // A deterministic per-cell wobble softens the edge into a
            // speckled dissolve instead of a hard ring.
            let wobble = ((x as u32 * 7 + y as u32 * 13) % 17) as f32 / 17.0 * 0.08;
            let threshold = 0.08 + d * 0.8 + wobble;
            let cell = if progress >= threshold {
                to.get(x, y)
            } else {
                from.get(x, y)
            };
            out.set(x, y, cell.ch, cell.style);
        }
    }
}

/// Composite two grids into `out` according to the transition's kind and
/// progress.
pub fn composite(transition: &Transition, from: &Grid, to: &Grid, out: &mut Grid) {
    let progress = transition.progress();
    match transition {
        Transition::Fade { .. } => composite_fade(from, to, progress, out),
        Transition::Slide { direction, .. } => composite_slide(from, to, progress, *direction, out),
        Transition::Cube { .. } => composite_cube(from, to, progress, out),
        Transition::Bloom { .. } => composite_bloom(from, to, progress, out),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Cell;
    use crate::style::{Color, Style};

    fn make_grid(w: u16, h: u16, ch: char, color: Color) -> Grid {
        let mut g = Grid::new(w, h, Cell::blank());
        for y in 0..h {
            for x in 0..w {
                g.set(x, y, ch, Style::DEFAULT.fg(color));
            }
        }
        g
    }

    #[test]
    fn fade_starts_as_from() {
        let from = make_grid(10, 5, 'A', Color::Ansi(1));
        let to = make_grid(10, 5, 'B', Color::Ansi(2));
        let mut out = Grid::new(10, 5, Cell::blank());
        let t = Transition::fade(std::time::Duration::from_millis(100));
        composite(&t, &from, &to, &mut out);
        // At progress 0, the threshold is >= 0.2, so nothing shows 'to'.
        for y in 0..5 {
            for x in 0..10 {
                assert_eq!(out.get(x, y).ch, 'A');
            }
        }
    }

    #[test]
    fn slide_reveals_from_at_zero() {
        let from = make_grid(10, 5, 'A', Color::Ansi(1));
        let to = make_grid(10, 5, 'B', Color::Ansi(2));
        let mut out = Grid::new(10, 5, Cell::blank());
        let t = Transition::slide(std::time::Duration::from_millis(100), SlideDirection::Left);
        // Progress is 0 at construction, so all 'A'.
        composite(&t, &from, &to, &mut out);
        for y in 0..5 {
            for x in 0..10 {
                assert_eq!(out.get(x, y).ch, 'A');
            }
        }
    }

    #[test]
    fn bloom_starts_as_from_and_ends_as_to() {
        let from = make_grid(16, 8, 'A', Color::Ansi(1));
        let to = make_grid(16, 8, 'B', Color::Ansi(2));
        let mut out = Grid::new(16, 8, Cell::blank());

        composite_bloom(&from, &to, 0.0, &mut out);
        for y in 0..8 {
            for x in 0..16 {
                assert_eq!(out.get(x, y).ch, 'A');
            }
        }

        composite_bloom(&from, &to, 1.0, &mut out);
        for y in 0..8 {
            for x in 0..16 {
                assert_eq!(out.get(x, y).ch, 'B');
            }
        }
    }
}
