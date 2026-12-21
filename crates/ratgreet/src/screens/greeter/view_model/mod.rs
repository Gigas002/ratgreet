//! What the greeter screen shows, built from ratgreet-core's `Greeter` and the screen's
//! [`Options`]: plain data, no drawing. The time comes in as a value, and so does whether
//! caps lock is on, so building it reads neither the clock nor the console.

use std::borrow::Cow;

use jiff::ZonedDateTime;
use ratatui::layout::Alignment;
use ratgreet_core::{Greeter, Mode, model::menu::MenuItem, model::sessions::SessionSource};

use super::{Options, SecretDisplay};
use crate::strings;
use crate::theme::GreetAlign;

#[cfg(test)]
mod tests;

/// The whole screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GreeterVm {
    /// Cells between the screen's edge and the bars.
    pub window_padding: u16,
    /// The time line, when shown.
    pub time: Option<String>,
    /// The status bar.
    pub status: StatusVm,
    /// The panels' size.
    pub layout: PanelLayout,
    /// The panel the mode shows.
    pub panel: PanelVm,
    /// Whether the cursor is hidden.
    pub hide_cursor: bool,
}

/// The status bar: the actions on the left, caps lock on the right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusVm {
    /// Each key and what it does, in order.
    pub actions: Vec<ActionVm>,
    /// Whether caps lock is on.
    pub caps_lock: bool,
}

/// A key in the status bar and what it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionVm {
    /// The key (`ESC`, `F2`), or the session source's kind (`SESS`, `CMD`).
    pub key: String,
    /// What it does, or the session that starts.
    pub label: String,
    /// Whether its panel is open.
    pub open: bool,
}

/// The size of the panels in the middle of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelLayout {
    /// Their width, in cells.
    pub width: u16,
    /// Cells between a border and the content, the border included.
    pub container_padding: u16,
    /// Rows between the user name and greetd's prompt.
    pub prompt_padding: u16,
}

/// The panel in the middle of the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PanelVm {
    /// The login: user name, greetd's prompt, the greeting and a message.
    Login(LoginVm),
    /// The command editor.
    Command(CommandVm),
    /// The sessions or power menu.
    Menu(MenuVm),
    /// "Please wait".
    Processing(String),
}

/// The login panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginVm {
    /// The title.
    pub title: String,
    /// The greeting, if any.
    pub greeting: Option<String>,
    /// How the greeting is aligned.
    pub align: Alignment,
    /// Which step of the login it is.
    pub stage: Stage,
    /// The user name's label.
    pub username_label: String,
    /// The user name, as shown.
    pub username: String,
    /// greetd's prompt and the answer, when asked (or just asked).
    pub answer: Option<AnswerVm>,
    /// A message under the panel.
    pub message: Option<String>,
    /// Where the cursor is.
    pub cursor: LoginCursor,
}

/// The step of the login.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Typing the user name.
    Username,
    /// Answering greetd; `prompt` is whether it asked something.
    Answer {
        /// Whether greetd's prompt shows.
        prompt: bool,
    },
    /// Waiting on an action.
    Action,
}

/// greetd's prompt and the answer typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswerVm {
    /// The label: greetd's prompt, or "please wait" while greetd works.
    pub label: AnswerLabel,
    /// The answer as shown; `None` for a secret that doesn't show.
    pub value: Option<String>,
    /// The prompt's width, where the answer starts.
    pub prompt_width: u16,
    /// greetd's prompt, for the answer's width.
    pub prompt: Option<String>,
}

/// The answer's label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnswerLabel {
    /// Plain text: greetd is working.
    Wait(String),
    /// greetd's prompt, if any.
    Prompt(Option<String>),
}

/// Where the cursor is in the login panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginCursor {
    /// In the user name, this many characters in.
    Username(u16),
    /// In the answer, this many characters in.
    Answer(u16),
    /// Nowhere in particular.
    None,
}

/// The command editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandVm {
    /// The title.
    pub title: String,
    /// The label.
    pub label: String,
    /// The command typed.
    pub value: String,
    /// The cursor, this many characters in.
    pub cursor: u16,
}

/// A menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuVm {
    /// The title.
    pub title: String,
    /// The entries.
    pub entries: Vec<String>,
    /// The selected entry.
    pub selected: usize,
}

/// The screen for `greeter` with `options`, at `now`, with caps lock `caps_lock`; the host
/// is named `hostname` in the login panel's title.
pub fn build(
    greeter: &Greeter,
    options: &Options,
    now: &ZonedDateTime,
    caps_lock: bool,
    hostname: &str,
) -> GreeterVm {
    GreeterVm {
        window_padding: options.window_padding,
        time: options.show_time.then(|| time(options, now)),
        status: status(greeter, caps_lock),
        layout: PanelLayout {
            width: options.width,
            container_padding: options.container_padding,
            prompt_padding: options.prompt_padding,
        },
        panel: panel(greeter, options, hostname),
        hide_cursor: hide_cursor(greeter),
    }
}

fn time(options: &Options, now: &ZonedDateTime) -> String {
    let format = match &options.time_format {
        Some(format) => Cow::Borrowed(format),
        None => Cow::Owned(strings::get("date")),
    };

    // A bad format shows nothing rather than panicking (validated at load).
    jiff::fmt::strtime::format(format.as_ref(), now).unwrap_or_default()
}

fn status(greeter: &Greeter, caps_lock: bool) -> StatusVm {
    let action = |key: String, label: String, open: bool| ActionVm { key, label, open };
    let source_kind = match greeter.session_source {
        SessionSource::Session(_) => strings::get("status_session"),
        _ => strings::get("status_command"),
    };
    let source = greeter.session_source.label(greeter).unwrap_or("-");

    StatusVm {
        actions: vec![
            action("ESC".into(), strings::get("action_reset"), false),
            action(
                format!("F{}", greeter.kb_command),
                strings::get("action_command"),
                greeter.mode == Mode::Command,
            ),
            action(
                format!("F{}", greeter.kb_sessions),
                strings::get("action_session"),
                greeter.mode == Mode::Sessions,
            ),
            action(
                format!("F{}", greeter.kb_power),
                strings::get("action_power"),
                greeter.mode == Mode::Power,
            ),
            action(source_kind, source.to_string(), false),
        ],
        caps_lock,
    }
}

fn panel(greeter: &Greeter, options: &Options, hostname: &str) -> PanelVm {
    match greeter.mode {
        Mode::Command => PanelVm::Command(CommandVm {
            title: strings::get("title_command"),
            label: strings::get("new_command"),
            value: greeter.buffer.clone(),
            cursor: cursor_in(&greeter.buffer, greeter.cursor_offset),
        }),
        Mode::Sessions => PanelVm::Menu(menu(&greeter.sessions)),
        Mode::Power => PanelVm::Menu(menu(&greeter.powers)),
        Mode::Processing => PanelVm::Processing(strings::get("wait")),
        Mode::Username | Mode::Password | Mode::Action => {
            PanelVm::Login(login(greeter, options, hostname))
        }
    }
}

fn menu<T: MenuItem>(menu: &ratgreet_core::model::menu::Menu<T>) -> MenuVm {
    MenuVm {
        title: menu.title.clone(),
        entries: menu
            .options
            .iter()
            .map(|o| o.format().into_owned())
            .collect(),
        selected: menu.selected,
    }
}

fn login(greeter: &Greeter, options: &Options, hostname: &str) -> LoginVm {
    let stage = match greeter.mode {
        Mode::Username => Stage::Username,
        Mode::Password => Stage::Answer {
            prompt: greeter.prompt.is_some(),
        },
        _ => Stage::Action,
    };
    let secret = options.secret_display;
    let answer =
        (greeter.mode == Mode::Password || greeter.previous_mode == Mode::Password).then(|| {
            AnswerVm {
                label: if greeter.working {
                    AnswerLabel::Wait(strings::get("wait"))
                } else {
                    AnswerLabel::Prompt(greeter.prompt.clone())
                },
                value: (!greeter.asking_for_secret || secret.shows_input()).then(|| {
                    if greeter.asking_for_secret {
                        match secret {
                            SecretDisplay::Hidden => String::new(),
                            SecretDisplay::Plain => greeter.buffer.clone(),
                            SecretDisplay::Masked(c) => {
                                std::iter::repeat_n(c, greeter.buffer.chars().count()).collect()
                            }
                        }
                    } else {
                        greeter.buffer.clone()
                    }
                }),
                prompt_width: greeter.prompt_width() as u16,
                prompt: greeter.prompt.clone(),
            }
        });
    let cursor = match greeter.mode {
        Mode::Username => {
            LoginCursor::Username(cursor_in(greeter.username.get(), greeter.cursor_offset))
        }
        Mode::Password if greeter.asking_for_secret && !secret.shows_input() => {
            LoginCursor::Answer(0)
        }
        Mode::Password => LoginCursor::Answer(cursor_in(&greeter.buffer, greeter.cursor_offset)),
        _ => LoginCursor::None,
    };

    LoginVm {
        title: strings::title_authenticate(hostname),
        greeting: greeter.greeting.clone(),
        align: match options.greet_align {
            GreetAlign::Center => Alignment::Center,
            GreetAlign::Left => Alignment::Left,
            GreetAlign::Right => Alignment::Right,
        },
        stage,
        username_label: strings::get("username"),
        username: greeter.username.get().to_string(),
        answer,
        message: greeter.message.clone(),
        cursor,
    }
}

/// The cursor's position in `value`, `offset` characters from its end, kept within it.
fn cursor_in(value: &str, offset: i16) -> u16 {
    let length = value.chars().count() as i16;
    (length + offset).clamp(0, length) as u16
}

/// Whether the cursor is hidden: while greetd works, after a login, while a menu or the
/// processing panel shows, and when there is no prompt to answer.
fn hide_cursor(greeter: &Greeter) -> bool {
    greeter.working
        || greeter.done
        || (greeter.mode == Mode::Password && greeter.prompt.is_none())
        || greeter.mode == Mode::Sessions
        || greeter.mode == Mode::Power
        || greeter.mode == Mode::Processing
        || greeter.mode == Mode::Action
}
