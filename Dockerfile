# Multi-stage Dockerfile for Rocket 0.5 + SQLx (Postgres) API
# Builder stage: use a pinned Rust toolchain image
FROM rust:1.91-bullseye AS builder

# Install system packages required to build SQLx with Postgres
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
       libpq-dev build-essential pkg-config libssl-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Cache cargo registry and build dependencies layer
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Build in release mode the generator server
RUN cargo build --release --bin generator_server

# Runtime stage: minimal Debian with libpq for Postgres runtime
FROM debian:12-slim

# Install runtime dependencies
RUN apt-get update \
    && apt-get install -y --no-install-recommends libpq5 ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN groupadd -r app && useradd -r -g app app
WORKDIR /app

# Copy generator_server binary from builder
COPY --from=builder /app/target/release/generator_server /app/generator_server
RUN chown app:app /app/generator_server

USER app

# Expose port used by the generated API
EXPOSE 8000

# Default command
CMD ["/app/generator_server"]
