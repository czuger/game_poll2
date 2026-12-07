use sqlx::{Sqlite, SqlitePool, Transaction};

use crate::db::snowflake::to_db;
use crate::db::Database;
use crate::error::Error;
use crate::models::{Game, GamesCatalog};
use crate::services::slug::slugify;

const GAME_COLUMNS: &str = "game_key, short_name, long_name, votes_score";

/// Result of [`GuildRepository::add_temporary_game`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemporaryGameOutcome {
    /// The game was added under this key.
    Added(String),
    /// A game with the same key already exists.
    AlreadyExists,
}

/// Guilds and their game catalogs.
#[derive(Debug, Clone)]
pub struct GuildRepository {
    pool: SqlitePool,
}

impl GuildRepository {
    /// Creates a repository on `db`.
    pub fn new(db: &Database) -> Self {
        Self {
            pool: db.pool().clone(),
        }
    }

    /// Registers the guild on first sight, seeding its games from `catalog`.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn ensure_guild(&self, guild_id: u64, catalog: &GamesCatalog) -> Result<(), Error> {
        let guild = to_db(guild_id)?;
        let mut tx = self.pool.begin().await?;
        let inserted = sqlx::query("INSERT OR IGNORE INTO guilds (guild_id) VALUES (?)")
            .bind(guild)
            .execute(&mut *tx)
            .await?
            .rows_affected();
        if inserted > 0 {
            seed_games(&mut tx, guild, catalog).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Every game of the guild catalog.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn games(&self, guild_id: u64) -> Result<Vec<Game>, Error> {
        let sql =
            format!("SELECT {GAME_COLUMNS} FROM guild_games WHERE guild_id = ? ORDER BY rowid");
        Ok(sqlx::query_as::<_, Game>(&sql)
            .bind(to_db(guild_id)?)
            .fetch_all(&self.pool)
            .await?)
    }

    /// One game of the guild catalog.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn game(&self, guild_id: u64, game_key: &str) -> Result<Option<Game>, Error> {
        let sql =
            format!("SELECT {GAME_COLUMNS} FROM guild_games WHERE guild_id = ? AND game_key = ?");
        Ok(sqlx::query_as::<_, Game>(&sql)
            .bind(to_db(guild_id)?)
            .bind(game_key)
            .fetch_optional(&self.pool)
            .await?)
    }

    /// Adds a user-defined game to the catalog of an existing guild.
    ///
    /// # Errors
    ///
    /// Fails on database errors, including when the guild is unknown.
    pub async fn add_temporary_game(
        &self,
        guild_id: u64,
        name: &str,
        now: i64,
    ) -> Result<TemporaryGameOutcome, Error> {
        let key = slugify(name);
        let inserted = sqlx::query(
            "INSERT OR IGNORE INTO guild_games \
             (guild_id, game_key, short_name, long_name, temporary, created_at) \
             VALUES (?, ?, ?, ?, 1, ?)",
        )
        .bind(to_db(guild_id)?)
        .bind(&key)
        .bind(name)
        .bind(name)
        .bind(now)
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(if inserted > 0 {
            TemporaryGameOutcome::Added(key)
        } else {
            TemporaryGameOutcome::AlreadyExists
        })
    }
}

async fn seed_games(
    tx: &mut Transaction<'_, Sqlite>,
    guild: i64,
    catalog: &GamesCatalog,
) -> Result<(), Error> {
    for (key, game) in &catalog.games {
        sqlx::query(
            "INSERT INTO guild_games (guild_id, game_key, short_name, long_name, kind, is_default) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(guild)
        .bind(key)
        .bind(&game.short)
        .bind(&game.long)
        .bind(&game.kind)
        .bind(catalog.is_default(key))
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}
