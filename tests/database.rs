mod common;

use common::{catalog, CHANNEL, GUILD};
use gamebot::db::Database;
use gamebot::repositories::PollRepository;

#[tokio::test]
async fn file_database_persists_across_reopenings() {
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("persist.sqlite");
    for suffix in ["", "-wal", "-shm"] {
        let file = format!("{}{suffix}", path.display());
        if std::path::Path::new(&file).exists() {
            std::fs::remove_file(&file).unwrap();
        }
    }

    let db = Database::open(&path).await.unwrap();
    PollRepository::new(&db)
        .find_or_create(CHANNEL, GUILD, &catalog())
        .await
        .unwrap();
    db.pool().close().await;

    let reopened = Database::open(&path).await.unwrap();
    let poll = PollRepository::new(&reopened).find(CHANNEL).await.unwrap();
    assert!(poll.is_some());
}
