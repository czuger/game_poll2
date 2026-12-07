/// Game of a guild catalog.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct Game {
    /// Stable key (slug of the name).
    #[sqlx(rename = "game_key")]
    pub key: String,
    /// Button label.
    pub short_name: String,
    /// Full name, used in messages and the poll summary.
    pub long_name: String,
    /// Popularity score maintained by the `compute_votes` job.
    pub votes_score: f64,
}
