use poise::serenity_prelude::{self as serenity, ComponentInteraction, EditInteractionResponse};

use crate::discord::messages;
use crate::discord::players_embed::players_embed;
use crate::discord::temporary_message::{respond_ephemeral, INTERACTION_LIFETIME};
use crate::discord::BotData;
use crate::error::Error;
use crate::logging::log_target;
use crate::repositories::{PollRepository, VoteRepository};

/// Toggles the clicking user's vote for `element_key` and refreshes the poll summary.
///
/// # Errors
///
/// Fails on database or Discord errors.
pub async fn handle_vote(
    ctx: &serenity::Context,
    data: &BotData,
    interaction: &ComponentInteraction,
    element_key: &str,
) -> Result<(), Error> {
    let polls = PollRepository::new(&data.db);
    let channel_id = interaction.channel_id.get();
    let Some(poll) = polls.find(channel_id).await? else {
        return respond_ephemeral(
            ctx,
            interaction,
            messages::POLL_NOT_FOUND,
            INTERACTION_LIFETIME,
        )
        .await;
    };
    // Acknowledge first: resolving voter names may exceed the 3 s interaction deadline.
    interaction.defer(ctx).await?;

    let user_id = interaction.user.id.get();
    if poll.accepts_vote(element_key) {
        let now = chrono::Utc::now().timestamp();
        let outcome = VoteRepository::new(&data.db)
            .toggle_vote(&poll, user_id, element_key, now)
            .await?;
        tracing::debug!(target: log_target::VOTERS_ENGINE, "Poll {channel_id}: {user_id} {outcome:?} {element_key}");
    } else {
        tracing::error!(target: log_target::VOTERS_ENGINE, "Poll {channel_id}: button {element_key} not found");
    }

    let Some(poll) = polls.find(channel_id).await? else {
        return Ok(());
    };
    let embed = players_embed(ctx, &poll).await?;
    interaction
        .edit_response(ctx, EditInteractionResponse::new().embed(embed))
        .await?;
    Ok(())
}
