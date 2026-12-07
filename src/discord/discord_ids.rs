//! Typed Discord ids from stored `u64` values.

use std::num::NonZeroU64;

use poise::serenity_prelude::{ChannelId, GuildId, UserId};

use crate::error::Error;

fn non_zero(id: u64) -> Result<NonZeroU64, Error> {
    NonZeroU64::new(id).ok_or(Error::InvalidStoredId(0))
}

/// Channel id; fails on 0.
///
/// # Errors
///
/// Returns [`Error::InvalidStoredId`] for 0.
pub fn channel(id: u64) -> Result<ChannelId, Error> {
    non_zero(id).map(ChannelId::from)
}

/// Guild id; fails on 0.
///
/// # Errors
///
/// Returns [`Error::InvalidStoredId`] for 0.
pub fn guild(id: u64) -> Result<GuildId, Error> {
    non_zero(id).map(GuildId::from)
}

/// User id; fails on 0.
///
/// # Errors
///
/// Returns [`Error::InvalidStoredId`] for 0.
pub fn user(id: u64) -> Result<UserId, Error> {
    non_zero(id).map(UserId::from)
}
