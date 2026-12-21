//! Fakes at the loop's ports and fixtures for the tests: a console that records what it
//! was asked, a clock at a fixed time, and a greeter in each mode.

use jiff::ZonedDateTime;
use ratgreet_core::{
    Greeter, Mode,
    clock::ManualClock,
    model::{menu::Menu, power_item::Power, sessions::Session},
};

use crate::ui::Console;

/// A console whose caps lock is `caps_lock` and that records each mode change.
#[derive(Debug, Default)]
pub struct FakeConsole {
    /// Whether caps lock is on.
    pub caps_lock: bool,
    /// Each call, by name, in order.
    pub calls: Vec<&'static str>,
}

impl Console for FakeConsole {
    fn caps_lock(&self) -> bool {
        self.caps_lock
    }

    fn clear_screen(&mut self) {
        self.calls.push("clear_screen");
    }

    fn leave_alternate_screen(&mut self) -> std::io::Result<()> {
        self.calls.push("leave_alternate_screen");
        Ok(())
    }

    fn disable_raw_mode(&mut self) -> std::io::Result<()> {
        self.calls.push("disable_raw_mode");
        Ok(())
    }
}

/// 2026-12-04 21:03 UTC, a Friday.
pub fn now() -> ZonedDateTime {
    "2026-12-04T21:03:00+00:00[UTC]"
        .parse()
        .expect("a zoned date and time")
}

/// A clock stopped at [`now`].
pub fn clock() -> ManualClock {
    ManualClock::new(now())
}

/// A greeter in `mode` with the user `grace`, five sessions and two power options; in
/// the password mode greetd asked `Password:` and `secret` is typed; with `text`, a long
/// greeting and a message.
pub fn greeter(mode: Mode, text: bool) -> Greeter {
    let mut greeter = Greeter::default();
    greeter.mode = mode;
    if mode == Mode::Password {
        greeter.set_prompt("Password:");
        greeter.buffer = "secret".into();
    }
    if text {
        greeter.greeting = Some("Welcome to a host with a long banner line\n".repeat(3));
        greeter.message = Some("Authentication failed, please try again.".into());
    }
    greeter.username.value = "grace".into();
    greeter.sessions = Menu {
        title: "Change session".into(),
        options: (0..5)
            .map(|i| Session {
                name: format!("Session {i}"),
                ..Session::default()
            })
            .collect(),
        selected: 0,
    };
    greeter.powers = Menu {
        title: "Power options".into(),
        options: vec![Power::default(), Power::default()],
        selected: 1,
    };
    greeter
}

/// The settings with no config and no theme: every default. The files named don't
/// exist, so the host's never reach a test.
pub fn settings() -> crate::settings::Settings {
    let missing = |name: &str| std::path::PathBuf::from("/nonexistent/ratgreet").join(name);
    crate::settings::Settings::load(&crate::settings::CliOverrides {
        config: Some(missing("config.toml")),
        theme: Some(missing("theme.toml")),
        ..Default::default()
    })
    .expect("the defaults load")
}
