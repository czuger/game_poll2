//! Configuration file and project layout.

mod config;
mod project_root;

pub use config::{Config, DatabaseConfig, DiscordConfig, LoggingConfig, CONFIG_FILE};
pub use project_root::find_project_root;
