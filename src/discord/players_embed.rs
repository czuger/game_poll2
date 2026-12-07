use poise::serenity_prelude::{self as serenity, Colour, CreateEmbed};

use crate::discord::discord_ids;
use crate::discord::voter_names::voter_names;
use crate::error::Error;
use crate::models::Poll;
use crate::services::poll_summary::{format_line, summary_lines, EMBED_TITLE};

// Zero-width space: embed fields require a name, the poll only shows values.
const EMPTY_FIELD_NAME: &str = "\u{200b}";

/// Embed listing, for each voted element, the names of its voters.
///
/// # Errors
///
/// Fails when the stored guild id is invalid.
pub async fn players_embed(ctx: &serenity::Context, poll: &Poll) -> Result<CreateEmbed, Error> {
    let guild_id = discord_ids::guild(poll.guild_id)?;
    let mut embed = CreateEmbed::new().title(EMBED_TITLE).colour(Colour::BLUE);
    for line in summary_lines(poll) {
        let names = voter_names(ctx, guild_id, &line.voter_ids).await;
        embed = embed.field(EMPTY_FIELD_NAME, format_line(&line.label, &names), false);
    }
    Ok(embed)
}
