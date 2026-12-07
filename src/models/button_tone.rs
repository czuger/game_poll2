/// Visual style of a button, independent of the Discord library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonTone {
    /// Blurple.
    Primary,
    /// Grey.
    Secondary,
    /// Green.
    Success,
}
