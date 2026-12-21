//! The pieces of the greeter screen, each props and a render function: the status bar,
//! the login panel, a menu, the command editor and the processing panel; and the layout
//! they share (where a panel goes, how wide an input is, how tall the greeting is).

use ratatui::{
    prelude::Rect,
    widgets::{Paragraph, Wrap},
};
use ratgreet_tui_ui::tokens::palette::{Palette, Role};

pub mod command;
pub mod login;
pub mod menu;
pub mod processing;
pub mod status_bar;

#[cfg(test)]
mod tests;

/// A panel `width` × `height`, centered in `area` and clamped to it: `(x, y, width,
/// height)`.
pub fn bounds(width: u16, height: u16, area: Rect) -> (u16, u16, u16, u16) {
    let x = if width < area.width {
        (area.width - width) / 2
    } else {
        0
    };
    let y = if height < area.height {
        (area.height - height) / 2
    } else {
        0
    };

    let (x, width) = if (x + width) >= area.width {
        (0, area.width)
    } else {
        (x, width)
    };
    let (y, height) = if (y + height) >= area.height {
        (0, area.height)
    } else {
        (y, height)
    };

    (x, y, width, height)
}

/// The width of an input after `label`, in a panel `panel_width` wide drawn `width` wide.
pub fn input_width(panel_width: u16, width: u16, label: Option<&str>) -> u16 {
    let width = std::cmp::min(panel_width, width);

    let label_width = match label {
        None => 0,
        Some(label) => label.chars().count(),
    };

    width.saturating_sub(label_width as u16 + 4 + 1)
}

/// The greeting's paragraph wrapped in a panel `width` wide with `padding` on each side,
/// and its height with a row after it; no paragraph and `fallback` rows without one.
pub fn greeting(
    greeting: Option<&str>,
    width: u16,
    padding: u16,
    fallback: u16,
) -> (Option<Paragraph<'_>>, u16) {
    if let Some(greeting) = greeting {
        let paragraph = Paragraph::new(greeting.trim()).wrap(Wrap { trim: false });
        let height = paragraph.line_count(width.saturating_sub(2 * padding)) + 1;

        (Some(paragraph), height as u16)
    } else {
        (None, fallback)
    }
}

/// The message's paragraph wrapped in a panel `width` wide, and its height plus
/// `padding`; no paragraph and `fallback` rows without one.
pub fn message<'a>(
    message: Option<&'a str>,
    palette: &Palette,
    width: u16,
    padding: u16,
    fallback: u16,
) -> (Option<Paragraph<'a>>, u16) {
    if let Some(message) = message {
        let paragraph = Paragraph::new(message.trim_end())
            .wrap(Wrap { trim: true })
            .style(palette.style(Role::Text));
        let height = paragraph.line_count(width.saturating_sub(4));

        (Some(paragraph), height as u16 + padding)
    } else {
        (None, fallback)
    }
}
