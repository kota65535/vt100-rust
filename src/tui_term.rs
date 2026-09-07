//! Glue for rendering a [`Screen`](crate::Screen) with
//! [`tui_term::widget::PseudoTerminal`].

use ratatui::style::{Modifier, Style};

impl tui_term::widget::Screen for crate::Screen {
    type C = crate::Cell;

    fn cell(&self, row: u16, col: u16) -> Option<&Self::C> {
        self.cell(row, col)
    }

    fn hide_cursor(&self) -> bool {
        self.hide_cursor()
    }

    fn cursor_position(&self) -> (u16, u16) {
        self.cursor_position()
    }
}

impl tui_term::widget::Screen for crate::EntireScreen<'_> {
    type C = crate::Cell;

    fn cell(&self, row: u16, col: u16) -> Option<&Self::C> {
        self.cell(row, col)
    }

    fn hide_cursor(&self) -> bool {
        true
    }

    fn cursor_position(&self) -> (u16, u16) {
        (0, 0)
    }
}

impl tui_term::widget::Cell for crate::Cell {
    fn has_contents(&self) -> bool {
        self.has_contents()
    }

    fn apply(&self, cell: &mut ratatui::buffer::Cell) {
        cell.set_symbol(self.contents());
        let mut style = Style::reset();
        if self.bold() {
            style = style.add_modifier(Modifier::BOLD);
        }
        if self.dim() {
            style = style.add_modifier(Modifier::DIM);
        }
        if self.italic() {
            style = style.add_modifier(Modifier::ITALIC);
        }
        if self.underline() {
            style = style.add_modifier(Modifier::UNDERLINED);
        }
        if self.inverse() {
            style = style.add_modifier(Modifier::REVERSED);
        }
        cell.set_style(style);
        cell.set_fg(color(self.fgcolor()));
        cell.set_bg(color(self.bgcolor()));
    }
}

fn color(c: crate::Color) -> ratatui::style::Color {
    match c {
        crate::Color::Default => ratatui::style::Color::Reset,
        crate::Color::Idx(i) => ratatui::style::Color::Indexed(i),
        crate::Color::Rgb(r, g, b) => ratatui::style::Color::Rgb(r, g, b),
    }
}
