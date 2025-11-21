use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Request DTO for user signup
#[derive(Debug, Deserialize)]
pub struct SignupRequest {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub first_name: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
}

/// Response DTO for user signup
#[derive(Debug, Serialize)]
pub struct SignupResponse {
    pub message: String,
    pub user_id: Uuid,
}

/// Request DTO for user login
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Response DTO for user login
#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

/// Request DTO for password reset
#[derive(Debug, Deserialize)]
pub struct ResetPasswordRequest {
    pub email: String,
}

/// Response DTO for password reset
#[derive(Debug, Serialize)]
pub struct ResetPasswordResponse {
    pub message: String,
    pub reset_token: String,
    pub expires_at: String,
}

/// Request DTO for token validation
#[derive(Debug, Deserialize)]
pub struct ValidateTokenRequest {
    pub token: String,
}

/// Response DTO for token validation
#[derive(Debug, Serialize)]
pub struct ValidateTokenResponse {
    pub valid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<TokenUserInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// User information extracted from token
#[derive(Debug, Serialize)]
pub struct TokenUserInfo {
    pub user_id: String,
    pub email: String,
    pub exp: i64,
}

