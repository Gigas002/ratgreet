//! Core greeter: greetd IPC, session discovery, greeter state, keyboard, events.

mod strings;

pub mod clock;
pub mod event;
/// The greeter's state.
pub mod greeter;
/// The machine: host name, `/etc/issue`, sessions, caps lock.
pub mod info;
/// Talking to greetd.
pub mod ipc;
pub mod key;
/// What keys do.
pub mod keyboard;
/// Menus, sessions, power actions, masked strings.
pub mod model;
/// Shutting down and rebooting.
pub mod power;

pub use event::Event;
pub use greeter::*;
