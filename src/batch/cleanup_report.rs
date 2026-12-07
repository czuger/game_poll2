use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::error::Error;
use crate::services::poll_cleanup::{CleanupAction, CleanupDecision};

/// JSON report of a `clean_polls` run.
#[derive(Debug, Clone, Serialize)]
pub struct CleanupReport {
    /// Run date (RFC 3339).
    pub timestamp: String,
    /// Games not voted since this date (RFC 3339) were candidates for removal.
    pub cutoff_date: String,
    /// One entry per game of every poll.
    pub operations: Vec<CleanupOperation>,
}

/// Report entry for one game of one poll.
#[derive(Debug, Clone, Serialize)]
pub struct CleanupOperation {
    /// `kept` or `removed`.
    pub action: &'static str,
    /// Why a game was kept: `recent_vote` or `minimum_5_games`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
    /// Channel of the poll.
    pub poll_id: String,
    /// Game key.
    pub game_key: String,
    /// Full name of the game, or its key when it left the catalog.
    pub game_name: String,
    /// Last vote (RFC 3339), if any.
    pub last_vote: Option<String>,
}

impl CleanupReport {
    /// Creates an empty report.
    pub fn new(now: i64, cutoff: i64) -> Self {
        Self {
            timestamp: format_timestamp(now),
            cutoff_date: format_timestamp(cutoff),
            operations: Vec::new(),
        }
    }

    /// Adds the decision taken for one game.
    pub fn record(&mut self, channel_id: u64, game_name: &str, decision: &CleanupDecision) {
        let (action, reason) = match decision.action {
            CleanupAction::KeptRecent => ("kept", Some("recent_vote")),
            CleanupAction::KeptMinimum => ("kept", Some("minimum_5_games")),
            CleanupAction::Removed => ("removed", None),
        };
        self.operations.push(CleanupOperation {
            action,
            reason,
            poll_id: channel_id.to_string(),
            game_key: decision.game_key.clone(),
            game_name: game_name.to_owned(),
            last_vote: decision.last_vote.map(format_timestamp),
        });
    }

    /// Appends the report, pretty-printed, to `path`.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be written.
    pub fn append_to(&self, path: &Path) -> Result<(), Error> {
        let json = serde_json::to_string_pretty(self).map_err(|source| Error::Json {
            path: path.to_path_buf(),
            source,
        })?;
        let io_error = |source| Error::Io {
            path: path.to_path_buf(),
            source,
        };
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(io_error)?;
        writeln!(file, "{json}").map_err(io_error)
    }
}

fn format_timestamp(unix: i64) -> String {
    DateTime::<Utc>::from_timestamp(unix, 0)
        .map_or_else(|| unix.to_string(), |date| date.to_rfc3339())
}
