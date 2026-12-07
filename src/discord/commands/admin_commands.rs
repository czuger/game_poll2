use crate::discord::commands::command_support::{ensure_super_admin, log_command};
use crate::discord::messages;
use crate::discord::temporary_message::{say_temporary, SHORT_LIFETIME};
use crate::discord::Context;
use crate::error::Error;
use crate::logging::log_target;
use crate::repositories::{AdminOutcome, AdminRepository};

/// `grant <user_id>`: makes a user admin (super admin).
#[poise::command(prefix_command, rename = "grant")]
pub async fn grant(ctx: Context<'_>, user_id: u64) -> Result<(), Error> {
    log_command(ctx, "grant");
    if !ensure_super_admin(ctx).await? {
        return Ok(());
    }
    let outcome = AdminRepository::new(&ctx.data().db).grant(user_id).await?;
    reply(
        ctx,
        "grant",
        user_id,
        outcome,
        messages::ADMIN_DONE,
        messages::ADMIN_NOT_FOUND,
    )
    .await
}

/// `upgrade <user_id>`: makes an admin super admin (super admin).
#[poise::command(prefix_command, rename = "upgrade")]
pub async fn upgrade(ctx: Context<'_>, user_id: u64) -> Result<(), Error> {
    log_command(ctx, "upgrade");
    if !ensure_super_admin(ctx).await? {
        return Ok(());
    }
    let outcome = AdminRepository::new(&ctx.data().db)
        .upgrade(user_id)
        .await?;
    reply(
        ctx,
        "upgrade",
        user_id,
        outcome,
        messages::ADMIN_DONE,
        messages::ADMIN_NOT_FOUND_FOR_UPGRADE,
    )
    .await
}

/// `downgrade <user_id>`: makes a super admin a regular admin (super admin).
#[poise::command(prefix_command, rename = "downgrade")]
pub async fn downgrade(ctx: Context<'_>, user_id: u64) -> Result<(), Error> {
    log_command(ctx, "downgrade");
    if !ensure_super_admin(ctx).await? {
        return Ok(());
    }
    let outcome = AdminRepository::new(&ctx.data().db)
        .downgrade(user_id)
        .await?;
    reply(
        ctx,
        "downgrade",
        user_id,
        outcome,
        messages::ADMIN_DONE,
        messages::ADMIN_NOT_FOUND,
    )
    .await
}

/// `revoke <user_id>`: removes admin rights (super admin).
#[poise::command(prefix_command, rename = "revoke")]
pub async fn revoke(ctx: Context<'_>, user_id: u64) -> Result<(), Error> {
    log_command(ctx, "revoke");
    if !ensure_super_admin(ctx).await? {
        return Ok(());
    }
    let outcome = AdminRepository::new(&ctx.data().db).revoke(user_id).await?;
    reply(
        ctx,
        "revoke",
        user_id,
        outcome,
        messages::ADMIN_DONE,
        messages::ADMIN_NOT_FOUND,
    )
    .await
}

/// `super_admin`: makes the author super admin when none exists yet.
#[poise::command(prefix_command, rename = "super_admin")]
pub async fn super_admin(ctx: Context<'_>) -> Result<(), Error> {
    log_command(ctx, "super_admin");
    let user_id = ctx.author().id.get();
    let outcome = AdminRepository::new(&ctx.data().db)
        .claim_super_admin(user_id)
        .await?;
    reply(
        ctx,
        "super_admin",
        user_id,
        outcome,
        messages::SUPER_ADMIN_CREATED,
        messages::ADMIN_NOT_FOUND,
    )
    .await
}

async fn reply(
    ctx: Context<'_>,
    command: &str,
    user_id: u64,
    outcome: AdminOutcome,
    done_message: &str,
    not_admin_message: &str,
) -> Result<(), Error> {
    tracing::info!(target: log_target::ADMINS, "{command} by {} for {user_id}: {outcome:?}", ctx.author().id);
    let content = match outcome {
        AdminOutcome::Done => done_message,
        AdminOutcome::AlreadyListed => messages::ADMIN_ALREADY_LISTED,
        AdminOutcome::NotAdmin => not_admin_message,
        AdminOutcome::SuperAdminExists => messages::SUPER_ADMIN_EXISTS,
    };
    say_temporary(ctx, content, SHORT_LIFETIME).await
}
