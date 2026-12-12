//! The cell grid: the back buffer widgets paint into.

use unicode_width::UnicodeWidthChar;

use crate::layout::Rect;
use crate::style::{Color, Style};

/// The display width of a character: 0 for control characters and
/// zero-width ones (e.g. combining marks), otherwise the Unicode width.
pub fn char_width(ch: char) -> u16 {
    match ch {
        '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}' => 0,
        _ => UnicodeWidthChar::width(ch).unwrap_or(0) as u16,
    }
}

/// The display width of a string: the sum of its characters' widths.
pub fn str_width(s: &str) -> usize {
    s.chars().map(|c| char_width(c) as usize).sum()
}

/// The longest prefix of `s` that fits in `width` display columns. When the
/// string has to be clipped, the last column is an ellipsis `…`.
pub fn truncate_width(s: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    if str_width(s) <= width {
        return s.to_string();
    }
    let mut out = String::new();
    let mut w = 0usize;
    for ch in s.chars() {
        let cw = char_width(ch) as usize;
        if w + cw > width - 1 {
            break;
        }
        out.push(ch);
        w += cw;
    }
    out.push('…');
    out
}

/// One cell of the grid: a character plus its [`Style`].
///
/// Semi-transparent cells (opacity < 255) are pre-blended into solid colors
/// when written, so the diff renderer only ever stores resolved colors.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    pub ch: char,
    pub style: Style,
}

impl Cell {
    pub const fn new(ch: char, style: Style) -> Cell {
        Cell { ch, style }
    }

    pub const fn blank() -> Cell {
        Cell::new(' ', Style::DEFAULT)
    }
}

/// The back buffer a widget tree paints into.
///
/// Widgets paint into a [`Grid`] as the [`App`](crate::app::App) lays them
/// out; the app diffs the grid against the previous frame and writes only
/// the changed cells to the terminal.
///
/// The grid holds an assumed *canvas* background color (default black) that
/// semi-transparent cells are blended toward, producing crisp transparency
/// on top of any dark terminal theme.
#[derive(Debug)]
pub struct Grid {
    width: usize,
    height: usize,
    /// The canvas foreground color semi-transparent cells blend toward.
    canvas_fg: Color,
    /// The canvas background color semi-transparent cells blend toward.
    canvas_bg: Color,
    cells: Vec<Cell>,
}

impl Clone for Grid {
    fn clone(&self) -> Grid {
        Grid {
            width: self.width,
            height: self.height,
            canvas_fg: self.canvas_fg,
            canvas_bg: self.canvas_bg,
            cells: self.cells.clone(),
        }
    }

    /// Reuse the existing cell buffer when possible: the diff renderer
    /// snapshots every frame, and this keeps that allocation-free.
    fn clone_from(&mut self, source: &Grid) {
        self.width = source.width;
        self.height = source.height;
        self.canvas_fg = source.canvas_fg;
        self.canvas_bg = source.canvas_bg;
        self.cells.clone_from(&source.cells);
    }
}

impl Grid {
    pub fn new(width: u16, height: u16, fill: Cell) -> Grid {
        let width = width as usize;
        let height = height as usize;
        Grid {
            width,
            height,
            canvas_fg: Color::Default,
            canvas_bg: Color::Default,
            cells: vec![fill; width * height],
        }
    }

    /// Set the canvas colors that semi-transparent cells are blended toward.
    /// Defaults to black `(0, 0, 0)` on both sides; set these to match your
    /// terminal theme (e.g. Catppuccin mocha base `#1e1e2e`) so transparency
    /// looks right against it.
    pub fn set_canvas_colors(&mut self, fg: Color, bg: Color) {
        self.canvas_fg = fg;
        self.canvas_bg = bg;
    }

    /// Resolve a style into solid colors by alpha-blending semi-transparent
    /// cells over the canvas colors. Fully opaque styles pass through.
    fn resolve_style(&self, style: Style) -> Style {
        if style.opacity == 255 {
            return style;
        }
        let alpha = style.opacity;
        let fg = style.fg.alpha_over(self.canvas_fg, alpha);
        let bg = style.bg.alpha_over(self.canvas_bg, alpha);
        Style {
            fg,
            bg,
            mods: style.mods,
            opacity: 255,
        }
    }

    pub fn width(&self) -> u16 {
        self.width as u16
    }

    pub fn height(&self) -> u16 {
        self.height as u16
    }

    /// Read the cell at `(x, y)`; blank when out of bounds.
    pub fn get(&self, x: u16, y: u16) -> Cell {
        if (x as usize) < self.width && (y as usize) < self.height {
            self.cells[y as usize * self.width + x as usize]
        } else {
            Cell::blank()
        }
    }

    /// Write a cell at `(x, y)`; ignored when out of bounds. Semi-transparent
    /// styles are blended over the canvas before storing.
    pub fn set(&mut self, x: u16, y: u16, ch: char, style: Style) {
        if (x as usize) < self.width && (y as usize) < self.height {
            self.cells[y as usize * self.width + x as usize] =
                Cell::new(ch, self.resolve_style(style));
        }
    }

    /// Write `text` with `style` starting at `(x, y)`.
    ///
    /// Wide characters occupy two cells; the second cell is blanked to
    /// match the rendered output. Text is clipped to the grid edge and
    /// zero-width characters are skipped. Returns the next `x` after the
    /// last written character.
    pub fn set_str(&mut self, x: u16, y: u16, text: &str, style: Style) -> u16 {
        if (y as usize) >= self.height {
            return x;
        }
        let style = self.resolve_style(style);
        let mut x = x;
        for ch in text.chars() {
            let w = char_width(ch);
            if w == 0 {
                continue;
            }
            if (x as usize) >= self.width || (w as usize) > self.width - x as usize {
                break;
            }
            self.set(x, y, ch, style);
            if w > 1 {
                self.set(x + 1, y, ' ', style);
            }
            x += w;
        }
        x
    }

    /// Fill the rectangle with `ch` and `style`, clipped to the grid.
    /// Semi-transparent styles are blended over the canvas before storing.
    pub fn fill_rect(&mut self, area: Rect, ch: char, style: Style) {
        let area = area.intersection(Rect::new(0, 0, self.width(), self.height()));
        if area.is_empty() {
            return;
        }
        let cell = Cell::new(ch, self.resolve_style(style));
        let (x0, x1) = (area.x as usize, area.right() as usize);
        for y in area.y as usize..area.bottom() as usize {
            let start = y * self.width;
            self.cells[start + x0..start + x1].fill(cell);
        }
    }

    /// Set every cell to blank with `style`. Semi-transparent styles are
    /// blended over the canvas before storing.
    pub fn clear(&mut self, style: Style) {
        let cell = Cell::new(' ', self.resolve_style(style));
        self.cells.fill(cell);
    }

    /// The cells of row `y`; empty when out of bounds.
    pub fn row(&self, y: u16) -> &[Cell] {
        if (y as usize) < self.height {
            let start = y as usize * self.width;
            &self.cells[start..start + self.width]
        } else {
            &[]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_rect_clips_to_the_grid() {
        let mut g = Grid::new(4, 3, Cell::blank());
        g.fill_rect(Rect::new(2, 1, 10, 10), 'x', Style::DEFAULT);
        assert_eq!(g.get(2, 1).ch, 'x');
        assert_eq!(g.get(3, 2).ch, 'x');
        assert_eq!(g.get(1, 1).ch, ' ');
        assert_eq!(g.get(2, 0).ch, ' ');
        // Fully out of bounds is a no-op.
        g.fill_rect(Rect::new(20, 20, 3, 3), 'y', Style::DEFAULT);
        assert_eq!(g.get(3, 2).ch, 'x');
        assert_eq!(g.get(0, 0).ch, ' ');
    }

    #[test]
    fn truncate_width_counts_display_columns() {
        assert_eq!(truncate_width("hello", 10), "hello");
        assert_eq!(truncate_width("hello", 5), "hello");
        assert_eq!(truncate_width("hello", 4), "hel…");
        assert_eq!(truncate_width("hello", 1), "…");
        assert_eq!(truncate_width("hello", 0), "");
        // Wide characters occupy two columns each.
        assert_eq!(truncate_width("中中中", 5), "中中…");
    }

    #[test]
    fn clone_from_matches_the_source() {
        let mut a = Grid::new(3, 2, Cell::blank());
        a.set(1, 1, 'x', Style::DEFAULT);
        let mut b = Grid::new(1, 1, Cell::new('q', Style::DEFAULT));
        b.clone_from(&a);
        assert_eq!(b.width(), 3);
        assert_eq!(b.height(), 2);
        assert_eq!(b.get(1, 1).ch, 'x');
        assert_eq!(b.get(0, 0).ch, ' ');
    }

    #[test]
    fn clear_resets_every_cell() {
        let mut g = Grid::new(3, 2, Cell::new('x', Style::DEFAULT));
        g.clear(Style::DEFAULT);
        for y in 0..2 {
            for x in 0..3 {
                assert_eq!(g.get(x, y), Cell::blank());
            }
        }
    }
}
