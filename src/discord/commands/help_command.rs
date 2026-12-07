use crate::discord::bot_client::PREFIX;
use crate::discord::commands::command_support::log_command;
use crate::discord::messages;
use crate::discord::temporary_message::{say_temporary, LONG_LIFETIME};
use crate::discord::Context;
use crate::error::Error;

/// `help`: lists the commands with their French descriptions.
#[poise::command(prefix_command, rename = "help")]
pub async fn help(ctx: Context<'_>) -> Result<(), Error> {
    log_command(ctx, "help");
    let lines: Vec<String> = ctx
        .framework()
        .options()
        .commands
        .iter()
        .map(|command| {
            let description = command.description.as_deref().unwrap_or_default();
            format!("`{PREFIX}{}` — {description}", command.name)
        })
        .collect();
    let content = format!("{}\n{}", messages::HELP_HEADER, lines.join("\n"));
    say_temporary(ctx, &content, LONG_LIFETIME).await
}
