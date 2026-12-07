use std::path::{Path, PathBuf};

use serde::Deserialize;
use tracing::level_filters::LevelFilter;

use crate::error::Error;
use crate::settings::find_project_root;

/// Name of the configuration file, at the project root.
pub const CONFIG_FILE: &str = "config.json";

const DEFAULT_DATABASE_FILE: &str = "gamebot.sqlite";
const DEFAULT_LOG_DIRECTORY: &str = "game_poll2_logs";
const DEFAULT_LOGGING_LEVEL: &str = "INFO";
const LOG_ROOT: &str = "/var/log";

/// Bot configuration, read from a JSON file at the project root.
///
/// Unknown sections (such as the legacy `mongo` one) are ignored.
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    /// Discord settings.
    #[serde(default)]
    pub discord: DiscordConfig,
    /// SQLite settings.
    #[serde(default)]
    pub database: DatabaseConfig,
    /// Log files settings.
    #[serde(default)]
    pub logging: LoggingConfig,
    #[serde(skip)]
    project_root: PathBuf,
}

/// Discord section of the configuration.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct DiscordConfig {
    /// Bot token.
    #[serde(default)]
    pub token: String,
}

/// Database section of the configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    /// SQLite file, absolute or relative to the project root.
    #[serde(default = "default_database_path")]
    pub path: String,
}

/// Logging section of the configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct LoggingConfig {
    /// Directory name under `/var/log`.
    #[serde(default = "default_log_directory")]
    pub log_directory: String,
    /// Python-style level name (`DEBUG`, `INFO`, `WARNING`, ...).
    #[serde(default = "default_logging_level")]
    pub logging_level: String,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            path: default_database_path(),
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            log_directory: default_log_directory(),
            logging_level: default_logging_level(),
        }
    }
}

fn default_database_path() -> String {
    DEFAULT_DATABASE_FILE.to_owned()
}

fn default_log_directory() -> String {
    DEFAULT_LOG_DIRECTORY.to_owned()
}

fn default_logging_level() -> String {
    DEFAULT_LOGGING_LEVEL.to_owned()
}

impl Config {
    /// Loads `file_name` from the project root found above the current directory.
    ///
    /// # Errors
    ///
    /// Fails when the project root, the file or its JSON content is invalid.
    pub fn load(file_name: &str) -> Result<Config, Error> {
        let current = std::env::current_dir().map_err(|source| Error::Io {
            path: PathBuf::from("."),
            source,
        })?;
        Self::load_from(&find_project_root(&current)?, file_name)
    }

    /// Loads `file_name` located in `project_root`.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be read or is not valid JSON.
    pub fn load_from(project_root: &Path, file_name: &str) -> Result<Config, Error> {
        let path = project_root.join(file_name);
        let content = std::fs::read_to_string(&path).map_err(|source| Error::Io {
            path: path.clone(),
            source,
        })?;
        let mut config: Config =
            serde_json::from_str(&content).map_err(|source| Error::Json { path, source })?;
        config.project_root = project_root.to_path_buf();
        Ok(config)
    }

    /// Directory containing the configuration file.
    pub fn project_root(&self) -> &Path {
        &self.project_root
    }

    /// SQLite database file.
    pub fn database_path(&self) -> PathBuf {
        self.project_root.join(&self.database.path)
    }

    /// Directory receiving the log files.
    pub fn log_directory(&self) -> PathBuf {
        Path::new(LOG_ROOT).join(&self.logging.log_directory)
    }

    /// Level of the general log file; unknown names fall back to `INFO`.
    pub fn level_filter(&self) -> LevelFilter {
        match self.logging.logging_level.to_uppercase().as_str() {
            "CRITICAL" | "FATAL" | "ERROR" => LevelFilter::ERROR,
            "WARNING" | "WARN" => LevelFilter::WARN,
            "DEBUG" => LevelFilter::DEBUG,
            "NOTSET" => LevelFilter::TRACE,
            _ => LevelFilter::INFO,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_sections_use_defaults() {
        let config: Config = serde_json::from_str(r#"{"mongo": {"server": "x"}}"#).unwrap();
        assert_eq!(config.database.path, "gamebot.sqlite");
        assert_eq!(config.logging.log_directory, "game_poll2_logs");
        assert_eq!(config.level_filter(), LevelFilter::INFO);
    }

    #[test]
    fn python_level_names_are_mapped() {
        let config: Config =
            serde_json::from_str(r#"{"logging": {"logging_level": "warning"}}"#).unwrap();
        assert_eq!(config.level_filter(), LevelFilter::WARN);
    }
}
