# syntax=docker/dockerfile:1

# The web app, built with Bun.
FROM oven/bun:1.5.0 AS web
WORKDIR /web
COPY web/package.json web/bun.lock ./
RUN bun install --frozen-lockfile
COPY web/ ./
RUN bun run build

# The person detector's model: the weights of D-FINE-N (Apache-2.0) from its Hugging Face port at a pinned revision,
# checked by SHA-256, exported to ONNX. The file fits every platform, so it is made once, on the builder's own.
FROM --platform=$BUILDPLATFORM python:3.14.11-slim-trixie AS model
WORKDIR /model
RUN pip install --no-cache-dir --index-url https://download.pytorch.org/whl/cpu torch==2.16.0 \
  && pip install --no-cache-dir transformers==5.27.1 onnx==1.24.0
COPY scripts/export_detector.py ./
RUN python -I export_detector.py dfine-n-coco.onnx

# The server, with the web app embedded. ONNX Runtime links in statically and needs the C++ library.
FROM rust:1.100.1-slim-trixie AS server
RUN apt-get update \
  && apt-get install --yes --no-install-recommends g++ \
  && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY assets/siren.mp3 ./assets/
COPY --from=web /web/dist ./web/dist
RUN cargo build --release --locked

# The image: the binary, the person detector's model, FFmpeg for the detectors and clips, curl for the health check.
FROM debian:trixie-20261218-slim
RUN apt-get update \
  && apt-get install --yes --no-install-recommends ca-certificates curl ffmpeg \
  && rm -rf /var/lib/apt/lists/* \
  && useradd --uid 10001 --user-group --home-dir /data --create-home sentinela
COPY --from=server /src/target/release/sentinela /usr/local/bin/sentinela
COPY --from=model /model/dfine-n-coco.onnx /usr/local/share/sentinela/dfine-n-coco.onnx
COPY models/coco-labels.txt /usr/local/share/sentinela/coco-labels.txt
USER sentinela
WORKDIR /data
# The database and the recordings live in /data: mount a volume there. 9464 serves /metrics for Prometheus only.
ENV SENTINELA_PORT=8080 \
  SENTINELA__STORAGE__DATA_DIR=/data
EXPOSE 8080 9464
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD curl --fail --silent --show-error http://127.0.0.1:8080/health || exit 1
ENTRYPOINT ["/usr/local/bin/sentinela"]
