use sqlx::{Sqlite, SqlitePool, Transaction};

use crate::db::snowflake::to_db;
use crate::db::Database;
use crate::error::Error;
use crate::models::Poll;

/// Result of [`VoteRepository::toggle_vote`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToggleOutcome {
    /// The user now votes for the element.
    Added,
    /// The user's vote was withdrawn.
    Removed,
}

/// Votes of polls and the vote event log.
#[derive(Debug, Clone)]
pub struct VoteRepository {
    pool: SqlitePool,
}

impl VoteRepository {
    /// Creates a repository on `db`.
    pub fn new(db: &Database) -> Self {
        Self {
            pool: db.pool().clone(),
        }
    }

    /// Adds or withdraws the vote of `user_id` for `element_key` and logs a ±1 vote event.
    ///
    /// The caller checks beforehand that the poll accepts `element_key`.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn toggle_vote(
        &self,
        poll: &Poll,
        user_id: u64,
        element_key: &str,
        now: i64,
    ) -> Result<ToggleOutcome, Error> {
        let channel = to_db(poll.channel_id)?;
        let user = to_db(user_id)?;
        let mut tx = self.pool.begin().await?;
        let removed = sqlx::query(
            "DELETE FROM poll_votes WHERE channel_id = ? AND element_key = ? AND user_id = ?",
        )
        .bind(channel)
        .bind(element_key)
        .bind(user)
        .execute(&mut *tx)
        .await?
        .rows_affected();

        let outcome = if removed > 0 {
            ToggleOutcome::Removed
        } else {
            sqlx::query(
                "INSERT INTO poll_votes (channel_id, element_key, user_id, voted_at) VALUES (?, ?, ?, ?)",
            )
            .bind(channel)
            .bind(element_key)
            .bind(user)
            .bind(now)
            .execute(&mut *tx)
            .await?;
            ToggleOutcome::Added
        };

        let event = VoteEvent {
            guild: to_db(poll.guild_id)?,
            element_key,
            delta: if outcome == ToggleOutcome::Added {
                1
            } else {
                -1
            },
            user,
            now,
        };
        log_vote_event(&mut tx, &event).await?;
        tx.commit().await?;
        Ok(outcome)
    }

    /// Removes every vote of a poll (the event log is kept).
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn reset_votes(&self, channel_id: u64) -> Result<(), Error> {
        sqlx::query("DELETE FROM poll_votes WHERE channel_id = ?")
            .bind(to_db(channel_id)?)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

struct VoteEvent<'a> {
    guild: i64,
    element_key: &'a str,
    delta: i64,
    user: i64,
    now: i64,
}

async fn log_vote_event(
    tx: &mut Transaction<'_, Sqlite>,
    event: &VoteEvent<'_>,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO vote_events (guild_id, game_key, delta, user_id, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(event.guild)
    .bind(event.element_key)
    .bind(event.delta)
    .bind(event.user)
    .bind(event.now)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
