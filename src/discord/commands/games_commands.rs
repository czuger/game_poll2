use crate::discord::commands::command_support::{log_command, require_guild};
use crate::discord::messages;
use crate::discord::temporary_message::{say_temporary, LONG_LIFETIME};
use crate::discord::Context;
use crate::error::Error;
use crate::repositories::{GuildRepository, TemporaryGameOutcome};
use crate::services::slug::capitalize_first;

/// Discord limit of a button label.
const MAX_GAME_NAME_CHARS: usize = 80;

/// `ajouter <nom>`: adds a game to the guild catalog.
#[poise::command(prefix_command, rename = "ajouter", guild_only)]
pub async fn add_game(ctx: Context<'_>, #[rest] game_name: Option<String>) -> Result<(), Error> {
    log_command(ctx, "ajouter");
    let game_name = capitalize_first(game_name.as_deref().unwrap_or_default().trim());
    if game_name.is_empty() {
        return say_temporary(ctx, messages::GAME_NAME_MISSING, LONG_LIFETIME).await;
    }
    if game_name.chars().count() > MAX_GAME_NAME_CHARS {
        return say_temporary(ctx, messages::GAME_NAME_TOO_LONG, LONG_LIFETIME).await;
    }

    let guild_id = require_guild(ctx)?;
    let data = ctx.data();
    let guilds = GuildRepository::new(&data.db);
    guilds.ensure_guild(guild_id, &data.catalog).await?;
    let now = chrono::Utc::now().timestamp();
    match guilds.add_temporary_game(guild_id, &game_name, now).await? {
        TemporaryGameOutcome::Added(_) => {
            say_temporary(ctx, messages::GAME_ADDED, LONG_LIFETIME).await?;
            say_temporary(ctx, messages::GAME_ADD_REMINDER, LONG_LIFETIME).await
        }
        TemporaryGameOutcome::AlreadyExists => {
            say_temporary(ctx, messages::GAME_ALREADY_EXISTS, LONG_LIFETIME).await
        }
    }
}
