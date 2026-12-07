use std::fmt;

/// Identity of a button, encoded in its Discord `custom_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ButtonId {
    /// Vote for a game of the poll (`g_<game_key>`).
    Game(String),
    /// One of the [`crate::models::OTHER_BUTTONS`] (`o_<other_key>`).
    Other(String),
    /// Game offered in the add-game DM menu (`a_<game_key>`).
    AddCandidate(String),
}

impl ButtonId {
    /// Parses a `custom_id`; returns `None` for ids this bot did not create.
    pub fn parse(custom_id: &str) -> Option<ButtonId> {
        let (prefix, key) = custom_id.split_once('_')?;
        if key.is_empty() {
            return None;
        }
        let key = key.to_owned();
        match prefix {
            "g" => Some(ButtonId::Game(key)),
            "o" => Some(ButtonId::Other(key)),
            "a" => Some(ButtonId::AddCandidate(key)),
            _ => None,
        }
    }
}

impl fmt::Display for ButtonId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ButtonId::Game(key) => write!(f, "g_{key}"),
            ButtonId::Other(key) => write!(f, "o_{key}"),
            ButtonId::AddCandidate(key) => write!(f, "a_{key}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_keys_containing_underscores() {
        for id in [
            ButtonId::Game("la_guerre_de_l_anneau".to_owned()),
            ButtonId::Other("present_with_key".to_owned()),
            ButtonId::AddCandidate("adg".to_owned()),
        ] {
            assert_eq!(ButtonId::parse(&id.to_string()), Some(id));
        }
    }

    #[test]
    fn rejects_foreign_ids() {
        assert_eq!(ButtonId::parse("x_adg"), None);
        assert_eq!(ButtonId::parse("g_"), None);
        assert_eq!(ButtonId::parse("adg"), None);
    }
}
