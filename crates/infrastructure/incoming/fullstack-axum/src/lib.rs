//! Fullstack incoming adapter: the HTTP API plus the `web/` frontend
//! embedded in the binary, served same-origin by Axum.
//!
//! This is the one sanctioned adapter-on-adapter composition
//! (AGENTS.md §6): it merges [`http_axum::api_router`] with an
//! embedded-asset fallback and adds nothing else — no routes of its
//! own, no business logic. The disk-serving alternative is the
//! `example` binary over `http-axum` alone (`WEB_DIST`); pick one
//! binary and delete the other (README, Frontend section).
//!
//! Assets come from `web/dist` via `rust-embed`: release builds bake
//! them into the binary (build the frontend first —
//! `just build-fullstack` orders it), debug builds read the folder
//! from disk so the dev loop stays fast. API routes live under
//! `/api`, hashed build assets under `/assets` (immutable caching),
//! and every other GET falls back to `index.html` so client-side
//! routes deep-link. Unknown `/api/*` paths always answer 404 JSON,
//! never the SPA shell. When no frontend was built before compiling,
//! the router runs API-only and says so in the log. Every route is
//! wrapped in spectro telemetry, outermost, exactly like `http-axum`.

use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get};
use rust_embed::RustEmbed;
use spectro::Metrics;

/// The built `web/` frontend, embedded at release-build time.
///
/// The folder is resolved from this crate's manifest directory, so
/// builds work from any working directory; `build.rs` guarantees the
/// directory exists (possibly empty) on a fresh clone.
#[derive(Debug, RustEmbed)]
#[folder = "$CARGO_MANIFEST_DIR/../../../../web/dist"]
struct WebAssets;

/// Builds the fullstack router: API routes plus embedded frontend,
/// with telemetry middleware outermost.
///
/// Pass the metrics handle from the spectro guard
/// (`guard.metrics()`); with `None` — console-only mode, no OTLP
/// endpoint configured — spans are still recorded and the metrics
/// instruments are simply absent. There is no `WEB_DIST`: the assets
/// are in the binary (release) or read from `web/dist` (debug).
pub fn router(metrics: Option<&Metrics>) -> Router {
    router_with_assets::<WebAssets>(metrics)
}

/// [`router`] over an arbitrary embedded asset set, so tests can use
/// fixtures instead of the real `web/dist`.
fn router_with_assets<A: RustEmbed + 'static>(metrics: Option<&Metrics>) -> Router {
    let api = http_axum::api_router();
    let app = if A::get("index.html").is_some() {
        tracing::info!("serving embedded web frontend");
        api.fallback(get(serve_asset::<A>))
    } else {
        tracing::warn!(
            "no embedded web frontend found; serving API only (build it with `just build-fullstack`)"
        );
        api.fallback(any(http_axum::not_found))
    };
    app.layer(http_axum::telemetry_layer(metrics))
}

/// Fallback handler for non-API GETs: the exact embedded asset when
/// one matches, else `index.html` so client-side routes deep-link.
///
/// Unknown `/api/*` never reaches here (`api_router` answers it),
/// but the guard stays so this handler is safe on its own. Hashed
/// assets under `assets/` are immutable; everything else — the SPA
/// shell above all — revalidates so new deploys are picked up.
async fn serve_asset<A: RustEmbed>(request: Request) -> Response {
    let path = request.uri().path().trim_start_matches('/');
    if path == "api" || path.starts_with("api/") {
        return http_axum::not_found().await.into_response();
    }
    let path = if path.is_empty() { "index.html" } else { path };
    match A::get(path) {
        Some(file) => asset_response(path, &file),
        None => match A::get("index.html") {
            Some(index) => asset_response("index.html", &index),
            None => http_axum::not_found().await.into_response(),
        },
    }
}

/// One embedded file as a response: stored mime type, cache policy
/// by path (immutable hashed assets, revalidating shell).
fn asset_response(path: &str, file: &rust_embed::EmbeddedFile) -> Response {
    let cache = if path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let content_type = HeaderValue::from_str(file.metadata.mimetype())
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    let mut response = Response::new(Body::from(file.data.clone()));
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(header::CONTENT_TYPE, content_type);
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    response
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode, header};
    use rust_embed::RustEmbed;
    use tower::ServiceExt;

    use super::router_with_assets;

    /// Fixture shaped like a Vite build: shell plus hashed asset.
    #[derive(Debug, RustEmbed)]
    #[folder = "$CARGO_MANIFEST_DIR/tests/fixtures/dist"]
    struct FixtureAssets;

    /// Fixture with no `index.html`: the never-built frontend.
    #[derive(Debug, RustEmbed)]
    #[folder = "$CARGO_MANIFEST_DIR/tests/fixtures/empty"]
    struct EmptyAssets;

    async fn get(router: axum::Router, uri: &str) -> (StatusCode, Option<String>, String) {
        let response = router
            .oneshot(Request::builder().uri(uri).body(Body::empty()).expect("valid request"))
            .await
            .expect("router responds");
        let status = response.status();
        let cache = response
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let body = to_bytes(response.into_body(), usize::MAX).await.expect("body reads");
        (status, cache, String::from_utf8_lossy(&body).into_owned())
    }

    #[tokio::test]
    async fn root_serves_embedded_index() {
        let (status, cache, body) = get(router_with_assets::<FixtureAssets>(None), "/").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("embedded spa shell"), "body: {body}");
        assert_eq!(cache.as_deref(), Some("no-cache"));
    }

    #[tokio::test]
    async fn spa_fallback_serves_index_for_client_routes() {
        let (status, cache, body) = get(router_with_assets::<FixtureAssets>(None), "/about").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("embedded spa shell"), "body: {body}");
        assert_eq!(cache.as_deref(), Some("no-cache"));
    }

    #[tokio::test]
    async fn hashed_assets_are_served_immutable() {
        let (status, cache, body) =
            get(router_with_assets::<FixtureAssets>(None), "/assets/app-abc123.js").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("console.log"), "body: {body}");
        assert!(cache.as_deref().is_some_and(|c| c.contains("immutable")), "cache: {cache:?}");
    }

    #[tokio::test]
    async fn api_health_still_answers_json() {
        let (status, _, body) = get(router_with_assets::<FixtureAssets>(None), "/api/health").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("\"status\":\"ok\""), "body: {body}");
    }

    #[tokio::test]
    async fn unknown_api_route_stays_404_json_with_frontend() {
        let (status, _, body) = get(router_with_assets::<FixtureAssets>(None), "/api/nope").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(body.contains("not_found"), "body: {body}");
        assert!(!body.contains("embedded spa shell"), "body: {body}");
    }

    #[tokio::test]
    async fn missing_index_runs_api_only() {
        let (status, _, _) = get(router_with_assets::<EmptyAssets>(None), "/").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _, body) = get(router_with_assets::<EmptyAssets>(None), "/api/health").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("\"status\":\"ok\""), "body: {body}");
    }
}
