//! JWT validation utilities for Keycloak/OIDC tokens with JWKS offline verification.
//!
//! This crate provides:
//! - JWKS key fetching and caching
//! - JWT token validation (signature, issuer, audience, expiration)
//! - Claims extraction for authenticated users
//! - Support for Keycloak-specific claims (tenant_id, roles)

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use jsonwebtoken::{
    decode, decode_header, Algorithm, DecodingKey, Validation,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

/// Configuration for JWT validation
#[derive(Debug, Clone)]
pub struct AuthConfig {
    /// OIDC issuer URL (e.g., `http://localhost:8080/realms/assessment`)
    pub issuer: String,
    /// JWKS URL (e.g., `http://localhost:8080/realms/assessment/protocol/openid-connect/certs`)
    pub jwks_url: String,
    /// Expected audience (client ID, e.g., `backend-api`)
    pub audience: String,
    /// Clock skew tolerance in seconds (default: 60)
    pub clock_skew_seconds: u64,
}

impl AuthConfig {
    /// Create a new AuthConfig from environment variables
    pub fn from_env() -> Result<Self> {
        let issuer = std::env::var("AUTH_ISSUER")
            .context("AUTH_ISSUER environment variable not set")?;
        let jwks_url = std::env::var("AUTH_JWKS_URL")
            .context("AUTH_JWKS_URL environment variable not set")?;
        let audience = std::env::var("AUTH_AUDIENCE")
            .context("AUTH_AUDIENCE environment variable not set")?;
        let clock_skew_seconds = std::env::var("AUTH_CLOCK_SKEW_SECONDS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(60);

        Ok(Self {
            issuer,
            jwks_url,
            audience,
            clock_skew_seconds,
        })
    }
}

/// Authenticated user information extracted from JWT claims
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthenticatedUser {
    /// User ID (from `sub` claim)
    pub user_id: String,
    /// User's email (if present)
    pub email: Option<String>,
    /// Preferred username (if present)
    pub preferred_username: Option<String>,
    /// Realm roles (deprecated - authorization handled by permissions service)
    /// Kept for backward compatibility but should not be used for authorization decisions
    pub roles: Vec<String>,
    /// Tenant ID (custom claim, if multi-tenant)
    pub tenant_id: Option<String>,
    /// Raw claims for extensibility
    pub raw_claims: serde_json::Value,
}

/// JWT claims structure (standard OIDC claims)
#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    /// Subject (user ID)
    sub: String,
    /// Issuer
    iss: String,
    /// Audience
    aud: serde_json::Value, // Can be string or array
    /// Expiration time
    exp: i64,
    /// Issued at
    iat: Option<i64>,
    /// Not before
    nbf: Option<i64>,
    /// Email
    email: Option<String>,
    /// Preferred username
    preferred_username: Option<String>,
    /// Realm access (roles)
    #[serde(rename = "realm_access")]
    realm_access: Option<RealmAccess>,
    /// Tenant ID (custom claim)
    #[serde(rename = "tenant_id")]
    tenant_id: Option<String>,
    /// Additional claims
    #[serde(flatten)]
    extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct RealmAccess {
    roles: Vec<String>,
}

/// JWKS key set response
#[derive(Debug, Deserialize)]
struct JwksResponse {
    keys: Vec<Jwk>,
}

/// JSON Web Key
#[derive(Debug, Deserialize, Clone)]
struct Jwk {
    /// Key ID
    kid: String,
    /// Key type
    kty: String,
    /// Algorithm
    #[allow(dead_code)]
    alg: Option<String>,
    /// RSA modulus (for RSA keys)
    n: Option<String>,
    /// RSA exponent (for RSA keys)
    e: Option<String>,
    /// EC curve (for EC keys)
    #[allow(dead_code)]
    crv: Option<String>,
    /// EC x coordinate (for EC keys)
    x: Option<String>,
    /// EC y coordinate (for EC keys)
    y: Option<String>,
}

/// Cached JWKS entry with expiration
#[derive(Clone)]
struct CachedJwks {
    keys: HashMap<String, DecodingKey>,
    expires_at: DateTime<Utc>,
}

/// JWKS cache manager
pub struct JwksCache {
    cache: Arc<RwLock<Option<CachedJwks>>>,
    jwks_url: String,
    cache_ttl_seconds: u64,
}

impl JwksCache {
    /// Create a new JWKS cache
    pub fn new(jwks_url: String, cache_ttl_seconds: u64) -> Self {
        Self {
            cache: Arc::new(RwLock::new(None)),
            jwks_url,
            cache_ttl_seconds,
        }
    }

    /// Get decoding key for a given key ID, fetching JWKS if needed
    pub async fn get_key(&self, kid: &str) -> Result<DecodingKey> {
        // Check cache first
        {
            let cache_guard = self.cache.read().await;
            if let Some(ref cached) = *cache_guard {
                if cached.expires_at > Utc::now() {
                    if let Some(key) = cached.keys.get(kid) {
                        debug!(kid = kid, "Using cached JWKS key");
                        return Ok(key.clone());
                    }
                }
            }
        }

        // Cache miss or expired, fetch fresh JWKS
        info!("Fetching fresh JWKS from {}", self.jwks_url);
        let jwks = self.fetch_jwks().await?;
        let keys = self.parse_jwks(jwks)?;

        // Update cache
        let expires_at = Utc::now() + chrono::Duration::seconds(self.cache_ttl_seconds as i64);
        {
            let mut cache_guard = self.cache.write().await;
            *cache_guard = Some(CachedJwks { keys: keys.clone(), expires_at });
        }

        // Return the requested key
        keys.get(kid)
            .ok_or_else(|| anyhow::anyhow!("Key ID {} not found in JWKS", kid))
            .map(|k| k.clone())
    }

    /// Fetch JWKS from the URL
    async fn fetch_jwks(&self) -> Result<JwksResponse> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .context("Failed to create HTTP client")?;

        let response = client
            .get(&self.jwks_url)
            .send()
            .await
            .context("Failed to fetch JWKS")?;

        if !response.status().is_success() {
            anyhow::bail!("JWKS endpoint returned status: {}", response.status());
        }

        let jwks: JwksResponse = response
            .json()
            .await
            .context("Failed to parse JWKS response")?;

        Ok(jwks)
    }

    /// Parse JWKS into decoding keys
    fn parse_jwks(&self, jwks: JwksResponse) -> Result<HashMap<String, DecodingKey>> {
        let mut keys = HashMap::new();

        for jwk in jwks.keys {
            let decoding_key = match jwk.kty.as_str() {
                "RSA" => {
                    let n = jwk.n.ok_or_else(|| anyhow::anyhow!("Missing 'n' in RSA key"))?;
                    let e = jwk.e.ok_or_else(|| anyhow::anyhow!("Missing 'e' in RSA key"))?;
                    // JWKS uses base64url encoding, jsonwebtoken expects base64url strings
                    DecodingKey::from_rsa_components(&n, &e)
                        .context("Failed to create RSA decoding key")?
                }
                "EC" => {
                    let x = jwk.x.ok_or_else(|| anyhow::anyhow!("Missing 'x' in EC key"))?;
                    let y = jwk.y.ok_or_else(|| anyhow::anyhow!("Missing 'y' in EC key"))?;
                    DecodingKey::from_ec_components(&x, &y)
                        .context("Failed to create EC decoding key")?
                }
                _ => {
                    warn!(kty = jwk.kty, "Unsupported key type, skipping");
                    continue;
                }
            };

            keys.insert(jwk.kid.clone(), decoding_key);
        }

        Ok(keys)
    }
}

/// JWT validator
pub struct JwtValidator {
    config: AuthConfig,
    jwks_cache: JwksCache,
}

impl JwtValidator {
    /// Create a new JWT validator
    pub fn new(config: AuthConfig) -> Self {
        let cache_ttl = 3600; // Cache JWKS for 1 hour
        let jwks_cache = JwksCache::new(config.jwks_url.clone(), cache_ttl);
        Self { config, jwks_cache }
    }

    /// Validate and decode a JWT token
    pub async fn validate_and_decode(&self, token: &str) -> Result<AuthenticatedUser> {
        // Decode header to get key ID
        let header = decode_header(token).context("Failed to decode JWT header")?;
        let kid = header.kid.ok_or_else(|| anyhow::anyhow!("Missing 'kid' in JWT header"))?;

        // Get decoding key from JWKS cache
        let decoding_key = self.jwks_cache.get_key(&kid).await?;

        // Build validation
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_issuer(&[&self.config.issuer]);
        validation.set_audience(&[&self.config.audience]);
        validation.leeway = self.config.clock_skew_seconds;
        validation.validate_exp = true;
        validation.validate_nbf = true;

        // Decode and validate token
        let token_data = decode::<Claims>(token, &decoding_key, &validation)
            .context("Failed to decode or validate JWT")?;

        let claims = token_data.claims;

        // Verify audience (can be string or array)
        let aud_match = match &claims.aud {
            serde_json::Value::String(s) => s == &self.config.audience,
            serde_json::Value::Array(arr) => {
                arr.iter().any(|v| v.as_str() == Some(&self.config.audience))
            }
            _ => false,
        };

        if !aud_match {
            anyhow::bail!("Token audience does not match expected audience");
        }

        // Extract roles
        let roles = claims
            .realm_access
            .as_ref()
            .map(|ra| ra.roles.clone())
            .unwrap_or_default();

        // Build authenticated user
        let mut raw_claims = serde_json::json!({
            "sub": claims.sub,
            "iss": claims.iss,
            "aud": claims.aud,
            "exp": claims.exp,
        });

        if let Some(email) = &claims.email {
            raw_claims["email"] = serde_json::Value::String(email.clone());
        }
        if let Some(preferred_username) = &claims.preferred_username {
            raw_claims["preferred_username"] = serde_json::Value::String(preferred_username.clone());
        }
        if let Some(tenant_id) = &claims.tenant_id {
            raw_claims["tenant_id"] = serde_json::Value::String(tenant_id.clone());
        }

        // Add extra claims
        for (k, v) in claims.extra {
            if !raw_claims.as_object().unwrap().contains_key(&k) {
                raw_claims[k] = v;
            }
        }

        Ok(AuthenticatedUser {
            user_id: claims.sub,
            email: claims.email,
            preferred_username: claims.preferred_username,
            roles,
            tenant_id: claims.tenant_id,
            raw_claims,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auth_config_from_env() {
        std::env::set_var("AUTH_ISSUER", "http://localhost:8080/realms/test");
        std::env::set_var("AUTH_JWKS_URL", "http://localhost:8080/realms/test/protocol/openid-connect/certs");
        std::env::set_var("AUTH_AUDIENCE", "backend-api");

        let config = AuthConfig::from_env().unwrap();
        assert_eq!(config.issuer, "http://localhost:8080/realms/test");
        assert_eq!(config.audience, "backend-api");
        assert_eq!(config.clock_skew_seconds, 60);

        std::env::remove_var("AUTH_ISSUER");
        std::env::remove_var("AUTH_JWKS_URL");
        std::env::remove_var("AUTH_AUDIENCE");
    }
}

