use std::{fs::OpenOptions, os::unix::fs::OpenOptionsExt};

use ratgreet_core::Greeter;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::filter::{LevelFilter, Targets};

use crate::config::LogLevel;

#[cfg(test)]
mod tests;

/// With `--debug`, log ratgreet's and ratgreet-core's events at `level` to the
/// log file; without it, log nothing and leave the file alone.
pub fn init(greeter: &Greeter, level: LogLevel) -> Option<WorkerGuard> {
    use tracing_subscriber::prelude::*;

    if !greeter.debug {
        return None;
    }
    // The log names every user that tried to log in (and whatever was typed
    // as a username, a password at times): readable by its owner only, and
    // never through a symlink someone else planted in /tmp.
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32)
        .open(&greeter.logfile)
        .ok()?;
    let (appender, guard) = tracing_appender::non_blocking(file);

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(appender)
                .with_line_number(true),
        )
        .with(targets(level))
        .init();

    Some(guard)
}

/// Both crates log: the greeter state machine and greetd IPC live in
/// ratgreet-core (target `ratgreet_core`). `ratgreet` already matches it as a
/// prefix; naming it keeps its events logged if either crate is renamed.
fn targets(level: LogLevel) -> Targets {
    let level = match level {
        LogLevel::Trace => LevelFilter::TRACE,
        LogLevel::Debug => LevelFilter::DEBUG,
        LogLevel::Info => LevelFilter::INFO,
        LogLevel::Warn => LevelFilter::WARN,
        LogLevel::Error => LevelFilter::ERROR,
    };
    Targets::new()
        .with_target("ratgreet", level)
        .with_target("ratgreet_core", level)
}
