//! The smallest pieces, each a styled span: a key hint, an action, a prompt, text, a menu
//! entry.

use ratatui::{style::Modifier, text::Span};

use crate::tokens::palette::{Palette, Role};

#[cfg(test)]
mod tests;

/// A key in the status bar (`ESC`, `F2`): reversed, in the keys' color.
pub fn key_hint(palette: &Palette, key: impl Into<String>) -> Span<'static> {
    Span::styled(
        key.into(),
        palette.style(Role::Button).add_modifier(Modifier::REVERSED),
    )
}

/// What a key does, after its hint: a space and `label`, reversed in the keys' color when
/// its panel is `open`, else in the actions' color.
pub fn action(palette: &Palette, label: &str, open: bool) -> Span<'static> {
    let style = if open {
        palette.style(Role::Button).add_modifier(Modifier::REVERSED)
    } else {
        palette.style(Role::Action)
    };
    Span::from(format!(" {label}")).style(style)
}

/// A prompt (`Username:`), bold; nothing for `None`.
pub fn prompt(palette: &Palette, label: Option<impl Into<String>>) -> Span<'static> {
    match label {
        Some(label) => Span::styled(
            label.into(),
            palette.style(Role::Prompt).add_modifier(Modifier::BOLD),
        ),
        None => Span::from(""),
    }
}

/// Plain text.
pub fn text(palette: &Palette, text: impl Into<String>) -> Span<'static> {
    Span::styled(text.into(), palette.style(Role::Text))
}

/// A menu entry, reversed when `selected`.
pub fn menu_entry(palette: &Palette, name: impl Into<String>, selected: bool) -> Span<'static> {
    let style = palette.style(Role::Text);
    if selected {
        Span::styled(name.into(), style.add_modifier(Modifier::REVERSED))
    } else {
        Span::styled(name.into(), style)
    }
}
