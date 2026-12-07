mod common;

use std::collections::HashSet;

use common::{
    catalog, create_poll, database, set_score, sorted_keys, CHANNEL, DAY, GUILD, NOW, USER,
};
use gamebot::repositories::{AddGameOutcome, GuildRepository, PollRepository, VoteRepository};
use gamebot::services::PollLayout;

#[tokio::test]
async fn new_poll_gets_the_default_games() {
    let db = database().await;
    let poll = create_poll(&db).await;

    assert_eq!(poll.channel_id, CHANNEL);
    assert_eq!(poll.guild_id, GUILD);
    assert_eq!(
        sorted_keys(&poll),
        ["adg", "bolt_action", "frostgrave", "malifaux", "saga"]
    );
    assert!(poll.games.iter().all(|game| game.added_at.is_none()));

    let found = PollRepository::new(&db).find(CHANNEL).await.unwrap();
    assert_eq!(found, Some(poll));
}

#[tokio::test]
async fn poll_buttons_match_the_python_bot() {
    let db = database().await;
    let poll = create_poll(&db).await;

    let layout = PollLayout::for_poll(&poll);
    let labels: HashSet<&str> = layout.labels().into_iter().collect();
    let expected: HashSet<&str> = [
        "Bolt action",
        "Frostgrave",
        "Malifaux",
        "Saga",
        "ADG",
        "Clés",
        "Autre",
        "Absent",
        "Ajouter",
    ]
    .into_iter()
    .collect();
    assert_eq!(labels, expected);
}

#[tokio::test]
async fn unknown_channel_has_no_poll() {
    let db = database().await;
    assert_eq!(PollRepository::new(&db).find(CHANNEL).await.unwrap(), None);
}

#[tokio::test]
async fn delete_removes_poll_and_votes() {
    let db = database().await;
    let poll = create_poll(&db).await;
    VoteRepository::new(&db)
        .toggle_vote(&poll, USER, "adg", NOW)
        .await
        .unwrap();

    let polls = PollRepository::new(&db);
    assert!(polls.delete(CHANNEL).await.unwrap());
    assert!(!polls.delete(CHANNEL).await.unwrap());

    let recreated = create_poll(&db).await;
    assert!(recreated.votes.is_empty());
}

#[tokio::test]
async fn add_game_reports_each_outcome() {
    let db = database().await;
    let polls = PollRepository::new(&db);
    assert_eq!(
        polls.add_game(CHANNEL, "dune", NOW).await.unwrap(),
        AddGameOutcome::PollNotFound
    );

    create_poll(&db).await;
    let added = polls.add_game(CHANNEL, "dune", NOW).await.unwrap();
    assert_eq!(added, AddGameOutcome::Added { evicted: vec![] });
    assert_eq!(
        polls.add_game(CHANNEL, "dune", NOW).await.unwrap(),
        AddGameOutcome::AlreadyPresent
    );
    assert_eq!(
        polls.add_game(CHANNEL, "nope", NOW).await.unwrap(),
        AddGameOutcome::UnknownGame
    );

    let poll = polls.find(CHANNEL).await.unwrap().unwrap();
    let dune = poll.games.iter().find(|game| game.key == "dune").unwrap();
    assert_eq!(dune.added_at, Some(NOW));
    assert_eq!(dune.long_name, "Dune");
}

/// Fills the poll up to 20 games, added two days before `NOW`.
async fn fill_poll(db: &gamebot::db::Database) -> Vec<String> {
    let poll = create_poll(db).await;
    let candidates: Vec<String> = GuildRepository::new(db)
        .games(GUILD)
        .await
        .unwrap()
        .into_iter()
        .map(|game| game.key)
        .filter(|key| !poll.has_game(key))
        .take(20 - poll.games.len())
        .collect();
    let polls = PollRepository::new(db);
    for key in &candidates {
        polls.add_game(CHANNEL, key, NOW - 2 * DAY).await.unwrap();
    }
    candidates
}

/// A catalog game that is not in the poll.
async fn outsider(db: &gamebot::db::Database) -> String {
    let poll = PollRepository::new(db)
        .find(CHANNEL)
        .await
        .unwrap()
        .unwrap();
    catalog()
        .games
        .keys()
        .find(|key| !poll.has_game(key))
        .unwrap()
        .clone()
}

#[tokio::test]
async fn full_poll_evicts_the_least_popular_game() {
    let db = database().await;
    let added = fill_poll(&db).await;
    for key in &added {
        set_score(&db, key, 10.0).await;
    }
    for key in ["adg", "bolt_action", "frostgrave", "saga"] {
        set_score(&db, key, 50.0).await;
    }
    set_score(&db, "malifaux", 1.0).await;

    let polls = PollRepository::new(&db);
    let poll = polls.find(CHANNEL).await.unwrap().unwrap();
    assert_eq!(poll.games.len(), 20);
    VoteRepository::new(&db)
        .toggle_vote(&poll, USER, "malifaux", NOW)
        .await
        .unwrap();

    let outcome = polls
        .add_game(CHANNEL, &outsider(&db).await, NOW)
        .await
        .unwrap();
    assert_eq!(
        outcome,
        AddGameOutcome::Added {
            evicted: vec!["malifaux".to_owned()]
        }
    );
    let poll = polls.find(CHANNEL).await.unwrap().unwrap();
    assert_eq!(poll.games.len(), 20);
    assert!(!poll.has_game("malifaux"));
    assert!(poll.voters("malifaux").is_empty());
}

#[tokio::test]
async fn games_added_in_the_last_day_are_not_evicted() {
    let db = database().await;
    fill_poll(&db).await;
    sqlx::query("UPDATE poll_games SET added_at = ?")
        .bind(NOW - DAY / 2)
        .execute(db.pool())
        .await
        .unwrap();

    let polls = PollRepository::new(&db);
    let outcome = polls
        .add_game(CHANNEL, &outsider(&db).await, NOW)
        .await
        .unwrap();
    assert_eq!(outcome, AddGameOutcome::PollFull);
    assert_eq!(polls.find(CHANNEL).await.unwrap().unwrap().games.len(), 20);
}
