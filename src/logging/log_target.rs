//! `tracing` targets, one per log file area.

/// Commands issued by users.
pub const COMMANDS: &str = "commands";
/// Admin rights management.
pub const ADMINS: &str = "admins";
/// Poll display and lifecycle.
pub const POLLS: &str = "polls";
/// Add-game flow.
pub const ADD_GAMES: &str = "add_games";
/// Automatic poll reposting in busy channels.
pub const AUTO_REFRESH: &str = "auto_refresh_poll";
/// Weekly scheduled poll resets.
pub const SCHEDULE_POLL: &str = "schedule_poll";
/// Vote toggles.
pub const VOTERS_ENGINE: &str = "voters_engine_log";
/// The `compute_votes` batch job.
pub const COMPUTE_VOTES: &str = "compute_votes";
/// The `clean_polls` batch job.
pub const CLEAN_POLLS: &str = "clean_polls";
