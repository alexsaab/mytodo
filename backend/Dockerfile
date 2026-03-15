# Build stage — use latest stable Rust
FROM rust:latest AS builder

WORKDIR /app

# Copy manifests and lockfile for dependency caching
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release 2>/dev/null || true

# Build actual app
COPY . .
RUN touch src/main.rs && cargo build --release

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/taskcontrol-backend /app/taskcontrol-backend
COPY --from=builder /app/migrations /app/migrations

RUN mkdir -p /app/uploads

ENV RUST_LOG=info

EXPOSE 8080

CMD ["./taskcontrol-backend"]
