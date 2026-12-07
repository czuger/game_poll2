use poise::FrameworkError;

use crate::discord::messages;
use crate::discord::temporary_message::{say_temporary, LONG_LIFETIME};
use crate::discord::{BotData, Context};
use crate::error::Error;
use crate::logging::log_target;

/// Logs framework errors and tells the user, in French, when a command fails.
pub async fn handle_framework_error(error: FrameworkError<'_, BotData, Error>) {
    match error {
        FrameworkError::Command { error, ctx, .. } => {
            tracing::error!(target: log_target::COMMANDS, "Command {} failed: {error}", ctx.command().name);
            notify(ctx, messages::GENERIC_ERROR).await;
        }
        FrameworkError::ArgumentParse { error, ctx, .. } => {
            tracing::info!(target: log_target::COMMANDS, "Command {}: invalid argument: {error}", ctx.command().name);
            notify(ctx, messages::INVALID_ARGUMENT).await;
        }
        FrameworkError::GuildOnly { ctx, .. } => notify(ctx, messages::GUILD_ONLY).await,
        FrameworkError::EventHandler { error, event, .. } => {
            tracing::error!("Event {} failed: {error}", event.snake_case_name());
        }
        other => tracing::warn!("Framework error: {other}"),
    }
}

async fn notify(ctx: Context<'_>, content: &str) {
    if let Err(error) = say_temporary(ctx, content, LONG_LIFETIME).await {
        tracing::error!("Cannot send error message: {error}");
    }
}
