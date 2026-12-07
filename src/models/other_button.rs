use crate::models::ButtonTone;

/// Behaviour of an other button that does not record a vote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtherAction {
    /// Opens the add-game DM menu.
    AddGame,
}

/// Non-game button shown under every poll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OtherButton {
    /// Element key, used for votes.
    pub key: &'static str,
    /// Button label.
    pub short_name: &'static str,
    /// Label in the poll summary.
    pub long_name: &'static str,
    /// Unicode emoji shown on the button and in the summary.
    pub emoji: &'static str,
    /// Button style.
    pub tone: ButtonTone,
    /// Action triggered instead of a vote, if any.
    pub action: Option<OtherAction>,
}

/// Other buttons, in display order.
pub const OTHER_BUTTONS: [OtherButton; 4] = [
    OtherButton {
        key: "present_with_key",
        short_name: "Clés",
        long_name: "Présent avec les clés",
        emoji: "🔑",
        tone: ButtonTone::Success,
        action: None,
    },
    OtherButton {
        key: "other",
        short_name: "Autre",
        long_name: "Autre activité",
        emoji: "♟️",
        tone: ButtonTone::Primary,
        action: None,
    },
    OtherButton {
        key: "away",
        short_name: "Absent",
        long_name: "Absent",
        emoji: "⛱️",
        tone: ButtonTone::Primary,
        action: None,
    },
    OtherButton {
        key: "add",
        short_name: "Ajouter",
        long_name: "Ajouter un jeu",
        emoji: "🧩",
        tone: ButtonTone::Secondary,
        action: Some(OtherAction::AddGame),
    },
];

impl OtherButton {
    /// Looks up an other button by key.
    pub fn find(key: &str) -> Option<&'static OtherButton> {
        OTHER_BUTTONS.iter().find(|button| button.key == key)
    }

    /// Whether clicking the button toggles a vote.
    pub fn is_votable(&self) -> bool {
        self.action.is_none()
    }
}
