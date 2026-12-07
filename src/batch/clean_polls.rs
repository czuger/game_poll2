//! Removes from polls the games nobody voted for during the last months.

use indexmap::IndexMap;

use crate::batch::CleanupReport;
use crate::db::Database;
use crate::error::Error;
use crate::logging::log_target;
use crate::repositories::{CleanupRepository, PollGameActivity};
use crate::services::poll_cleanup::{
    plan_poll_cleanup, CleanupAction, GameActivity, MONTHS_TO_KEEP,
};

const SECONDS_PER_MONTH: i64 = 30 * 24 * 60 * 60;

/// Removes stale games from every poll, keeping at least 5 games per poll.
///
/// # Errors
///
/// Fails on database errors.
pub async fn clean_polls(db: &Database, now: i64) -> Result<CleanupReport, Error> {
    let cutoff = now - MONTHS_TO_KEEP * SECONDS_PER_MONTH;
    let repository = CleanupRepository::new(db);
    let mut report = CleanupReport::new(now, cutoff);

    for (channel_id, games) in group_by_poll(repository.poll_games_activity().await?) {
        let removed = clean_poll(channel_id, &games, cutoff, &mut report);
        if !removed.is_empty() {
            tracing::info!(target: log_target::CLEAN_POLLS, "Poll {channel_id}: removing {removed:?}");
            repository.remove_poll_games(channel_id, &removed).await?;
        }
    }
    Ok(report)
}

fn group_by_poll(rows: Vec<PollGameActivity>) -> IndexMap<u64, Vec<PollGameActivity>> {
    let mut polls: IndexMap<u64, Vec<PollGameActivity>> = IndexMap::new();
    for row in rows {
        polls.entry(row.channel_id).or_default().push(row);
    }
    polls
}

/// Records the decisions for one poll and returns the keys to remove.
fn clean_poll(
    channel_id: u64,
    games: &[PollGameActivity],
    cutoff: i64,
    report: &mut CleanupReport,
) -> Vec<String> {
    let activities: Vec<GameActivity> = games
        .iter()
        .map(|game| GameActivity {
            game_key: game.game_key.clone(),
            last_vote: game.last_vote,
        })
        .collect();

    let mut removed = Vec::new();
    for (decision, game) in plan_poll_cleanup(&activities, cutoff).iter().zip(games) {
        report.record(
            channel_id,
            game.long_name.as_deref().unwrap_or(&game.game_key),
            decision,
        );
        if decision.action == CleanupAction::Removed {
            removed.push(decision.game_key.clone());
        }
    }
    removed
}
