# Multi-stage Dockerfile for rocket-forge
# Builder: use a pinned Rust toolchain
FROM rust:1.72.0 as builder

# Create non-root user for build to reduce cache churn from root-owned files
RUN useradd -m builder
WORKDIR /home/builder

# Copy manifests first to cache dependencies
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY factories ./factories

# Build release binary (use --locked for deterministic builds)
RUN cargo build --release --locked --bin rocket-forge

# Runtime image: slim debian with libpq runtime
FROM debian:bookworm-slim

# Create non-root user
RUN useradd -m appuser

# Install runtime dependencies
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libpq5 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the compiled binary from the builder
COPY --from=builder /home/builder/target/release/rocket-forge /usr/local/bin/rocket-forge

# Ensure binary is executable
RUN chmod +x /usr/local/bin/rocket-forge

# Drop privileges
USER appuser

# Default port
EXPOSE 8000

ENTRYPOINT ["/usr/local/bin/rocket-forge"]
