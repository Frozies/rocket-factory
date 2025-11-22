# Multi-stage Dockerfile for Rocket 0.5 + SQLx (Postgres) API
# Builder stage: use a pinned Rust toolchain image
FROM rust:1.91-bullseye AS builder

# Install system packages required to build SQLx with Postgres
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
       libpq-dev build-essential pkg-config libssl-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the generated sample service (used by integration test) into the build context
COPY tmp/generated_test/Cargo.toml ./
COPY tmp/generated_test/src ./src

# Build the sample service binary (blogservice)
RUN cargo build --release --bin blogservice

# Runtime stage: minimal Debian with libpq for Postgres runtime
FROM debian:12-slim

# Install runtime dependencies
RUN apt-get update \
    && apt-get install -y --no-install-recommends libpq5 ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN groupadd -r app && useradd -r -g app app
WORKDIR /app

# Copy built blogservice binary from builder
COPY --from=builder /app/target/release/blogservice /app/blogservice
RUN chown app:app /app/blogservice

USER app

# Expose port used by the generated API
EXPOSE 8000

# Default command: run the generated sample service which mounts /users and /posts
CMD ["/app/blogservice"]
