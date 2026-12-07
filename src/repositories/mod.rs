//! SQL access, one repository per aggregate.

mod admin_repository;
mod cleanup_repository;
mod guild_repository;
mod poll_repository;
mod schedule_repository;
mod vote_repository;
mod vote_statistics_repository;

pub use admin_repository::{AdminOutcome, AdminRepository};
pub use cleanup_repository::{CleanupRepository, PollGameActivity};
pub use guild_repository::{GuildRepository, TemporaryGameOutcome};
pub use poll_repository::{AddGameOutcome, PollRepository};
pub use schedule_repository::{ScheduleOutcome, ScheduleRepository};
pub use vote_repository::{ToggleOutcome, VoteRepository};
pub use vote_statistics_repository::{GameVoteTotals, VoteStatisticsRepository};
