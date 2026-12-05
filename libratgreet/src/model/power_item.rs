use std::borrow::Cow;

use crate::power::PowerOption;

use super::menu::MenuItem;

/// A power menu entry.
#[derive(Clone, Default)]
pub struct Power {
    /// What it does.
    pub action: PowerOption,
    /// Its label.
    pub label: String,
    /// The command it runs instead of the default one.
    pub command: Option<String>,
}

impl MenuItem for Power {
    fn format(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.label)
    }
}
