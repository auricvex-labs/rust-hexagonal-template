//! The boxed future returned by object-safe port traits.
//!
//! Ports return [`crate::future::BoxFuture`] instead of using `async fn` so they stay
//! usable as trait objects (`Arc<dyn UserRepository>`) without a macro
//! dependency. Implementors wrap their async block explicitly:
//! `Box::pin(async move { ... })`.

use std::future::Future;
use std::pin::Pin;

/// Boxed, `Send` future returned by port and repository traits.
///
/// The `Send` bound lets use cases run on a multi-threaded runtime; `Sync`
/// is deliberately not required, since nothing needs to share the future
/// itself across threads.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
