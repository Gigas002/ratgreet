//! The events the greeter's loop handles: keys from the frontend, a redraw, a power
//! command to run, and leaving with an authentication result.

use tokio::process::Command;

use crate::{AuthStatus, key::Key};

/// An event for the loop.
pub enum Event {
    /// A key was pressed.
    Key(Key),
    /// The screen should be drawn again.
    Render,
    /// A power command (shutdown, reboot) to run.
    PowerCommand(Command),
    /// Leave, with this result.
    Exit(AuthStatus),
}
