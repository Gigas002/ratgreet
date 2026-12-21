//! A panel: a plain border in the borders' color around the container's background, with
//! an optional title (` title `) in the titles' color.

use ratatui::{
    text::Span,
    widgets::{Block, BorderType, Borders},
};

use crate::tokens::palette::{Palette, Role};

#[cfg(test)]
mod tests;

/// The panel's block, titled `title` if given.
pub fn panel(palette: &Palette, title: Option<&str>) -> Block<'static> {
    let block = Block::default();
    let block = match title {
        Some(title) => block
            .title(Span::from(format!(" {title} ")))
            .title_style(palette.style(Role::Title)),
        None => block,
    };
    block
        .style(palette.style(Role::Container))
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(palette.style(Role::Border))
}
