//! The greeter's loop: [`run`] waits on its inbox of events (keys, redraws, power
//! commands, the exit) and draws on a ratatui terminal, reading the time from a [`Clock`]
//! and caps lock and the terminal's modes from a [`Console`]. All are given to it, so the
//! tests run the real loop on a test terminal with fakes. [`input`] is the real terminal's
//! key reader.

use std::{error::Error, io, sync::Arc};

use ratatui::{Terminal, backend::Backend};
use ratgreet_core::{
    clock::Clock,
    event::Event,
    greeter::{AuthStatus, Greeter},
    info::get_hostname,
    ipc::Ipc,
    keyboard,
    power::PowerPostAction,
};
use ratgreet_tui_ui::tokens::palette::Palette;
use tokio::sync::{RwLock, mpsc::Receiver};

use crate::screens::greeter::{Options, view, view_model};

pub mod input;

#[cfg(test)]
mod tests;

/// The terminal's state beyond what is drawn: its modes, and caps lock.
pub trait Console: Send {
    /// Whether caps lock is on.
    fn caps_lock(&self) -> bool;
    /// Clears the screen and hides the cursor, before leaving after a login.
    fn clear_screen(&mut self);
    /// Leaves the alternate screen.
    ///
    /// # Errors
    ///
    /// When the terminal can't be written to.
    fn leave_alternate_screen(&mut self) -> io::Result<()>;
    /// Leaves raw mode.
    ///
    /// # Errors
    ///
    /// When the terminal's mode can't be set.
    fn disable_raw_mode(&mut self) -> io::Result<()>;
}

/// What the loop runs on.
pub struct Ports<'a, B: Backend> {
    /// The events, from the key reader, greetd's handler and the greeter itself.
    pub inbox: Receiver<Event>,
    /// The terminal drawn on.
    pub terminal: &'a mut Terminal<B>,
    /// The time, for the time line.
    pub clock: &'a dyn Clock,
    /// The terminal's modes and caps lock.
    pub console: &'a mut dyn Console,
}

/// Draws `greeter` with `options` and `palette` on `terminal`, at `clock`'s time, with
/// caps lock as `console` reports it.
///
/// # Errors
///
/// When the terminal can't be drawn on.
pub fn draw<B: Backend>(
    terminal: &mut Terminal<B>,
    greeter: &Greeter,
    options: &Options,
    palette: &Palette,
    clock: &dyn Clock,
    console: &dyn Console,
) -> Result<(), B::Error> {
    let vm = view_model::build(
        greeter,
        options,
        &clock.now(),
        console.caps_lock(),
        &get_hostname(),
    );
    terminal.draw(|f| view::draw(f, &vm, palette))?;
    Ok(())
}

/// Runs the greeter until it exits: draws on each redraw, applies keys, sends greetd's
/// requests on a task of its own, runs power commands.
///
/// # Errors
///
/// The exit status as an [`AuthStatus`] once the greeter is done; else a terminal's or
/// greetd's error.
pub async fn run<B>(
    greeter: Greeter,
    options: &Options,
    palette: &Palette,
    ports: Ports<'_, B>,
) -> Result<(), Box<dyn Error>>
where
    B: Backend,
    <B as Backend>::Error: 'static,
{
    let Ports {
        mut inbox,
        terminal,
        clock,
        console,
    } = ports;

    tracing::info!("ratgreet started");

    terminal.clear()?;

    let ipc = Ipc::new();

    let greeter = Arc::new(RwLock::new(greeter));

    tokio::task::spawn({
        let greeter = greeter.clone();
        let mut ipc = ipc.clone();

        async move {
            loop {
                if let Err(err) = ipc.handle(greeter.clone()).await {
                    tracing::error!("greetd request failed: {err}");
                }
            }
        }
    });

    loop {
        if let Some(status) = greeter.read().await.exit {
            tracing::info!("exiting main loop");

            return Err(status.into());
        }

        match inbox.recv().await {
            Some(Event::Render) => {
                let greeter = greeter.read().await;
                draw(terminal, &greeter, options, palette, clock, console)?;
            }
            Some(Event::Key(key)) => keyboard::handle(greeter.clone(), key, ipc.clone()).await?,

            Some(Event::Exit(status)) => {
                exit(&mut *greeter.write().await, status, console).await;
            }

            Some(Event::PowerCommand(command)) => {
                if let PowerPostAction::ClearScreen =
                    ratgreet_core::power::run(&greeter, command).await
                {
                    console.leave_alternate_screen()?;
                    terminal.set_cursor_position((1, 1))?;
                    terminal.clear()?;
                    console.disable_raw_mode()?;

                    break;
                }
            }

            None => {}
        }
    }

    Ok(())
}

/// Ends the greeter with `status`: cancels the session with greetd unless it succeeded,
/// clears the screen and leaves the terminal's modes.
pub async fn exit(greeter: &mut Greeter, status: AuthStatus, console: &mut dyn Console) {
    tracing::info!("preparing exit with status {}", status);

    match status {
        AuthStatus::Success => {}
        AuthStatus::Cancel | AuthStatus::Failure => Ipc::cancel(greeter).await,
    }

    console.clear_screen();

    let _ = console.leave_alternate_screen();
    let _ = console.disable_raw_mode();

    greeter.exit = Some(status);
}
