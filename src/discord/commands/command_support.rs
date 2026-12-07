use crate::discord::messages;
use crate::discord::temporary_message::{say_temporary, SHORT_LIFETIME};
use crate::discord::Context;
use crate::error::Error;
use crate::logging::{log_command_call, log_target};
use crate::repositories::AdminRepository;

/// Records the command in the commands log.
pub fn log_command(ctx: Context<'_>, command: &str) {
    let author = ctx.author();
    log_command_call(
        &author.name,
        author.id.get(),
        ctx.channel_id().get(),
        command,
    );
}

/// Guild the command was issued in.
///
/// # Errors
///
/// Returns [`Error::NotInGuild`] in a private conversation.
pub fn require_guild(ctx: Context<'_>) -> Result<u64, Error> {
    ctx.guild_id()
        .map(|guild| guild.get())
        .ok_or(Error::NotInGuild)
}

/// Whether the author is an admin; tells them otherwise.
///
/// # Errors
///
/// Fails on database or Discord errors.
pub async fn ensure_admin(ctx: Context<'_>) -> Result<bool, Error> {
    let user_id = ctx.author().id.get();
    let granted = AdminRepository::new(&ctx.data().db)
        .is_admin(user_id)
        .await?;
    deny_unless(ctx, granted).await
}

/// Whether the author is a super admin; tells them otherwise.
///
/// # Errors
///
/// Fails on database or Discord errors.
pub async fn ensure_super_admin(ctx: Context<'_>) -> Result<bool, Error> {
    let user_id = ctx.author().id.get();
    let granted = AdminRepository::new(&ctx.data().db)
        .is_super_admin(user_id)
        .await?;
    deny_unless(ctx, granted).await
}

async fn deny_unless(ctx: Context<'_>, granted: bool) -> Result<bool, Error> {
    if !granted {
        let author = ctx.author();
        tracing::warn!(target: log_target::ADMINS, "Access denied for: {} ({})", author.id, author.name);
        say_temporary(ctx, messages::ACCESS_DENIED, SHORT_LIFETIME).await?;
    }
    Ok(granted)
}
