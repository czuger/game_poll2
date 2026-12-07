use sqlx::SqlitePool;

use crate::db::snowflake::{from_db, to_db};
use crate::db::Database;
use crate::error::Error;

/// A game of a poll with the date of its last vote event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PollGameActivity {
    /// Channel of the poll.
    pub channel_id: u64,
    /// Game key.
    pub game_key: String,
    /// Full name, if the game still is in the guild catalog.
    pub long_name: Option<String>,
    /// Unix time of the last vote event of the guild for this game.
    pub last_vote: Option<i64>,
}

/// Queries used by the `clean_polls` job.
#[derive(Debug, Clone)]
pub struct CleanupRepository {
    pool: SqlitePool,
}

impl CleanupRepository {
    /// Creates a repository on `db`.
    pub fn new(db: &Database) -> Self {
        Self {
            pool: db.pool().clone(),
        }
    }

    /// Every game of every poll, ordered by channel then insertion.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn poll_games_activity(&self) -> Result<Vec<PollGameActivity>, Error> {
        let rows: Vec<(i64, String, Option<String>, Option<i64>)> = sqlx::query_as(
            "SELECT pg.channel_id, pg.game_key, gg.long_name, \
             (SELECT MAX(e.created_at) FROM vote_events e \
              WHERE e.guild_id = p.guild_id AND e.game_key = pg.game_key) \
             FROM poll_games pg \
             JOIN polls p ON p.channel_id = pg.channel_id \
             LEFT JOIN guild_games gg ON gg.guild_id = p.guild_id AND gg.game_key = pg.game_key \
             ORDER BY pg.channel_id, pg.rowid",
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|(channel, game_key, long_name, last_vote)| {
                Ok(PollGameActivity {
                    channel_id: from_db(channel)?,
                    game_key,
                    long_name,
                    last_vote,
                })
            })
            .collect()
    }

    /// Removes games from a poll.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn remove_poll_games(
        &self,
        channel_id: u64,
        game_keys: &[String],
    ) -> Result<(), Error> {
        let channel = to_db(channel_id)?;
        let mut tx = self.pool.begin().await?;
        for key in game_keys {
            sqlx::query("DELETE FROM poll_games WHERE channel_id = ? AND game_key = ?")
                .bind(channel)
                .bind(key)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }
}
