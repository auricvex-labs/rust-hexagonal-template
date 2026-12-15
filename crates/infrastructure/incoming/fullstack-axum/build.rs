//! Fresh-clone safety for the `rust-embed` derive in `src/lib.rs`.
//!
//! The derive needs `web/dist` to exist at compile time, but a fresh
//! clone has no frontend build yet — and `cargo test --workspace`
//! must still pass there (CI Lint/Test run before any web build).
//! Create the empty directory when `web/` exists; the router then
//! finds no embedded `index.html` and serves API-only with a warning.
//! When `web/` itself is deleted the frontend is gone for good:
//! delete this crate, `bins/fullstack`, and `docker/fullstack` with
//! it (README, Frontend section) instead of letting this script
//! resurrect an empty `web/`.

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").ok_or("cargo sets CARGO_MANIFEST_DIR")?,
    );
    // crates/infrastructure/incoming/fullstack-axum -> workspace root.
    let web = manifest_dir.join("../../../../web");
    if web.is_dir() {
        let dist = web.join("dist");
        std::fs::create_dir_all(&dist)?;
        // Rebuild (and re-embed) when the frontend build output
        // changes, so `just build-fullstack` never ships stale assets.
        println!("cargo:rerun-if-changed={}", dist.display());
    }
    Ok(())
}
