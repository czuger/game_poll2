use sqlx::SqlitePool;

use crate::db::snowflake::{from_db, to_db};
use crate::db::Database;
use crate::error::Error;
use crate::services::schedule_calendar::reset_cutoff;

/// Result of [`ScheduleRepository::set_schedule`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleOutcome {
    /// The weekly reset day was changed.
    Scheduled,
    /// The poll already used this day.
    Unchanged,
    /// The channel has no poll.
    PollNotFound,
}

/// Weekly reset days of polls.
#[derive(Debug, Clone)]
pub struct ScheduleRepository {
    pool: SqlitePool,
}

impl ScheduleRepository {
    /// Creates a repository on `db`.
    pub fn new(db: &Database) -> Self {
        Self {
            pool: db.pool().clone(),
        }
    }

    /// Sets the weekday (0 = Monday, at most 6) the poll is played on.
    ///
    /// # Errors
    ///
    /// Fails on database errors, including a day above 6.
    pub async fn set_schedule(&self, channel_id: u64, day: u8) -> Result<ScheduleOutcome, Error> {
        let channel = to_db(channel_id)?;
        let changed = sqlx::query(
            "UPDATE polls SET schedule_day = ? \
             WHERE channel_id = ? AND (schedule_day IS NULL OR schedule_day != ?)",
        )
        .bind(day)
        .bind(channel)
        .bind(day)
        .execute(&self.pool)
        .await?
        .rows_affected();
        if changed > 0 {
            return Ok(ScheduleOutcome::Scheduled);
        }
        let exists: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM polls WHERE channel_id = ?)")
                .bind(channel)
                .fetch_one(&self.pool)
                .await?;
        Ok(if exists {
            ScheduleOutcome::Unchanged
        } else {
            ScheduleOutcome::PollNotFound
        })
    }

    /// Channels of polls scheduled on `day` that were not reset during the last 6 days.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn due_polls(&self, day: u8, now: i64) -> Result<Vec<u64>, Error> {
        let channels: Vec<i64> = sqlx::query_scalar(
            "SELECT channel_id FROM polls \
             WHERE schedule_day = ? AND (last_scheduled_at IS NULL OR last_scheduled_at < ?)",
        )
        .bind(day)
        .bind(reset_cutoff(now))
        .fetch_all(&self.pool)
        .await?;
        channels.into_iter().map(from_db).collect()
    }

    /// Records that the poll was reset at `now`.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn mark_scheduled(&self, channel_id: u64, now: i64) -> Result<(), Error> {
        sqlx::query("UPDATE polls SET last_scheduled_at = ? WHERE channel_id = ?")
            .bind(now)
            .bind(to_db(channel_id)?)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
