use poise::serenity_prelude::{self as serenity, ComponentInteraction};

use crate::discord::add_game_flow::start_add_game_flow;
use crate::discord::vote_handler::handle_vote;
use crate::discord::BotData;
use crate::error::Error;
use crate::models::{ButtonId, OtherAction, OtherButton};

/// Dispatches a click on a poll button.
///
/// Add-game menu buttons (in DMs) are handled by the collector of their flow and ignored here.
///
/// # Errors
///
/// Propagates the errors of the handlers.
pub async fn route_component(
    ctx: &serenity::Context,
    data: &BotData,
    interaction: &ComponentInteraction,
) -> Result<(), Error> {
    if interaction.guild_id.is_none() {
        return Ok(());
    }
    match ButtonId::parse(&interaction.data.custom_id) {
        Some(ButtonId::Game(key)) => handle_vote(ctx, data, interaction, &key).await,
        Some(ButtonId::Other(key)) => {
            match OtherButton::find(&key).and_then(|button| button.action) {
                Some(OtherAction::AddGame) => start_add_game_flow(ctx, data, interaction).await,
                None => handle_vote(ctx, data, interaction, &key).await,
            }
        }
        Some(ButtonId::AddCandidate(_)) => Ok(()),
        None => {
            tracing::warn!("Unknown button id {}", interaction.data.custom_id);
            Ok(())
        }
    }
}
