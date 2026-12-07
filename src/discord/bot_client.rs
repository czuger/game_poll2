//! Discord client setup.

use poise::serenity_prelude::{self as serenity, GatewayIntents};
use poise::{Framework, FrameworkOptions, PrefixFrameworkOptions};

use crate::discord::commands::all_commands;
use crate::discord::error_handler::handle_framework_error;
use crate::discord::event_handler::handle_event;
use crate::discord::jobs::{spawn_refresh_job, spawn_schedule_job};
use crate::discord::BotData;
use crate::error::Error;

/// Prefix of every command.
pub const PREFIX: &str = "g2!";

/// Connects to Discord and runs the bot until the connection ends.
///
/// # Errors
///
/// Fails when the client cannot be built or the gateway connection fails.
pub async fn run(token: &str, data: BotData) -> Result<(), Error> {
    let options = FrameworkOptions {
        commands: all_commands(),
        prefix_options: PrefixFrameworkOptions {
            prefix: Some(PREFIX.to_owned()),
            ..Default::default()
        },
        event_handler: |ctx, event, _framework, data| Box::pin(handle_event(ctx, event, data)),
        on_error: |error| Box::pin(handle_framework_error(error)),
        ..Default::default()
    };
    let framework = Framework::builder()
        .options(options)
        .setup(move |ctx, ready, _framework| {
            Box::pin(async move {
                tracing::info!("Logged in as {} (ID: {})", ready.user.name, ready.user.id);
                spawn_schedule_job(ctx.clone(), data.clone());
                spawn_refresh_job(ctx.clone(), data.clone());
                Ok(data)
            })
        })
        .build();

    let mut client = serenity::ClientBuilder::new(token, intents())
        .framework(framework)
        .await?;
    client.start().await?;
    Ok(())
}

fn intents() -> GatewayIntents {
    GatewayIntents::non_privileged()
        | GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::MESSAGE_CONTENT
}
