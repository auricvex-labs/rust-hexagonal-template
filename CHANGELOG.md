# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!--
How to use this file:
- Every user-facing change adds an entry under "Unreleased", in the same
  commit/PR as the change. Use the categories Added, Changed, Deprecated,
  Removed, Fixed, and Security. Write for users, not as a commit log.
- At release time, rename "Unreleased" to the version being released
  (e.g. "## [0.2.0] - 2026-12-11"), then start a fresh empty
  "Unreleased" section above it. The Release workflow copies that
  version's section into the GitHub Release notes.
- If you created your project from this template, delete the seeded
  Unreleased entries below first — they describe the template, not
  your project.
-->

## [Unreleased]

### Added

- embedded fullstack option: a `fullstack-axum` incoming adapter that
  composes the http-axum API router with the `web/` frontend baked
  into the binary at release-build time (`rust-embed` over
  `web/dist`; debug builds read the folder from disk), a
  `bins/fullstack` composition root, `docker/fullstack/` (Bun stage
  first, runtime image holds only the binary), and
  `just build-fullstack` / `just run-fullstack` with the build order
  enforced. CI builds the fullstack image and smoke-tests it — the
  runtime has no dist folder, so a served frontend proves the embed.
  The disk-served `example` binary remains; pick one and delete the
  other. See the README Frontend section.

- optional Svelte static frontend in `web/` (Svelte 5 runes, Vite,
  TypeScript strict, Tailwind CSS v4, Bun): built to static assets and
  served same-origin by the binary (`WEB_DIST`, default `web/dist`),
  with SPA deep-link fallback, immutable caching for hashed assets,
  unknown `/api/*` answering 404 JSON, and API-only mode with a clear
  log line when no build is present. Includes a two-view example app
  with a typed API client calling the new `GET /api/health` JSON
  endpoint, Vite dev proxy, `just web-*` recipes folded into `just ci`
  (skipped when `web/` is deleted), a Bun stage in the Docker image, a
  dev compose web service, and a CI Web job. Delete `web/` for an
  API-only project; see the README Frontend section.

- testcontainers-backed database tests: a dev-only
  `crates/shared/test-support` crate resolves a throwaway Postgres
  (`TEST_DATABASE_URL` when set, otherwise a shared
  `postgres:18-alpine` testcontainer with a random per-container
  password; local skip without Docker, hard failure in CI), and the
  migrations crate gains an integration test that applies and rolls
  back every migration on a fresh per-test database. CI needs no
  Postgres service.

- spectro observability integration: OTLP traces/logs/metrics
  initialised in the composition root (console-only until an
  `OTEL_EXPORTER_OTLP_ENDPOINT` is set), spectro tower middleware on
  the HTTP router, and a runnable example binary serving `/health`
  on port 8080 with graceful shutdown.

- This changelog, following Keep a Changelog; the Release workflow now
  uses the released version's section as the GitHub Release notes.

### Changed

- Removed the direct `async-trait` dependency: port and repository traits
  now return `domain::future::BoxFuture` instead of using `async fn`,
  staying object-safe (`Arc<dyn Port>`) without a
  macro crate. Implementors wrap their async block in
  `Box::pin(async move { ... })`. The SeaORM migration traits still use
  SeaORM's own `async_trait` re-export, so it remains a transitive
  dependency only.

- Consolidated GitHub workflows into one cached CI workflow (Lint, Test,
  Docker) plus weekly Audit and Release, replacing the per-stage
  Check/Test/Build/Docs workflows.

### Fixed

- Docker release image runtime base moved to `debian:trixie-slim`: the
  pinned Rust build image now links a newer glibc than bookworm ships,
  so the container exited immediately with a missing GLIBC symbol. CI
  only built the image, never ran it; the frontend work ran it.

- Updated `serde_json` to 1.0.157, fixing RUSTSEC-2026-0649,
  RUSTSEC-2026-0650, and RUSTSEC-2026-0659; updated `serde` off the
  yanked 1.0.229.
