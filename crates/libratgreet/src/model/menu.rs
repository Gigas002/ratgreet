use std::borrow::Cow;

/// Something a menu lists.
pub trait MenuItem {
    /// Its line in the menu.
    fn format(&self) -> Cow<'_, str>;
}

/// A titled list with one entry selected.
#[derive(Default)]
pub struct Menu<T>
where
    T: MenuItem,
{
    /// The title.
    pub title: String,
    /// The entries.
    pub options: Vec<T>,
    /// The selected entry's index.
    pub selected: usize,
}
