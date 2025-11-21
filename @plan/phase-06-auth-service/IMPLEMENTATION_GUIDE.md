# Implementation Guide - Simple Auth Service

This guide provides a step-by-step breakdown for implementing the auth service following the 4-layer architecture.

## Implementation Order

Follow this order to build the service layer by layer:

### Phase 1: Foundation & Database (Model + Repository)

#### Step 1.1: Database Migration
1. Create `services/auth/migrations/001_create_users_table.sql`
2. Define the `users` table schema (see `DATABASE_SETUP.md`)
3. Add indexes and triggers
4. Test migration: `sqlx migrate run`

#### Step 1.2: Model Layer (`models/`)
1. Create `models/mod.rs`
2. Create `models/entities.rs`:
   - `User` struct with fields matching database schema
   - Use `sqlx::FromRow` for database mapping
   - Use `serde::Serialize`/`Deserialize` for JSON
3. Create `models/dto.rs`:
   - `SignupRequest` (email, password, first_name?, last_name?)
   - `SignupResponse` (message, user_id)
   - `LoginRequest` (email, password)
   - `LoginResponse` (access_token, refresh_token, token_type, expires_in)
   - `ResetPasswordRequest` (email)
   - `ResetPasswordResponse` (message, reset_token, expires_at)
   - `ValidateTokenRequest` (token)
   - `ValidateTokenResponse` (valid, user, error)

#### Step 1.3: Repository Layer (`repository/`)
1. Create `repository/mod.rs`:
   - Define `UserRepository` trait with methods:
     - `create(&self, email: &str, password_hash: &str) -> Result<User>`
     - `find_by_email(&self, email: &str) -> Result<Option<User>>`
     - `find_by_uuid(&self, uuid: &Uuid) -> Result<Option<User>>`
     - `update_password(&self, user_id: &Uuid, password_hash: &str) -> Result<()>`
     - `soft_delete(&self, user_id: &Uuid) -> Result<()>`
2. Create `repository/user_repository.rs`:
   - Implement `UserRepository` trait using SQLx
   - Use connection pool from `AppState`
   - Handle soft deletes (`WHERE deleted_at IS NULL`)
   - Return proper errors

### Phase 2: Business Logic (Service Layer)

#### Step 2.1: Password Service (`service/password_service.rs`)
1. Create `service/mod.rs`
2. Create `service/password_service.rs`:
   - `hash_password(password: &str) -> Result<String>`
     - Use `argon2` crate
     - Configure: time_cost=3, memory_cost=65536, parallelism=4
   - `verify_password(password: &str, hash: &str) -> Result<bool>`
     - Use `argon2::verify_encoded`

#### Step 2.2: JWT Service (`service/jwt_service.rs`)
1. Create `service/jwt_service.rs`:
   - `generate_access_token(user: &User) -> Result<String>`
     - Claims: `sub` (user UUID), `email`, `iss`, `aud`, `exp`, `iat`
     - Expiry: 15 minutes (configurable)
   - `generate_refresh_token(user: &User) -> Result<String>`
     - Claims: `sub`, `iss`, `aud`, `exp`, `iat`, `type: "refresh"`
     - Expiry: 7 days (configurable)
   - Use `jsonwebtoken` crate (already in dependencies)
   - Read `JWT_SECRET` from environment

#### Step 2.3: User Service (`service/user_service.rs`)
1. Create `service/user_service.rs`:
   - `validate_email(email: &str) -> Result<()>`
     - Basic email format validation
   - `validate_password_strength(password: &str) -> Result<()>`
     - Minimum 8 characters
     - Optional: check for complexity

### Phase 3: Use Cases (Application Service Layer)

#### Step 3.1: Signup Application Service (`app_service/signup_service.rs`)
1. Create `app_service/mod.rs`
2. Create `app_service/signup_service.rs`:
   - `SignupAppService` struct with dependencies:
     - `user_repository: Arc<dyn UserRepository>`
     - `password_service: Arc<PasswordService>`
   - `signup(&self, request: SignupRequest) -> Result<SignupResponse>`
     - Validate email format
     - Check if email exists (return error if exists)
     - Validate password strength
     - Hash password
     - Create user via repository
     - Return user ID

#### Step 3.2: Login Application Service (`app_service/login_service.rs`)
1. Create `app_service/login_service.rs`:
   - `LoginAppService` struct with dependencies:
     - `user_repository: Arc<dyn UserRepository>`
     - `password_service: Arc<PasswordService>`
     - `jwt_service: Arc<JwtService>`
   - `login(&self, request: LoginRequest) -> Result<LoginResponse>`
     - Find user by email
     - Verify password
     - Generate access token and refresh token
     - Return tokens

#### Step 3.3: Password Reset Application Service (`app_service/password_reset_service.rs`)
1. Create `app_service/password_reset_service.rs`:
   - `PasswordResetAppService` struct with dependencies:
     - `user_repository: Arc<dyn UserRepository>`
   - `request_reset(&self, request: ResetPasswordRequest) -> Result<ResetPasswordResponse>`
     - Find user by email
     - Generate secure random reset token (use `rand` crate)
     - Store reset token (for now, return it; later store in DB)
     - Return reset token and expiry

### Phase 4: HTTP Layer (Controller)

#### Step 4.1: Auth Controller (`controller/http/auth_controller.rs`)
1. Create `controller/http/mod.rs`
2. Create `controller/http/auth_controller.rs`:
   - `signup_handler(State, Json<SignupRequest>) -> Result<Json<SignupResponse>>`
     - Extract request
     - Call `SignupAppService::signup`
     - Map to HTTP response (201 Created on success)
   - `login_handler(State, Json<LoginRequest>) -> Result<Json<LoginResponse>>`
     - Extract request
     - Call `LoginAppService::login`
     - Map to HTTP response (200 OK)
   - `reset_password_handler(State, Json<ResetPasswordRequest>) -> Result<Json<ResetPasswordResponse>>`
     - Extract request
     - Call `PasswordResetAppService::request_reset`
     - Map to HTTP response (200 OK)
   - `validate_token_handler(State, Json<ValidateTokenRequest>) -> Result<Json<ValidateTokenResponse>>`
     - Extract token
     - Use existing `JwtValidator` from `jwt-validation` crate
     - Return validation result

#### Step 4.2: Routes (`routes/external.rs`)
1. Update `routes/external.rs`:
   - Add routes for auth endpoints
   - Wire up handlers from controller
   - Apply middlewares (request_trace, etc.)

#### Step 4.3: Update Main (`main.rs`)
1. Update `main.rs`:
   - Remove Keycloak-related code
   - Add database connection pool setup
   - Initialize repositories
   - Initialize services
   - Initialize application services
   - Wire up AppState with all dependencies
   - Update router to use new controllers

### Phase 5: Configuration & Dependencies

#### Step 5.1: Update Cargo.toml
```toml
[dependencies]
# Remove: reqwest (no longer needed)
# Add:
sqlx = { version = "0.7", features = ["runtime-tokio-rustls", "postgres", "uuid", "chrono"] }
argon2 = "0.5"
uuid = { version = "1", features = ["v4", "serde"] }
rand = "0.8"
jsonwebtoken = "9"  # Already have this
```

#### Step 5.2: Update Environment Variables
Remove:
- `KEYCLOAK_URL`
- `KEYCLOAK_REALM`
- `KEYCLOAK_ADMIN`
- `KEYCLOAK_ADMIN_PASSWORD`
- `KEYCLOAK_CLIENT_ID`
- `KEYCLOAK_CLIENT_SECRET`

Add:
- `DATABASE_URL` (or reuse `DB_URL`)
- `JWT_SECRET`
- `JWT_ISSUER`
- `JWT_AUDIENCE`
- `JWT_ACCESS_TOKEN_EXPIRY_SECONDS` (optional, default 900)
- `JWT_REFRESH_TOKEN_EXPIRY_SECONDS` (optional, default 604800)

#### Step 5.3: Update docker-compose.yml
- Remove Keycloak service
- Remove Keycloak dependencies from auth service
- Update healthcheck if needed

## Code Structure Example

```
services/auth/src/
├── main.rs                    # Server setup, AppState, router wiring
├── models/
│   ├── mod.rs
│   ├── entities.rs           # User entity
│   └── dto.rs                 # Request/Response DTOs
├── repository/
│   ├── mod.rs                 # UserRepository trait
│   └── user_repository.rs     # SQLx implementation
├── service/
│   ├── mod.rs
│   ├── password_service.rs   # Password hashing/verification
│   ├── jwt_service.rs         # Token generation
│   └── user_service.rs        # User validation logic
├── app_service/
│   ├── mod.rs
│   ├── signup_service.rs      # Signup use case
│   ├── login_service.rs       # Login use case
│   └── password_reset_service.rs  # Password reset use case
├── controller/
│   └── http/
│       ├── mod.rs
│       └── auth_controller.rs # HTTP handlers
├── routes/
│   └── external.rs            # Route definitions
└── utils/
    └── config.rs              # Configuration loading
```

## Testing Strategy

1. **Unit Tests**:
   - Password service: test hashing and verification
   - JWT service: test token generation and validation
   - User service: test validation logic

2. **Integration Tests**:
   - Repository: test database operations
   - Application services: test full flows with test database
   - Controllers: test HTTP endpoints with test server

3. **Manual Testing**:
   - Use Postman/HTTPie to test all endpoints
   - Verify tokens work with other services
   - Test error cases

## Migration Checklist

- [ ] Create database migration
- [ ] Implement model layer
- [ ] Implement repository layer
- [ ] Implement service layer
- [ ] Implement application service layer
- [ ] Implement controller layer
- [ ] Update routes
- [ ] Update main.rs
- [ ] Update Cargo.toml
- [ ] Update environment variables
- [ ] Update docker-compose.yml
- [ ] Remove Keycloak service
- [ ] Test all endpoints
- [ ] Update documentation
- [ ] Update Postman collection

