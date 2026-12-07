use poise::serenity_prelude::{
    self as serenity, ChunkGuildFilter, FullEvent, Interaction, Message,
};

use crate::discord::interaction_router::route_component;
use crate::discord::BotData;
use crate::error::Error;
use crate::logging::log_target;

/// Handles gateway events not covered by the command framework.
///
/// # Errors
///
/// Propagates button handler errors.
pub async fn handle_event(
    ctx: &serenity::Context,
    event: &FullEvent,
    data: &BotData,
) -> Result<(), Error> {
    match event {
        FullEvent::Message { new_message } => track_message(ctx, data, new_message),
        FullEvent::InteractionCreate {
            interaction: Interaction::Component(component),
        } => route_component(ctx, data, component).await?,
        // Fill the member cache so voter names resolve without API calls.
        FullEvent::GuildCreate { guild, .. } => {
            ctx.shard
                .chunk_guild(guild.id, None, false, ChunkGuildFilter::None, None);
        }
        _ => {}
    }
    Ok(())
}

fn track_message(ctx: &serenity::Context, data: &BotData, message: &Message) {
    if message.guild_id.is_none() || message.author.id == ctx.cache.current_user().id {
        return;
    }
    let now = chrono::Utc::now().timestamp();
    let lines = data
        .activity
        .record_message(message.channel_id.get(), &message.content, now);
    tracing::debug!(target: log_target::AUTO_REFRESH, "Line count for channel {}: {lines}", message.channel_id);
}
