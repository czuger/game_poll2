//! Popularity score of a game.

const TOTAL_VOTES_CAP: i64 = 9999;

/// Recent votes as the integer part, all-time votes (capped at 9999) as the decimal part.
pub fn compute_game_score(total_votes: i64, last_votes: i64) -> f64 {
    let decimal_part = total_votes.saturating_abs().min(TOTAL_VOTES_CAP) as f64 / 10_000.0;
    last_votes as f64 + decimal_part
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_votes_dominate() {
        assert_eq!(compute_game_score(42, 3), 3.0042);
        assert!(compute_game_score(9_999, 1) < compute_game_score(0, 2));
    }

    #[test]
    fn total_is_capped_and_absolute() {
        assert_eq!(compute_game_score(123_456, 0), 0.9999);
        assert_eq!(compute_game_score(-5, 0), 0.0005);
    }
}
