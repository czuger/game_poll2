use sqlx::SqlitePool;

use crate::db::snowflake::to_db;
use crate::db::Database;
use crate::error::Error;

/// Result of an admin rights change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdminOutcome {
    /// The change was applied.
    Done,
    /// `grant`: the user already is an admin.
    AlreadyListed,
    /// `upgrade`, `downgrade`, `revoke`: the user is not an admin.
    NotAdmin,
    /// `claim_super_admin`: a super admin already exists.
    SuperAdminExists,
}

/// Admins and super admins of the bot (global, not per guild).
#[derive(Debug, Clone)]
pub struct AdminRepository {
    pool: SqlitePool,
}

impl AdminRepository {
    /// Creates a repository on `db`.
    pub fn new(db: &Database) -> Self {
        Self {
            pool: db.pool().clone(),
        }
    }

    /// Whether the user is an admin (super admins included).
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn is_admin(&self, user_id: u64) -> Result<bool, Error> {
        self.exists(
            "SELECT EXISTS (SELECT 1 FROM admins WHERE user_id = ?)",
            user_id,
        )
        .await
    }

    /// Whether the user is a super admin.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn is_super_admin(&self, user_id: u64) -> Result<bool, Error> {
        self.exists(
            "SELECT EXISTS (SELECT 1 FROM admins WHERE user_id = ? AND super_admin = 1)",
            user_id,
        )
        .await
    }

    /// Makes the user a regular admin.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn grant(&self, user_id: u64) -> Result<AdminOutcome, Error> {
        let inserted =
            sqlx::query("INSERT OR IGNORE INTO admins (user_id, super_admin) VALUES (?, 0)")
                .bind(to_db(user_id)?)
                .execute(&self.pool)
                .await?
                .rows_affected();
        Ok(if inserted > 0 {
            AdminOutcome::Done
        } else {
            AdminOutcome::AlreadyListed
        })
    }

    /// Turns an admin into a super admin.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn upgrade(&self, user_id: u64) -> Result<AdminOutcome, Error> {
        self.update_existing(
            "UPDATE admins SET super_admin = 1 WHERE user_id = ?",
            user_id,
        )
        .await
    }

    /// Turns a super admin back into a regular admin.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn downgrade(&self, user_id: u64) -> Result<AdminOutcome, Error> {
        self.update_existing(
            "UPDATE admins SET super_admin = 0 WHERE user_id = ?",
            user_id,
        )
        .await
    }

    /// Removes the admin rights of the user.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn revoke(&self, user_id: u64) -> Result<AdminOutcome, Error> {
        self.update_existing("DELETE FROM admins WHERE user_id = ?", user_id)
            .await
    }

    /// Makes the user super admin, only if no super admin exists yet.
    ///
    /// # Errors
    ///
    /// Fails on database errors.
    pub async fn claim_super_admin(&self, user_id: u64) -> Result<AdminOutcome, Error> {
        let inserted = sqlx::query(
            "INSERT INTO admins (user_id, super_admin) \
             SELECT ?, 1 WHERE NOT EXISTS (SELECT 1 FROM admins WHERE super_admin = 1) \
             ON CONFLICT (user_id) DO UPDATE SET super_admin = 1",
        )
        .bind(to_db(user_id)?)
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(if inserted > 0 {
            AdminOutcome::Done
        } else {
            AdminOutcome::SuperAdminExists
        })
    }

    async fn exists(&self, sql: &str, user_id: u64) -> Result<bool, Error> {
        Ok(sqlx::query_scalar(sql)
            .bind(to_db(user_id)?)
            .fetch_one(&self.pool)
            .await?)
    }

    async fn update_existing(&self, sql: &str, user_id: u64) -> Result<AdminOutcome, Error> {
        let changed = sqlx::query(sql)
            .bind(to_db(user_id)?)
            .execute(&self.pool)
            .await?
            .rows_affected();
        Ok(if changed > 0 {
            AdminOutcome::Done
        } else {
            AdminOutcome::NotAdmin
        })
    }
}
