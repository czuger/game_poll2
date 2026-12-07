mod common;

use common::{catalog, database, GUILD, NOW};
use gamebot::repositories::{GuildRepository, TemporaryGameOutcome};

#[tokio::test]
async fn new_guild_is_seeded_from_the_catalog() {
    let db = database().await;
    let guilds = GuildRepository::new(&db);
    guilds.ensure_guild(GUILD, &catalog()).await.unwrap();
    guilds.ensure_guild(GUILD, &catalog()).await.unwrap();

    let games = guilds.games(GUILD).await.unwrap();
    assert_eq!(games.len(), catalog().games.len());
    let adg = guilds.game(GUILD, "adg").await.unwrap().unwrap();
    assert_eq!(adg.short_name, "ADG");
}

#[tokio::test]
async fn temporary_game_is_added_once() {
    let db = database().await;
    let guilds = GuildRepository::new(&db);
    guilds.ensure_guild(GUILD, &catalog()).await.unwrap();

    let outcome = guilds
        .add_temporary_game(GUILD, "Test Game", NOW)
        .await
        .unwrap();
    assert_eq!(outcome, TemporaryGameOutcome::Added("test_game".to_owned()));
    let game = guilds.game(GUILD, "test_game").await.unwrap().unwrap();
    assert_eq!(game.long_name, "Test Game");

    let again = guilds
        .add_temporary_game(GUILD, "Test game", NOW)
        .await
        .unwrap();
    assert_eq!(again, TemporaryGameOutcome::AlreadyExists);
}

#[tokio::test]
async fn catalog_games_cannot_be_added_again() {
    let db = database().await;
    let guilds = GuildRepository::new(&db);
    guilds.ensure_guild(GUILD, &catalog()).await.unwrap();

    let outcome = guilds.add_temporary_game(GUILD, "Adg", NOW).await.unwrap();
    assert_eq!(outcome, TemporaryGameOutcome::AlreadyExists);
}
