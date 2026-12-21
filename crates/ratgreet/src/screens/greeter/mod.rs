//! The greeter screen. Its state is ratgreet-core's `Greeter` (the login under way, the
//! menus), which keys and greetd change; this module holds what the screen adds: the
//! [`Options`] of the look, resolved from the theme and config. [`view_model`] turns both
//! into what is drawn, and [`view`] draws it.
//!
//! ```text
//!                 Fri, 04 Dec 2026 - 21:03                    the time line (optional)
//!
//!         ┌ Authenticate into host ─────────────┐
//!         │          Welcome to host            │             the greeting
//!         │ Username: grace                     │
//!         │ Password: *****                     │             greetd's prompt
//!         └─────────────────────────────────────┘
//!               Authentication failed              a message from greetd
//!
//!  ESC Reset F2 Change command F3 Choose session F12 Power SESS sway    CAPS LOCK
//! ```
//!
//! The command editor, the sessions and power menus and the "please wait" panel take the
//! login panel's place in their modes.

use crate::config::SecretDisplayMode;
use crate::settings::Settings;
use crate::theme::GreetAlign;

pub mod view;
pub mod view_model;

#[cfg(test)]
mod tests;

/// How secret answers show while typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretDisplay {
    /// Nothing shows.
    Hidden,
    /// As typed.
    Plain,
    /// One mask character per character typed.
    Masked(char),
}

impl SecretDisplay {
    /// Whether typed characters show at all.
    pub fn shows_input(&self) -> bool {
        !matches!(self, SecretDisplay::Hidden)
    }
}

/// The look, resolved from the theme and config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The panels' width, in cells.
    pub width: u16,
    /// Cells between the screen's edge and the bars.
    pub window_padding: u16,
    /// Cells between a panel's border and its content, the border included.
    pub container_padding: u16,
    /// Rows between the user name and greetd's prompt.
    pub prompt_padding: u16,
    /// How the greeting is aligned.
    pub greet_align: GreetAlign,
    /// Whether the time line shows.
    pub show_time: bool,
    /// The time line's `strftime` format, else the default.
    pub time_format: Option<String>,
    /// How secret answers show.
    pub secret_display: SecretDisplay,
}

impl Default for Options {
    /// The theme's defaults: 80 wide, no window padding, one cell of container padding,
    /// one row before the prompt, centered, no time line, secrets masked with `*`.
    fn default() -> Self {
        Self {
            width: 80,
            window_padding: 0,
            container_padding: 2,
            prompt_padding: 1,
            greet_align: GreetAlign::Center,
            show_time: false,
            time_format: None,
            secret_display: SecretDisplay::Masked('*'),
        }
    }
}

impl Options {
    /// The options `settings` resolve to.
    pub fn from_settings(settings: &Settings) -> Self {
        Self {
            width: settings.ui.width,
            window_padding: settings.ui.window_padding,
            container_padding: settings.ui.container_padding.saturating_add(1),
            prompt_padding: settings.ui.prompt_padding,
            greet_align: settings.ui.greet_align,
            show_time: settings.ui.show_time,
            time_format: settings.ui.time_format.clone(),
            secret_display: match settings.secrets.display {
                SecretDisplayMode::Hidden => SecretDisplay::Hidden,
                SecretDisplayMode::Plain => SecretDisplay::Plain,
                SecretDisplayMode::Masked => SecretDisplay::Masked(settings.secrets.mask_char),
            },
        }
    }
}
