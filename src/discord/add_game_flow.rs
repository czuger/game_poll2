use std::time::Duration;

use futures::StreamExt;
use poise::serenity_prelude::{
    self as serenity, ComponentInteraction, ComponentInteractionCollector, CreateMessage, Message,
    MessageId,
};

use crate::discord::add_game_choice::{handle_add_game_choice, AddGameSession};
use crate::discord::components::action_rows;
use crate::discord::messages;
use crate::discord::temporary_message::{respond_ephemeral, INTERACTION_LIFETIME};
use crate::discord::BotData;
use crate::error::Error;
use crate::logging::log_target;
use crate::models::Game;
use crate::repositories::{GuildRepository, PollRepository};
use crate::services::add_game_menu::candidate_chunks;
use crate::services::PollLayout;

/// How long the DM menus stay usable before being deleted.
const MENU_LIFETIME: Duration = Duration::from_secs(300);

/// Answers the "Ajouter" button by DMing the user menus of the games missing from the poll.
///
/// # Errors
///
/// Fails on database or Discord errors.
pub async fn start_add_game_flow(
    ctx: &serenity::Context,
    data: &BotData,
    interaction: &ComponentInteraction,
) -> Result<(), Error> {
    let guild_id = interaction.guild_id.ok_or(Error::NotInGuild)?.get();
    let channel_id = interaction.channel_id.get();
    let Some(poll) = PollRepository::new(&data.db).find(channel_id).await? else {
        return respond_ephemeral(
            ctx,
            interaction,
            messages::POLL_NOT_FOUND,
            INTERACTION_LIFETIME,
        )
        .await;
    };
    let guilds = GuildRepository::new(&data.db);
    guilds.ensure_guild(guild_id, &data.catalog).await?;
    let chunks = candidate_chunks(guilds.games(guild_id).await?, &poll);
    if chunks.is_empty() {
        return respond_ephemeral(
            ctx,
            interaction,
            messages::NO_GAME_TO_ADD,
            INTERACTION_LIFETIME,
        )
        .await;
    }
    respond_ephemeral(
        ctx,
        interaction,
        messages::ADD_GAME_DM_NOTICE,
        INTERACTION_LIFETIME,
    )
    .await?;

    let menus = send_menus(ctx, &interaction.user, &chunks).await?;
    let session = AddGameSession {
        channel_id,
        guild_id,
        poll_message_id: interaction.message.id,
    };
    tokio::spawn(collect_choices(ctx.clone(), data.clone(), session, menus));
    Ok(())
}

async fn send_menus(
    ctx: &serenity::Context,
    user: &serenity::User,
    chunks: &[Vec<Game>],
) -> Result<Vec<Message>, Error> {
    let mut menus = Vec::with_capacity(chunks.len());
    for (index, chunk) in chunks.iter().enumerate() {
        let message = CreateMessage::new()
            .content(messages::add_game_menu_title(index))
            .components(action_rows(&PollLayout::for_add_menu(chunk)));
        menus.push(user.direct_message(ctx, message).await?);
    }
    Ok(menus)
}

/// Handles clicks on the DM menus until they expire, then deletes them.
async fn collect_choices(
    ctx: serenity::Context,
    data: BotData,
    session: AddGameSession,
    menus: Vec<Message>,
) {
    let menu_ids: Vec<MessageId> = menus.iter().map(|menu| menu.id).collect();
    let choices = ComponentInteractionCollector::new(&ctx)
        .filter(move |choice| menu_ids.contains(&choice.message.id))
        .timeout(MENU_LIFETIME)
        .stream();
    let mut choices = std::pin::pin!(choices);
    while let Some(choice) = choices.next().await {
        if let Err(error) = handle_add_game_choice(&ctx, &data, &session, &choice).await {
            tracing::error!(target: log_target::ADD_GAMES, "Add game choice failed: {error}");
        }
    }
    for menu in menus {
        if let Err(error) = menu.delete(&ctx).await {
            tracing::warn!(target: log_target::ADD_GAMES, "Cannot delete add-game menu {}: {error}", menu.id);
        }
    }
}
