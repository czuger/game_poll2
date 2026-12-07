//! Messages deleted after a delay.

use std::sync::Arc;
use std::time::Duration;

use poise::serenity_prelude::{
    self as serenity, ComponentInteraction, CreateInteractionResponse,
    CreateInteractionResponseMessage, Http, Message,
};

use crate::discord::Context;
use crate::error::Error;

/// Lifetime of short notices (admin commands).
pub const SHORT_LIFETIME: Duration = Duration::from_secs(15);
/// Lifetime of interaction replies.
pub const INTERACTION_LIFETIME: Duration = Duration::from_secs(30);
/// Lifetime of command replies.
pub const LONG_LIFETIME: Duration = Duration::from_secs(120);
/// Lifetime of `planif_jeux` replies.
pub const SCHEDULE_LIFETIME: Duration = Duration::from_secs(10);

/// Sends `content` in the command channel and deletes it after `lifetime`.
///
/// # Errors
///
/// Fails when the message cannot be sent.
pub async fn say_temporary(
    ctx: Context<'_>,
    content: &str,
    lifetime: Duration,
) -> Result<(), Error> {
    let message = ctx.say(content).await?.into_message().await?;
    delete_after(ctx.serenity_context().http.clone(), message, lifetime);
    Ok(())
}

/// Deletes `message` after `lifetime`, in the background.
pub fn delete_after(http: Arc<Http>, message: Message, lifetime: Duration) {
    tokio::spawn(async move {
        tokio::time::sleep(lifetime).await;
        if let Err(error) = message.delete(&*http).await {
            tracing::warn!("Cannot delete message {}: {error}", message.id);
        }
    });
}

/// Replies to a button click with an ephemeral message deleted after `lifetime`.
///
/// # Errors
///
/// Fails when the response cannot be sent.
pub async fn respond_ephemeral(
    ctx: &serenity::Context,
    interaction: &ComponentInteraction,
    content: &str,
    lifetime: Duration,
) -> Result<(), Error> {
    let message = CreateInteractionResponseMessage::new()
        .content(content)
        .ephemeral(true);
    interaction
        .create_response(&ctx.http, CreateInteractionResponse::Message(message))
        .await?;

    let http = ctx.http.clone();
    let interaction = interaction.clone();
    tokio::spawn(async move {
        tokio::time::sleep(lifetime).await;
        if let Err(error) = interaction.delete_response(&*http).await {
            tracing::warn!(
                "Cannot delete interaction response {}: {error}",
                interaction.id
            );
        }
    });
    Ok(())
}
