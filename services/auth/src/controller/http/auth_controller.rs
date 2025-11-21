use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use tracing::{info, instrument, warn};

use crate::models::dto::{
    LoginRequest, LoginResponse, ResetPasswordRequest, ResetPasswordResponse,
    SignupRequest, SignupResponse, ValidateTokenRequest, ValidateTokenResponse, TokenUserInfo,
};
use crate::AppState;
use api_envelope::{ErrorEnvelope, SuccessEnvelope, errorcodes};

/// Signup handler
#[instrument(skip_all, fields(category = "api"))]
pub async fn signup_handler(
    State(state): State<AppState>,
    Json(request): Json<SignupRequest>,
) -> Result<(StatusCode, Json<SuccessEnvelope<SignupResponse>>), (StatusCode, Json<ErrorEnvelope>)> {
    info!(
        email = request.email.as_str(),
        category = "api",
        "Signup request received"
    );

    match state.signup_service.signup(request).await {
        Ok(user) => {
            info!(
                user_id = user.uuid.to_string().as_str(),
                category = "api",
                "User created successfully"
            );

            let response = SignupResponse {
                message: "User created successfully".to_string(),
                user_id: user.uuid,
            };

            Ok((
                StatusCode::CREATED,
                Json(SuccessEnvelope::new(response, "User created successfully")),
            ))
        }
        Err(e) => {
            warn!(
                error = %e,
                category = "api",
                "Signup failed"
            );

            let error_code = if e.to_string().contains("already exists") {
                errorcodes::CONFLICT
            } else {
                errorcodes::INVALID_INPUT
            };

            Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorEnvelope::new(e.to_string(), error_code)),
            ))
        }
    }
}

/// Login handler
#[instrument(skip_all, fields(category = "api"))]
pub async fn login_handler(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> Result<(StatusCode, Json<SuccessEnvelope<LoginResponse>>), (StatusCode, Json<ErrorEnvelope>)> {
    info!(
        email = request.email.as_str(),
        category = "api",
        "Login request received"
    );

    match state.login_service.login(request).await {
        Ok(result) => {
            info!(
                email = result.access_token.as_str().get(0..20).unwrap_or(""),
                category = "api",
                "Login successful"
            );

            let response = LoginResponse {
                access_token: result.access_token,
                refresh_token: result.refresh_token,
                token_type: "Bearer".to_string(),
                expires_in: result.expires_in,
            };

            Ok((
                StatusCode::OK,
                Json(SuccessEnvelope::new(response, "Login successful")),
            ))
        }
        Err(e) => {
            warn!(
                error = %e,
                category = "api",
                "Login failed"
            );

            Err((
                StatusCode::UNAUTHORIZED,
                Json(ErrorEnvelope::new(
                    "Invalid email or password",
                    errorcodes::UNAUTHORIZED,
                )),
            ))
        }
    }
}

/// Password reset handler
#[instrument(skip_all, fields(category = "api"))]
pub async fn reset_password_handler(
    State(state): State<AppState>,
    Json(request): Json<ResetPasswordRequest>,
) -> Result<(StatusCode, Json<SuccessEnvelope<ResetPasswordResponse>>), (StatusCode, Json<ErrorEnvelope>)> {
    info!(
        email = request.email.as_str(),
        category = "api",
        "Password reset request received"
    );

    match state.reset_service.request_reset(&request.email).await {
        Ok(result) => {
            info!(
                email = request.email.as_str(),
                category = "api",
                "Password reset token generated"
            );

            let response = ResetPasswordResponse {
                message: "Password reset token generated".to_string(),
                reset_token: result.reset_token,
                expires_at: result.expires_at.to_rfc3339(),
            };

            Ok((
                StatusCode::OK,
                Json(SuccessEnvelope::new(response, "Password reset token generated")),
            ))
        }
        Err(e) => {
            warn!(
                error = %e,
                category = "api",
                "Password reset failed"
            );

            let status = if e.to_string().contains("not found") {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };

            Err((
                status,
                Json(ErrorEnvelope::new(e.to_string(), errorcodes::NOT_FOUND)),
            ))
        }
    }
}

/// Token validation handler
#[instrument(skip_all, fields(category = "api"))]
pub async fn validate_token_handler(
    State(state): State<AppState>,
    Json(request): Json<ValidateTokenRequest>,
) -> (StatusCode, Json<ValidateTokenResponse>) {
    info!(
        category = "api",
        "Token validation request received"
    );

    match state.jwt_service.validate_token(&request.token) {
        Ok(result) => {
            info!(
                user_id = result.user_id.as_str(),
                category = "api",
                "Token validated successfully"
            );

            (
                StatusCode::OK,
                Json(ValidateTokenResponse {
                    valid: true,
                    user: Some(TokenUserInfo {
                        user_id: result.user_id,
                        email: result.email,
                        exp: result.exp,
                    }),
                    error: None,
                }),
            )
        }
        Err(e) => {
            warn!(
                error = %e,
                category = "api",
                "Token validation failed"
            );

            (
                StatusCode::UNAUTHORIZED,
                Json(ValidateTokenResponse {
                    valid: false,
                    user: None,
                    error: Some(e.to_string()),
                }),
            )
        }
    }
}

