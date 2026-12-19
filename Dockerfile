# syntax=docker/dockerfile:1

# The web app, built with Bun.
FROM oven/bun:1.5.0 AS web
WORKDIR /web
COPY web/package.json web/bun.lock ./
RUN bun install --frozen-lockfile
COPY web/ ./
RUN bun run build

# The server, with the web app embedded.
FROM rust:1.100.1-slim-trixie AS server
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY --from=web /web/dist ./web/dist
RUN cargo build --release --locked

# The image: the binary, FFmpeg for clips, curl for the health check.
FROM debian:trixie-20261218-slim
RUN apt-get update \
  && apt-get install --yes --no-install-recommends ca-certificates curl ffmpeg \
  && rm -rf /var/lib/apt/lists/* \
  && useradd --uid 10001 --user-group --home-dir /data --create-home sentinela
COPY --from=server /src/target/release/sentinela /usr/local/bin/sentinela
USER sentinela
WORKDIR /data
# The database and the recordings live in /data: mount a volume there. 9464 serves /metrics for Prometheus only.
ENV SENTINELA_PORT=8080 \
  SENTINELA__STORAGE__DATA_DIR=/data
EXPOSE 8080 9464
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD curl --fail --silent --show-error http://127.0.0.1:8080/health || exit 1
ENTRYPOINT ["/usr/local/bin/sentinela"]
