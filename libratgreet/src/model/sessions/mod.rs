use std::{
    borrow::Cow,
    path::{Path, PathBuf},
};

use crate::Greeter;

use super::menu::MenuItem;

/// What starts on login.
#[derive(Default)]
pub enum SessionSource {
    /// Nothing chosen.
    #[default]
    None,
    /// The configured command, with its environment.
    DefaultCommand(String, Option<Vec<String>>),
    /// A command typed in the command editor.
    Command(String),
    /// The sessions menu's entry at this index.
    Session(usize),
}

impl SessionSource {
    /// Its name in the status bar.
    pub fn label<'g, 'ss: 'g>(&'ss self, greeter: &'g Greeter) -> Option<&'g str> {
        match self {
            SessionSource::None => None,
            SessionSource::DefaultCommand(command, _) => Some(command),
            SessionSource::Command(command) => Some(command),
            SessionSource::Session(index) => greeter
                .sessions
                .options
                .get(*index)
                .map(|session| session.name.as_str()),
        }
    }

    /// The command it runs.
    pub fn command<'g, 'ss: 'g>(&'ss self, greeter: &'g Greeter) -> Option<&'g str> {
        match self {
            SessionSource::None => None,
            SessionSource::DefaultCommand(command, _) => Some(command.as_str()),
            SessionSource::Command(command) => Some(command.as_str()),
            SessionSource::Session(index) => greeter
                .sessions
                .options
                .get(*index)
                .map(|session| session.command.as_str()),
        }
    }

    /// The environment it sets, if any.
    pub fn env<'g, 'ss: 'g>(&'ss self) -> Option<Vec<String>> {
        match self {
            SessionSource::None => None,
            SessionSource::DefaultCommand(_, env) => env.clone(),
            SessionSource::Command(_) => None,
            SessionSource::Session(_) => None,
        }
    }
}

/// What kind of session a file describes.
#[derive(Debug, Copy, Clone, PartialEq, Default)]
pub enum SessionType {
    /// An X11 session.
    X11,
    /// A Wayland session.
    Wayland,
    /// A console session.
    Tty,
    /// Not known.
    #[default]
    None,
}

impl SessionType {
    /// Its `XDG_SESSION_TYPE`.
    pub fn as_xdg_session_type(&self) -> &'static str {
        match self {
            SessionType::X11 => "x11",
            SessionType::Wayland => "wayland",
            SessionType::Tty => "tty",
            SessionType::None => "unspecified",
        }
    }
}

/// A session from a `.desktop` file.
#[derive(Clone, Default)]
pub struct Session {
    /// The file's name without its extension.
    pub slug: Option<String>,
    /// Its name.
    pub name: String,
    /// The command it runs.
    pub command: String,
    /// Its kind.
    pub session_type: SessionType,
    /// The file.
    pub path: Option<PathBuf>,
    /// Its `DesktopNames`, for `XDG_CURRENT_DESKTOP`.
    pub xdg_desktop_names: Option<String>,
}

impl MenuItem for Session {
    fn format(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.name)
    }
}

impl Session {
    /// The session read from `path`, if listed.
    pub fn from_path<P>(greeter: &Greeter, path: P) -> Option<&Session>
    where
        P: AsRef<Path>,
    {
        greeter
            .sessions
            .options
            .iter()
            .find(|session| session.path.as_deref() == Some(path.as_ref()))
    }

    /// The session selected in the menu.
    pub fn get_selected(greeter: &Greeter) -> Option<&Session> {
        match greeter.session_source {
            SessionSource::Session(index) => greeter.sessions.options.get(index),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
