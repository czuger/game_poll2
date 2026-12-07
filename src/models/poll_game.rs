/// Game currently shown in a poll.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct PollGame {
    /// Game key in the guild catalog.
    #[sqlx(rename = "game_key")]
    pub key: String,
    /// Button label.
    pub short_name: String,
    /// Full name, used in the poll summary.
    pub long_name: String,
    /// Popularity score from the guild catalog.
    pub votes_score: f64,
    /// Unix time the game was added; `None` for the guild's default games.
    pub added_at: Option<i64>,
}
