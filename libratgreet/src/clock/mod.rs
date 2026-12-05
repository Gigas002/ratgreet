//! Time as a port: code that shows or expands the time takes a [`Clock`], so tests use a
//! [`ManualClock`] instead of the wall clock (docs/ARCHITECTURE.md §7.2).

use std::sync::{Mutex, PoisonError};

use jiff::ZonedDateTime;

#[cfg(test)]
mod tests;

/// The local date and time.
pub trait Clock: Send + Sync {
    /// Now, in the system's time zone.
    fn now(&self) -> ZonedDateTime;
}

/// The system's clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> ZonedDateTime {
        ZonedDateTime::now()
    }
}

/// A clock that shows what it is set to: the fake for tests.
#[derive(Debug)]
pub struct ManualClock {
    now: Mutex<ZonedDateTime>,
}

impl ManualClock {
    /// A clock showing `now`.
    pub fn new(now: ZonedDateTime) -> Self {
        Self {
            now: Mutex::new(now),
        }
    }

    /// Sets the time it shows.
    pub fn set(&self, now: ZonedDateTime) {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner) = now;
    }
}

impl Clock for ManualClock {
    fn now(&self) -> ZonedDateTime {
        self.now
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}
