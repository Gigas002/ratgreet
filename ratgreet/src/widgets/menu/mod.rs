//! A menu: a titled panel listing its entries, the selected one reversed.

use ratatui::{Frame, prelude::Rect, widgets::Paragraph};
use ratgreet_tui_ui::{atoms, molecules::panel::panel, tokens::palette::Palette};

use super::bounds;
use crate::screens::greeter::view_model::{MenuVm, PanelLayout};

#[cfg(test)]
mod tests;

/// Draws the menu centered in `f`.
pub fn render(f: &mut Frame, vm: &MenuVm, layout: &PanelLayout, palette: &Palette) {
    let size = f.area();
    let height = 2 * layout.container_padding + vm.entries.len() as u16;
    let (x, y, width, height) = bounds(layout.width, height, size);

    let container = Rect::new(x, y, width, height);

    for (index, entry) in vm.entries.iter().enumerate() {
        let name = format!("{:1$}", entry, (layout.width as usize).saturating_sub(4));

        let frame = Rect::new(x + 2, y + 2 + index as u16, width.saturating_sub(4), 1);
        let option = Paragraph::new(atoms::menu_entry(palette, name, vm.selected == index));

        f.render_widget(option, frame);
    }

    f.render_widget(panel(palette, Some(&vm.title)), container);
}
