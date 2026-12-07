use poise::serenity_prelude::{self as serenity, GuildId};

use crate::discord::discord_ids;
use crate::logging::log_target;

/// Display names of the voters still in the guild (from the cache, else the API).
pub async fn voter_names(
    ctx: &serenity::Context,
    guild_id: GuildId,
    user_ids: &[u64],
) -> Vec<String> {
    let mut names = Vec::with_capacity(user_ids.len());
    for &id in user_ids {
        let member = match discord_ids::user(id) {
            Ok(user_id) => guild_id.member(ctx, user_id).await,
            Err(error) => {
                tracing::warn!(target: log_target::POLLS, "Skipping voter {id}: {error}");
                continue;
            }
        };
        match member {
            Ok(member) => names.push(member.display_name().to_owned()),
            Err(error) => {
                tracing::warn!(target: log_target::POLLS, "Cannot find member {id}: {error}")
            }
        }
    }
    names
}
