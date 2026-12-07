mod common;

use common::{create_poll, database, CHANNEL, DAY, NOW};
use gamebot::repositories::{ScheduleOutcome, ScheduleRepository};

#[tokio::test]
async fn set_schedule_reports_changes() {
    let db = database().await;
    let schedules = ScheduleRepository::new(&db);
    assert_eq!(
        schedules.set_schedule(CHANNEL, 3).await.unwrap(),
        ScheduleOutcome::PollNotFound
    );

    create_poll(&db).await;
    assert_eq!(
        schedules.set_schedule(CHANNEL, 3).await.unwrap(),
        ScheduleOutcome::Scheduled
    );
    assert_eq!(
        schedules.set_schedule(CHANNEL, 3).await.unwrap(),
        ScheduleOutcome::Unchanged
    );
    assert_eq!(
        schedules.set_schedule(CHANNEL, 4).await.unwrap(),
        ScheduleOutcome::Scheduled
    );
}

#[tokio::test]
async fn polls_are_due_once_per_week() {
    let db = database().await;
    create_poll(&db).await;
    let schedules = ScheduleRepository::new(&db);
    schedules.set_schedule(CHANNEL, 2).await.unwrap();

    assert_eq!(schedules.due_polls(2, NOW).await.unwrap(), [CHANNEL]);
    assert!(schedules.due_polls(1, NOW).await.unwrap().is_empty());

    schedules.mark_scheduled(CHANNEL, NOW).await.unwrap();
    assert!(schedules.due_polls(2, NOW + DAY).await.unwrap().is_empty());
    assert_eq!(
        schedules.due_polls(2, NOW + 7 * DAY).await.unwrap(),
        [CHANNEL]
    );
}
