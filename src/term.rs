//! The terminal backend: alternate screen, raw mode, diffed output.

use std::io::{self, Write};
use std::time::Duration;

use crossterm::event::{
    self, DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste,
    EnableFocusChange, EnableMouseCapture, Event,
};
use crossterm::execute;
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};

use crate::grid::{Cell, Grid, char_width};
use crate::style::{Color, Modifiers, Style};

/// The terminal backend: enters the alternate screen, puts the terminal in
/// raw mode, hides the cursor, and writes diffs of the back-buffer grid.
pub struct Term {
    /// The previously drawn frame, used to diff against.
    last: Grid,
    /// The style currently active on the terminal, if known.
    sgr: Option<Style>,
    /// Where the terminal cursor is after the last write, if known.
    cursor: Option<(u16, u16)>,
    /// Reused output buffer so drawing allocates nothing per frame.
    out: Vec<u8>,
    left: bool,
}

impl Term {
    /// Enter the alternate screen and start raw mode; paint a blank frame.
    pub fn enter() -> io::Result<Term> {
        let (w, h) = terminal::size()?;
        execute!(
            io::stdout(),
            EnterAlternateScreen,
            EnableMouseCapture,
            EnableBracketedPaste,
            EnableFocusChange
        )?;
        write_ansi(b"\x1b[?25l")?; // hide cursor
        terminal::enable_raw_mode()?;
        Ok(Term {
            last: Grid::new(w, h, Cell::blank()),
            sgr: None,
            cursor: None,
            out: Vec::with_capacity(1 << 16),
            left: false,
        })
    }

    /// The current terminal size `(width, height)`, falling back to the
    /// last known size if the query fails.
    pub fn size(&mut self) -> (u16, u16) {
        terminal::size().unwrap_or_else(|_| (self.last.width(), self.last.height()))
    }

    /// Write the changed cells of `grid` to the terminal.
    ///
    /// Rows that did not change are skipped as a whole, changed cells are
    /// batched into one buffered write, and the cursor is only repositioned
    /// when the next cell is not already under it. The previous frame is
    /// kept in place and updated in place, so drawing does not allocate.
    pub fn draw(&mut self, grid: &Grid) -> io::Result<()> {
        if self.last.width() != grid.width() || self.last.height() != grid.height() {
            self.last = Grid::new(grid.width(), grid.height(), Cell::blank());
            self.cursor = None;
        }
        self.out.clear();
        diff_into(
            &self.last,
            grid,
            &mut self.sgr,
            &mut self.cursor,
            &mut self.out,
        );
        if !self.out.is_empty() {
            let mut stdout = io::stdout();
            stdout.write_all(&self.out)?;
            stdout.flush()?;
        }
        self.last.clone_from(grid);
        Ok(())
    }

    /// Whether an event is waiting. See [`crossterm::event::poll`].
    pub fn poll(&self, dur: Duration) -> io::Result<bool> {
        event::poll(dur)
    }

    /// Read the next event. See [`crossterm::event::read`].
    pub fn read(&self) -> io::Result<Event> {
        event::read()
    }

    /// Move the terminal cursor to 0-based `(x, y)` and show it.
    pub fn set_cursor(&mut self, x: u16, y: u16) -> io::Result<()> {
        let mut out = io::stdout();
        write!(out, "\x1b[{};{}H\x1b[?25h", y + 1, x + 1)?;
        out.flush()?;
        self.cursor = Some((x, y));
        Ok(())
    }

    /// Hide the terminal cursor (used when no widget wants a caret).
    pub fn hide_cursor(&mut self) -> io::Result<()> {
        if self.cursor.take().is_none() {
            return Ok(());
        }
        write_ansi(b"\x1b[?25l")
    }

    /// Leave the alternate screen, restore the cursor, and leave raw mode.
    /// Idempotent.
    pub fn leave(&mut self) -> io::Result<()> {
        if self.left {
            return Ok(());
        }
        let mut out = io::stdout();
        execute!(
            out,
            DisableMouseCapture,
            DisableBracketedPaste,
            DisableFocusChange,
            LeaveAlternateScreen
        )?;
        write_ansi(b"\x1b[?25h")?; // show cursor
        terminal::disable_raw_mode()?;
        out.flush()?;
        self.left = true;
        Ok(())
    }
}

impl Drop for Term {
    fn drop(&mut self) {
        let _ = self.leave();
    }
}

fn write_ansi(bytes: &[u8]) -> io::Result<()> {
    let mut out = io::stdout();
    out.write_all(bytes)?;
    out.flush()
}

/// Append the escape sequences for the changed cells of `new` (compared to
/// `old`) to `out`, updating the tracked SGR state and cursor position.
///
/// Kept free of I/O so it can be unit-tested.
fn diff_into(
    old: &Grid,
    new: &Grid,
    sgr: &mut Option<Style>,
    cursor: &mut Option<(u16, u16)>,
    out: &mut Vec<u8>,
) {
    let height = old.height().min(new.height());
    let width = old.width().min(new.width());
    let mut buf = [0u8; 4];
    for y in 0..height {
        let new_row = new.row(y);
        let old_row = old.row(y);
        if new_row[..width as usize] == old_row[..width as usize] {
            continue;
        }
        for x in 0..width {
            let cell = new_row[x as usize];
            if cell == old_row[x as usize] {
                continue;
            }
            if *cursor != Some((x, y)) {
                let _ = write!(out, "\x1b[{};{}H", y + 1, x + 1);
            }
            if *sgr != Some(cell.style) {
                write_sgr(out, cell.style);
                *sgr = Some(cell.style);
            }
            out.extend_from_slice(cell.ch.encode_utf8(&mut buf).as_bytes());
            *cursor = Some((x + char_width(cell.ch).max(1), y));
        }
    }
}

/// The SGR escape sequence for a style, prefixed with a reset.
fn write_sgr(out: &mut Vec<u8>, style: Style) {
    out.extend_from_slice(b"\x1b[0m");
    match style.fg {
        Color::Default => {}
        Color::Ansi(n) if n < 8 => {
            let _ = write!(out, "\x1b[{}m", 30 + n);
        }
        Color::Ansi(n) => {
            let _ = write!(out, "\x1b[{}m", 90 + n - 8);
        }
        Color::Ansi256(n) => {
            let _ = write!(out, "\x1b[38;5;{}m", n);
        }
        Color::Rgb(r, g, b) => {
            let _ = write!(out, "\x1b[38;2;{};{};{}m", r, g, b);
        }
    }
    match style.bg {
        Color::Default => {}
        Color::Ansi(n) if n < 8 => {
            let _ = write!(out, "\x1b[{}m", 40 + n);
        }
        Color::Ansi(n) => {
            let _ = write!(out, "\x1b[{}m", 100 + n - 8);
        }
        Color::Ansi256(n) => {
            let _ = write!(out, "\x1b[48;5;{}m", n);
        }
        Color::Rgb(r, g, b) => {
            let _ = write!(out, "\x1b[48;2;{};{};{}m", r, g, b);
        }
    }
    for (code, flag) in [
        (1u8, Modifiers::BOLD),
        (2, Modifiers::DIM),
        (3, Modifiers::ITALIC),
        (4, Modifiers::UNDERLINE),
        (5, Modifiers::BLINK),
        (7, Modifiers::REVERSE),
        (9, Modifiers::STRIKETHROUGH),
    ] {
        if style.mods.contains(flag) {
            let _ = write!(out, "\x1b[{}m", code);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid_with(row0: &str, row1: &str) -> Grid {
        let mut g = Grid::new(8, 2, Cell::blank());
        g.set_str(0, 0, row0, Style::DEFAULT);
        g.set_str(0, 1, row1, Style::DEFAULT);
        g
    }

    #[test]
    fn identical_frames_emit_nothing() {
        let a = grid_with("hello", "world");
        let b = a.clone();
        let mut out = Vec::new();
        diff_into(&a, &b, &mut None, &mut None, &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn unchanged_rows_are_skipped() {
        let a = grid_with("hello", "world");
        let b = grid_with("hello", "WORLD");
        let mut out = Vec::new();
        diff_into(&a, &b, &mut None, &mut None, &mut out);
        let text = String::from_utf8(out).unwrap();
        // Nothing from the first row, and the second row is addressed once.
        assert!(!text.contains('h'));
        assert_eq!(text.matches("\x1b[2;1H").count(), 1);
        assert!(text.contains('W'));
    }

    #[test]
    fn adjacent_cells_reuse_the_cursor() {
        let a = Grid::new(8, 1, Cell::blank());
        let b = grid_with("abc", "");
        let mut out = Vec::new();
        let mut cursor = None;
        diff_into(&a, &b, &mut None, &mut cursor, &mut out);
        let text = String::from_utf8(out).unwrap();
        // One cursor move for the whole run, not one per cell.
        assert_eq!(text.matches("\x1b[1;1H").count(), 1);
        assert!(text.contains("abc"));
        assert_eq!(cursor, Some((3, 0)));
    }

    #[test]
    fn style_changes_emit_sgr_once() {
        let a = Grid::new(8, 1, Cell::blank());
        let mut b = Grid::new(8, 1, Cell::blank());
        let style = Style::DEFAULT.fg(Color::Ansi(2)).mods(Modifiers::BOLD);
        b.set_str(0, 0, "ab", style);
        let mut out = Vec::new();
        let mut sgr = None;
        diff_into(&a, &b, &mut sgr, &mut None, &mut out);
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text.matches("\x1b[0m").count(), 1);
        assert_eq!(text.matches("\x1b[32m").count(), 1);
        assert_eq!(text.matches("\x1b[1m").count(), 1);
    }
}
