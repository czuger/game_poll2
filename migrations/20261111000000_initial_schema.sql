-- Discord snowflakes are stored as INTEGER, timestamps as unix seconds (UTC).

CREATE TABLE guilds (
    guild_id INTEGER PRIMARY KEY
);

-- Game catalog of a guild, seeded from games/games.json.
CREATE TABLE guild_games (
    guild_id INTEGER NOT NULL REFERENCES guilds (guild_id) ON DELETE CASCADE,
    game_key TEXT NOT NULL,
    short_name TEXT NOT NULL,
    long_name TEXT NOT NULL,
    kind TEXT,
    is_default INTEGER NOT NULL DEFAULT 0,
    temporary INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER,
    votes_score REAL NOT NULL DEFAULT 0,
    total_votes INTEGER NOT NULL DEFAULT 0,
    last_votes INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (guild_id, game_key)
);

-- One poll per Discord channel.
CREATE TABLE polls (
    channel_id INTEGER PRIMARY KEY,
    guild_id INTEGER NOT NULL REFERENCES guilds (guild_id) ON DELETE CASCADE,
    schedule_day INTEGER CHECK (schedule_day BETWEEN 0 AND 6),
    last_scheduled_at INTEGER
);

-- Games shown in a poll; added_at is NULL for the guild's default games.
CREATE TABLE poll_games (
    channel_id INTEGER NOT NULL REFERENCES polls (channel_id) ON DELETE CASCADE,
    game_key TEXT NOT NULL,
    added_at INTEGER,
    PRIMARY KEY (channel_id, game_key)
);

-- element_key is either a game key or an "other" button key (away, other, ...).
CREATE TABLE poll_votes (
    channel_id INTEGER NOT NULL REFERENCES polls (channel_id) ON DELETE CASCADE,
    element_key TEXT NOT NULL,
    user_id INTEGER NOT NULL,
    voted_at INTEGER NOT NULL,
    PRIMARY KEY (channel_id, element_key, user_id)
);

-- Append-only log of vote toggles, aggregated by the compute_votes job.
CREATE TABLE vote_events (
    event_id INTEGER PRIMARY KEY AUTOINCREMENT,
    guild_id INTEGER NOT NULL,
    game_key TEXT NOT NULL,
    delta INTEGER NOT NULL CHECK (delta IN (-1, 1)),
    user_id INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE INDEX vote_events_by_game ON vote_events (guild_id, game_key, created_at);

CREATE TABLE admins (
    user_id INTEGER PRIMARY KEY,
    super_admin INTEGER NOT NULL DEFAULT 0
);
