//! The command editor: a titled panel with the command being typed.

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::Span,
    widgets::Paragraph,
};
use ratgreet_tui_ui::{
    atoms,
    molecules::panel::panel,
    tokens::palette::{Palette, Role},
};

use super::{bounds, input_width};
use crate::screens::greeter::view_model::{CommandVm, PanelLayout};

#[cfg(test)]
mod tests;

/// Draws the editor centered in `f`; where the cursor goes (1-based).
pub fn render(
    f: &mut Frame,
    vm: &CommandVm,
    layout: &PanelLayout,
    palette: &Palette,
) -> (u16, u16) {
    let size = f.area();
    let container_padding = layout.container_padding;
    let (x, y, width, height) = bounds(layout.width, (2 * container_padding) + 1, size);

    let container = Rect::new(x, y, width, height);
    let frame = Rect::new(
        x + container_padding,
        y + container_padding,
        width.saturating_sub(container_padding),
        height.saturating_sub(container_padding),
    );

    f.render_widget(panel(palette, Some(&vm.title)), container);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1)].as_ref())
        .split(frame);
    let cursor = chunks[0];

    let label = Paragraph::new(atoms::prompt(palette, Some(vm.label.as_str())))
        .style(palette.style(Role::Prompt));
    let value = Paragraph::new(Span::from(vm.value.as_str())).style(palette.style(Role::Input));

    f.render_widget(label, chunks[0]);
    f.render_widget(
        value,
        Rect::new(
            1 + chunks[0].x + vm.label.chars().count() as u16,
            chunks[0].y,
            input_width(layout.width, width, Some(&vm.label)),
            1,
        ),
    );

    (
        2 + cursor.x + vm.label.chars().count() as u16 + vm.cursor,
        cursor.y + 1,
    )
}
