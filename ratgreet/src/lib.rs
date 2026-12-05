//! Shipped greeter: CLI, config/theme TOML, settings merge, logging, TUI, main loop.

pub mod app;
pub mod cli;
pub mod config;
/// Logging to a file.
pub mod logger;
pub mod screens;
pub mod settings;
pub mod strings;
#[cfg(test)]
mod testing;
pub mod theme;
pub mod ui;
pub mod widgets;
