mod common;

use common::{create_poll, database, CHANNEL, DAY, GUILD, NOW, USER};
use gamebot::batch::clean_polls::clean_polls;
use gamebot::batch::compute_votes::compute_votes;
use gamebot::repositories::{GuildRepository, PollRepository, VoteRepository};

#[tokio::test]
async fn compute_votes_scores_recent_and_total_votes() {
    let db = database().await;
    let poll = create_poll(&db).await;
    let votes = VoteRepository::new(&db);
    // Three old votes (one withdrawn) and one recent vote for ADG.
    votes
        .toggle_vote(&poll, 1, "adg", NOW - 100 * DAY)
        .await
        .unwrap();
    votes
        .toggle_vote(&poll, 2, "adg", NOW - 100 * DAY)
        .await
        .unwrap();
    votes
        .toggle_vote(&poll, 2, "adg", NOW - 99 * DAY)
        .await
        .unwrap();
    votes
        .toggle_vote(&poll, USER, "adg", NOW - DAY)
        .await
        .unwrap();
    votes.toggle_vote(&poll, USER, "away", NOW).await.unwrap();

    let updated = compute_votes(&db, NOW).await.unwrap();
    assert_eq!(updated, 1);

    let adg = GuildRepository::new(&db)
        .game(GUILD, "adg")
        .await
        .unwrap()
        .unwrap();
    assert!(
        (adg.votes_score - 1.0002).abs() < 1e-9,
        "{}",
        adg.votes_score
    );
    let saga = GuildRepository::new(&db)
        .game(GUILD, "saga")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(saga.votes_score, 0.0);
}

#[tokio::test]
async fn clean_polls_removes_stale_games_but_keeps_five() {
    let db = database().await;
    create_poll(&db).await;
    let polls = PollRepository::new(&db);
    for key in ["dune", "firefly", "congo"] {
        polls.add_game(CHANNEL, key, NOW - 200 * DAY).await.unwrap();
    }
    let poll = polls.find(CHANNEL).await.unwrap().unwrap();
    let votes = VoteRepository::new(&db);
    votes
        .toggle_vote(&poll, USER, "adg", NOW - DAY)
        .await
        .unwrap();
    votes
        .toggle_vote(&poll, USER, "dune", NOW - 120 * DAY)
        .await
        .unwrap();
    votes
        .toggle_vote(&poll, USER, "congo", NOW - 150 * DAY)
        .await
        .unwrap();

    let report = clean_polls(&db, NOW).await.unwrap();
    assert_eq!(report.operations.len(), 8);

    let mut remaining: Vec<String> = polls
        .find(CHANNEL)
        .await
        .unwrap()
        .unwrap()
        .games
        .into_iter()
        .map(|game| game.key)
        .collect();
    remaining.sort();
    // ADG was voted recently; DUNE, CONGO and two never-voted games fill the minimum of 5.
    assert_eq!(remaining.len(), 5);
    assert!(remaining.contains(&"adg".to_owned()));
    assert!(remaining.contains(&"dune".to_owned()));
    assert!(remaining.contains(&"congo".to_owned()));
}
