//! Choice of the stale games removed from a poll by the `clean_polls` job.

/// Months without votes after which a game leaves the poll.
pub const MONTHS_TO_KEEP: i64 = 3;

/// A poll always keeps at least this many games.
pub const MIN_GAMES_KEPT: usize = 5;

/// Last vote received by a game of a poll.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameActivity {
    /// Game key.
    pub game_key: String,
    /// Unix time of the last vote event, if any.
    pub last_vote: Option<i64>,
}

/// Fate of a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanupAction {
    /// Voted for after the cutoff.
    KeptRecent,
    /// Stale, but kept so the poll retains [`MIN_GAMES_KEPT`] games.
    KeptMinimum,
    /// Stale and removed.
    Removed,
}

/// Decision for one game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanupDecision {
    /// Game key.
    pub game_key: String,
    /// Last vote, as in the input.
    pub last_vote: Option<i64>,
    /// Decided action.
    pub action: CleanupAction,
}

/// Decides which games leave a poll; among stale games the most recently voted are kept first.
pub fn plan_poll_cleanup(games: &[GameActivity], cutoff: i64) -> Vec<CleanupDecision> {
    let is_stale = |game: &GameActivity| game.last_vote.is_none_or(|last| last < cutoff);
    let mut stale: Vec<&GameActivity> = games.iter().filter(|game| is_stale(game)).collect();
    stale.sort_by_key(|game| std::cmp::Reverse(game.last_vote));

    let fresh_count = games.len() - stale.len();
    let keep_count = MIN_GAMES_KEPT.saturating_sub(fresh_count).min(stale.len());
    let (kept, removed) = stale.split_at(keep_count);

    let decide = |game: &GameActivity| {
        let action = if !is_stale(game) {
            CleanupAction::KeptRecent
        } else if kept.iter().any(|k| k.game_key == game.game_key) {
            CleanupAction::KeptMinimum
        } else {
            debug_assert!(removed.iter().any(|r| r.game_key == game.game_key));
            CleanupAction::Removed
        };
        CleanupDecision {
            game_key: game.game_key.clone(),
            last_vote: game.last_vote,
            action,
        }
    };
    games.iter().map(decide).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn activity(key: &str, last_vote: Option<i64>) -> GameActivity {
        GameActivity {
            game_key: key.to_owned(),
            last_vote,
        }
    }

    fn action_of(decisions: &[CleanupDecision], key: &str) -> CleanupAction {
        decisions.iter().find(|d| d.game_key == key).unwrap().action
    }

    #[test]
    fn stale_games_are_removed_when_enough_remain() {
        let mut games: Vec<GameActivity> = (0..5)
            .map(|i| activity(&format!("f{i}"), Some(200)))
            .collect();
        games.push(activity("stale", Some(50)));
        games.push(activity("never", None));
        let decisions = plan_poll_cleanup(&games, 100);
        assert_eq!(action_of(&decisions, "f0"), CleanupAction::KeptRecent);
        assert_eq!(action_of(&decisions, "stale"), CleanupAction::Removed);
        assert_eq!(action_of(&decisions, "never"), CleanupAction::Removed);
    }

    #[test]
    fn most_recent_stale_games_fill_the_minimum() {
        let games = vec![
            activity("fresh", Some(200)),
            activity("never", None),
            activity("old", Some(10)),
            activity("older", Some(5)),
            activity("recentish", Some(90)),
            activity("ancient", Some(1)),
            activity("middle", Some(50)),
        ];
        let decisions = plan_poll_cleanup(&games, 100);
        for key in ["recentish", "middle", "old", "older"] {
            assert_eq!(
                action_of(&decisions, key),
                CleanupAction::KeptMinimum,
                "{key}"
            );
        }
        assert_eq!(action_of(&decisions, "ancient"), CleanupAction::Removed);
        assert_eq!(action_of(&decisions, "never"), CleanupAction::Removed);
    }
}
