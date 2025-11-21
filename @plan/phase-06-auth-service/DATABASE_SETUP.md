# Database Setup - Auth Service User Table

## Overview

The auth service uses a simple `users` table in PostgreSQL to store user credentials and metadata. This replaces the Keycloak dependency with a lightweight, focused solution.

## Schema Configuration

- **Database**: Shared Postgres database (from `DB_URL` environment variable)
- **Table**: `users` (in the default schema or service-specific schema if using schema isolation)
- **Connection**: Standard PostgreSQL connection via SQLx

## Table Schema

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

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_users_email ON users(email) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_users_uuid ON users(uuid) WHERE deleted_at IS NULL;

-- Function to automatically update updated_at timestamp
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

-- Trigger to auto-update updated_at
CREATE TRIGGER update_users_updated_at 
    BEFORE UPDATE ON users 
    FOR EACH ROW 
    EXECUTE FUNCTION update_updated_at_column();
```

## Field Descriptions

- **id**: Primary key (UUID, auto-generated)
- **uuid**: Unique identifier for external references (UUID, auto-generated, unique)
- **email**: User's email address (unique, used for login)
- **password_hash**: Argon2-hashed password (never store plaintext passwords)
- **created_at**: Timestamp when user was created
- **updated_at**: Timestamp when user was last updated (auto-updated via trigger)
- **deleted_at**: Soft delete timestamp (NULL = active, timestamp = deleted)

## Migration Setup

Migrations should be placed in `services/auth/migrations/` directory:

```
services/auth/
  migrations/
    001_create_users_table.sql
    002_add_password_reset_token.sql  # Future enhancement
```

Use SQLx migrations:
```bash
sqlx migrate add create_users_table
```

## Environment Variables

```bash
# Database connection (shared with other services)
DB_URL=postgresql://postgres:password@localhost:5432/asm_app_local

# JWT Configuration
JWT_SECRET=your-secret-key-here-change-in-production
JWT_ISSUER=http://localhost:8083
JWT_AUDIENCE=backend-api
JWT_ACCESS_TOKEN_EXPIRY_SECONDS=900  # 15 minutes
JWT_REFRESH_TOKEN_EXPIRY_SECONDS=604800  # 7 days
```

## Password Security

- Use **Argon2** for password hashing (industry standard, resistant to GPU attacks)
- Never log or return password hashes in responses
- Use secure random generation for password reset tokens
- Implement rate limiting on login attempts (future enhancement)

## Soft Delete Pattern

Users are soft-deleted by setting `deleted_at` timestamp:
- Active users: `deleted_at IS NULL`
- Deleted users: `deleted_at IS NOT NULL`
- Queries should filter: `WHERE deleted_at IS NULL`

## Verification

After creating the table:

```bash
# Connect to your database
psql -h localhost -U postgres -d asm_app_local

# List tables
\dt users

# Check table structure
\d users

# Verify indexes
\di users*
```

## Future Enhancements

Potential additions to the schema:
- `password_reset_token` and `password_reset_expires_at` for password reset flow
- `email_verified_at` for email verification
- `last_login_at` for tracking login activity
- `failed_login_attempts` and `locked_until` for account lockout
- `tenant_id` if multi-tenancy is enabled

## Backups

When backing up the database, include the `users` table:

```bash
pg_dump -U postgres -d asm_app_local -t users > users_backup.sql
```

## Troubleshooting

### Table doesn't exist
- Run migrations: `sqlx migrate run` (or via application startup)
- Check migration files are in `services/auth/migrations/`

### Connection errors
- Verify `DB_URL` is correct
- Ensure PostgreSQL is running and accessible
- Check network connectivity from Docker containers

### Password hash issues
- Ensure `argon2` crate is properly configured
- Verify password hashing parameters (time_cost, memory_cost, parallelism)
