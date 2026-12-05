//! Draws the greeter screen from its view model: the time line at the top, the panel in
//! the middle, the status bar at the bottom, and the cursor.

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    text::Span,
    widgets::Paragraph,
};
use ratgreet_tui_ui::tokens::palette::{Palette, Role};

use super::view_model::{GreeterVm, PanelVm};
use crate::widgets::{command, login, menu, processing, status_bar};

#[cfg(test)]
mod tests;

const TITLEBAR_INDEX: usize = 1;
const STATUSBAR_INDEX: usize = 3;

/// Draws `vm` on `f`.
pub fn draw(f: &mut Frame, vm: &GreeterVm, palette: &Palette) {
    let chunks = Layout::default()
        .constraints(
            [
                Constraint::Length(vm.window_padding), // Top vertical padding
                Constraint::Length(1),                 // Date and time
                Constraint::Min(1),                    // Main area
                Constraint::Length(1),                 // Status line
                Constraint::Length(vm.window_padding), // Bottom vertical padding
            ]
            .as_ref(),
        )
        .split(f.area());

    if let Some(time) = &vm.time {
        let time = Paragraph::new(Span::from(time.as_str()))
            .alignment(Alignment::Center)
            .style(palette.style(Role::Time));

        f.render_widget(time, chunks[TITLEBAR_INDEX]);
    }

    status_bar::render(
        f,
        chunks[STATUSBAR_INDEX],
        &vm.status,
        vm.window_padding,
        palette,
    );

    let cursor = match &vm.panel {
        PanelVm::Login(login) => login::render(f, login, &vm.layout, palette),
        PanelVm::Command(command) => command::render(f, command, &vm.layout, palette),
        PanelVm::Menu(menu) => {
            menu::render(f, menu, &vm.layout, palette);
            (1, 1)
        }
        PanelVm::Processing(text) => {
            processing::render(f, text, &vm.layout, palette);
            (1, 1)
        }
    };

    if !vm.hide_cursor {
        f.set_cursor_position((cursor.0.saturating_sub(1), cursor.1.saturating_sub(1)));
    }
}
