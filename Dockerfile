# syntax=docker/dockerfile:1
FROM node:22-bookworm-slim AS frontend-build
WORKDIR /build/frontend
COPY frontend/package*.json ./
RUN npm ci
COPY frontend/ ./
RUN npm run build

FROM rust:1-bookworm AS backend-build
WORKDIR /build/backend
COPY backend/ ./
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/build/backend/target \
    cargo build --release --locked && cp target/release/filmquiz /usr/local/bin/filmquiz

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* && useradd --system --uid 10001 --create-home filmquiz
WORKDIR /app
COPY --from=backend-build /usr/local/bin/filmquiz /app/filmquiz
COPY --from=frontend-build /build/frontend/dist /app/frontend
ENV BIND_ADDRESS=0.0.0.0:3000 FRONTEND_DIR=/app/frontend
USER filmquiz
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=3s --start-period=15s CMD curl --fail http://127.0.0.1:3000/api/health || exit 1
CMD ["/app/filmquiz"]
