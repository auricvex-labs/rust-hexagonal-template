# rust-hexagonal-template

A Rust workspace template implementing hexagonal architecture (ports and
adapters), on Rust edition 2024. The domain stays pure, adapters implement
ports, and only the binaries wire everything together. An optional Svelte
static frontend in `web/` is served same-origin by the binary; delete it
and the project is API-only.

## Layout

| Crate | Role |
|---|---|
| `crates/domain` | Pure domain: entities, value objects, ports. Depends on nothing. |
| `crates/application` | Application services and use cases, built on domain ports. |
| `crates/infrastructure/incoming/http-axum` | Incoming adapter: HTTP API via axum, frontend served from disk (`WEB_DIST`). |
| `crates/infrastructure/incoming/fullstack-axum` | Incoming adapter: same API, frontend embedded in the binary (release builds). |
| `crates/infrastructure/outgoing/seaorm-postgres` | Outgoing adapter: Postgres persistence via SeaORM. |
| `crates/shared/migrations` | Database migrations (SeaORM). |
| `crates/shared/test-support` | Dev-only: throwaway Postgres for DB-backed tests (testcontainers). Never linked into a binary. |
| `bins/example` | Composition root: API + frontend from disk (`WEB_DIST`). |
| `bins/fullstack` | Composition root: API + frontend embedded in the binary. Pick one binary, delete the other. |
| `web/` | Optional frontend: Svelte 5 + Vite + Tailwind, built to static assets the binary serves same-origin. Deletable. |

Dependencies are declared once in the root `Cargo.toml`
`[workspace.dependencies]` and inherited by member crates. Features are
configured there only.

## Requirements

- Rust stable 1.100+ (MSRV, see `clippy.toml`)
- Nightly toolchain with rustfmt, for formatting (`rustfmt.toml` enables
  unstable options)
- [`just`](https://github.com/casey/just) — the task runner
- [Bun](https://bun.sh) 1.4.5+ — only for the optional `web/` frontend
- Docker — only for the DB-backed tests, and only if you don't set
  `TEST_DATABASE_URL` (see Development)

## Getting started

If you created your project from this template, rename it first:

```bash
scripts/rename.sh my-service
```

This renames the template to your project name everywhere it appears.
Then run `just ci` to verify and commit the rename. Also clear the
seeded entries under `Unreleased` in `CHANGELOG.md` — they describe
the template, not your project.

```bash
git clone https://github.com/auricvex-labs/rust-hexagonal-template.git
cd rust-hexagonal-template

just setup        # toolchains, clippy, sea-orm-cli, bun check
just ci           # full verification gate: fmt-check, clippy, test, doc, web
just build        # build the whole workspace
cargo run -p example   # serves /health on :8080 (wire your adapters there)
just build-fullstack   # web build + release binary with frontend embedded
```

Both binaries serve a `/health` route through their incoming adapter;
construct the outgoing adapters and inject them into the application
layer to build on it. They differ only in how the frontend ships:
from disk (`example`) or embedded (`fullstack`) — see Frontend.

## Frontend (optional)

`web/` is a Svelte 5 (runes) + Vite + TypeScript + Tailwind CSS v4
single-page app, built to static assets and served by the Rust binary
from the same origin — no separate frontend deploy, no CORS, no BFF.
API routes live under `/api`; every other path falls back to
`index.html` so client routes deep-link, while unknown `/api/*` paths
answer 404 JSON. The example app has two views (Home, About) with
minimal history routing and a status card that calls `GET /api/health`
through the typed client in `web/src/lib/api.ts`.

Development, two terminals:

```bash
cargo run -p example   # Rust API on :8080
just web-dev           # Vite on :5173, proxying /api and /health to :8080
```

Open <http://localhost:5173>. The proxy target is `API_PROXY_TARGET`
(default `http://localhost:8080`); the dev compose stack sets it to the
app service and serves the UI on :5173 too. Client code always uses
relative `/api/...` paths, in dev and production alike.

Production: `just web-build` writes `web/dist`; the binary serves it
when `WEB_DIST` points at it (default `web/dist` relative to the
working directory; the Docker image builds the frontend in its Bun
stage and sets `WEB_DIST=/app/web/dist`). Hashed assets under `/assets`
are cached immutably, `index.html` revalidates. If no built frontend is
found, the binary logs a warning and serves API-only — `/` 404s,
`/api/health` still answers.

Adding a page: create `web/src/lib/pages/<Name>.svelte`, register it in
the route map in `web/src/App.svelte`, link to it. Adding an API call:
add the endpoint in the http-axum adapter, then a typed function in
`web/src/lib/api.ts` mirroring the payload type by hand — update both
sides in the same commit. Auth fits the same-origin shape: the server
sets an `httpOnly` session cookie and the browser sends it with every
`/api` call; there is no token handling in client code. Never put
secrets in client code or `VITE_*` variables — everything in `web/`
ships to the browser.

Embedded option (`fullstack`): the `fullstack-axum` adapter composes
the same API router with the frontend baked into the binary at
release-build time (`rust-embed` over `web/dist`; debug builds read
the folder from disk). `just build-fullstack` runs the web build
first, then the release compile — build order matters, the embed
step reads whatever `web/dist` holds at compile time. The result is
one self-contained binary: no `WEB_DIST`, no dist folder to ship,
frontend and API versioned atomically, at the cost of the dist size
added to the binary and a binary rebuild for every frontend change.
`docker/fullstack/` mirrors this (Bun stage first, runtime image
holds only the binary, trixie-slim, non-root); CI builds that image
and smoke-tests it, which proves the embed because the runtime has
no dist to fall back to. Pick embedded for single-binary deploys;
pick the disk-served `example` when the frontend should update
without recompiling Rust. Delete the binary, adapter, and docker
folder you don't use.

Removing the frontend entirely: delete `web/`, `bins/fullstack`,
`crates/infrastructure/incoming/fullstack-axum`, `docker/fullstack/`,
the `web` stage and its `COPY`/`ENV` lines in
`docker/example/Dockerfile`, the `web` services in the dev compose
files, and the Web job in CI. `just ci` skips the frontend gate
automatically when `web/` is absent, and the `example` binary runs
API-only.

## Development

- `just ci` is the gate: formatting (nightly rustfmt), clippy (pedantic,
  deny-level), tests, docs, and the web gate (`just web-ci`: svelte-check,
  prettier + eslint, vitest, licence check, production build; skipped
  when `web/` is deleted). Everything must pass.
- `just audit` — audit dependencies against the RustSec advisory DB.
- `just licenses` — check dependency licenses against `deny.toml`
  (cargo-deny). New dependencies must pass it; see `AGENTS.md` §8.
- `just fmt` / `just clippy-fix` — auto-fix formatting and clippy findings.
- Files stay at or under 350 code lines. No `unwrap()`, `expect()`,
  `panic!`, or `println!` in production code. Public items must be
  documented. See `AGENTS.md` for the binding rules.
- Docker: `docker/example/Dockerfile` and `docker/fullstack/Dockerfile`,
  build context is always the repo root. `just build` builds the
  workspace; CI builds both images and runs the fullstack one as the
  embed proof. The Release workflow pushes the `example` image to
  GHCR; point it at `fullstack` if that is the binary you kept.
- DB-backed tests run against a real, throwaway Postgres provided by
  `crates/shared/test-support` (dev-dependency only, never in a binary):
  with Docker running they start a shared `postgres:18-alpine`
  testcontainer automatically — that is also how CI runs them, no
  Postgres service needed — or set `TEST_DATABASE_URL` to a disposable
  Postgres you already run (the account needs `CREATEDB` plus
  `CONNECT` on its `postgres` maintenance database; tests create
  and drop their own random-named databases on it). Locally without
  Docker and without the variable, DB tests skip with a notice; in CI
  they hard-fail instead of skipping. Leaked test containers are
  labelled `rust-hexagonal-template.test-db=true`; prune them with
  `docker rm -fv $(docker ps -aq --filter label=rust-hexagonal-template.test-db=true)`.

## Observability

Telemetry is [spectro](https://crates.io/crates/spectro): traces, logs,
and metrics via OTLP, initialised in the composition root before
anything else logs, with spectro's tower middleware on the HTTP router
(one span per request, request-duration histogram, active-requests
gauge). With no endpoint configured it is console-only and says so in
the log; set the standard variables to export:

```bash
OTEL_EXPORTER_OTLP_ENDPOINT=https://otel.example.com:4318 \
OTEL_EXPORTER_OTLP_HEADERS="Authorization=Bearer <token>" \
ENVIRONMENT=production \
cargo run -p example
```

Domain and application crates never depend on spectro — observability
lives in the composition root and infrastructure adapters. A failed
telemetry init exits 2 rather than serving without observability.
Browser telemetry is deliberately not wired: the frontend sends no
spans, server-side request spans are the whole picture.

## CI

Consolidated workflows in `.github/workflows/`, kept few and cached so
they stay fast and cheap on Actions minutes: CI (Lint = nightly fmt,
clippy, docs, licenses; Test; Web = svelte-check, lint, vitest,
licenses, build; Docker with layer cache, building `web/` inside both
images and smoke-testing the embedded fullstack one), Audit (weekly
cargo-audit), and Release (manual dispatch, or
automatically on `v*` tags — it creates the GitHub Release with the
binary and pushes the Docker image to GHCR). Dependabot updates cargo,
bun (`web/`), and GitHub Actions dependencies weekly.

## Changelog

Notable changes are recorded in [CHANGELOG.md](CHANGELOG.md)
(Keep a Changelog format). Every user-facing change adds an entry
under `Unreleased` in the same PR; at release time that section is
renamed to the version being released, and the Release workflow
copies it into the GitHub Release notes.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Please read the
[Code of Conduct](CODE_OF_CONDUCT.md) before contributing.

## Security

See [SECURITY.md](SECURITY.md). Do not open a public issue for a
vulnerability; use private vulnerability reporting or email.

## License

Dual-licensed under MIT or Apache-2.0, at your option: see
[LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
