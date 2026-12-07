use std::sync::Arc;

use crate::db::Database;
use crate::error::Error;
use crate::models::GamesCatalog;
use crate::services::ChannelActivityTracker;

/// Poise command context of this bot.
pub type Context<'a> = poise::Context<'a, BotData, Error>;

/// State shared by commands, event handlers and background jobs.
#[derive(Debug, Clone)]
pub struct BotData {
    /// SQLite database.
    pub db: Database,
    /// Catalog new guilds are seeded from.
    pub catalog: Arc<GamesCatalog>,
    /// Line counters driving the automatic poll reposting.
    pub activity: Arc<ChannelActivityTracker>,
}

impl BotData {
    /// Bundles the shared state.
    pub fn new(db: Database, catalog: GamesCatalog) -> Self {
        Self {
            db,
            catalog: Arc::new(catalog),
            activity: Arc::new(ChannelActivityTracker::new()),
        }
    }
}
