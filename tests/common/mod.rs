#![allow(dead_code)]

use std::path::Path;

use gamebot::db::Database;
use gamebot::models::{GamesCatalog, Poll};
use gamebot::repositories::PollRepository;

pub const GUILD: u64 = 123_456;
pub const CHANNEL: u64 = 654_321;
pub const USER: u64 = 252_627;
pub const NOW: i64 = 1_800_000_000;
pub const DAY: i64 = 24 * 60 * 60;

pub async fn database() -> Database {
    Database::open_in_memory().await.unwrap()
}

pub fn catalog() -> GamesCatalog {
    GamesCatalog::load(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap()
}

pub async fn create_poll(db: &Database) -> Poll {
    PollRepository::new(db)
        .find_or_create(CHANNEL, GUILD, &catalog())
        .await
        .unwrap()
}

pub async fn set_score(db: &Database, game_key: &str, score: f64) {
    sqlx::query("UPDATE guild_games SET votes_score = ? WHERE game_key = ?")
        .bind(score)
        .bind(game_key)
        .execute(db.pool())
        .await
        .unwrap();
}

pub fn sorted_keys(poll: &Poll) -> Vec<String> {
    let mut keys: Vec<String> = poll.games.iter().map(|game| game.key.clone()).collect();
    keys.sort();
    keys
}
