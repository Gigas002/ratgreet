mod command;
/// What the panels share.
pub mod common;
pub mod input;
mod processing;
mod prompt;
pub(crate) mod strings;
mod util;

use std::{
    borrow::Cow,
    error::Error,
    io::{self, Write},
    sync::Arc,
};

use libratgreet::{
    Greeter, Mode,
    clock::{Clock, SystemClock},
    info::capslock_status,
    model::sessions::SessionSource,
};
use ratatui::{
    Terminal,
    layout::{Alignment, Constraint, Direction, Layout},
    text::{Line, Span},
    widgets::Paragraph,
};
use tokio::sync::RwLock;

use crate::ui::util::should_hide_cursor;

use ratgreet_tui_ui::{
    atoms,
    tokens::palette::{Palette, Role},
};

pub(super) use ratatui::Frame;

const TITLEBAR_INDEX: usize = 1;
const STATUSBAR_INDEX: usize = 3;
const STATUSBAR_LEFT_INDEX: usize = 1;
const STATUSBAR_RIGHT_INDEX: usize = 2;

enum Button {
    Command,
    Session,
    Power,
    Other,
}

/// Draws the greeter.
///
/// # Errors
///
/// When the terminal can't be drawn on.
pub async fn draw<B>(
    greeter: Arc<RwLock<Greeter>>,
    palette: &Palette,
    terminal: &mut Terminal<B>,
) -> Result<(), Box<dyn Error>>
where
    B: ratatui::backend::Backend,
    <B as ratatui::backend::Backend>::Error: 'static,
{
    let mut greeter = greeter.write().await;
    let hide_cursor = should_hide_cursor(&greeter);

    // `capslock_status` shells out to an external process; do this before entering the
    // (synchronous) `terminal.draw` closure so the `.await` cannot block the caller mid-draw.
    let caps_lock_on = capslock_status().await;

    terminal.draw(|f| {
        let size = f.area();
        let chunks = Layout::default()
            .constraints(
                [
                    Constraint::Length(greeter.window_padding()), // Top vertical padding
                    Constraint::Length(1),                        // Date and time
                    Constraint::Min(1),                           // Main area
                    Constraint::Length(1),                        // Status line
                    Constraint::Length(greeter.window_padding()), // Bottom vertical padding
                ]
                .as_ref(),
            )
            .split(size);

        if greeter.time {
            let time_text = Span::from(get_time(&greeter));
            let time = Paragraph::new(time_text)
                .alignment(Alignment::Center)
                .style(palette.style(Role::Time));

            f.render_widget(time, chunks[TITLEBAR_INDEX]);
        }

        let status_block_size_right =
            1 + greeter.window_padding() + strings::get("status_caps").chars().count() as u16;
        let status_block_size_left = size
            .width
            .saturating_sub(greeter.window_padding())
            .saturating_sub(status_block_size_right);

        let status_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(
                [
                    Constraint::Length(greeter.window_padding()),
                    Constraint::Length(status_block_size_left),
                    Constraint::Length(status_block_size_right),
                    Constraint::Length(greeter.window_padding()),
                ]
                .as_ref(),
            )
            .split(chunks[STATUSBAR_INDEX]);

        let session_source_label = match greeter.session_source {
            SessionSource::Session(_) => strings::get("status_session"),
            _ => strings::get("status_command"),
        };

        let session_source = greeter.session_source.label(&greeter).unwrap_or("-");

        let status_left_text = Line::from(vec![
            status_label(palette, "ESC"),
            status_value(
                &greeter,
                palette,
                Button::Other,
                strings::get("action_reset"),
            ),
            Span::from(" "),
            status_label(palette, format!("F{}", greeter.kb_command)),
            status_value(
                &greeter,
                palette,
                Button::Command,
                strings::get("action_command"),
            ),
            Span::from(" "),
            status_label(palette, format!("F{}", greeter.kb_sessions)),
            status_value(
                &greeter,
                palette,
                Button::Session,
                strings::get("action_session"),
            ),
            Span::from(" "),
            status_label(palette, format!("F{}", greeter.kb_power)),
            status_value(
                &greeter,
                palette,
                Button::Power,
                strings::get("action_power"),
            ),
            Span::from(" "),
            status_label(palette, session_source_label),
            status_value(&greeter, palette, Button::Other, session_source),
        ]);
        let status_left = Paragraph::new(status_left_text);

        f.render_widget(status_left, status_chunks[STATUSBAR_LEFT_INDEX]);

        if caps_lock_on {
            let status_right_text = status_label(palette, strings::get("status_caps"));
            let status_right = Paragraph::new(status_right_text).alignment(Alignment::Right);

            f.render_widget(status_right, status_chunks[STATUSBAR_RIGHT_INDEX]);
        }

        let cursor = match greeter.mode {
            Mode::Command => self::command::draw(&mut greeter, palette, f).ok(),
            Mode::Sessions => {
                use common::menu::DrawMenu;
                greeter.sessions.draw(&greeter, palette, f).ok()
            }
            Mode::Power => {
                use common::menu::DrawMenu;
                greeter.powers.draw(&greeter, palette, f).ok()
            }
            Mode::Processing => self::processing::draw(&mut greeter, palette, f).ok(),
            _ => self::prompt::draw(&mut greeter, palette, f).ok(),
        };

        if !hide_cursor && let Some(cursor) = cursor {
            f.set_cursor_position((cursor.0.saturating_sub(1), cursor.1.saturating_sub(1)));
        }
    })?;

    io::stdout().flush()?;

    Ok(())
}

fn get_time(greeter: &Greeter) -> String {
    let format = match &greeter.time_format {
        Some(format) => Cow::Borrowed(format),
        None => Cow::Owned(strings::get("date")),
    };

    // A bad format shows nothing rather than panicking (validated at load).
    jiff::fmt::strtime::format(format.as_ref(), &SystemClock.now()).unwrap_or_default()
}

fn status_label<S>(palette: &Palette, text: S) -> Span<'static>
where
    S: Into<String>,
{
    atoms::key_hint(palette, text)
}

fn status_value<S>(greeter: &Greeter, palette: &Palette, button: Button, text: S) -> Span<'static>
where
    S: Into<String>,
{
    let relevant_mode = match button {
        Button::Command => Mode::Command,
        Button::Session => Mode::Sessions,
        Button::Power => Mode::Power,
        Button::Other => return atoms::action(palette, &text.into(), false),
    };

    atoms::action(palette, &text.into(), greeter.mode == relevant_mode)
}

fn prompt_value<S>(palette: &Palette, text: Option<S>) -> Span<'static>
where
    S: Into<String>,
{
    atoms::prompt(palette, text)
}

fn themed_text<S>(palette: &Palette, text: S) -> Span<'static>
where
    S: Into<String>,
{
    atoms::text(palette, text)
}

#[cfg(test)]
mod tests;
