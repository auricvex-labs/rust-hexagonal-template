# syntax=docker/dockerfile:1

# Container image for the `fullstack` binary (bins/fullstack): the API
# plus the web/ frontend embedded in the binary at release-build time.
#
# Two targets:
#   - dev:     toolchain + cargo-watch, used by dev.compose.yml. No source is
#              baked in — compose bind-mounts the repository at /app, and
#              debug builds read web/dist from disk instead of embedding.
#   - release: production image (the default target). The Bun stage builds
#              web/ first, its dist is copied into the Rust build context
#              before `cargo build --release`, and the runtime image holds
#              only the binary — no dist folder, no WEB_DIST.
#
# Template convention: one folder per binary under docker/, named after the
# binary in bins/. To add another binary, copy this folder to docker/<name>/
# and replace `example` everywhere (package name, binary path, compose
# service/credentials).

# MSRV is 1.100 (clippy.toml). The build image is pinned to match; it also
# keeps cargo-chef/cargo-watch installable, whose dependencies require a
# newer rustc than older MSRVs did.
ARG RUST_VERSION=1.100
# Bun version for the web/ frontend stage; keep in sync with the CI Web
# job pin (oven-sh/setup-bun) so local, CI, and image builds match.
ARG BUN_VERSION=1.4.5

# ── dev ──────────────────────────────────────────────────────────────────────

# Development toolchain. Source comes from the bind mount, so this stage only
# provides rustc and cargo-watch for the rebuild-on-save loop.
FROM rust:${RUST_VERSION} AS dev
RUN cargo install cargo-watch --locked
WORKDIR /app
# Conventional port of the incoming adapter (http-axum); keep in sync with
# the port mapping in dev.compose.yml.
EXPOSE 8080
CMD ["cargo", "watch", "-x", "run -p fullstack"]

# ── web ──────────────────────────────────────────────────────────────────────

# Builds the Svelte frontend in web/ into static assets. The builder
# stage copies dist/ into the Rust build context before compiling, so
# rust-embed bakes it into the binary; the runtime image never sees it.
FROM oven/bun:${BUN_VERSION} AS web
WORKDIR /app/web
# Manifests first: the install layer caches until the lockfile changes.
COPY web/package.json web/bun.lock ./
RUN bun install --frozen-lockfile
COPY web/ ./
RUN bun run build

# ── release ──────────────────────────────────────────────────────────────────

# cargo-chef plans the dependency graph so dependencies compile in their own
# layer, cached until Cargo.lock changes.
FROM rust:${RUST_VERSION} AS chef
RUN cargo install cargo-chef --locked
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json .
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
# The embed step reads web/dist at compile time (.dockerignore keeps the
# host's dist out of the context), so the Bun stage's fresh build must
# land here before cargo runs — build order is the whole point.
COPY --from=web /app/web/dist /app/web/dist
# --locked keeps the build reproducible against the committed Cargo.lock.
RUN cargo build --release --locked --package fullstack

# Minimal runtime: glibc matches the rust build image (trixie); TLS root
# certificates for outgoing HTTPS via rustls-native-certs.
FROM debian:trixie-slim AS release
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home app
COPY --from=builder /app/target/release/fullstack /usr/local/bin/fullstack
USER app
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/fullstack"]
