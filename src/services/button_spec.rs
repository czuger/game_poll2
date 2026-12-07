use crate::models::ButtonTone;

/// Library-independent description of a button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonSpec {
    /// Discord `custom_id` (see [`crate::models::ButtonId`]).
    pub custom_id: String,
    /// Text on the button.
    pub label: String,
    /// Optional unicode emoji.
    pub emoji: Option<&'static str>,
    /// Style.
    pub tone: ButtonTone,
}
