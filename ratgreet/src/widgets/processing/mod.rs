//! The processing panel: "please wait" in an untitled panel.

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    widgets::Paragraph,
};
use ratgreet_tui_ui::{atoms, molecules::panel::panel, tokens::palette::Palette};

use super::bounds;
use crate::screens::greeter::view_model::PanelLayout;

#[cfg(test)]
mod tests;

/// Draws `text` in a panel centered in `f`.
pub fn render(f: &mut Frame, text: &str, layout: &PanelLayout, palette: &Palette) {
    let size = f.area();

    // Centered and clamped to the terminal, like the other screens.
    let container_padding = layout.container_padding;
    let (x, y, width, height) = bounds(layout.width, 2 * container_padding + 1, size);

    let container = Rect::new(x, y, width, height);
    let frame = Rect::new(
        x + container_padding,
        y + container_padding,
        width.saturating_sub(2 * container_padding),
        height.saturating_sub(2 * container_padding),
    );

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1)].as_ref())
        .split(frame);
    let paragraph = Paragraph::new(atoms::text(palette, text)).alignment(Alignment::Center);

    f.render_widget(paragraph, chunks[0]);
    f.render_widget(panel(palette, None), container);
}
