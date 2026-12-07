use std::time::Duration;

use poise::serenity_prelude as serenity;

use crate::discord::poll_poster::post_poll;
use crate::discord::BotData;
use crate::error::Error;
use crate::logging::log_target;
use crate::repositories::PollRepository;

const REFRESH_PERIOD: Duration = Duration::from_secs(30 * 60);

/// Every 30 minutes, reposts the poll of channels that were busy and are now quiet.
pub fn spawn_refresh_job(ctx: serenity::Context, data: BotData) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(REFRESH_PERIOD);
        loop {
            interval.tick().await;
            refresh_quiet_channels(&ctx, &data).await;
        }
    });
}

async fn refresh_quiet_channels(ctx: &serenity::Context, data: &BotData) {
    let now = chrono::Utc::now().timestamp();
    for channel_id in data.activity.channels_to_refresh(now) {
        match repost(ctx, data, channel_id).await {
            Ok(true) => {
                tracing::debug!(target: log_target::AUTO_REFRESH, "Channel {channel_id}: poll reposted");
                data.activity.mark_refreshed(channel_id);
            }
            Ok(false) => {
                tracing::debug!(target: log_target::AUTO_REFRESH, "Channel {channel_id}: no poll");
                data.activity.mark_without_poll(channel_id);
            }
            Err(error) => {
                tracing::error!(target: log_target::AUTO_REFRESH, "Channel {channel_id}: repost failed: {error}");
            }
        }
    }
}

/// Reposts the poll of the channel; returns `false` when the channel has none.
async fn repost(ctx: &serenity::Context, data: &BotData, channel_id: u64) -> Result<bool, Error> {
    let Some(poll) = PollRepository::new(&data.db).find(channel_id).await? else {
        return Ok(false);
    };
    post_poll(ctx, &poll).await?;
    Ok(true)
}
