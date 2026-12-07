use poise::serenity_prelude::{self as serenity, CreateMessage, Message};

use crate::discord::components::action_rows;
use crate::discord::discord_ids;
use crate::discord::players_embed::players_embed;
use crate::error::Error;
use crate::models::Poll;
use crate::services::PollLayout;

/// Posts the poll (summary embed and buttons) in its channel.
///
/// # Errors
///
/// Fails when the message cannot be sent.
pub async fn post_poll(ctx: &serenity::Context, poll: &Poll) -> Result<Message, Error> {
    let embed = players_embed(ctx, poll).await?;
    let message = CreateMessage::new()
        .embed(embed)
        .components(action_rows(&PollLayout::for_poll(poll)));
    Ok(discord_ids::channel(poll.channel_id)?
        .send_message(ctx, message)
        .await?)
}
