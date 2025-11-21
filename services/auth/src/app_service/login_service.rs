use anyhow::{bail, Context, Result};
use std::sync::Arc;

use crate::models::dto::LoginRequest;
use crate::repository::UserRepository;
use crate::service::{JwtService, PasswordService};

/// Response for login operation
pub struct LoginResult {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
}

/// Application service for user login use case
pub struct LoginAppService {
    user_repository: Arc<dyn UserRepository>,
    password_service: Arc<PasswordService>,
    jwt_service: Arc<JwtService>,
}

impl LoginAppService {
    pub fn new(
        user_repository: Arc<dyn UserRepository>,
        password_service: Arc<PasswordService>,
        jwt_service: Arc<JwtService>,
    ) -> Self {
        Self {
            user_repository,
            password_service,
            jwt_service,
        }
    }

    /// Authenticate user and generate tokens
    pub async fn login(&self, request: LoginRequest) -> Result<LoginResult> {
        // Find user by email
        let user = self
            .user_repository
            .find_by_email(&request.email)
            .await
            .context("Failed to find user")?
            .ok_or_else(|| anyhow::anyhow!("Invalid email or password"))?;

        // Verify password
        let password_valid = self
            .password_service
            .verify_password(&request.password, &user.password_hash)
            .context("Failed to verify password")?;

        if !password_valid {
            bail!("Invalid email or password");
        }

        // Generate tokens
        let access_token = self
            .jwt_service
            .generate_access_token(&user)
            .context("Failed to generate access token")?;

        let refresh_token = self
            .jwt_service
            .generate_refresh_token(&user)
            .context("Failed to generate refresh token")?;

        Ok(LoginResult {
            access_token,
            refresh_token,
            expires_in: self.jwt_service.access_token_expiry_seconds(),
        })
    }
}

