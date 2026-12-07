use std::collections::HashMap;

use crate::db::snowflake::{from_db, to_db};
use crate::db::Database;
use crate::error::Error;
use crate::models::{GamesCatalog, Poll, PollGame};
use crate::repositories::GuildRepository;
use crate::services::game_trimmer::{plan_evictions, MAX_POLL_GAMES};

/// Result of [`PollRepository::add_game`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddGameOutcome {
    /// The game was added, after evicting these games.
    Added {
        /// Keys of the games removed to make room.
        evicted: Vec<String>,
    },
    /// The game already is in the poll.
    AlreadyPresent,
    /// The poll is full and no game is old enough to be evicted.
    PollFull,
    /// The game is not in the guild catalog.
    UnknownGame,
    /// The channel has no poll.
    PollNotFound,
}

/// Polls, their games and their votes.
#[derive(Debug, Clone)]
pub struct PollRepository {
    db: Database,
}

impl PollRepository {
    /// Creates a repository on `db`.
    pub fn new(db: &Database) -> Self {
        Self { db: db.clone() }
    }

    /// Loads the poll of a channel.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn find(&self, channel_id: u64) -> Result<Option<Poll>, Error> {
        let channel = to_db(channel_id)?;
        let guild: Option<i64> =
            sqlx::query_scalar("SELECT guild_id FROM polls WHERE channel_id = ?")
                .bind(channel)
                .fetch_optional(self.db.pool())
                .await?;
        let Some(guild) = guild else {
            return Ok(None);
        };
        Ok(Some(Poll {
            channel_id,
            guild_id: from_db(guild)?,
            games: self.load_games(channel).await?,
            votes: self.load_votes(channel).await?,
        }))
    }

    /// Loads the poll of a channel, creating it with the guild's default games if needed.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn find_or_create(
        &self,
        channel_id: u64,
        guild_id: u64,
        catalog: &GamesCatalog,
    ) -> Result<Poll, Error> {
        if let Some(poll) = self.find(channel_id).await? {
            return Ok(poll);
        }
        GuildRepository::new(&self.db)
            .ensure_guild(guild_id, catalog)
            .await?;
        self.create(channel_id, guild_id).await?;
        self.find(channel_id)
            .await?
            .ok_or(Error::Database(sqlx::Error::RowNotFound))
    }

    /// Deletes the poll of a channel with its games and votes; returns whether it existed.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn delete(&self, channel_id: u64) -> Result<bool, Error> {
        let deleted = sqlx::query("DELETE FROM polls WHERE channel_id = ?")
            .bind(to_db(channel_id)?)
            .execute(self.db.pool())
            .await?
            .rows_affected();
        Ok(deleted > 0)
    }

    /// Adds a catalog game to the poll, evicting the least popular games when it is full.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn add_game(
        &self,
        channel_id: u64,
        game_key: &str,
        now: i64,
    ) -> Result<AddGameOutcome, Error> {
        let Some(poll) = self.find(channel_id).await? else {
            return Ok(AddGameOutcome::PollNotFound);
        };
        if poll.has_game(game_key) {
            return Ok(AddGameOutcome::AlreadyPresent);
        }
        if !self.catalog_has_game(&poll, game_key).await? {
            return Ok(AddGameOutcome::UnknownGame);
        }
        let evicted = plan_evictions(&poll.games, now);
        if poll.games.len() - evicted.len() >= MAX_POLL_GAMES {
            return Ok(AddGameOutcome::PollFull);
        }
        self.replace_games(channel_id, &evicted, game_key, now)
            .await?;
        Ok(AddGameOutcome::Added { evicted })
    }

    async fn create(&self, channel_id: u64, guild_id: u64) -> Result<(), Error> {
        let channel = to_db(channel_id)?;
        let mut tx = self.db.pool().begin().await?;
        sqlx::query("INSERT INTO polls (channel_id, guild_id) VALUES (?, ?)")
            .bind(channel)
            .bind(to_db(guild_id)?)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT INTO poll_games (channel_id, game_key, added_at) \
             SELECT ?, game_key, NULL FROM guild_games WHERE guild_id = ? AND is_default = 1 \
             ORDER BY short_name COLLATE NOCASE",
        )
        .bind(channel)
        .bind(to_db(guild_id)?)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    async fn load_games(&self, channel: i64) -> Result<Vec<PollGame>, Error> {
        Ok(sqlx::query_as::<_, PollGame>(
            "SELECT pg.game_key, gg.short_name, gg.long_name, gg.votes_score, pg.added_at \
             FROM poll_games pg \
             JOIN polls p ON p.channel_id = pg.channel_id \
             JOIN guild_games gg ON gg.guild_id = p.guild_id AND gg.game_key = pg.game_key \
             WHERE pg.channel_id = ? ORDER BY pg.rowid",
        )
        .bind(channel)
        .fetch_all(self.db.pool())
        .await?)
    }

    async fn load_votes(&self, channel: i64) -> Result<HashMap<String, Vec<u64>>, Error> {
        let rows: Vec<(String, i64)> = sqlx::query_as(
            "SELECT element_key, user_id FROM poll_votes WHERE channel_id = ? ORDER BY voted_at, rowid",
        )
        .bind(channel)
        .fetch_all(self.db.pool())
        .await?;
        let mut votes: HashMap<String, Vec<u64>> = HashMap::new();
        for (element_key, user_id) in rows {
            votes
                .entry(element_key)
                .or_default()
                .push(from_db(user_id)?);
        }
        Ok(votes)
    }

    async fn catalog_has_game(&self, poll: &Poll, game_key: &str) -> Result<bool, Error> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM guild_games WHERE guild_id = ? AND game_key = ?)",
        )
        .bind(to_db(poll.guild_id)?)
        .bind(game_key)
        .fetch_one(self.db.pool())
        .await?)
    }

    /// Removes `evicted` games (and their votes) and adds `game_key`, atomically.
    async fn replace_games(
        &self,
        channel_id: u64,
        evicted: &[String],
        game_key: &str,
        now: i64,
    ) -> Result<(), Error> {
        let channel = to_db(channel_id)?;
        let mut tx = self.db.pool().begin().await?;
        for key in evicted {
            sqlx::query("DELETE FROM poll_games WHERE channel_id = ? AND game_key = ?")
                .bind(channel)
                .bind(key)
                .execute(&mut *tx)
                .await?;
            sqlx::query("DELETE FROM poll_votes WHERE channel_id = ? AND element_key = ?")
                .bind(channel)
                .bind(key)
                .execute(&mut *tx)
                .await?;
        }
        sqlx::query("INSERT INTO poll_games (channel_id, game_key, added_at) VALUES (?, ?, ?)")
            .bind(channel)
            .bind(game_key)
            .bind(now)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }
}
