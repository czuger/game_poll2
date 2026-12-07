//! Games offered in the add-game DM menu.

use crate::models::{Game, Poll};

/// Discord limit of buttons per message.
pub const MENU_CHUNK_SIZE: usize = 25;

/// Guild games missing from `poll`, sorted by short name, split in messages of 25.
pub fn candidate_chunks(mut guild_games: Vec<Game>, poll: &Poll) -> Vec<Vec<Game>> {
    guild_games.retain(|game| !poll.has_game(&game.key));
    guild_games.sort_by(|a, b| a.short_name.cmp(&b.short_name));
    guild_games
        .chunks(MENU_CHUNK_SIZE)
        .map(<[Game]>::to_vec)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::models::PollGame;

    fn game(key: &str) -> Game {
        Game {
            key: key.to_owned(),
            short_name: key.to_uppercase(),
            long_name: key.to_owned(),
            votes_score: 0.0,
        }
    }

    #[test]
    fn excludes_poll_games_and_chunks_by_25() {
        let guild_games: Vec<Game> = (0..30).map(|i| game(&format!("g{i:02}"))).collect();
        let poll = Poll {
            channel_id: 1,
            guild_id: 1,
            games: vec![PollGame {
                key: "g00".to_owned(),
                short_name: "G00".to_owned(),
                long_name: String::new(),
                votes_score: 0.0,
                added_at: None,
            }],
            votes: HashMap::new(),
        };
        let chunks = candidate_chunks(guild_games, &poll);
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].len(), 25);
        assert_eq!(chunks[0][0].key, "g01");
        assert_eq!(chunks[1].len(), 4);
    }
}
