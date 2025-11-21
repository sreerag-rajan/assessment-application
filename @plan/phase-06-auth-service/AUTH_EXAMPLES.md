# Authentication Service - API Examples

This document provides HTTP examples for using the authentication service endpoints.

## Prerequisites

1. Start the services:
```bash
docker compose up auth
```

2. Ensure the database is set up (run migrations):
```bash
# Migrations run automatically on startup, or manually:
sqlx migrate run --database-url $DB_URL
```

3. The auth service will be available at:
   - Direct: `http://localhost:8083`
   - Via Gateway: `http://localhost/api/v1/auth`

## Environment Variables

For local development, ensure these are set (or use defaults from `env.example`):

```bash
DB_URL=postgresql://postgres:password@localhost:5432/asm_app_local
JWT_SECRET=your-secret-key-change-in-production
JWT_ISSUER=http://localhost:8083
JWT_AUDIENCE=backend-api
JWT_ACCESS_TOKEN_EXPIRY_SECONDS=900
JWT_REFRESH_TOKEN_EXPIRY_SECONDS=604800
```

## API Endpoints

### 1. Health Check

**GET** `/health`

```bash
curl http://localhost:8083/health
```

Response:
```json
{
  "status": "ok",
  "service": "auth"
}
```

### 2. User Signup

**POST** `/api/v1/auth/signup`

Creates a new user account.

Request:
```bash
curl -X POST http://localhost/api/v1/auth/signup \
  -H "Content-Type: application/json" \
  -d '{
    "email": "testuser@example.com",
    "password": "SecurePassword123!",
    "first_name": "Test",
    "last_name": "User"
  }'
```

Response (201 Created):
```json
{
  "message": "User created successfully",
  "user_id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890"
}
```

Error Response (400 Bad Request):
```json
{
  "message": "Email already exists",
  "errorcode": "EMAIL_EXISTS"
}
```

### 3. User Login

**POST** `/api/v1/auth/login`

Authenticates a user and returns JWT tokens.

Request:
```bash
curl -X POST http://localhost/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "testuser@example.com",
    "password": "SecurePassword123!"
  }'
```

Response (200 OK):
```json
{
  "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "token_type": "Bearer",
  "expires_in": 900
}
```

Error Response (401 Unauthorized):
```json
{
  "message": "Invalid email or password",
  "errorcode": "INVALID_CREDENTIALS"
}
```

### 4. Password Reset Request

**POST** `/api/v1/auth/reset-password`

Requests a password reset. Returns a reset token (email sending can be added later).

Request:
```bash
curl -X POST http://localhost/api/v1/auth/reset-password \
  -H "Content-Type: application/json" \
  -d '{
    "email": "testuser@example.com"
  }'
```

Response (200 OK):
```json
{
  "message": "Password reset token generated",
  "reset_token": "abc123def456...",
  "expires_at": "2025-11-21T16:50:00Z"
}
```

Error Response (404 Not Found):
```json
{
  "message": "User not found",
  "errorcode": "USER_NOT_FOUND"
}
```

### 5. Token Validation

**POST** `/api/v1/auth/validate`

Validates a JWT token and returns decoded user information.

Request:
```bash
curl -X POST http://localhost/api/v1/auth/validate \
  -H "Content-Type: application/json" \
  -d '{
    "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
  }'
```

Response (200 OK):
```json
{
  "valid": true,
  "user": {
    "user_id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
    "email": "testuser@example.com",
    "exp": 1234567890
  },
  "error": null
}
```

Error Response (401 Unauthorized):
```json
{
  "valid": false,
  "user": null,
  "error": "Token validation failed: Token expired"
}
```

## Using Tokens in Other Services

Once you have an access token, you can use it to authenticate requests to other services:

```bash
# Example: Call assessment service with token
curl http://localhost/api/v1/assessment/health \
  -H "Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
```

## Testing with HTTPie

```bash
# Signup
http POST http://localhost/api/v1/auth/signup \
  email=test@example.com \
  password=SecurePass123! \
  first_name=Test \
  last_name=User

# Login
http POST http://localhost/api/v1/auth/login \
  email=test@example.com \
  password=SecurePass123!

# Validate token (save token from login response)
TOKEN="eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
http POST http://localhost/api/v1/auth/validate token="$TOKEN"
```

## Security Considerations

### Password Requirements
- Minimum 8 characters (enforced in service layer)
- Should contain uppercase, lowercase, number, and special character (recommended)
- Passwords are hashed using Argon2 before storage

### Token Security
- Access tokens are short-lived (15 minutes default)
- Refresh tokens are long-lived (7 days default)
- Tokens are signed with `JWT_SECRET` (keep secret!)
- Never log or expose tokens in error messages

### Rate Limiting (Future)
- Implement rate limiting on login attempts
- Lock account after N failed attempts
- Implement CAPTCHA for repeated signup attempts

## Troubleshooting

### User creation fails
- Check email format is valid
- Verify email doesn't already exist
- Ensure password meets requirements
- Check database connection

### Login fails
- Verify email exists
- Check password is correct
- Ensure user account is not deleted (`deleted_at IS NULL`)

### Token validation fails
- Verify `JWT_SECRET` matches between services
- Check token hasn't expired
- Ensure `JWT_ISSUER` and `JWT_AUDIENCE` match configuration
- Verify token format is correct

### Database connection errors
- Verify `DB_URL` is correct
- Ensure PostgreSQL is running
- Check network connectivity from Docker containers
- Verify database and user exist
