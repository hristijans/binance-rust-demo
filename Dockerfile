FROM rust:latest

RUN rustup component add rustfmt clippy

ARG UID=1000
ARG GID=1000

RUN apt-get update \
 && apt-get install -y --no-install-recommends git curl ca-certificates pkg-config libssl-dev postgresql-client \
 && curl -fsSL https://deb.nodesource.com/setup_lts.x | bash - \
 && apt-get install -y --no-install-recommends nodejs \
 && rm -rf /var/lib/apt/lists/*

# Run as a host-matching user so files created in the bind mount aren't root-owned
RUN (getent group ${GID} || groupadd -g ${GID} dev) \
 && useradd -m -u ${UID} -g ${GID} -s /bin/bash dev \
 && mkdir -p /usr/local/cargo /usr/local/rustup /app \
 && chown -R ${UID}:${GID} /usr/local/cargo /usr/local/rustup /app

USER dev
ENV PATH="/home/dev/.laravel/bin:${PATH}"

# Official Laravel CLI installer (installs to ~/.laravel/bin)
RUN curl -fsSL https://laravel.com/install.sh | sh

WORKDIR /app
