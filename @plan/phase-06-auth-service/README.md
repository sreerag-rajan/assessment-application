# Phase 06 — Auth Service (Simple Implementation)

## Goal
Implement a lightweight authentication service with user management, JWT token generation, and validation. Replace Keycloak dependency with a simple, focused Rust-based auth service.

## Outcomes (What is achieved)
- Auth service endpoints for signup, login, and password reset operational
- User data stored in PostgreSQL with proper password hashing
- JWT token generation and validation using the existing `jwt-validation` crate
- Lightweight, fast startup, and resource-efficient compared to Keycloak
- Reusable server setup and extensible architecture

## Definition of Done
- Able to create a user via signup endpoint
- Able to login and obtain JWT access token and refresh token
- Able to reset password via reset password endpoint
- Services can validate JWT tokens using the `jwt-validation` crate
- User data persisted in PostgreSQL `users` table
- Password stored securely using Argon2 hashing
- All endpoints follow the 4-layer architecture (Model → Repository → Service → Application Service → Controller)

## Architecture Overview

Following the 4-layer architecture pattern:

1. **Model Layer** (`models/`)
   - User entity with database schema
   - DTOs for request/response mapping

2. **Repository Layer** (`repository/`)
   - User repository trait and implementation
   - Database queries and operations

3. **Service Layer** (`service/`)
   - Password hashing/verification service
   - JWT token generation service
   - User domain logic

4. **Application Service Layer** (`app_service/`)
   - Signup use case orchestration
   - Login use case orchestration
   - Password reset use case orchestration

5. **Controller Layer** (`controller/http/`)
   - HTTP handlers for signup, login, reset password
   - Request/response mapping

## Tasks Breakdown

### Task 1: Database Schema & Model Layer
- [ ] Create database migration for `users` table
  - Fields: `id` (UUID, PK), `uuid` (UUID, unique), `email` (string, unique), `password_hash` (string), `created_at`, `updated_at`, `deleted_at` (nullable)
  - Indexes on `email` and `uuid`
- [ ] Create `models/entities.rs` with `User` struct
- [ ] Create `models/dto.rs` with request/response DTOs:
  - `SignupRequest`, `SignupResponse`
  - `LoginRequest`, `LoginResponse`
  - `ResetPasswordRequest`, `ResetPasswordResponse`
  - `ValidateTokenRequest`, `ValidateTokenResponse`

### Task 2: Repository Layer
- [ ] Create `repository/mod.rs` with `UserRepository` trait
  - Methods: `create`, `find_by_email`, `find_by_uuid`, `update_password`, `soft_delete`
- [ ] Implement `repository/user_repository.rs` with SQLx-based implementation
- [ ] Add database connection pool setup in `utils/config.rs`
- [ ] Add repository to `AppState`

### Task 3: Service Layer
- [ ] Create `service/password_service.rs` for password hashing/verification
  - Use `argon2` crate for secure password hashing
  - Methods: `hash_password`, `verify_password`
- [ ] Create `service/jwt_service.rs` for token generation
  - Generate access tokens (short-lived, e.g., 15 minutes)
  - Generate refresh tokens (long-lived, e.g., 7 days)
  - Use existing `jwt-validation` crate patterns
- [ ] Create `service/user_service.rs` for user domain logic
  - User validation, email format checking
  - User existence checks

### Task 4: Application Service Layer
- [ ] Create `app_service/signup_service.rs`
  - Orchestrate: validate input → check email exists → hash password → create user → return user ID
- [ ] Create `app_service/login_service.rs`
  - Orchestrate: find user by email → verify password → generate tokens → return tokens
- [ ] Create `app_service/password_reset_service.rs`
  - Orchestrate: find user by email → generate reset token → store reset token → send reset email (future) → return reset token
  - For now: return reset token in response (email sending can be added later)
- [ ] Create `app_service/mod.rs` to export all app services

### Task 5: Controller Layer
- [ ] Create `controller/http/auth_controller.rs`
  - `signup_handler` → calls `SignupAppService`
  - `login_handler` → calls `LoginAppService`
  - `reset_password_handler` → calls `PasswordResetAppService`
  - `validate_token_handler` → uses existing `JwtValidator` from `jwt-validation` crate
- [ ] Update `routes/external.rs` to wire up routes
- [ ] Update `main.rs` to use new controller structure
- [ ] Remove Keycloak-related code and dependencies

### Task 6: Configuration & Dependencies
- [ ] Update `Cargo.toml`:
  - Remove `reqwest` dependency (no longer needed for Keycloak API calls)
  - Add `sqlx` with `runtime-tokio-rustls` and `postgres` features
  - Add `argon2` for password hashing
  - Add `uuid` with `v4` feature for UUID generation
- [ ] Update environment variables:
  - Remove Keycloak-related env vars
  - Add `DATABASE_URL` (or use existing `DB_URL`)
  - Add `JWT_SECRET` for signing tokens
  - Add `JWT_ISSUER` (e.g., `http://localhost:8083`)
  - Add `JWT_AUDIENCE` (e.g., `backend-api`)
- [ ] Update `docker-compose.yml`:
  - Remove Keycloak service
  - Remove Keycloak dependencies from auth service
  - Update healthcheck if needed

### Task 7: Testing & Documentation
- [ ] Update `AUTH_EXAMPLES.md` with new API examples
- [ ] Update `DATABASE_SETUP.md` with user table schema
- [ ] Create integration tests for each endpoint
- [ ] Update Postman collection

## Database Schema

```sql
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    uuid UUID UNIQUE NOT NULL DEFAULT gen_random_uuid(),
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMP WITH TIME ZONE NULL
);

CREATE INDEX idx_users_email ON users(email) WHERE deleted_at IS NULL;
CREATE INDEX idx_users_uuid ON users(uuid) WHERE deleted_at IS NULL;
```

## API Endpoints

### POST `/api/v1/auth/signup`
Create a new user account.

### POST `/api/v1/auth/login`
Authenticate user and return JWT tokens.

### POST `/api/v1/auth/reset-password`
Request password reset (returns reset token for now).

### POST `/api/v1/auth/validate`
Validate JWT token (reuses existing `jwt-validation` crate).

### GET `/health`
Health check endpoint (already implemented).

## Migration from Keycloak

The existing server setup (`main.rs`, logging, routing) remains reusable. Changes:
- Remove Keycloak HTTP client calls
- Replace with database operations
- Keep JWT validation logic (already in `jwt-validation` crate)
- Keep existing middleware structure

## References
- `.cursor/rules/project-structure-rule.mdc` - 4-layer architecture
- `.cursor/rules/database-design-rule.mdc` - Database schema standards
- `.cursor/rules/api-guidelines-rule.mdc` - API response conventions
- `@architecture/project-structure.md` - Detailed architecture guide

## Time Estimate
~12 hours (more focused than Keycloak integration, but requires building all layers)
