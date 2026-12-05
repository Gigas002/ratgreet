mod align;

use std::{
    error::Error,
    fmt::{self, Display},
    io,
    path::PathBuf,
    sync::Arc,
};

use tokio::{
    net::UnixStream,
    sync::{RwLock, RwLockWriteGuard, mpsc::Sender},
};
use tracing_appender::non_blocking::WorkerGuard;
use zeroize::Zeroize;

use crate::{
    event::Event,
    model::{
        masked::MaskedString,
        menu::Menu,
        power_item::Power,
        sessions::{Session, SessionSource, SessionType},
    },
};

pub use align::GreetAlign;

/// How a login ended.
#[derive(Debug, Copy, Clone)]
pub enum AuthStatus {
    /// greetd started the session.
    Success,
    /// Authentication failed.
    Failure,
    /// The user cancelled.
    Cancel,
}

impl Display for AuthStatus {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl Error for AuthStatus {}

/// What the greeter is showing and what keys do.
#[derive(Debug, Copy, Clone, PartialEq, Default)]
pub enum Mode {
    /// Asking for the user name.
    #[default]
    Username,
    /// Answering greetd's prompt (a password, a code).
    Password,
    /// Waiting on an action.
    Action,
    /// Editing the session command.
    Command,
    /// Choosing a session.
    Sessions,
    /// Choosing a power action.
    Power,
    /// Waiting on greetd or a power command.
    Processing,
}

/// How password prompts are shown while the user types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretDisplay {
    /// Do not render the typed characters.
    Hidden,
    /// Show the password as entered.
    Plain,
    /// Replace each character with a single mask character.
    Masked(char),
}

impl Default for SecretDisplay {
    fn default() -> Self {
        Self::Masked('*')
    }
}

impl SecretDisplay {
    /// Whether typed characters show at all.
    pub fn shows_input(&self) -> bool {
        !matches!(self, SecretDisplay::Hidden)
    }
}

/// The greeter's state: the connection to greetd, the login under way, the menus and
/// the settings that steer them. Keys change it ([`crate::keyboard::handle`]), as do
/// greetd's answers ([`crate::ipc::Ipc::handle`]).
pub struct Greeter {
    /// Whether debug logging is on.
    pub debug: bool,
    /// Where the log goes.
    pub logfile: String,
    /// Keeps the log writer alive.
    pub logger: Option<WorkerGuard>,

    /// The panels' width, in cells.
    pub width: u16,
    /// Cells between the screen's edge and the bars.
    pub window_padding: u16,
    /// Cells between a panel's border and its content.
    pub container_padding: u16,
    /// Rows between the user name and the prompt.
    pub prompt_padding: u16,
    /// How the greeting is aligned.
    pub greet_align: GreetAlign,

    /// greetd's socket.
    pub socket: String,
    /// The connection to greetd.
    pub stream: Option<Arc<RwLock<UnixStream>>>,
    /// Where events for the loop go.
    pub events: Option<Sender<Event>>,

    /// What is shown.
    pub mode: Mode,
    /// What to go back to when a menu or the command editor closes.
    pub previous_mode: Mode,
    /// The cursor's offset from the end of the field being edited (0 or less).
    pub cursor_offset: i16,

    /// The answer being typed when the command editor opened.
    pub previous_buffer: Option<String>,
    /// The answer or command being typed.
    pub buffer: String,

    /// What session starts on login.
    pub session_source: SessionSource,
    /// Where session files are looked for.
    pub session_paths: Vec<(PathBuf, SessionType)>,
    /// The sessions menu.
    pub sessions: Menu<Session>,
    /// A command non-X11 sessions are started through.
    pub session_wrapper: Option<String>,
    /// A command X11 sessions are started through.
    pub xsession_wrapper: Option<String>,

    /// The user name being typed.
    pub username: MaskedString,
    /// greetd's question, ending in a space.
    pub prompt: Option<String>,

    /// Whether the answer is secret.
    pub asking_for_secret: bool,
    /// How secret answers show.
    pub secret_display: SecretDisplay,

    /// Whether the time line shows.
    pub time: bool,
    /// The time line's `strftime` format, else the default.
    pub time_format: Option<String>,
    /// The greeting above the prompts.
    pub greeting: Option<String>,
    /// A message under the panel (greetd's error, a failed login).
    pub message: Option<String>,

    /// The power menu.
    pub powers: Menu<Power>,
    /// Whether power commands run through `setsid`.
    pub power_setsid: bool,

    /// The function key that opens the command editor.
    pub kb_command: u8,
    /// The function key that opens the sessions menu.
    pub kb_sessions: u8,
    /// The function key that opens the power menu.
    pub kb_power: u8,

    /// Whether a request to greetd is under way: keys are ignored until it answers.
    pub working: bool,
    /// Whether authentication succeeded and greetd was asked to start the session.
    pub done: bool,
    /// Set when the loop should end, with how.
    pub exit: Option<AuthStatus>,
}

impl Default for Greeter {
    fn default() -> Self {
        Self {
            debug: false,
            logfile: String::new(),
            logger: None,
            width: 80,
            window_padding: 0,
            container_padding: 2,
            prompt_padding: 1,
            greet_align: GreetAlign::default(),
            socket: String::new(),
            stream: None,
            events: None,
            mode: Mode::default(),
            previous_mode: Mode::default(),
            cursor_offset: 0,
            previous_buffer: None,
            buffer: String::new(),
            session_source: SessionSource::default(),
            session_paths: Vec::new(),
            sessions: Menu::default(),
            session_wrapper: None,
            xsession_wrapper: None,
            username: MaskedString::default(),
            prompt: None,
            asking_for_secret: false,
            secret_display: SecretDisplay::default(),
            time: false,
            time_format: None,
            greeting: None,
            message: None,
            powers: Menu::default(),
            power_setsid: false,
            kb_command: 2,
            kb_sessions: 3,
            kb_power: 12,
            working: false,
            done: false,
            exit: None,
        }
    }
}

impl Drop for Greeter {
    fn drop(&mut self) {
        self.scrub(true, false);
    }
}

impl Greeter {
    // Scrub memory of all data, unless `soft` is true, in which case, we will
    // keep the username (can happen if a wrong password was entered, we want to
    // give the user another chance, as PAM would).
    fn scrub(&mut self, scrub_message: bool, soft: bool) {
        self.buffer.zeroize();
        self.prompt.zeroize();

        if !soft {
            self.username.zeroize();
        }

        if scrub_message {
            self.message.zeroize();
        }
    }

    /// Reset the software to its initial state, on a new connection to greetd.
    pub async fn reset(&mut self, soft: bool) -> io::Result<()> {
        if soft {
            self.mode = Mode::Password;
            self.previous_mode = Mode::Password;
        } else {
            self.mode = Mode::Username;
            self.previous_mode = Mode::Username;
        }

        self.working = false;
        self.done = false;
        self.cursor_offset = 0;

        self.scrub(false, soft);
        self.connect().await
    }

    /// Connect to `greetd`, keeping a stream we can safely write to.
    pub async fn connect(&mut self) -> io::Result<()> {
        let stream = UnixStream::connect(&self.socket).await.map_err(|err| {
            io::Error::new(
                err.kind(),
                format!("cannot connect to greetd at {}: {err}", self.socket),
            )
        })?;
        self.stream = Some(Arc::new(RwLock::new(stream)));
        Ok(())
    }

    /// The connection to greetd, locked for writing.
    ///
    /// # Panics
    ///
    /// When not connected.
    pub async fn stream(&self) -> RwLockWriteGuard<'_, UnixStream> {
        self.stream.as_ref().unwrap().write().await
    }

    /// The panels' width.
    pub fn width(&self) -> u16 {
        self.width
    }

    /// Cells between the screen's edge and the bars.
    pub fn window_padding(&self) -> u16 {
        self.window_padding
    }

    /// Cells between a panel's border and its content.
    pub fn container_padding(&self) -> u16 {
        self.container_padding
    }

    /// Rows between the user name and the prompt.
    pub fn prompt_padding(&self) -> u16 {
        self.prompt_padding
    }

    /// How the greeting is aligned.
    pub fn greet_align(&self) -> GreetAlign {
        self.greet_align
    }

    /// Shows `prompt`, with a space after it.
    pub fn set_prompt(&mut self, prompt: &str) {
        self.prompt = if prompt.ends_with(' ') {
            Some(prompt.into())
        } else {
            Some(format!("{prompt} "))
        };
    }

    /// Shows no prompt.
    pub fn remove_prompt(&mut self) {
        self.prompt = None;
    }

    /// Computes the size of the prompt to help determine where input should start.
    pub fn prompt_width(&self) -> usize {
        match &self.prompt {
            None => 0,
            Some(prompt) => prompt.chars().count(),
        }
    }
}

#[cfg(test)]
mod tests;
