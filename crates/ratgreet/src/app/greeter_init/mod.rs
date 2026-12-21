use ratgreet_core::{
    clock::SystemClock,
    event::Event,
    greeter::Greeter,
    info::{get_issue, get_sessions},
    model::{
        menu::Menu,
        power_item::Power,
        sessions::{SessionSource, SessionType},
    },
    power::PowerOption,
};
use tokio::sync::mpsc::Sender;

use crate::settings::{SessionKind, Settings};
use crate::strings;

#[cfg(test)]
mod tests;

/// The greeter `settings` describe, sending its events to `events`, connected to greetd at
/// `socket` if given; the error says why it can't connect.
pub async fn init_greeter(
    events: Sender<Event>,
    settings: &Settings,
    socket: Option<String>,
) -> Result<Greeter, String> {
    let mut greeter = Greeter::default();
    greeter.events = Some(events);

    greeter.powers = Menu {
        title: strings::get("title_power"),
        options: Default::default(),
        selected: 0,
    };

    apply_config(&mut greeter, settings);

    if let Some(socket) = socket {
        greeter.socket = socket;
        greeter.connect().await.map_err(|err| err.to_string())?;
    }

    greeter.logger = crate::logger::init(&greeter, settings.logging.level);
    for warning in &settings.warnings {
        tracing::warn!("{warning}");
    }

    let sessions = get_sessions(&greeter).unwrap_or_default();

    if let SessionSource::None = greeter.session_source
        && !sessions.is_empty()
    {
        greeter.session_source = SessionSource::Session(0);
    }

    greeter.sessions = Menu {
        title: strings::get("title_session"),
        options: sessions,
        selected: 0,
    };

    Ok(greeter)
}

fn apply_config(greeter: &mut Greeter, settings: &Settings) {
    greeter.debug = settings.logging.debug;
    greeter.logfile = settings.logging.file.clone();

    if settings.ui.issue {
        greeter.greeting = get_issue(&SystemClock);
    } else {
        greeter.greeting = settings.ui.greeting.clone();
    }

    greeter.session_paths = settings
        .session
        .session_paths
        .iter()
        .map(|(path, kind)| {
            let session_type = match kind {
                SessionKind::Wayland => SessionType::Wayland,
                SessionKind::X11 => SessionType::X11,
            };
            (path.clone(), session_type)
        })
        .collect();
    greeter.session_wrapper = settings.session.session_wrapper.clone();
    greeter.xsession_wrapper = settings.session.xsession_wrapper.clone();

    if let Some(command) = &settings.session.cmd {
        let envs = if settings.session.env.is_empty() {
            None
        } else {
            Some(settings.session.env.clone())
        };
        greeter.session_source = SessionSource::DefaultCommand(command.clone(), envs);
    }

    greeter.powers.options = vec![
        Power {
            action: PowerOption::Shutdown,
            label: strings::get("shutdown"),
            command: settings.power.shutdown.clone(),
        },
        Power {
            action: PowerOption::Reboot,
            label: strings::get("reboot"),
            command: settings.power.reboot.clone(),
        },
    ];
    greeter.power_setsid = settings.power.setsid;
    greeter.kb_command = settings.keybindings.command;
    greeter.kb_sessions = settings.keybindings.sessions;
    greeter.kb_power = settings.keybindings.power;
}
