use anyhow::{Context, Result};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use crate::models::entities::User;

/// JWT claims structure
#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    /// Subject (user UUID)
    sub: String,
    /// Issuer
    iss: String,
    /// Audience
    aud: String,
    /// Expiration time
    exp: i64,
    /// Issued at
    iat: i64,
    /// Email
    email: String,
    /// Token type (access or refresh)
    #[serde(rename = "type")]
    token_type: Option<String>,
}

/// Service for JWT token generation and validation
pub struct JwtService {
    secret: String,
    issuer: String,
    audience: String,
    access_token_expiry_seconds: i64,
    refresh_token_expiry_seconds: i64,
}

impl JwtService {
    pub fn new(
        secret: String,
        issuer: String,
        audience: String,
        access_token_expiry_seconds: Option<i64>,
        refresh_token_expiry_seconds: Option<i64>,
    ) -> Self {
        Self {
            secret,
            issuer,
            audience,
            access_token_expiry_seconds: access_token_expiry_seconds.unwrap_or(900), // 15 minutes
            refresh_token_expiry_seconds: refresh_token_expiry_seconds.unwrap_or(604800), // 7 days
        }
    }

    /// Generate an access token for a user
    pub fn generate_access_token(&self, user: &User) -> Result<String> {
        let now = Utc::now();
        let exp = now + Duration::seconds(self.access_token_expiry_seconds);

        let claims = Claims {
            sub: user.uuid.to_string(),
            iss: self.issuer.clone(),
            aud: self.audience.clone(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            email: user.email.clone(),
            token_type: None, // Access tokens don't need type claim
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.secret.as_ref()),
        )
        .context("Failed to encode JWT token")?;

        Ok(token)
    }

    /// Generate a refresh token for a user
    pub fn generate_refresh_token(&self, user: &User) -> Result<String> {
        let now = Utc::now();
        let exp = now + Duration::seconds(self.refresh_token_expiry_seconds);

        let claims = Claims {
            sub: user.uuid.to_string(),
            iss: self.issuer.clone(),
            aud: self.audience.clone(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            email: user.email.clone(),
            token_type: Some("refresh".to_string()),
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.secret.as_ref()),
        )
        .context("Failed to encode refresh token")?;

        Ok(token)
    }

    /// Validate and decode a JWT token
    pub fn validate_token(&self, token: &str) -> Result<TokenValidationResult> {
        let mut validation = Validation::default();
        validation.set_issuer(&[&self.issuer]);
        validation.set_audience(&[&self.audience]);
        validation.validate_exp = true;
        validation.validate_nbf = true;

        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.secret.as_ref()),
            &validation,
        )
        .context("Failed to decode or validate JWT token")?;

        let claims = token_data.claims;

        Ok(TokenValidationResult {
            user_id: claims.sub,
            email: claims.email,
            exp: claims.exp,
        })
    }

    /// Get access token expiry in seconds
    pub fn access_token_expiry_seconds(&self) -> i64 {
        self.access_token_expiry_seconds
    }
}

/// Result of token validation
#[derive(Debug, Clone)]
pub struct TokenValidationResult {
    pub user_id: String,
    pub email: String,
    pub exp: i64,
}

