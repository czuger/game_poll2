//! Choice of the games evicted to make room in a full poll.

use crate::models::PollGame;

/// Maximum number of games in a poll (4 rows of 5 buttons).
pub const MAX_POLL_GAMES: usize = 20;

/// Games added more recently than this are never evicted.
pub const EVICTION_GRACE_SECONDS: i64 = 24 * 60 * 60;

/// Returns the lowest-scored game that is old enough to be evicted (first one on ties).
pub fn pick_eviction<'a>(games: &[&'a PollGame], now: i64) -> Option<&'a PollGame> {
    games
        .iter()
        .copied()
        .filter(|game| {
            game.added_at
                .is_none_or(|added| added <= now - EVICTION_GRACE_SECONDS)
        })
        .fold(None, |lowest: Option<&PollGame>, game| match lowest {
            Some(current) if current.votes_score <= game.votes_score => Some(current),
            _ => Some(game),
        })
}

/// Keys of the games to remove so that one more game fits in the poll.
///
/// The result may leave the poll full when every remaining game is too recent.
pub fn plan_evictions(games: &[PollGame], now: i64) -> Vec<String> {
    let mut remaining: Vec<&PollGame> = games.iter().collect();
    let mut evicted = Vec::new();
    while remaining.len() >= MAX_POLL_GAMES {
        let Some(victim) = pick_eviction(&remaining, now) else {
            break;
        };
        remaining.retain(|game| game.key != victim.key);
        evicted.push(victim.key.clone());
    }
    evicted
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_000_000;

    fn game(key: &str, votes_score: f64, added_at: Option<i64>) -> PollGame {
        PollGame {
            key: key.to_owned(),
            short_name: key.to_owned(),
            long_name: key.to_owned(),
            votes_score,
            added_at,
        }
    }

    fn full_poll() -> Vec<PollGame> {
        (0..MAX_POLL_GAMES)
            .map(|i| game(&format!("g{i}"), 10.0 + i as f64, None))
            .collect()
    }

    #[test]
    fn small_polls_need_no_eviction() {
        assert!(plan_evictions(&full_poll()[1..], NOW).is_empty());
    }

    #[test]
    fn evicts_the_lowest_score() {
        let mut games = full_poll();
        games[7].votes_score = 0.5;
        assert_eq!(plan_evictions(&games, NOW), vec!["g7".to_owned()]);
    }

    #[test]
    fn skips_games_added_in_the_last_day() {
        let mut games = full_poll();
        games[3] = game("fresh", 0.0, Some(NOW - 60));
        games[4] = game("old", 1.0, Some(NOW - 2 * EVICTION_GRACE_SECONDS));
        assert_eq!(plan_evictions(&games, NOW), vec!["old".to_owned()]);
    }

    #[test]
    fn gives_up_when_every_game_is_recent() {
        let games: Vec<PollGame> = (0..MAX_POLL_GAMES)
            .map(|i| game(&format!("g{i}"), 0.0, Some(NOW)))
            .collect();
        assert!(plan_evictions(&games, NOW).is_empty());
    }

    #[test]
    fn shrinks_oversized_polls_below_the_limit() {
        let mut games = full_poll();
        games.push(game("extra", 100.0, None));
        assert_eq!(
            plan_evictions(&games, NOW),
            vec!["g0".to_owned(), "g1".to_owned()]
        );
    }
}
