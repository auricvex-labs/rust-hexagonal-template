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

- Updated `serde_json` to 1.0.157, fixing RUSTSEC-2026-0649,
  RUSTSEC-2026-0650, and RUSTSEC-2026-0659; updated `serde` off the
  yanked 1.0.229.
