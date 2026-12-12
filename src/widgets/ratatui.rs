//! Ratatui-inspired data widgets: progress gauges, sparklines, bar charts,
//! tabs and tables. They follow booms' reference-based [`Widget`] trait and
//! paint directly into the [`Grid`]: no extra dependencies.

use crate::grid::{Grid, char_width, str_width};
use crate::layout::{Constraint, Rect};
use crate::style::{Color, Modifiers, Style};
use crate::widgets::Widget;
use crate::widgets::shading::{glow, mix};

/// Left-aligned partial block glyphs for sub-cell precision.
const PARTIALS: [char; 9] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'];

/// A filled-block progress gauge with a percentage label.
pub struct Gauge {
    ratio: f32,
    label: Option<String>,
    filled: char,
    empty: char,
    color: Color,
}

impl Gauge {
    pub fn new(ratio: f32) -> Gauge {
        Gauge {
            ratio: ratio.clamp(0.0, 1.0),
            label: None,
            filled: '█',
            empty: '░',
            color: Color::Ansi(10),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Gauge {
        self.label = Some(label.into());
        self
    }

    pub fn color(mut self, color: Color) -> Gauge {
        self.color = color;
        self
    }

    pub fn ratio(mut self, ratio: f32) -> Gauge {
        self.ratio = ratio.clamp(0.0, 1.0);
        self
    }
}

impl Widget for Gauge {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(1)
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let text = match &self.label {
            Some(l) => format!(" {} ", l),
            None => format!(" {}% ", (self.ratio * 100.0).round() as u16),
        };
        grid.set_str(area.x, area.y, &text, Style::DEFAULT.fg(Color::Ansi(15)));
        let bar_start = area.x + char_width_first(&text);
        let bar_w = area.right().saturating_sub(bar_start);
        if bar_w == 0 {
            return;
        }
        // Sub-cell precision: a full block for whole cells and a partial
        // block for the fractional remainder, so the bar glides instead of
        // stepping.
        let exact = self.ratio * bar_w as f32;
        let full = exact.floor() as u16;
        let part = ((exact - full as f32) * 8.0).round() as usize;
        let empty_style = Style::DEFAULT.fg(Color::Ansi(8));
        for i in 0..bar_w {
            let t = i as f32 / bar_w.max(1) as f32;
            let color = mix(self.color, glow(self.color, 0.45), t);
            let (ch, st) = if i < full {
                (self.filled, Style::DEFAULT.fg(color).mods(Modifiers::BOLD))
            } else if i == full && part > 0 {
                (
                    PARTIALS[part.min(8)],
                    Style::DEFAULT.fg(color).mods(Modifiers::BOLD),
                )
            } else {
                (self.empty, empty_style)
            };
            grid.set(bar_start + i, area.y, ch, st);
        }
    }
}

fn char_width_first(s: &str) -> u16 {
    s.chars().map(char_width).sum()
}

/// A compact single-line gauge using a thin track and marker.
pub struct LineGauge {
    ratio: f32,
    label: Option<String>,
    color: Color,
}

impl LineGauge {
    pub fn new(ratio: f32) -> LineGauge {
        LineGauge {
            ratio: ratio.clamp(0.0, 1.0),
            label: None,
            color: Color::Ansi(6),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> LineGauge {
        self.label = Some(label.into());
        self
    }

    pub fn color(mut self, color: Color) -> LineGauge {
        self.color = color;
        self
    }
}

impl Widget for LineGauge {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(1)
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let label = self.label.as_deref().unwrap_or("");
        let label_w = char_width_first(label);
        let bar_w = area.width.saturating_sub(label_w).saturating_sub(1);
        if label_w > 0 {
            grid.set_str(area.x, area.y, label, Style::DEFAULT.fg(Color::Ansi(7)));
        }
        let bx = area.x + label_w + 1;
        let pos = (self.ratio * bar_w as f32).round() as u16;
        for i in 0..bar_w {
            let t = i as f32 / bar_w.max(1) as f32;
            let ch = if i == pos {
                '┿'
            } else if i < pos {
                '━'
            } else {
                '─'
            };
            let st = if i == pos {
                Style::DEFAULT.fg(Color::Ansi(15)).mods(Modifiers::BOLD)
            } else if i < pos {
                Style::DEFAULT.fg(mix(self.color, glow(self.color, 0.4), t))
            } else {
                Style::DEFAULT.fg(Color::Ansi(8))
            };
            grid.set(bx + i, area.y, ch, st);
        }
    }
}

/// A sparkline: a row of vertical bars from a series of values.
pub struct Sparkline {
    data: Vec<u64>,
    color: Color,
}

impl Sparkline {
    pub fn new<I: IntoIterator<Item = u64>>(data: I) -> Sparkline {
        Sparkline {
            data: data.into_iter().collect(),
            color: Color::Ansi(6),
        }
    }

    pub fn color(mut self, color: Color) -> Sparkline {
        self.color = color;
        self
    }
}

impl Widget for Sparkline {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(1)
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.width == 0 || area.height == 0 || self.data.is_empty() {
            return;
        }
        let bars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        let max = self.data.iter().copied().max().unwrap_or(1).max(1) as f32;
        for i in 0..area.width as usize {
            let idx = (i * self.data.len() / area.width as usize).min(self.data.len() - 1);
            let v = self.data[idx] as f32 / max;
            let level = ((v * (bars.len() - 1) as f32).round() as usize).min(bars.len() - 1);
            // Brighter hues for taller bars: the sparkline reads as a glow.
            let color = mix(self.color, glow(self.color, 0.55), v);
            grid.set(
                area.x + i as u16,
                area.y,
                bars[level],
                Style::DEFAULT.fg(color),
            );
        }
    }
}

/// A horizontal bar chart with labels.
pub struct BarChart {
    bars: Vec<(String, u64)>,
    color: Color,
}

impl BarChart {
    pub fn new<I, S>(bars: I) -> BarChart
    where
        I: IntoIterator<Item = (S, u64)>,
        S: Into<String>,
    {
        BarChart {
            bars: bars.into_iter().map(|(s, v)| (s.into(), v)).collect(),
            color: Color::Ansi(12),
        }
    }

    pub fn color(mut self, color: Color) -> BarChart {
        self.color = color;
        self
    }
}

impl Widget for BarChart {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(self.bars.len() as u16)
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.height == 0 || self.bars.is_empty() {
            return;
        }
        let label_w = self
            .bars
            .iter()
            .map(|(l, _)| char_width_first(l) as usize)
            .max()
            .unwrap_or(0)
            .min(area.width as usize)
            + 1;
        let bar_w = area.width as usize - label_w;
        let max = self.bars.iter().map(|(_, v)| *v).max().unwrap_or(1).max(1) as f32;
        for (i, (label, value)) in self.bars.iter().enumerate() {
            let y = area.y + i as u16;
            if y >= area.bottom() {
                break;
            }
            grid.set_str(area.x, y, label, Style::DEFAULT.fg(Color::Ansi(7)));
            let n = ((*value as f32 / max) * bar_w as f32).round() as usize;
            for j in 0..bar_w {
                grid.set(
                    area.x + label_w as u16 + j as u16,
                    y,
                    if j < n { '█' } else { ' ' },
                    Style::DEFAULT.fg(self.color),
                );
            }
        }
    }
}

/// A tab bar with a selected tab, styled after ratatui's `Tabs`.
pub struct Tabs {
    titles: Vec<String>,
    selected: usize,
    style: Style,
    selected_style: Style,
}

impl Tabs {
    pub fn new<I, S>(titles: I) -> Tabs
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Tabs {
            titles: titles.into_iter().map(Into::into).collect(),
            selected: 0,
            style: Style::DEFAULT.fg(Color::Ansi(7)),
            // A cozy pill: dark text on a warm highlight.
            selected_style: Style::DEFAULT
                .fg(Color::Ansi(0))
                .bg(Color::Ansi(14))
                .mods(Modifiers::BOLD),
        }
    }

    pub fn selected(mut self, selected: usize) -> Tabs {
        self.selected = selected;
        self
    }

    /// Style of unselected tabs.
    pub fn style(mut self, style: Style) -> Tabs {
        self.style = style;
        self
    }

    /// Style of the selected tab (drawn as a pill).
    pub fn selected_style(mut self, style: Style) -> Tabs {
        self.selected_style = style;
        self
    }

    pub fn select(&mut self, selected: usize) {
        self.selected = selected.min(self.titles.len().saturating_sub(1));
    }

    pub fn selection(&self) -> usize {
        self.selected
    }
}

impl Widget for Tabs {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(1)
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.height == 0 {
            return;
        }
        let selected = self.selected.min(self.titles.len().saturating_sub(1));
        let mut x = area.x;
        for (i, title) in self.titles.iter().enumerate() {
            let st = if i == selected {
                self.selected_style
            } else {
                self.style
            };
            let label = format!(" {} ", title);
            let end = grid.set_str(x, area.y, &label, st);
            x = end;
            if i + 1 < self.titles.len() {
                grid.set(x, area.y, '│', Style::DEFAULT.fg(Color::Ansi(8)));
                x += 1;
            }
            if x >= area.right() {
                break;
            }
        }
    }
}

/// A simple table with a header row and data rows.
pub struct Table {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
    header_style: Style,
    row_style: Style,
    striped: bool,
    separator: bool,
}

impl Table {
    pub fn new(header: Vec<String>, rows: Vec<Vec<String>>) -> Table {
        Table {
            header,
            rows,
            header_style: Style::DEFAULT.fg(Color::Ansi(14)).mods(Modifiers::BOLD),
            row_style: Style::DEFAULT.fg(Color::Ansi(7)),
            striped: true,
            separator: true,
        }
    }

    /// Alternate rows are dimmed for readability. On by default.
    pub fn striped(mut self, striped: bool) -> Table {
        self.striped = striped;
        self
    }

    /// Draw a rule between the header and the body. On by default.
    pub fn separator(mut self, separator: bool) -> Table {
        self.separator = separator;
        self
    }

    pub fn header_style(mut self, style: Style) -> Table {
        self.header_style = style;
        self
    }

    pub fn row_style(mut self, style: Style) -> Table {
        self.row_style = style;
        self
    }

    fn header_rows(&self) -> u16 {
        if self.header.is_empty() { 0 } else { 1 }
    }

    fn separator_rows(&self) -> u16 {
        if self.separator && !self.header.is_empty() {
            1
        } else {
            0
        }
    }
}

impl Widget for Table {
    fn constraint(&self) -> Constraint {
        Constraint::Exact(self.rows.len() as u16 + self.header_rows() + self.separator_rows())
    }

    fn render(&self, area: Rect, grid: &mut Grid) {
        if area.height == 0 {
            return;
        }
        let cols = self
            .header
            .len()
            .max(self.rows.iter().map(Vec::len).max().unwrap_or(0));
        if cols == 0 {
            return;
        }
        // Column widths from display width, plus one space of padding.
        let widths: Vec<usize> = (0..cols)
            .map(|c| {
                let mut w = self.header.get(c).map(|s| str_width(s)).unwrap_or(0);
                for row in &self.rows {
                    if let Some(cell) = row.get(c) {
                        w = w.max(str_width(cell));
                    }
                }
                (w + 2).min(area.width as usize)
            })
            .collect();
        let mut y = area.y;
        if !self.header.is_empty() && y < area.bottom() {
            draw_table_row(grid, area, &widths, y, &self.header, self.header_style);
            y += 1;
        }
        if self.separator && !self.header.is_empty() && y < area.bottom() {
            let rule = "─".repeat(area.width as usize);
            grid.set_str(area.x, y, &rule, Style::DEFAULT.fg(Color::Ansi(8)));
            y += 1;
        }
        for (i, row) in self.rows.iter().enumerate() {
            if y >= area.bottom() {
                break;
            }
            let mut style = self.row_style;
            if self.striped && i % 2 == 1 {
                style = style.mods(style.mods.union(Modifiers::DIM));
            }
            draw_table_row(grid, area, &widths, y, row, style);
            y += 1;
        }
    }
}

/// Draw one table row, fitting each cell into its column so long cells never
/// bleed into the next column.
fn draw_table_row(
    grid: &mut Grid,
    area: Rect,
    widths: &[usize],
    y: u16,
    cells: &[String],
    style: Style,
) {
    let mut x = area.x;
    for (c, cell) in cells.iter().enumerate() {
        if x >= area.right() || c >= widths.len() {
            break;
        }
        let fitted = crate::grid::truncate_width(cell, widths[c].saturating_sub(2));
        grid.set_str(x, y, &fitted, style);
        x += widths[c].min((area.right() - x) as usize) as u16;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gauge_fills_proportionally() {
        let g = Gauge::new(0.5);
        let mut grid = Grid::new(12, 1, crate::grid::Cell::blank());
        g.render(Rect::new(0, 0, 12, 1), &mut grid);
        let filled = (0..12).filter(|&x| grid.get(x, 0).ch == '█').count();
        assert!(filled > 0 && filled < 12);
    }

    #[test]
    fn sparkline_uses_bars() {
        let s = Sparkline::new([1, 5, 3, 9]);
        let mut grid = Grid::new(4, 1, crate::grid::Cell::blank());
        s.render(Rect::new(0, 0, 4, 1), &mut grid);
        assert_eq!(grid.get(3, 0).ch, '█');
    }

    #[test]
    fn gauge_uses_a_partial_block_for_the_remainder() {
        let g = Gauge::new(0.5);
        let mut grid = Grid::new(12, 1, crate::grid::Cell::blank());
        g.render(Rect::new(0, 0, 12, 1), &mut grid);
        // Label is 5 wide, bar is 7: 3 full cells, then a half block.
        let chars: Vec<char> = (5..12).map(|x| grid.get(x, 0).ch).collect();
        assert_eq!(chars[0], '█');
        assert_eq!(chars[3], '▌');
    }

    #[test]
    fn tabs_draw_the_selected_pill() {
        let tabs = Tabs::new(["one", "two"]);
        let mut grid = Grid::new(24, 1, crate::grid::Cell::blank());
        tabs.render(Rect::new(0, 0, 24, 1), &mut grid);
        assert_eq!(grid.get(0, 0).ch, ' ');
        assert_eq!(grid.get(0, 0).style.bg, Color::Ansi(14));
        assert!(grid.get(0, 0).style.mods.contains(Modifiers::BOLD));
    }

    #[test]
    fn table_has_header_separator_and_stripes() {
        let table = Table::new(
            vec!["name".into(), "n".into()],
            vec![
                vec!["alpha".into(), "1".into()],
                vec!["beta".into(), "2".into()],
            ],
        );
        let mut grid = Grid::new(20, 4, crate::grid::Cell::blank());
        table.render(Rect::new(0, 0, 20, 4), &mut grid);
        assert_eq!(grid.get(0, 0).ch, 'n'); // header
        assert_eq!(grid.get(0, 1).ch, '─'); // separator
        assert_eq!(grid.get(0, 2).ch, 'a'); // first row
        assert_eq!(grid.get(0, 3).ch, 'b'); // second row
        // Every other row is dimmed.
        assert!(!grid.get(0, 2).style.mods.contains(Modifiers::DIM));
        assert!(grid.get(0, 3).style.mods.contains(Modifiers::DIM));
    }
}
