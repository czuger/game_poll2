use crate::models::{ButtonId, ButtonTone, Game, OtherButton, Poll, PollGame, OTHER_BUTTONS};
use crate::services::game_trimmer::MAX_POLL_GAMES;
use crate::services::ButtonSpec;

/// Discord limit of buttons per row.
const BUTTONS_PER_ROW: usize = 5;

/// Discord limit of rows per message.
const MAX_ROWS: usize = 5;

/// Rows of buttons of a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PollLayout {
    /// Button rows, top to bottom.
    pub rows: Vec<Vec<ButtonSpec>>,
}

impl PollLayout {
    /// Game buttons sorted by short name (at most 20, 5 per row), then the other buttons.
    pub fn for_poll(poll: &Poll) -> PollLayout {
        let mut games: Vec<&PollGame> = poll.games.iter().collect();
        games.sort_by_key(|game| game.short_name.to_lowercase());
        let buttons: Vec<ButtonSpec> = games
            .into_iter()
            .take(MAX_POLL_GAMES)
            .map(game_button)
            .collect();

        let mut rows = into_rows(buttons);
        rows.push(OTHER_BUTTONS.iter().map(other_button).collect());
        PollLayout { rows }
    }

    /// Add-game menu: one button per game, in the given order, at most 25.
    pub fn for_add_menu(games: &[Game]) -> PollLayout {
        let buttons = games
            .iter()
            .take(BUTTONS_PER_ROW * MAX_ROWS)
            .map(candidate_button)
            .collect();
        PollLayout {
            rows: into_rows(buttons),
        }
    }

    /// Every button label, row by row.
    pub fn labels(&self) -> Vec<&str> {
        self.rows
            .iter()
            .flatten()
            .map(|button| button.label.as_str())
            .collect()
    }
}

fn into_rows(buttons: Vec<ButtonSpec>) -> Vec<Vec<ButtonSpec>> {
    buttons
        .chunks(BUTTONS_PER_ROW)
        .map(<[ButtonSpec]>::to_vec)
        .collect()
}

fn game_button(game: &PollGame) -> ButtonSpec {
    ButtonSpec {
        custom_id: ButtonId::Game(game.key.clone()).to_string(),
        label: game.short_name.clone(),
        emoji: None,
        tone: ButtonTone::Secondary,
    }
}

fn other_button(button: &OtherButton) -> ButtonSpec {
    ButtonSpec {
        custom_id: ButtonId::Other(button.key.to_owned()).to_string(),
        label: button.short_name.to_owned(),
        emoji: Some(button.emoji),
        tone: button.tone,
    }
}

fn candidate_button(game: &Game) -> ButtonSpec {
    ButtonSpec {
        custom_id: ButtonId::AddCandidate(game.key.clone()).to_string(),
        label: game.short_name.clone(),
        emoji: None,
        tone: ButtonTone::Primary,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn poll_with(count: usize) -> Poll {
        let games = (0..count)
            .map(|i| PollGame {
                key: format!("game{i:02}"),
                short_name: format!("Game {:02}", count - i),
                long_name: String::new(),
                votes_score: 0.0,
                added_at: None,
            })
            .collect();
        Poll {
            channel_id: 1,
            guild_id: 1,
            games,
            votes: HashMap::new(),
        }
    }

    #[test]
    fn games_are_sorted_and_split_in_rows_of_five() {
        let layout = PollLayout::for_poll(&poll_with(7));
        assert_eq!(layout.rows.len(), 3);
        assert_eq!(layout.rows[0].len(), 5);
        assert_eq!(layout.rows[0][0].label, "Game 01");
        assert_eq!(layout.rows[1].len(), 2);
        assert_eq!(layout.rows[2].len(), OTHER_BUTTONS.len());
    }

    #[test]
    fn at_most_twenty_games_are_shown() {
        let layout = PollLayout::for_poll(&poll_with(23));
        assert_eq!(layout.rows.len(), 5);
        assert_eq!(layout.labels().len(), 20 + OTHER_BUTTONS.len());
    }

    #[test]
    fn empty_poll_only_has_other_buttons() {
        let layout = PollLayout::for_poll(&poll_with(0));
        assert_eq!(layout.labels(), vec!["Clés", "Autre", "Absent", "Ajouter"]);
        assert_eq!(layout.rows[0][3].custom_id, "o_add");
    }
}
