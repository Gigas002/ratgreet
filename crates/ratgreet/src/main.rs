//! The ratgreet binary: a greetd greeter in the terminal. Reads the flags, resolves the
//! settings, prepares the terminal, connects to greetd and runs the loop.

use std::{io, process};

use clap::Parser;
use ratatui::{Terminal, backend::CrosstermBackend};
use ratgreet::{
    app::{self, TerminalConsole},
    cli::Cli,
    screens::greeter::Options,
    settings,
    ui::{self, Ports, input},
};
use ratgreet_core::{clock::SystemClock, greeter::AuthStatus};
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let settings = match settings::Settings::load(&(&cli).into()) {
        Ok(settings) => settings,
        Err(err) => {
            eprintln!("{err}");
            process::exit(1);
        }
    };

    app::register_panic_handler();
    if let Err(err) = app::prepare_terminal() {
        app::restore_terminal();
        eprintln!("failed to initialize terminal: {err}");
        process::exit(1);
    }

    let fail = |err: &dyn std::fmt::Display| -> ! {
        app::restore_terminal();
        eprintln!("ratgreet: {err}");
        process::exit(1);
    };

    let (events, inbox) = mpsc::channel(10);
    input::spawn_reader(events.clone());
    let socket =
        std::env::var("GREETD_SOCK").unwrap_or_else(|_| fail(&"GREETD_SOCK must be defined"));
    let greeter = app::init_greeter(events, &settings, Some(socket))
        .await
        .unwrap_or_else(|err| fail(&err));

    let mut terminal =
        Terminal::new(CrosstermBackend::new(io::stdout())).unwrap_or_else(|err| fail(&err));
    let ports = Ports {
        inbox,
        terminal: &mut terminal,
        clock: &SystemClock,
        console: &mut TerminalConsole,
    };
    let options = Options::from_settings(&settings);

    if let Err(error) = ui::run(greeter, &options, &settings.palette, ports).await {
        match error.downcast_ref::<AuthStatus>() {
            Some(AuthStatus::Success) => return,
            Some(_) => {}
            None => {
                app::restore_terminal();
                eprintln!("ratgreet: {error}");
            }
        }

        process::exit(1);
    }
}
