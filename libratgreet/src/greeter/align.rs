/// How the greeting is aligned in the login panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GreetAlign {
    /// Against the left border.
    Left,
    /// Centered.
    #[default]
    Center,
    /// Against the right border.
    Right,
}
