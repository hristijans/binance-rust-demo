# syntax=docker/dockerfile:1
# Production image for Coolify (or any Docker host). The dev image lives in ../Dockerfile.

# 1. Frontend assets. VITE_* values are baked in here, so changing the websocket host means rebuilding.
FROM node:24-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
COPY public ./public
ARG VITE_REVERB_APP_KEY
ARG VITE_REVERB_HOST
ARG VITE_REVERB_PORT=443
ARG VITE_REVERB_SCHEME=https
RUN npm run build

# 2. The application binary. Migrations are compiled into it.
FROM rust:1 AS binary
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs rustfmt.toml ./
COPY .cargo ./.cargo
COPY src ./src
COPY database ./database
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/usr/local/cargo/build \
    cargo build --release --locked

# 3. Runtime: the binary plus the directories the framework reads at run time.
FROM debian:trixie-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --home /app app

WORKDIR /app
COPY --from=binary /app/target/release/web /app/web
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
RUN mkdir -p storage/app storage/logs && chown -R app:app /app/storage

ENV APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000

USER app
EXPOSE 8000
# Serves the app. Other processes run the same binary with a command, e.g. `/app/web queue:work`.
CMD ["/app/web"]
