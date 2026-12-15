//! Example composition root — wires the hexagonal layers together and
//! serves the API plus the optional `web/` frontend from disk
//! (`WEB_DIST`). The embedded alternative is `bins/fullstack`; pick
//! one binary and delete the other (README, Frontend section).
//!
//! Observability is spectro: traces, logs, and metrics via OTLP, set up
//! here before anything else logs. With no `OTEL_EXPORTER_OTLP_ENDPOINT`
//! configured, telemetry is console-only and spectro logs one clear line
//! saying so; set the standard `OTEL_*` variables to export. A failed
//! telemetry init exits 2 rather than serving without observability.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

use spectro::{Config, Guard};

#[tokio::main]
async fn main() -> ExitCode {
    let mut guard = match init_telemetry() {
        Ok(guard) => guard,
        Err(code) => return code,
    };

    let port = match listen_port() {
        Ok(port) => port,
        Err(code) => {
            shutdown_telemetry(&mut guard);
            return code;
        }
    };
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(%addr, %error, "could not bind listen address");
            shutdown_telemetry(&mut guard);
            return ExitCode::FAILURE;
        }
    };

    // Replace this wiring with your own: construct the outgoing adapters
    // (e.g. `seaorm-postgres`), inject them into the application layer,
    // and serve traffic through the incoming adapter (`http-axum`). The
    // optional web frontend is served from the same origin when built.
    let web_dist = web_dist();
    let app = http_axum::router(guard.metrics(), Some(&web_dist));
    tracing::info!(%addr, "listening");

    let serve_result = axum::serve(listener, app).with_graceful_shutdown(shutdown_signal()).await;
    let exit_code = match serve_result {
        Ok(()) => {
            tracing::info!("shutdown complete");
            ExitCode::SUCCESS
        }
        Err(error) => {
            tracing::error!(%error, "server failed");
            ExitCode::FAILURE
        }
    };

    // Flush the final telemetry batch before exiting.
    shutdown_telemetry(&mut guard);
    exit_code
}

/// Initialises spectro before anything else logs, so every log line
/// carries trace context and the exporters are live before the first
/// request. Sampling is left at spectro's default
/// (`parentbased_always_on`); `OTEL_TRACES_SAMPLER` stays overridable.
/// `RUST_LOG` wins over the built-in filter when set.
///
/// `eprintln!` is deliberate on the error path: no subscriber exists
/// yet, so `tracing::error!` would be swallowed and the operator would
/// see nothing at all.
#[allow(clippy::print_stderr)]
fn init_telemetry() -> Result<Guard, ExitCode> {
    Config::builder()
        .service_name("example")
        .service_version(env!("CARGO_PKG_VERSION"))
        .environment(std::env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_owned()))
        .custom_filter("info,sqlx=warn")
        .allow_crates(["example", "http_axum"])
        .on_error(|error| {
            tracing::error!(
                signal = ?error.signal,
                message = %error.message,
                "telemetry export failed"
            );
        })
        .init()
        .map_err(|error| {
            eprintln!("error: could not initialise telemetry: {error}");
            ExitCode::from(2)
        })
}

/// The built web frontend directory: `WEB_DIST` when set (the Docker
/// image sets it), else `web/dist` relative to the working directory.
/// Missing output is not fatal — the router logs it and serves API only.
fn web_dist() -> PathBuf {
    std::env::var_os("WEB_DIST").map_or_else(|| PathBuf::from("web/dist"), PathBuf::from)
}

/// The listen port: `PORT` when set (most platforms inject it), else 8080,
/// matching the Dockerfile and compose mapping.
fn listen_port() -> Result<u16, ExitCode> {
    match std::env::var("PORT") {
        Ok(raw) => raw.parse().map_err(|error| {
            tracing::error!(port = %raw, %error, "PORT is not a valid port number");
            ExitCode::from(2)
        }),
        Err(_) => Ok(8080),
    }
}

/// Resolves on Ctrl-C or SIGTERM, so containers stop gracefully and the
/// final telemetry batch is flushed instead of dropped.
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "could not listen for Ctrl-C");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "could not listen for SIGTERM");
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received");
}

/// Flushes and shuts down telemetry, logging (not hiding) a failure.
fn shutdown_telemetry(guard: &mut Guard) {
    if let Err(error) = guard.shutdown() {
        tracing::error!(%error, "telemetry shutdown failed");
    }
}
