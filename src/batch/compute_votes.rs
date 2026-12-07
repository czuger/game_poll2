//! Recomputes the popularity score of every voted game.

use crate::db::Database;
use crate::error::Error;
use crate::logging::log_target;
use crate::repositories::VoteStatisticsRepository;
use crate::services::vote_score::compute_game_score;

/// Votes younger than this count as recent.
pub const RECENT_PERIOD_SECONDS: i64 = 2 * 30 * 24 * 60 * 60;

/// Stores, per guild game, all-time and recent vote sums and the derived `votes_score`.
///
/// Returns the number of catalog games updated; events of unknown keys (e.g. "away") are skipped.
///
/// # Errors
///
/// Fails on database errors.
pub async fn compute_votes(db: &Database, now: i64) -> Result<usize, Error> {
    let repository = VoteStatisticsRepository::new(db);
    let totals = repository.vote_totals(now - RECENT_PERIOD_SECONDS).await?;
    tracing::info!(target: log_target::COMPUTE_VOTES, "Updating {} games...", totals.len());

    let mut updated = 0;
    for game in &totals {
        let score = compute_game_score(game.total_votes, game.last_votes);
        if repository.store_score(game, score).await? {
            updated += 1;
            tracing::info!(
                target: log_target::COMPUTE_VOTES,
                "Updated {}/{}: total_votes={}, last_votes={}, votes_score={score}",
                game.guild_id, game.game_key, game.total_votes, game.last_votes
            );
        } else {
            tracing::info!(
                target: log_target::COMPUTE_VOTES,
                "Game {}/{} not found in guild catalog",
                game.guild_id, game.game_key
            );
        }
    }
    tracing::info!(target: log_target::COMPUTE_VOTES, "Finished updating {updated} games");
    Ok(updated)
}
