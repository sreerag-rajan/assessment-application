use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// User entity representing a user in the database
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    /// Primary key (internal)
    pub id: Uuid,
    /// Unique identifier for external references
    pub uuid: Uuid,
    /// User's email address (unique, used for login)
    pub email: String,
    /// Argon2-hashed password (never expose in responses)
    #[serde(skip_serializing)]
    pub password_hash: String,
    /// Timestamp when user was created
    pub created_at: DateTime<Utc>,
    /// Timestamp when user was last updated
    pub updated_at: DateTime<Utc>,
    /// Soft delete timestamp (NULL = active, timestamp = deleted)
    pub deleted_at: Option<DateTime<Utc>>,
}

impl User {
    /// Check if user is active (not soft-deleted)
    pub fn is_active(&self) -> bool {
        self.deleted_at.is_none()
    }
}

