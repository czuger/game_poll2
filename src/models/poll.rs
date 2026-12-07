use std::collections::HashMap;

use crate::models::{OtherButton, PollGame};

/// Poll of a Discord channel, with its games and current votes.
#[derive(Debug, Clone, PartialEq)]
pub struct Poll {
    /// Discord channel hosting the poll.
    pub channel_id: u64,
    /// Discord guild owning the channel.
    pub guild_id: u64,
    /// Games in insertion order.
    pub games: Vec<PollGame>,
    /// Voter ids per element key (game key or other button key).
    pub votes: HashMap<String, Vec<u64>>,
}

impl Poll {
    /// Users who voted for `element_key`, in voting order.
    pub fn voters(&self, element_key: &str) -> &[u64] {
        self.votes.get(element_key).map_or(&[], Vec::as_slice)
    }

    /// Whether the poll shows the game `game_key`.
    pub fn has_game(&self, game_key: &str) -> bool {
        self.games.iter().any(|game| game.key == game_key)
    }

    /// Whether `element_key` is a game of the poll or a votable other button.
    pub fn accepts_vote(&self, element_key: &str) -> bool {
        self.has_game(element_key)
            || OtherButton::find(element_key).is_some_and(OtherButton::is_votable)
    }
}
