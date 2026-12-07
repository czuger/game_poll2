use chrono::{Local, Utc};
use poise::serenity_prelude as serenity;

use crate::discord::poll_poster::post_poll;
use crate::discord::BotData;
use crate::error::Error;
use crate::logging::log_target;
use crate::repositories::{PollRepository, ScheduleRepository, VoteRepository};
use crate::services::schedule_calendar::{planning_day, until_next_check};

/// Every day at 12:00 UTC, resets and reposts the polls played six days later.
pub fn spawn_schedule_job(ctx: serenity::Context, data: BotData) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(until_next_check(Utc::now())).await;
            if let Err(error) = reset_due_polls(&ctx, &data).await {
                tracing::error!(target: log_target::SCHEDULE_POLL, "Scheduled reset failed: {error}");
            }
        }
    });
}

async fn reset_due_polls(ctx: &serenity::Context, data: &BotData) -> Result<(), Error> {
    let day = planning_day(Local::now().date_naive());
    let now = Utc::now().timestamp();
    let due = ScheduleRepository::new(&data.db)
        .due_polls(day, now)
        .await?;
    tracing::debug!(target: log_target::SCHEDULE_POLL, "Planning day {day}: polls {due:?}");
    for channel_id in due {
        if let Err(error) = reset_and_repost(ctx, data, channel_id, now).await {
            tracing::error!(target: log_target::SCHEDULE_POLL, "Poll {channel_id}: reset failed: {error}");
        }
    }
    Ok(())
}

async fn reset_and_repost(
    ctx: &serenity::Context,
    data: &BotData,
    channel_id: u64,
    now: i64,
) -> Result<(), Error> {
    VoteRepository::new(&data.db)
        .reset_votes(channel_id)
        .await?;
    let Some(poll) = PollRepository::new(&data.db).find(channel_id).await? else {
        return Ok(());
    };
    post_poll(ctx, &poll).await?;
    ScheduleRepository::new(&data.db)
        .mark_scheduled(channel_id, now)
        .await
}
