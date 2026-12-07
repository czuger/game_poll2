//! Gamebot Discord bot entry point.

use gamebot::db::Database;
use gamebot::discord::{bot_client, BotData};
use gamebot::logging::init_logging;
use gamebot::models::GamesCatalog;
use gamebot::settings::{Config, CONFIG_FILE};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load(CONFIG_FILE)?;
    init_logging(&config)?;
    let db = Database::open(&config.database_path()).await?;
    let catalog = GamesCatalog::load(config.project_root())?;
    bot_client::run(&config.discord.token, BotData::new(db, catalog)).await?;
    Ok(())
}
