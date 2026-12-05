//! ratgreet's terminal design system, on `ratatui`: the look and the reusable pieces,
//! taking plain values (text, flags, colors). It knows nothing of greetd or logins.
//!
//! Three levels, each built from those below: [`tokens`] (colors, the palette of roles),
//! [`atoms`] (a key hint, an action, a prompt, text, a menu entry), [`molecules`] (a titled
//! panel).

pub mod atoms;
pub mod molecules;
pub mod tokens;
