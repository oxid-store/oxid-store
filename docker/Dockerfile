# ==============================================================================
# OxidStore — Multi-stage Production Dockerfile (Docker-first + cargo-chef)
# ==============================================================================

# ------------------------------------------------------------------------------
# Stage 1a: Admin SPA Builder (Vue 3 + TypeScript -> admin/dist)
# ------------------------------------------------------------------------------
FROM node:22-alpine AS admin-builder
WORKDIR /app/admin
COPY admin/package*.json ./
RUN npm ci || npm install
COPY admin/ ./
RUN npm run build

# ------------------------------------------------------------------------------
# Stage 1b: Storefront SPA Builder (Vue 3 + TypeScript -> storefront/dist)
# ------------------------------------------------------------------------------
FROM node:22-alpine AS storefront-builder
WORKDIR /app/storefront
COPY storefront/package*.json ./
RUN npm ci || npm install
COPY storefront/ ./
RUN npm run build

# ------------------------------------------------------------------------------
# Stage 2: Base cargo-chef (cache inteligente de dependências Rust)
# ------------------------------------------------------------------------------
FROM lukemathwalker/cargo-chef:latest-rust-1-bookworm AS chef
WORKDIR /app/core

# ------------------------------------------------------------------------------
# Stage 3: Planner — gera recipe.json a partir dos Cargo.toml / Cargo.lock
# ------------------------------------------------------------------------------
FROM chef AS planner
COPY core/ ./
RUN cargo chef prepare --recipe-path recipe.json

# ------------------------------------------------------------------------------
# Stage 4: Builder — compila dependências em cache e depois o binário release
# ------------------------------------------------------------------------------
FROM chef AS builder
COPY --from=planner /app/core/recipe.json recipe.json

# Compila apenas as dependências (camada altamente cacheável)
RUN cargo chef cook --release --recipe-path recipe.json

# Copia código-fonte do core e estáticos do admin e storefront (para rust-embed)
COPY core/ ./
COPY --from=admin-builder /app/admin/dist /app/admin/dist
COPY --from=storefront-builder /app/storefront/dist /app/storefront/dist

# Compila o binário final otimizado
RUN cargo build --release --bin oxidstore-cli

# ------------------------------------------------------------------------------
# Stage 5: Runtime — imagem final enxuta sem toolchain Rust
# ------------------------------------------------------------------------------
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    curl \
    # pg_dump e pg_restore 17, para os backups (o Debian bookworm só traz o 15)
    && install -d /usr/share/postgresql-common/pgdg \
    && curl -fsSo /usr/share/postgresql-common/pgdg/apt.postgresql.org.asc https://www.postgresql.org/media/keys/ACCC4CF8.asc \
    && echo "deb [signed-by=/usr/share/postgresql-common/pgdg/apt.postgresql.org.asc] https://apt.postgresql.org/pub/repos/apt bookworm-pgdg main" > /etc/apt/sources.list.d/pgdg.list \
    && apt-get update && apt-get install -y --no-install-recommends postgresql-client-17 \
    && rm -rf /var/lib/apt/lists/*

# Usuário não-root dedicado para segurança em produção
RUN useradd --create-home --shell /bin/bash --uid 10001 oxidstore

WORKDIR /app

# Diretórios de volumes persistentes (storage e plugins Wasm)
RUN mkdir -p /data/storage/media /data/storage/plugins /data/storage/themes /data/storage/logs \
    && chown -R oxidstore:oxidstore /app /data

COPY --from=builder --chown=oxidstore:oxidstore /app/core/target/release/oxidstore-cli /app/oxidstore
COPY --from=builder --chown=oxidstore:oxidstore /app/core/config /app/config
COPY --chown=oxidstore:oxidstore docs /app/docs

USER oxidstore

ENV LOCO_ENV=production \
    APP_PORT=5150 \
    STORAGE_PATH=/data/storage \
    RUST_LOG=info

EXPOSE 5150

HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -fsS http://localhost:5150/_health || exit 1

ENTRYPOINT ["/app/oxidstore"]
CMD ["start"]
