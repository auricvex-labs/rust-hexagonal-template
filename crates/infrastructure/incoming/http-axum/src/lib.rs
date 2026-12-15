//! HTTP API layer built on Axum: routes, handlers, and request/response
//! types. The only entry point for external traffic.
//!
//! Every route is wrapped in spectro's [`TelemetryLayer`]: one server
//! span per request (incoming `traceparent` honoured, so traces continue
//! across services), plus the `http.server.request.duration` histogram
//! and `http.server.active_requests` gauge when the composition root
//! passes a metrics handle. Handler logs land inside the request span,
//! so they carry its trace and span IDs.
//!
//! The optional Svelte frontend in `web/` is served from the same origin:
//! API routes live under `/api`, hashed build assets under `/assets`
//! (immutable caching), and every other GET falls back to `index.html`
//! so client-side routes deep-link. Unknown `/api/*` paths always answer
//! 404 JSON, never the SPA shell. When no built frontend is present the
//! router runs API-only and says so in the log.
//!
//! The one sanctioned adapter-on-adapter composition (AGENTS.md §6):
//! `fullstack-axum` builds on [`api_router`], [`telemetry_layer`], and
//! [`not_found`] to serve the same API with the frontend embedded in
//! the binary instead of read from disk. No other adapter may depend
//! on this crate.

use std::path::Path;

use axum::http::{HeaderValue, StatusCode, header};
use axum::routing::{any, get};
use axum::{Json, Router};
use serde::Serialize;
use spectro::Metrics;
use spectro::tower::TelemetryLayer;
use tower::ServiceBuilder;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;

/// Builds the HTTP router with telemetry middleware applied.
///
/// Pass the metrics handle from the spectro guard
/// (`guard.metrics()`); with `None` — console-only mode, no OTLP
/// endpoint configured — the layer still records spans and the metrics
/// instruments are simply absent.
///
/// `web_dist` is the built frontend directory (`web/dist` by default,
/// resolved by the composition root). When it is `None`, or it contains
/// no `index.html`, the router serves the API only: `/` and unknown
/// routes answer 404 JSON instead of the SPA shell.
pub fn router(metrics: Option<&Metrics>, web_dist: Option<&Path>) -> Router {
    let api = api_router();

    let app = if let Some(dist) = web_dist.filter(|dist| dist.join("index.html").is_file()) {
        tracing::info!(dist = %dist.display(), "serving web frontend");
        // Vite fingerprints everything under assets/, so those URLs
        // are immutable; index.html (and anything else the fallback
        // serves) must revalidate so new deploys are picked up.
        let assets = ServiceBuilder::new()
            .layer(SetResponseHeaderLayer::overriding(
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=31536000, immutable"),
            ))
            .service(ServeDir::new(dist.join("assets")));
        let spa = ServiceBuilder::new()
            .layer(SetResponseHeaderLayer::overriding(
                header::CACHE_CONTROL,
                HeaderValue::from_static("no-cache"),
            ))
            .service(ServeDir::new(dist).fallback(ServeFile::new(dist.join("index.html"))));
        api.nest_service("/assets", assets).fallback_service(spa)
    } else {
        tracing::warn!(
            "no built web frontend found; serving API only (build it with `just web-build`, or set WEB_DIST)"
        );
        api.fallback(any(not_found))
    };

    app.layer(telemetry_layer(metrics))
}

/// The API routes without any frontend serving: `/health`,
/// `/api/health`, and 404 JSON for unknown `/api/*` paths.
///
/// This is the composition seam for `fullstack-axum` (the AGENTS.md §6
/// exception): it merges this router with its embedded-asset fallback
/// so both binaries serve byte-identical API behaviour. Callers add
/// their own fallback and [`telemetry_layer`].
pub fn api_router() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/health", get(api_health))
        // Unknown API paths are API errors, not SPA routes: they must
        // never fall through to an index.html fallback.
        .route("/api", any(not_found))
        .route("/api/{*rest}", any(not_found))
}

/// Spectro telemetry middleware for the HTTP adapters.
///
/// One server span per request, plus duration/active-request metrics
/// when the composition root passes a metrics handle (`None` in
/// console-only mode). Shared so `fullstack-axum` instruments
/// identically.
pub fn telemetry_layer(metrics: Option<&Metrics>) -> TelemetryLayer {
    let mut layer = TelemetryLayer::new();
    if let Some(metrics) = metrics {
        layer = layer.with_metrics(metrics);
    }
    layer
}

/// Liveness probe: the process is up and serving. Keep it dependency-
/// free; readiness checks that touch the database belong on a separate
/// route so a database outage does not restart-loop the container.
async fn health() -> &'static str {
    tracing::info!("health check");
    "ok"
}

/// JSON health payload for the web frontend's status card. Transport
/// type (§7): it mirrors what the client renders, nothing more.
#[derive(Debug, Serialize)]
struct HealthResponse {
    /// Always `"ok"` while the process serves.
    status: &'static str,
    /// Workspace version of the serving binary.
    version: &'static str,
}

/// API health check consumed by the frontend through its typed client.
async fn api_health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok", version: env!("CARGO_PKG_VERSION") })
}

/// JSON error payload for unknown routes.
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    /// Machine-readable error code.
    pub error: &'static str,
}

/// 404 JSON for unknown routes.
///
/// Unknown `/api/*` paths (and, in API-only mode, everything else)
/// answer JSON, so API clients and the frontend see a real error
/// instead of an HTML shell they would try to parse as data. Public
/// for `fullstack-axum`'s API-only fallback (AGENTS.md §6 exception).
pub async fn not_found() -> (StatusCode, Json<ErrorResponse>) {
    (StatusCode::NOT_FOUND, Json(ErrorResponse { error: "not_found" }))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode, header};
    use tower::ServiceExt;

    use super::router;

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

    /// A throwaway dist directory shaped like a Vite build.
    fn fake_dist(name: &str) -> PathBuf {
        let nanos =
            SystemTime::now().duration_since(UNIX_EPOCH).expect("clock after epoch").as_nanos();
        let dist = std::env::temp_dir()
            .join(format!("http-axum-test-{name}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(dist.join("assets")).expect("create dist");
        fs::write(dist.join("index.html"), "<html>spa shell</html>").expect("write index");
        fs::write(dist.join("assets/app-abc123.js"), "console.log(1)").expect("write asset");
        dist
    }

    #[tokio::test]
    async fn health_returns_ok() {
        let (status, _, body) = get(router(None, None), "/health").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, "ok");
    }

    #[tokio::test]
    async fn api_health_returns_json_status_and_version() {
        let (status, _, body) = get(router(None, None), "/api/health").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("\"status\":\"ok\""), "body: {body}");
        assert!(body.contains("\"version\":"), "body: {body}");
    }

    #[tokio::test]
    async fn unknown_api_route_returns_404_json() {
        let (status, _, body) = get(router(None, None), "/api/nope").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(body.contains("not_found"), "body: {body}");
    }

    #[tokio::test]
    async fn api_only_mode_root_returns_404() {
        let (status, _, _) = get(router(None, None), "/").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn missing_dist_runs_api_only() {
        let missing = std::env::temp_dir().join("http-axum-test-definitely-missing-dist");
        let (status, _, _) = get(router(None, Some(&missing)), "/").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _, _) = get(router(None, Some(&missing)), "/api/health").await;
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn spa_fallback_serves_index_for_client_routes() {
        let dist = fake_dist("spa");
        let (status, cache, body) = get(router(None, Some(&dist)), "/about").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("spa shell"), "body: {body}");
        assert_eq!(cache.as_deref(), Some("no-cache"));
        let _ = fs::remove_dir_all(&dist);
    }

    #[tokio::test]
    async fn hashed_assets_are_served_immutable() {
        let dist = fake_dist("assets");
        let (status, cache, body) = get(router(None, Some(&dist)), "/assets/app-abc123.js").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("console.log"), "body: {body}");
        assert!(cache.as_deref().is_some_and(|c| c.contains("immutable")), "cache: {cache:?}");
        let _ = fs::remove_dir_all(&dist);
    }

    #[tokio::test]
    async fn unknown_api_route_stays_404_json_with_frontend() {
        let dist = fake_dist("api404");
        let (status, _, body) = get(router(None, Some(&dist)), "/api/nope").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(body.contains("not_found"), "body: {body}");
        assert!(!body.contains("spa shell"), "body: {body}");
        let _ = fs::remove_dir_all(&dist);
    }
}
