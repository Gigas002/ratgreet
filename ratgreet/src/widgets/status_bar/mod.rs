//! The status bar: each key and what it does on the left, caps lock on the right.

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::Paragraph,
};
use ratgreet_tui_ui::{atoms, tokens::palette::Palette};

use crate::screens::greeter::view_model::StatusVm;
use crate::strings;

#[cfg(test)]
mod tests;

const LEFT_INDEX: usize = 1;
const RIGHT_INDEX: usize = 2;

/// Draws the bar in `area`, `padding` cells in from each side.
pub fn render(f: &mut Frame, area: Rect, vm: &StatusVm, padding: u16, palette: &Palette) {
    let caps = strings::get("status_caps");
    let right_width = 1 + padding + caps.chars().count() as u16;
    let left_width = f
        .area()
        .width
        .saturating_sub(padding)
        .saturating_sub(right_width);

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Length(padding),
                Constraint::Length(left_width),
                Constraint::Length(right_width),
                Constraint::Length(padding),
            ]
            .as_ref(),
        )
        .split(area);

    let mut spans = Vec::new();
    for (index, action) in vm.actions.iter().enumerate() {
        if index > 0 {
            spans.push(Span::from(" "));
        }
        spans.push(atoms::key_hint(palette, action.key.as_str()));
        spans.push(atoms::action(palette, &action.label, action.open));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), chunks[LEFT_INDEX]);

    if vm.caps_lock {
        let right = Paragraph::new(atoms::key_hint(palette, caps)).alignment(Alignment::Right);

        f.render_widget(right, chunks[RIGHT_INDEX]);
    }
}
