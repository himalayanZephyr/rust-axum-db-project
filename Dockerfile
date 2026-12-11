FROM rust:1.97-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release
RUN cargo build --release --manifest-path migration/Cargo.toml

# --- Runtime ---
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# --- API image ---
FROM runtime AS api
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/axum-api /usr/local/bin/axum-api
EXPOSE 3000
CMD ["axum-api"]

# --- Migration image ---
FROM runtime AS migration
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/migration/target/release/axum-migration /usr/local/bin/axum-migration
ENTRYPOINT ["axum-migration"]
CMD ["up"]
