//! Crate-wide error type.

use std::path::PathBuf;

use poise::serenity_prelude as serenity;

/// Errors raised by the bot, its batch jobs and their storage layer.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// No `.git` or `Cargo.toml` was found in the start directory or its parents.
    #[error("project root not found from {0}")]
    ProjectRootNotFound(PathBuf),

    /// A file or directory could not be read, written or created.
    #[error("I/O error on {path}: {source}")]
    Io {
        /// Path of the file or directory.
        path: PathBuf,
        /// Underlying error.
        #[source]
        source: std::io::Error,
    },

    /// A JSON file could not be parsed or written.
    #[error("invalid JSON in {path}: {source}")]
    Json {
        /// Path of the JSON file.
        path: PathBuf,
        /// Underlying error.
        #[source]
        source: serde_json::Error,
    },

    /// A SQLite query failed.
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    /// Applying the schema migrations failed.
    #[error("migration error: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),

    /// A Discord API call failed.
    #[error("Discord error: {0}")]
    Discord(Box<serenity::Error>),

    /// The logging subscriber could not be installed.
    #[error("logging setup failed: {0}")]
    Logging(#[from] tracing_subscriber::util::TryInitError),

    /// A Discord id does not fit in a SQLite integer.
    #[error("Discord id {0} does not fit in a SQLite integer")]
    IdOutOfRange(u64),

    /// A stored id is not a valid (non-zero, positive) Discord id.
    #[error("stored id {0} is not a valid Discord id")]
    InvalidStoredId(i64),

    /// A guild-only operation was triggered outside of a guild.
    #[error("operation requires a guild")]
    NotInGuild,
}

impl From<serenity::Error> for Error {
    fn from(error: serenity::Error) -> Self {
        Error::Discord(Box::new(error))
    }
}
