mod common;

use common::{create_poll, database, CHANNEL, NOW, USER};
use gamebot::repositories::{PollRepository, ToggleOutcome, VoteRepository};

async fn vote_event_deltas(db: &gamebot::db::Database, game_key: &str) -> Vec<i64> {
    sqlx::query_scalar("SELECT delta FROM vote_events WHERE game_key = ? ORDER BY event_id")
        .bind(game_key)
        .fetch_all(db.pool())
        .await
        .unwrap()
}

#[tokio::test]
async fn toggle_adds_removes_and_logs_votes() {
    let db = database().await;
    let poll = create_poll(&db).await;
    let votes = VoteRepository::new(&db);
    let polls = PollRepository::new(&db);

    assert_eq!(
        votes.toggle_vote(&poll, USER, "adg", NOW).await.unwrap(),
        ToggleOutcome::Added
    );
    assert_eq!(
        polls.find(CHANNEL).await.unwrap().unwrap().voters("adg"),
        [USER]
    );

    assert_eq!(
        votes.toggle_vote(&poll, USER, "adg", NOW).await.unwrap(),
        ToggleOutcome::Removed
    );
    assert!(polls
        .find(CHANNEL)
        .await
        .unwrap()
        .unwrap()
        .voters("adg")
        .is_empty());

    assert_eq!(
        votes.toggle_vote(&poll, USER, "adg", NOW).await.unwrap(),
        ToggleOutcome::Added
    );
    assert_eq!(vote_event_deltas(&db, "adg").await, [1, -1, 1]);
    assert!(vote_event_deltas(&db, "foo").await.is_empty());
}

#[tokio::test]
async fn voters_are_kept_in_voting_order() {
    let db = database().await;
    let poll = create_poll(&db).await;
    let votes = VoteRepository::new(&db);
    votes.toggle_vote(&poll, 30, "away", NOW).await.unwrap();
    votes.toggle_vote(&poll, 10, "away", NOW + 1).await.unwrap();

    let poll = PollRepository::new(&db)
        .find(CHANNEL)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(poll.voters("away"), [30, 10]);
}

#[tokio::test]
async fn reset_clears_votes_only() {
    let db = database().await;
    let poll = create_poll(&db).await;
    let votes = VoteRepository::new(&db);
    votes.toggle_vote(&poll, USER, "adg", NOW).await.unwrap();
    votes.toggle_vote(&poll, USER, "away", NOW).await.unwrap();

    votes.reset_votes(CHANNEL).await.unwrap();
    let poll = PollRepository::new(&db)
        .find(CHANNEL)
        .await
        .unwrap()
        .unwrap();
    assert!(poll.votes.is_empty());
    assert_eq!(poll.games.len(), 5);
    assert_eq!(vote_event_deltas(&db, "adg").await, [1]);
}

#[tokio::test]
async fn only_poll_games_and_votable_buttons_accept_votes() {
    let db = database().await;
    let poll = create_poll(&db).await;
    assert!(poll.accepts_vote("adg"));
    assert!(poll.accepts_vote("away"));
    assert!(poll.accepts_vote("present_with_key"));
    assert!(!poll.accepts_vote("add"));
    assert!(!poll.accepts_vote("dune"));
}
