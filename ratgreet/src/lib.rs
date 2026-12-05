//! Shipped greeter: CLI, config/theme TOML, settings merge, logging, TUI, main loop.

/// Starting the greeter and its loop.
pub mod app;
pub mod cli;
pub mod color;
pub mod config;
/// Logging to a file.
pub mod logger;
pub mod settings;
pub mod theme;
/// Drawing the greeter, and reading the terminal.
pub mod ui;
