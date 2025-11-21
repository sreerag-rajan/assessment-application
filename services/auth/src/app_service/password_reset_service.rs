use anyhow::{Context, Result};
use chrono::{Duration, Utc};
use std::sync::Arc;

use crate::repository::UserRepository;

/// Response for password reset request
pub struct PasswordResetResult {
    pub reset_token: String,
    pub expires_at: chrono::DateTime<Utc>,
}

/// Application service for password reset use case
pub struct PasswordResetAppService {
    user_repository: Arc<dyn UserRepository>,
}

impl PasswordResetAppService {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    /// Request password reset (generates reset token)
    /// For now, returns the token directly. Later, this can be stored in DB and sent via email.
    pub async fn request_reset(&self, email: &str) -> Result<PasswordResetResult> {
        // Find user by email
        let _user = self
            .user_repository
            .find_by_email(email)
            .await
            .context("Failed to find user")?
            .ok_or_else(|| anyhow::anyhow!("User not found"))?;

        // Generate secure random reset token
        let reset_token = generate_reset_token();

        // Set expiry (1 hour from now)
        let expires_at = Utc::now() + Duration::hours(1);

        // TODO: Store reset_token and expires_at in database
        // For now, just return the token

        Ok(PasswordResetResult {
            reset_token,
            expires_at,
        })
    }
}

/// Generate a secure random reset token
fn generate_reset_token() -> String {
    use rand::distributions::Alphanumeric;
    use rand::Rng;

    let mut rng = rand::thread_rng();
    let token: String = (0..32)
        .map(|_| rng.sample(Alphanumeric) as char)
        .collect();

    token
}

