//! The terminal's input: [`Events`] reads keys from the terminal on a thread of its own,
//! turns them into libratgreet's [`Key`]s with [`to_key`], and sends them, with a redraw
//! every half second, to the loop.

use std::time::Duration;

use libratgreet::{
    event::Event,
    key::{Key, KeyCode, Modifiers},
};
use ratatui::crossterm::event::{KeyCode as TermKeyCode, KeyEvent, KeyModifiers};
use tokio::sync::mpsc::{self, Sender};

#[cfg(test)]
mod tests;

const FRAME_RATE: f64 = 2.0;

/// `key` as the greeter understands it.
pub fn to_key(key: KeyEvent) -> Key {
    let code = match key.code {
        TermKeyCode::Char(c) => KeyCode::Char(c),
        TermKeyCode::Enter => KeyCode::Enter,
        TermKeyCode::Esc => KeyCode::Esc,
        TermKeyCode::Tab => KeyCode::Tab,
        TermKeyCode::Backspace => KeyCode::Backspace,
        TermKeyCode::Delete => KeyCode::Delete,
        TermKeyCode::Left => KeyCode::Left,
        TermKeyCode::Right => KeyCode::Right,
        TermKeyCode::Up => KeyCode::Up,
        TermKeyCode::Down => KeyCode::Down,
        TermKeyCode::F(n) => KeyCode::F(n),
        _ => KeyCode::Other,
    };
    let mut modifiers = Modifiers::NONE;
    for (term, ours) in [
        (KeyModifiers::SHIFT, Modifiers::SHIFT),
        (KeyModifiers::CONTROL, Modifiers::CONTROL),
        (KeyModifiers::ALT, Modifiers::ALT),
        (KeyModifiers::SUPER, Modifiers::SUPER),
        (KeyModifiers::HYPER, Modifiers::HYPER),
        (KeyModifiers::META, Modifiers::META),
    ] {
        if key.modifiers.contains(term) {
            modifiers = modifiers.union(ours);
        }
    }
    Key::with(code, modifiers)
}

/// The loop's events: the terminal's keys and a redraw every half second, plus whatever
/// else is sent through [`Events::sender`].
pub struct Events {
    rx: mpsc::Receiver<Event>,
    tx: mpsc::Sender<Event>,
}

impl Events {
    /// Starts reading the terminal (or, in tests, only the redraws).
    pub async fn new() -> Events {
        let (tx, rx) = mpsc::channel(10);
        let frame_duration = Duration::from_secs_f64(1.0 / FRAME_RATE);

        #[cfg(any(test, feature = "test-harness"))]
        {
            let tx = tx.clone();

            tokio::task::spawn(async move {
                let mut render_interval = tokio::time::interval(frame_duration);
                loop {
                    render_interval.tick().await;
                    let _ = tx.send(Event::Render).await;
                }
            });
        }

        // `crossterm::event::poll`/`read` are blocking syscalls (they call `poll(2)`/
        // `read(2)` directly on the tty). Running them inside a plain `tokio::task::spawn`
        // async task occupies a runtime worker thread for the whole duration of the call.
        // On a machine with few CPU cores (e.g. the real console ratgreet actually runs
        // on via greetd, as opposed to a many-core desktop used for local testing), this
        // can starve every other task — rendering, the greetd IPC loop and keyboard
        // dispatch — making the whole UI look unresponsive or "stuck", even though input
        // is technically still being read correctly. `spawn_blocking` runs this on a
        // dedicated blocking-task thread pool instead, so it can never block the async
        // runtime.
        #[cfg(all(not(test), not(feature = "test-harness")))]
        {
            let tx = tx.clone();

            tokio::task::spawn_blocking(move || {
                loop {
                    if ratatui::crossterm::event::poll(frame_duration).unwrap_or(false) {
                        while ratatui::crossterm::event::poll(Duration::ZERO).unwrap_or(false) {
                            if let Ok(ratatui::crossterm::event::Event::Key(key)) =
                                ratatui::crossterm::event::read()
                                && tx.blocking_send(Event::Key(to_key(key))).is_err()
                            {
                                return;
                            }
                        }
                    }

                    if tx.blocking_send(Event::Render).is_err() {
                        return;
                    }
                }
            });
        }

        Events { rx, tx }
    }

    /// The next event; `None` once every sender is gone.
    pub async fn next(&mut self) -> Option<Event> {
        self.rx.recv().await
    }

    /// A sender into the loop.
    pub fn sender(&self) -> Sender<Event> {
        self.tx.clone()
    }
}
