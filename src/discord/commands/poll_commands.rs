use crate::discord::commands::command_support::{
    ensure_admin, ensure_super_admin, log_command, require_guild,
};
use crate::discord::messages;
use crate::discord::poll_poster::post_poll;
use crate::discord::temporary_message::{say_temporary, LONG_LIFETIME, SCHEDULE_LIFETIME};
use crate::discord::Context;
use crate::error::Error;
use crate::repositories::{PollRepository, ScheduleOutcome, ScheduleRepository, VoteRepository};
use crate::services::schedule_calendar::french_day_name;

/// `sondage`: shows the channel poll, creating it on first use.
#[poise::command(prefix_command, rename = "sondage", guild_only)]
pub async fn show_poll(ctx: Context<'_>) -> Result<(), Error> {
    log_command(ctx, "sondage");
    let guild_id = require_guild(ctx)?;
    let data = ctx.data();
    let poll = PollRepository::new(&data.db)
        .find_or_create(ctx.channel_id().get(), guild_id, &data.catalog)
        .await?;
    post_poll(ctx.serenity_context(), &poll).await?;
    Ok(())
}

/// `reinit`: deletes and recreates the channel poll (super admin).
#[poise::command(prefix_command, rename = "reinit", guild_only)]
pub async fn reset_poll(ctx: Context<'_>) -> Result<(), Error> {
    log_command(ctx, "reinit");
    if !ensure_super_admin(ctx).await? {
        return Ok(());
    }
    let guild_id = require_guild(ctx)?;
    let data = ctx.data();
    let polls = PollRepository::new(&data.db);
    let channel_id = ctx.channel_id().get();
    if !polls.delete(channel_id).await? {
        return say_temporary(ctx, messages::POLL_NOT_FOUND, LONG_LIFETIME).await;
    }
    let poll = polls
        .find_or_create(channel_id, guild_id, &data.catalog)
        .await?;
    post_poll(ctx.serenity_context(), &poll).await?;
    Ok(())
}

/// `supp_votes`: removes every vote of the channel poll (admin).
#[poise::command(prefix_command, rename = "supp_votes", guild_only)]
pub async fn reset_votes(ctx: Context<'_>) -> Result<(), Error> {
    log_command(ctx, "supp_votes");
    if !ensure_admin(ctx).await? {
        return Ok(());
    }
    let data = ctx.data();
    let channel_id = ctx.channel_id().get();
    VoteRepository::new(&data.db)
        .reset_votes(channel_id)
        .await?;
    let Some(poll) = PollRepository::new(&data.db).find(channel_id).await? else {
        return say_temporary(ctx, messages::POLL_NOT_FOUND, LONG_LIFETIME).await;
    };
    post_poll(ctx.serenity_context(), &poll).await?;
    Ok(())
}

/// `planif_jeux <day>`: sets the weekday (0 = Monday) the poll is played on (admin).
#[poise::command(prefix_command, rename = "planif_jeux", guild_only)]
pub async fn schedule_poll(ctx: Context<'_>, day: i64) -> Result<(), Error> {
    log_command(ctx, "planif_jeux");
    if !ensure_admin(ctx).await? {
        return Ok(());
    }
    let Some((day, day_name)) = u8::try_from(day)
        .ok()
        .and_then(|day| french_day_name(day).map(|name| (day, name)))
    else {
        return say_temporary(ctx, messages::SCHEDULE_INVALID_DAY, SCHEDULE_LIFETIME).await;
    };
    let outcome = ScheduleRepository::new(&ctx.data().db)
        .set_schedule(ctx.channel_id().get(), day)
        .await?;
    let reply = match outcome {
        ScheduleOutcome::Scheduled => messages::schedule_set(day_name),
        ScheduleOutcome::Unchanged => messages::SCHEDULE_UNCHANGED.to_owned(),
        ScheduleOutcome::PollNotFound => messages::SCHEDULE_NO_POLL.to_owned(),
    };
    say_temporary(ctx, &reply, SCHEDULE_LIFETIME).await
}
