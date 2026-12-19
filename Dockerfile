# syntax=docker/dockerfile:1
# Deux images : `api` (serveur Axum) et `web` (Caddy et le frontend).

FROM rust:1-slim-trixie AS api-build
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p distrup-api -p distrup-importer \
    && cp target/release/distrup-api target/release/distrup-import /usr/local/bin/

FROM rust:1-slim-trixie AS web-build
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add wasm32-unknown-unknown
ARG TRUNK_VERSION=0.22.2
ARG TRUNK_SHA256=26fca8a9952e46cd7d8b8b9a2e2c1786c090fc14b8e10b6678ab4d0f9f1a385f
RUN curl -sSfL -o /tmp/trunk.tar.gz "https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-x86_64-unknown-linux-gnu.tar.gz" \
    && echo "${TRUNK_SHA256}  /tmp/trunk.tar.gz" | sha256sum --check \
    && tar -xzf /tmp/trunk.tar.gz -C /usr/local/bin trunk
WORKDIR /src
COPY . .
ENV DISTRUP_API_URL=/api/v1
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    --mount=type=cache,target=/root/.cache/trunk \
    cd apps/web && trunk build --release --locked

FROM node:24-slim AS web-shell
WORKDIR /src
COPY scripts ./scripts
COPY fixtures ./fixtures
COPY --from=web-build /src/apps/web/dist ./apps/web/dist
RUN node scripts/prerender.mjs --shell

FROM caddy:2-alpine AS web
COPY docker/Caddyfile /etc/caddy/Caddyfile
COPY --from=web-shell /src/apps/web/dist /srv

FROM debian:trixie-slim AS api
RUN useradd --system --no-create-home distrup
COPY --from=api-build /usr/local/bin/distrup-api /usr/local/bin/distrup-import /usr/local/bin/
USER distrup
ENV BIND_ADDR=0.0.0.0:3000
EXPOSE 3000
ENTRYPOINT ["distrup-api"]
CMD ["serve"]
