# syntax=docker/dockerfile:1.7

ARG RUST_VERSION=1.83
ARG APP_NAME=permission

FROM rust:${RUST_VERSION}-alpine AS chef
RUN apk add --no-cache build-base pkgconfig openssl-dev clang ca-certificates curl
RUN cargo install cargo-chef --locked
WORKDIR /app

FROM chef AS planner
COPY Cargo.toml Cargo.toml
COPY services/permission/Cargo.toml services/permission/Cargo.toml
COPY services/assessment/Cargo.toml services/assessment/Cargo.toml
COPY services/auth/Cargo.toml services/auth/Cargo.toml
COPY crates crates
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
ARG APP_NAME=permission
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY Cargo.toml Cargo.toml
COPY services/permission/Cargo.toml services/permission/Cargo.toml
COPY services/assessment/Cargo.toml services/assessment/Cargo.toml
COPY services/auth/Cargo.toml services/auth/Cargo.toml
COPY crates crates
COPY services/permission services/permission
# Debug: print source being compiled inside the image to confirm build context
RUN echo '=== DEBUG: services/permission/src/main.rs (first 120 lines) ===' && \
    sed -n '1,120p' services/permission/src/main.rs || true
# Force a fresh final build without cache mounts (to avoid stale artifacts)
RUN cargo build --release --bin ${APP_NAME}

FROM alpine:3.20 AS runtime
ARG APP_NAME=permission
RUN addgroup -S app && adduser -S -G app -u 10001 app
WORKDIR /app

# Copy binary only
COPY --from=builder /app/target/release/${APP_NAME} /app/${APP_NAME}

# Minimal runtime deps
RUN apk add --no-cache ca-certificates curl

# Env-driven port (health paths/timings are fixed across services)
# SERVICE_PORT should be set via docker-compose.yml or runtime environment
ENV SERVICE_NAME=${APP_NAME}

# Don't switch user yet - run as root to debug
# USER app

HEALTHCHECK --interval=10s --timeout=2s --start-period=10s --retries=3 \
    CMD sh -c 'curl -f http://localhost:${SERVICE_PORT:-8082}/health || exit 1'

# Enable richer logs by default inside the container for debugging
ENV APP_NAME=permission RUST_LOG=info RUST_BACKTRACE=1
# Run via shell so we can log exit status; keep container alive for inspection if it exits
CMD ["sh", "-lc", "echo \"Starting ${SERVICE_NAME:-permission}\"; /app/permission; status=$?; echo \"Process exited with status: $status\"; sleep 600"]
