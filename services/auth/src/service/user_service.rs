use anyhow::{bail, Result};

/// Service for user domain validation logic
#[derive(Clone)]
pub struct UserService;

impl UserService {
    pub fn new() -> Self {
        Self
    }

    /// Validate email format
    pub fn validate_email(&self, email: &str) -> Result<()> {
        if email.is_empty() {
            bail!("Email cannot be empty");
        }

        // Basic email validation (can be enhanced with regex)
        if !email.contains('@') || !email.contains('.') {
            bail!("Invalid email format");
        }

        // Check length
        if email.len() > 255 {
            bail!("Email is too long (max 255 characters)");
        }

        Ok(())
    }

    /// Validate password strength
    pub fn validate_password_strength(&self, password: &str) -> Result<()> {
        if password.len() < 8 {
            bail!("Password must be at least 8 characters long");
        }

        if password.len() > 128 {
            bail!("Password is too long (max 128 characters)");
        }

        // Optional: Add more complexity checks here
        // For now, just check minimum length

        Ok(())
    }
}

impl Default for UserService {
    fn default() -> Self {
        Self::new()
    }
}

