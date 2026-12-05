use std::error::Error;

use libratgreet::{Greeter, model::menu::MenuItem};
use ratatui::{prelude::Rect, widgets::Paragraph};
use ratgreet_tui_ui::{atoms, molecules::panel::panel, tokens::palette::Palette};

use crate::ui::{Frame, util::get_rect_bounds};

/// Draws a menu.
pub trait DrawMenu {
    /// Draws it centered; the cursor position.
    fn draw(
        &self,
        greeter: &Greeter,
        palette: &Palette,
        f: &mut Frame,
    ) -> Result<(u16, u16), Box<dyn Error>>;
}

impl<T> DrawMenu for libratgreet::model::menu::Menu<T>
where
    T: MenuItem,
{
    fn draw(
        &self,
        greeter: &Greeter,
        palette: &Palette,
        f: &mut Frame,
    ) -> Result<(u16, u16), Box<dyn Error>> {
        let size = f.area();
        let (x, y, width, height) = get_rect_bounds(greeter, size, self.options.len());

        let container = Rect::new(x, y, width, height);

        let block = panel(palette, Some(&self.title));

        for (index, option) in self.options.iter().enumerate() {
            let name = option.format();
            let name = format!("{:1$}", name, (greeter.width() as usize).saturating_sub(4));

            let frame = Rect::new(x + 2, y + 2 + index as u16, width.saturating_sub(4), 1);
            let option_text = atoms::menu_entry(palette, name, self.selected == index);
            let option = Paragraph::new(option_text);

            f.render_widget(option, frame);
        }

        f.render_widget(block, container);

        Ok((1, 1))
    }
}
