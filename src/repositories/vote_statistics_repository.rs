use sqlx::SqlitePool;

use crate::db::snowflake::{from_db, to_db};
use crate::db::Database;
use crate::error::Error;

/// Vote sums of one game of one guild.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameVoteTotals {
    /// Guild owning the game.
    pub guild_id: u64,
    /// Game key.
    pub game_key: String,
    /// Sum of all vote events.
    pub total_votes: i64,
    /// Sum of the vote events since the requested date.
    pub last_votes: i64,
}

/// Aggregations of the vote event log.
#[derive(Debug, Clone)]
pub struct VoteStatisticsRepository {
    pool: SqlitePool,
}

impl VoteStatisticsRepository {
    /// Creates a repository on `db`.
    pub fn new(db: &Database) -> Self {
        Self {
            pool: db.pool().clone(),
        }
    }

    /// Vote sums per guild and game, `last_votes` counting events at or after `since`.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn vote_totals(&self, since: i64) -> Result<Vec<GameVoteTotals>, Error> {
        let rows: Vec<(i64, String, i64, i64)> = sqlx::query_as(
            "SELECT guild_id, game_key, SUM(delta), \
             COALESCE(SUM(CASE WHEN created_at >= ? THEN delta END), 0) \
             FROM vote_events GROUP BY guild_id, game_key ORDER BY guild_id, game_key",
        )
        .bind(since)
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|(guild, game_key, total_votes, last_votes)| {
                Ok(GameVoteTotals {
                    guild_id: from_db(guild)?,
                    game_key,
                    total_votes,
                    last_votes,
                })
            })
            .collect()
    }

    /// Stores the sums and score of a catalog game; returns `false` if the game is not in the catalog.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn store_score(
        &self,
        totals: &GameVoteTotals,
        votes_score: f64,
    ) -> Result<bool, Error> {
        let updated = sqlx::query(
            "UPDATE guild_games SET total_votes = ?, last_votes = ?, votes_score = ? \
             WHERE guild_id = ? AND game_key = ?",
        )
        .bind(totals.total_votes)
        .bind(totals.last_votes)
        .bind(votes_score)
        .bind(to_db(totals.guild_id)?)
        .bind(&totals.game_key)
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(updated > 0)
    }
}
