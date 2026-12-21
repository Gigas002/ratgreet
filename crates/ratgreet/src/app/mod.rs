//! Starting the greeter: the terminal's raw mode and alternate screen (and putting them
//! back on a failure or a panic), the real [`Console`], and the greeter built from the
//! settings and connected to greetd.

use std::io;

use ratatui::crossterm::{
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use ratgreet_core::info::capslock_status_of;

use crate::ui::Console;

mod greeter_init;

#[cfg(test)]
mod tests;

pub use greeter_init::init_greeter;

/// Puts the terminal into raw mode and switches to the alternate screen.
///
/// This must run *before* anything else touches stdin — in particular before the key
/// reader ([`crate::ui::input::spawn_reader`]) starts, and before any other startup work
/// (settings/session loading, connecting to greetd) that could give the user time to type.
/// While the terminal is still in cooked/line-buffered mode, keystrokes are echoed straight
/// to the (not-yet-alternate) screen and only delivered a full line at a time; once raw
/// mode kicks in mid-typing, buffered input can be replayed out of order or misinterpreted
/// by the reader. Real greetd/VT sessions are especially prone to this, since there is
/// often stale input already queued on the tty (from boot messages, a previous session, or
/// an impatient user) by the time ratgreet starts, whereas a manual `cargo run` in a
/// desktop terminal rarely has any pending input at startup.
///
/// # Errors
///
/// When the terminal's mode can't be set.
pub fn prepare_terminal() -> io::Result<()> {
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;

    // Discard whatever was already buffered on the tty before we started reading for
    // real, so it cannot be misinterpreted as keystrokes once the main loop starts.
    while ratatui::crossterm::event::poll(std::time::Duration::ZERO).unwrap_or(false) {
        let _ = ratatui::crossterm::event::read();
    }

    Ok(())
}

/// The real terminal on standard output.
#[derive(Debug, Default)]
pub struct TerminalConsole;

impl Console for TerminalConsole {
    fn caps_lock(&self) -> bool {
        capslock_status_of(io::stdin())
    }

    fn clear_screen(&mut self) {
        clear_screen();
    }

    fn leave_alternate_screen(&mut self) -> io::Result<()> {
        execute!(io::stdout(), LeaveAlternateScreen)
    }

    fn disable_raw_mode(&mut self) -> io::Result<()> {
        disable_raw_mode()
    }
}

/// Restore the terminal before a panic message is printed. Install it before
/// [`prepare_terminal`].
pub fn register_panic_handler() {
    let hook = std::panic::take_hook();

    std::panic::set_hook(Box::new(move |info| {
        clear_screen();

        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        let _ = disable_raw_mode();

        hook(info);
    }));
}

/// Undo [`prepare_terminal`] on a failed start or run, so the error that
/// follows is readable (a terminal emulator would otherwise stay raw).
pub fn restore_terminal() {
    let _ = execute!(
        io::stdout(),
        LeaveAlternateScreen,
        ratatui::crossterm::cursor::Show
    );
    let _ = disable_raw_mode();
}

fn clear_screen() {
    let backend = CrosstermBackend::new(io::stdout());

    if let Ok(mut terminal) = Terminal::new(backend) {
        let _ = terminal.hide_cursor();
        let _ = terminal.clear();
    }
}
