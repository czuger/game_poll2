//! Batch job: removes from polls the games nobody voted for during the last 3 months.

use gamebot::batch::clean_polls::clean_polls;
use gamebot::db::Database;
use gamebot::logging::init_logging;
use gamebot::settings::{Config, CONFIG_FILE};

const REPORT_FILE: &str = "clean_logs.log";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load(CONFIG_FILE)?;
    init_logging(&config)?;
    let db = Database::open(&config.database_path()).await?;
    let report = clean_polls(&db, chrono::Utc::now().timestamp()).await?;
    report.append_to(&config.log_directory().join(REPORT_FILE))?;
    Ok(())
}
