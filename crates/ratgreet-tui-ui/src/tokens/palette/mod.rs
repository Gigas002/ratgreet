//! The palette: a color for each role the look uses, and the style of each role.

use ratatui::style::{Color, Style};

#[cfg(test)]
mod tests;

/// A role a color fills.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The panels' background.
    Container,
    /// The time line.
    Time,
    /// Plain text.
    Text,
    /// The panels' borders.
    Border,
    /// The panels' titles.
    Title,
    /// The greeting.
    Greet,
    /// The prompts.
    Prompt,
    /// What is typed.
    Input,
    /// The status bar's actions.
    Action,
    /// The status bar's keys, and the action of the panel that is open.
    Button,
}

const ROLES: usize = 10;

/// A color for each role, or none (the terminal's own).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Palette {
    colors: [Option<Color>; ROLES],
}

impl Palette {
    /// The palette with `colors` set; unset roles take another's: the time and the
    /// greeting take the text's, the titles the borders', the keys the actions'.
    pub fn new(colors: &[(Role, Color)]) -> Self {
        let mut palette = Self::default();
        for &(role, color) in colors {
            palette.colors[role as usize] = Some(color);
        }
        for (role, from) in [
            (Role::Time, Role::Text),
            (Role::Greet, Role::Text),
            (Role::Title, Role::Border),
            (Role::Button, Role::Action),
        ] {
            if palette.colors[role as usize].is_none() {
                palette.colors[role as usize] = palette.colors[from as usize];
            }
        }
        palette
    }

    /// The color of `role`, if set.
    pub fn color(&self, role: Role) -> Option<Color> {
        self.colors[role as usize]
    }

    /// The style of `role`: its color as the background for [`Role::Container`], as the
    /// foreground for the others; the terminal's when unset.
    pub fn style(&self, role: Role) -> Style {
        match (role, self.color(role)) {
            (_, None) => Style::default(),
            (Role::Container, Some(color)) => Style::default().bg(color),
            (_, Some(color)) => Style::default().fg(color),
        }
    }
}
