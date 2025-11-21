use anyhow::{bail, Context, Result};
use std::sync::Arc;

use crate::models::{dto::SignupRequest, entities::User};
use crate::repository::UserRepository;
use crate::service::{PasswordService, UserService};

/// Application service for user signup use case
pub struct SignupAppService {
    user_repository: Arc<dyn UserRepository>,
    password_service: Arc<PasswordService>,
    user_service: Arc<UserService>,
}

impl SignupAppService {
    pub fn new(
        user_repository: Arc<dyn UserRepository>,
        password_service: Arc<PasswordService>,
        user_service: Arc<UserService>,
    ) -> Self {
        Self {
            user_repository,
            password_service,
            user_service,
        }
    }

    /// Sign up a new user
    pub async fn signup(&self, request: SignupRequest) -> Result<User> {
        // Validate email format
        self.user_service
            .validate_email(&request.email)
            .context("Invalid email format")?;

        // Validate password strength
        self.user_service
            .validate_password_strength(&request.password)
            .context("Password does not meet requirements")?;

        // Check if email already exists
        if let Some(_existing_user) = self
            .user_repository
            .find_by_email(&request.email)
            .await
            .context("Failed to check if email exists")?
        {
            bail!("Email already exists");
        }

        // Hash password
        let password_hash = self
            .password_service
            .hash_password(&request.password)
            .context("Failed to hash password")?;

        // Create user
        let user = self
            .user_repository
            .create(&request.email, &password_hash)
            .await
            .context("Failed to create user")?;

        Ok(user)
    }
}

