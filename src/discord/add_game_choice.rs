use poise::serenity_prelude::{self as serenity, ComponentInteraction, EditMessage, MessageId};

use crate::discord::components::action_rows;
use crate::discord::discord_ids;
use crate::discord::messages;
use crate::discord::temporary_message::{respond_ephemeral, INTERACTION_LIFETIME};
use crate::discord::BotData;
use crate::error::Error;
use crate::logging::log_target;
use crate::models::ButtonId;
use crate::repositories::{AddGameOutcome, GuildRepository, PollRepository};
use crate::services::PollLayout;

/// Poll an add-game DM menu was opened from.
#[derive(Debug, Clone, Copy)]
pub struct AddGameSession {
    /// Channel of the poll.
    pub channel_id: u64,
    /// Guild of the poll.
    pub guild_id: u64,
    /// Poll message whose buttons are refreshed after an addition.
    pub poll_message_id: MessageId,
}

/// Adds the game chosen in a DM menu to the poll and answers the user.
///
/// # Errors
///
/// Fails on database or Discord errors.
pub async fn handle_add_game_choice(
    ctx: &serenity::Context,
    data: &BotData,
    session: &AddGameSession,
    choice: &ComponentInteraction,
) -> Result<(), Error> {
    let Some(ButtonId::AddCandidate(game_key)) = ButtonId::parse(&choice.data.custom_id) else {
        return Ok(());
    };
    let Some(game) = GuildRepository::new(&data.db)
        .game(session.guild_id, &game_key)
        .await?
    else {
        return respond_ephemeral(ctx, choice, messages::UNKNOWN_GAME, INTERACTION_LIFETIME).await;
    };

    let now = chrono::Utc::now().timestamp();
    let outcome = PollRepository::new(&data.db)
        .add_game(session.channel_id, &game_key, now)
        .await?;
    tracing::info!(target: log_target::ADD_GAMES, "Poll {}: add {game_key} -> {outcome:?}", session.channel_id);

    let reply = match outcome {
        AddGameOutcome::Added { .. } => {
            refresh_poll_buttons(ctx, data, session).await?;
            messages::game_added_to_poll(&game.long_name)
        }
        AddGameOutcome::AlreadyPresent => messages::game_already_in_poll(&game.long_name),
        AddGameOutcome::PollFull => messages::POLL_FULL.to_owned(),
        AddGameOutcome::UnknownGame => messages::UNKNOWN_GAME.to_owned(),
        AddGameOutcome::PollNotFound => messages::POLL_NOT_FOUND.to_owned(),
    };
    respond_ephemeral(ctx, choice, &reply, INTERACTION_LIFETIME).await
}

async fn refresh_poll_buttons(
    ctx: &serenity::Context,
    data: &BotData,
    session: &AddGameSession,
) -> Result<(), Error> {
    let Some(poll) = PollRepository::new(&data.db)
        .find(session.channel_id)
        .await?
    else {
        return Ok(());
    };
    let edit = EditMessage::new().components(action_rows(&PollLayout::for_poll(&poll)));
    discord_ids::channel(session.channel_id)?
        .edit_message(ctx, session.poll_message_id, edit)
        .await?;
    Ok(())
}
