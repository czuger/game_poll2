//! Batch jobs run outside the bot (cron).

pub mod clean_polls;
mod cleanup_report;
pub mod compute_votes;

pub use cleanup_report::{CleanupOperation, CleanupReport};
