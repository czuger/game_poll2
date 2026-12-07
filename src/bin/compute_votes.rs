//! Batch job: recomputes the popularity score of the games from the vote events.

use gamebot::batch::compute_votes::compute_votes;
use gamebot::db::Database;
use gamebot::logging::init_logging;
use gamebot::settings::{Config, CONFIG_FILE};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load(CONFIG_FILE)?;
    init_logging(&config)?;
    let db = Database::open(&config.database_path()).await?;
    compute_votes(&db, chrono::Utc::now().timestamp()).await?;
    Ok(())
}
