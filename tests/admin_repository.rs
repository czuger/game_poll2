mod common;

use common::database;
use gamebot::repositories::{AdminOutcome, AdminRepository};

const SUPER: u64 = 252_627;
const OTHER: u64 = 123_456;

#[tokio::test]
async fn admin_lifecycle() {
    let db = database().await;
    let admins = AdminRepository::new(&db);

    assert_eq!(
        admins.claim_super_admin(SUPER).await.unwrap(),
        AdminOutcome::Done
    );
    assert!(admins.is_super_admin(SUPER).await.unwrap());

    assert_eq!(admins.grant(OTHER).await.unwrap(), AdminOutcome::Done);
    assert_eq!(
        admins.grant(OTHER).await.unwrap(),
        AdminOutcome::AlreadyListed
    );
    assert!(admins.is_admin(OTHER).await.unwrap());
    assert!(!admins.is_super_admin(OTHER).await.unwrap());

    assert_eq!(admins.upgrade(OTHER).await.unwrap(), AdminOutcome::Done);
    assert!(admins.is_super_admin(OTHER).await.unwrap());

    assert_eq!(admins.downgrade(OTHER).await.unwrap(), AdminOutcome::Done);
    assert!(!admins.is_super_admin(OTHER).await.unwrap());
    assert!(admins.is_admin(OTHER).await.unwrap());

    assert_eq!(admins.revoke(OTHER).await.unwrap(), AdminOutcome::Done);
    assert!(!admins.is_admin(OTHER).await.unwrap());
    assert!(!admins.is_super_admin(OTHER).await.unwrap());
}

#[tokio::test]
async fn changes_on_non_admins_are_rejected() {
    let db = database().await;
    let admins = AdminRepository::new(&db);
    assert_eq!(admins.upgrade(OTHER).await.unwrap(), AdminOutcome::NotAdmin);
    assert_eq!(
        admins.downgrade(OTHER).await.unwrap(),
        AdminOutcome::NotAdmin
    );
    assert_eq!(admins.revoke(OTHER).await.unwrap(), AdminOutcome::NotAdmin);
}

#[tokio::test]
async fn super_admin_can_only_be_claimed_once() {
    let db = database().await;
    let admins = AdminRepository::new(&db);
    admins.grant(OTHER).await.unwrap();

    assert_eq!(
        admins.claim_super_admin(OTHER).await.unwrap(),
        AdminOutcome::Done
    );
    assert!(admins.is_super_admin(OTHER).await.unwrap());
    assert_eq!(
        admins.claim_super_admin(SUPER).await.unwrap(),
        AdminOutcome::SuperAdminExists
    );
    assert!(!admins.is_admin(SUPER).await.unwrap());
}
